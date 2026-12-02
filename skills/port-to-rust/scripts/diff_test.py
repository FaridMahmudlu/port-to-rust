#!/usr/bin/env python3
"""Differential / golden testing: original implementation vs Rust port.

Each case is a directory under --cases containing any of:
    args              one command-line argument per line (appended to the command)
    stdin             bytes fed to standard input
    env               KEY=VALUE per line, added to the environment
    expected_stdout   expected standard output (bytes)
    expected_stderr   expected standard error (bytes)
    expected_exit     expected exit code (integer)

Modes:
    --original CMD --record            run the original, write expected_* files
    --original CMD --rust CMD          run both, compare them to each other
                                       (and to expected_* files when present)
    --rust CMD                         compare Rust against expected_* files

Exit status: 0 = all cases equivalent, 1 = differences found, 2 = usage/setup error.

Standard library only. Python 3.8+.
"""
from __future__ import annotations

import argparse
import difflib
import os
import re
import shlex
import subprocess
import sys
import time

NORMALIZERS = {
    "strip-trailing-ws": lambda b: b"\n".join(l.rstrip() for l in b.split(b"\n")),
    "crlf": lambda b: b.replace(b"\r\n", b"\n"),
    "timestamps": lambda b: re.sub(
        rb"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(\.\d+)?(Z|[+-]\d{2}:?\d{2})?", b"<TIMESTAMP>", b
    ),
    "hex-addresses": lambda b: re.sub(rb"0x[0-9a-fA-F]{6,16}", b"<ADDR>", b),
    "tmp-paths": lambda b: re.sub(rb"(/tmp|/var/folders|C:\\\\Users\\\\[^\\\\]+\\\\AppData\\\\Local\\\\Temp)[^\s'\"]*", b"<TMP>", b),
    "sort-lines": lambda b: b"\n".join(sorted(b.split(b"\n"))),
}


def load_case(path: str) -> dict:
    def rd(name):
        p = os.path.join(path, name)
        if os.path.isfile(p):
            with open(p, "rb") as fh:
                return fh.read()
        return None

    args_raw = rd("args")
    env_raw = rd("env")
    env = {}
    if env_raw:
        for line in env_raw.decode("utf-8").splitlines():
            if line.strip() and not line.lstrip().startswith("#") and "=" in line:
                k, v = line.split("=", 1)
                env[k.strip()] = v
    exit_raw = rd("expected_exit")
    return {
        "name": os.path.basename(path.rstrip("/")),
        "path": path,
        "args": args_raw.decode("utf-8").splitlines() if args_raw else [],
        "stdin": rd("stdin"),
        "env": env,
        "expected_stdout": rd("expected_stdout"),
        "expected_stderr": rd("expected_stderr"),
        "expected_exit": int(exit_raw.decode().strip()) if exit_raw else None,
    }


def run(cmd: str, case: dict, timeout: float, cwd: str | None) -> dict:
    argv = shlex.split(cmd) + case["args"]
    env = dict(os.environ)
    env.update(case["env"])
    start = time.monotonic()
    try:
        proc = subprocess.run(
            argv,
            input=case["stdin"] if case["stdin"] is not None else b"",
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            env=env,
            cwd=cwd,
            timeout=timeout,
        )
        return {"stdout": proc.stdout, "stderr": proc.stderr, "exit": proc.returncode,
                "time": time.monotonic() - start, "error": None}
    except subprocess.TimeoutExpired:
        return {"stdout": b"", "stderr": b"", "exit": None, "time": timeout, "error": f"timeout after {timeout}s"}
    except OSError as exc:
        return {"stdout": b"", "stderr": b"", "exit": None, "time": 0.0, "error": f"failed to start: {exc}"}


def normalize(data: bytes, names: list) -> bytes:
    for n in names:
        data = NORMALIZERS[n](data)
    return data


def show_diff(label: str, a: bytes, b: bytes, a_name: str, b_name: str, limit: int = 40) -> str:
    a_lines = a.decode("utf-8", errors="backslashreplace").splitlines(keepends=True)
    b_lines = b.decode("utf-8", errors="backslashreplace").splitlines(keepends=True)
    diff = list(difflib.unified_diff(a_lines, b_lines, f"{label} ({a_name})", f"{label} ({b_name})"))
    if not diff and a != b:  # differ only in bytes not visible line-wise (e.g. trailing newline)
        diff = [f"{label}: byte-level difference: {a[-20:]!r} vs {b[-20:]!r}\n"]
    if len(diff) > limit:
        diff = diff[:limit] + [f"... ({len(diff) - limit} more diff lines)\n"]
    return "".join(diff)


