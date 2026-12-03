#!/usr/bin/env python3
"""Build the strangler package: original go-version with the ported exported
functions removed from the *non-test* sources and replaced by rust_bridge.go.
Test files are copied byte for byte (checked by hash).

Usage: make_shim.py ORIGINAL_DIR OUT_DIR LIBGOVERSION_FFI_A
"""
import hashlib
import os
import re
import shutil
import subprocess
import sys

PORTED = ["newVersion", "Compare", "equalSegments", "allZero", "isNumericIdentifier",
          "compareNumericIdentifiers", "comparePart", "comparePrereleases", "parseSingle",
          "prereleaseCheck", "constraintEqual", "constraintNotEqual", "constraintGreaterThan", "constraintLessThan", "constraintGreaterThanEqual", "constraintLessThanEqual", "constraintPessimistic"]


def remove_func(src, name):
    m = re.search(r"(?m)^(//[^\n]*\n)*func (\(\w+ \*?\w+\) )?" + re.escape(name) + r"\(", src)
    if not m:
        return src, False
    i = src.index("{", m.end())
    depth = 0
    for j in range(i, len(src)):
        if src[j] == "{":
            depth += 1
        elif src[j] == "}":
            depth -= 1
            if depth == 0:
                return src[:m.start()] + src[j + 1:], True
    raise SystemExit(f"unbalanced braces in {name}")


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def main():
    orig, out, lib = sys.argv[1:4]
    if os.path.exists(out):
        shutil.rmtree(out)
    shutil.copytree(orig, out, ignore=shutil.ignore_patterns(".git"))
    removed = set()
    for fn in sorted(os.listdir(out)):
        if fn.endswith(".go") and not fn.endswith("_test.go"):
            p = os.path.join(out, fn)
            src = open(p).read()
            for name in PORTED:
                src, ok = remove_func(src, name)
                if ok:
                    removed.add(name)
            open(p, "w").write(src)
    missing = set(PORTED) - removed
    if missing:
        raise SystemExit(f"not found: {sorted(missing)}")
    here = os.path.dirname(os.path.abspath(__file__))
    shutil.copy(os.path.join(here, "rust_bridge.go"), out)
    shutil.copy(lib, os.path.join(out, "libgoversion_ffi.a"))
    # Drop imports the removed functions left unused (Go rejects them).
    for _ in range(20):
        r = subprocess.run(["go", "build", "./..."], cwd=out, capture_output=True, text=True)
        bad = re.findall(r"^\./?([\w./]+\.go):(\d+):\d+: \"[^\"]+\" imported and not used", r.stderr, re.M)
        if not bad:
            break
        for f, line in bad:
            p = os.path.join(out, f)
            lines = open(p).read().split("\n")
            lines[int(line) - 1] = ""
            open(p, "w").write("\n".join(lines))
    if r.returncode != 0:
        raise SystemExit(r.stderr)
    for root, _, files in os.walk(orig):
        for fn in files:
            if fn.endswith("_test.go"):
                a = os.path.join(root, fn)
                b = os.path.join(out, os.path.relpath(a, orig))
                assert sha(a) == sha(b), f"test file changed: {fn}"
    print(f"shim ready: {len(removed)} functions replaced by Rust calls; test files unchanged")


if __name__ == "__main__":
    main()