def compare(ref: dict, got: dict, ref_name: str, got_name: str, opts) -> list:
    problems = []
    if got.get("error"):
        return [f"{got_name}: {got['error']}"]
    if ref.get("error"):
        return [f"{ref_name}: {ref['error']}"]
    if ref.get("stdout") is not None:
        a, b = normalize(ref["stdout"], opts.normalize), normalize(got["stdout"], opts.normalize)
        if a != b:
            problems.append(show_diff("stdout", a, b, ref_name, got_name))
    if not opts.ignore_stderr and ref.get("stderr") is not None:
        a, b = normalize(ref["stderr"], opts.normalize), normalize(got["stderr"], opts.normalize)
        if a != b:
            problems.append(show_diff("stderr", a, b, ref_name, got_name))
    if ref.get("exit") is not None and ref["exit"] != got["exit"]:
        problems.append(f"exit code: {ref_name}={ref['exit']} {got_name}={got['exit']}")
    return problems


def expected_of(case: dict) -> dict | None:
    if case["expected_stdout"] is None and case["expected_stderr"] is None and case["expected_exit"] is None:
        return None
    return {"stdout": case["expected_stdout"], "stderr": case["expected_stderr"],
            "exit": case["expected_exit"], "error": None}


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--original", help="command that runs the original implementation")
    p.add_argument("--rust", help="command that runs the Rust implementation")
    p.add_argument("--cases", required=True, help="directory containing one sub-directory per case")
    p.add_argument("--record", action="store_true", help="write expected_* files from --original")
    p.add_argument("--normalize", nargs="*", default=[], choices=sorted(NORMALIZERS),
                   help="normalizers applied before comparing (document each in MIGRATION_LOG.md)")
    p.add_argument("--ignore-stderr", action="store_true", help="do not compare stderr")
    p.add_argument("--timeout", type=float, default=60.0, help="per-run timeout in seconds")
    p.add_argument("--cwd", help="working directory for both commands (default: current)")
    p.add_argument("--filter", help="only run cases whose name matches this regex")
    p.add_argument("--report", help="write a Markdown report to this file")
    opts = p.parse_args()

    if not os.path.isdir(opts.cases):
        print(f"error: cases directory not found: {opts.cases}", file=sys.stderr)
        return 2
    if opts.record and not opts.original:
        print("error: --record requires --original", file=sys.stderr)
        return 2
    if not opts.record and not opts.rust:
        print("error: provide --rust (compare) or --original --record", file=sys.stderr)
        return 2

    case_dirs = sorted(
        os.path.join(opts.cases, d) for d in os.listdir(opts.cases)
        if os.path.isdir(os.path.join(opts.cases, d))
    )
    if opts.filter:
        rx = re.compile(opts.filter)
        case_dirs = [c for c in case_dirs if rx.search(os.path.basename(c))]
    if not case_dirs:
        print("error: no cases found", file=sys.stderr)
        return 2

    results = []
    for cdir in case_dirs:
        case = load_case(cdir)
        if opts.record:
            r = run(opts.original, case, opts.timeout, opts.cwd)
            if r["error"]:
                results.append((case["name"], [f"original: {r['error']}"], None))
                continue
            for name, data in (("expected_stdout", r["stdout"]), ("expected_stderr", r["stderr"]),
                               ("expected_exit", f"{r['exit']}\n".encode())):
                with open(os.path.join(cdir, name), "wb") as fh:
                    fh.write(data)
            results.append((case["name"], [], r))
            continue

        problems = []
        rust = run(opts.rust, case, opts.timeout, opts.cwd)
        expected = expected_of(case)
        if expected:
            problems += [f"[vs expected] {x}" for x in compare(expected, rust, "expected", "rust", opts)]
        if opts.original:
            orig = run(opts.original, case, opts.timeout, opts.cwd)
            ref = {"stdout": orig["stdout"], "stderr": orig["stderr"], "exit": orig["exit"], "error": orig["error"]}
            problems += [f"[vs original] {x}" for x in compare(ref, rust, "original", "rust", opts)]
        if not expected and not opts.original:
            problems.append("no expected_* files and no --original to compare against")
        results.append((case["name"], problems, rust))

    failed = [r for r in results if r[1]]
    lines = []
    verb = "recorded" if opts.record else "equivalent"
    for name, problems, r in results:
        status = "FAIL" if problems else ("REC " if opts.record else "OK  ")
        t = f" ({r['time']:.3f}s)" if r else ""
        lines.append(f"{status} {name}{t}")
        for prob in problems:
            lines.extend("     " + l for l in prob.rstrip("\n").splitlines())
    summary = f"{len(results) - len(failed)}/{len(results)} cases {verb}"
    if opts.normalize:
        summary += f" (normalizers: {', '.join(opts.normalize)})"
    print("\n".join(lines))
    print(summary)

    if opts.report:
        with open(opts.report, "w", encoding="utf-8") as fh:
            fh.write("# Differential Test Report\n\n")
            fh.write(f"- Original: `{opts.original or '(expected files)'}`\n- Rust: `{opts.rust or '-'}`\n")
            fh.write(f"- Cases: `{opts.cases}`\n- Result: **{summary}**\n\n")
            for name, problems, _ in results:
                if problems:
                    fh.write(f"## {name}\n\n```diff\n" + "\n".join(problems) + "\n```\n\n")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
