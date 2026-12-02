#!/usr/bin/env python3
"""Differential test: original python-semver vs the Rust-backed hybrid.

Runs the same seeded random operations in two interpreters (one per source tree)
and compares every result, including exception types and messages.

    python3 diff_semver.py --original ORIG/src --hybrid HYBRID/src [--n 200000] [--seed 1]

The hybrid tree needs `semver_native` importable (maturin build + pip install).
"""
import argparse
import json
import os
import random
import subprocess
import sys

WORKER = r'''
import json, random, sys, warnings
warnings.simplefilter("ignore")
import semver.version as V
from semver import Version
mode = sys.argv[1]
if mode == "hybrid":
    assert V._rs is not None, "semver_native not loaded"
else:
    assert getattr(V, "_rs", None) is None
seed, n = int(sys.argv[2]), int(sys.argv[3])
rnd = random.Random(seed)

DIGITS = "0123456789"
UNI_DIGITS = "٠١٩۵०０９\U0001d7ce\U0001d7d9၀"
NOT_DECIMAL = "²①½Ⅷ"  # digit-like but not Nd
ALNUM = "abcxyzABZ-"
ODD = "\n\t .+-_\x00éİK𐏿"

def piece():
    r = rnd.random()
    k = rnd.randint(0, 4)
    if r < 0.35:
        return "".join(rnd.choice(DIGITS) for _ in range(rnd.randint(1, 3)))
    if r < 0.6:
        return "".join(rnd.choice(ALNUM + DIGITS) for _ in range(rnd.randint(1, 4)))
    if r < 0.75:
        return "".join(rnd.choice(UNI_DIGITS + DIGITS) for _ in range(rnd.randint(1, 3)))
    if r < 0.85:
        return "".join(rnd.choice(NOT_DECIMAL + DIGITS + ALNUM) for _ in range(k + 1))
    if r < 0.9:
        return "9" * rnd.randint(1, 40)
    return "".join(rnd.choice(ODD + ALNUM + DIGITS) for _ in range(k + 1))

def ident():
    return ".".join(piece() for _ in range(rnd.randint(1, 4)))

def vstr():
    r = rnd.random()
    if rnd.random() < 0.75:  # mostly well-formed cores, so later stages are reached
        core = ".".join(rnd.choice(["0", "1", "2", "10", str(rnd.randint(0, 10**rnd.randint(1, 30)))]) for _ in range(rnd.choice([1, 2, 3, 3, 3, 3])))
    else:
        core = ".".join(rnd.choice(["0", "1", "2", "10", "01", piece()]) for _ in range(rnd.choice([1, 2, 3, 3, 3, 4])))
    s = core
    if rnd.random() < 0.6:
        s += "-" + (ident() if rnd.random() < 0.5 else ".".join(rnd.choice(["rc", "alpha", "1", "2", "10", "x-y", "0a"]) for _ in range(rnd.randint(1, 3))))
    if rnd.random() < 0.3:
        s += "+" + ident()
    if r < 0.05:
        s += "\n"
    if r > 0.97:
        s = s.replace(".", rnd.choice(ODD), 1)
    return s

def anyver():
    for _ in range(20):
        try:
            return Version.parse(vstr(), optional_minor_and_patch=True)
        except ValueError:
            pass
    return Version(rnd.randint(0, 3), rnd.randint(0, 3), rnd.randint(0, 3), ident() if rnd.random() < 0.7 else None, ident() if rnd.random() < 0.3 else None)

def safe(f):
    try:
        return ascii(f())
    except Exception as e:  # noqa: BLE001 -- the exception itself is the result
        return "EXC " + type(e).__name__ + ": " + ascii(str(e))

def mkver(pre, build):
    return Version(1, 2, 3, pre, build)

ops = [
    lambda: ("parse", safe(lambda: Version.parse(vstr()))),
    lambda: ("parse_opt", safe(lambda: Version.parse(vstr(), optional_minor_and_patch=True))),
    lambda: ("init", safe(lambda: mkver(ident() if rnd.random() < 0.8 else None, ident() if rnd.random() < 0.5 else None))),
    lambda: ("nat_cmp", safe(lambda: Version._nat_cmp(rnd.choice([None, "", ident()]), rnd.choice([None, "", ident()])))),
    lambda: ("compare", safe(lambda: anyver().compare(anyver()))),
    lambda: ("compare_str", safe(lambda: anyver().compare(vstr()))),
    lambda: ("match", safe(lambda: anyver().match(rnd.choice(["", ">", "<", ">=", "<=", "==", "!=", "=", "~", "é"]) + vstr()))),
    lambda: ("bump_pre", safe(lambda: anyver().bump_prerelease(rnd.choice([None, "", "rc", "alpha", piece()]), bump_when_empty=rnd.random() < 0.5))),
    lambda: ("bump_build", safe(lambda: anyver().bump_build(rnd.choice([None, "", "build", piece()])))),
    lambda: ("inc_pre", safe(lambda: Version._increment_prerelease(rnd.choice([ident(), piece(), ident() + "\n", ident() + "\n" + piece()])))),
    lambda: ("inc_str", safe(lambda: Version._increment_string(rnd.choice([ident(), piece(), vstr()])))),
    lambda: ("next", safe(lambda: anyver().next_version(rnd.choice(["major", "minor", "patch", "prerelease", "build"]), rnd.choice(["rc", "alpha", "a", piece()])))),
    lambda: ("compatible", safe(lambda: anyver().is_compatible(anyver()))),
    lambda: ("sort", safe(lambda: [str(v) for v in sorted(anyver() for _ in range(5))])),
]
out = sys.stdout
for i in range(n):
    name, res = rnd.choice(ops)()
    out.write(name + "\t" + res + "\n")
'''


def run(src, mode, seed, n):
    env = dict(os.environ, PYTHONPATH=src, PYTHONHASHSEED="0")
    p = subprocess.run(
        [sys.executable, "-c", WORKER, mode, str(seed), str(n)],
        env=env, capture_output=True, text=True, check=False,
    )
    if p.returncode != 0:
        sys.exit(f"{mode} worker failed:\n{p.stderr}")
    return p.stdout.splitlines()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--original", required=True)
    ap.add_argument("--hybrid", required=True)
    ap.add_argument("--n", type=int, default=200000)
    ap.add_argument("--seed", type=int, default=1)
    a = ap.parse_args()
    orig = run(a.original, "original", a.seed, a.n)
    hyb = run(a.hybrid, "hybrid", a.seed, a.n)
    assert len(orig) == len(hyb) == a.n, (len(orig), len(hyb))
    diffs = [(i, o, h) for i, (o, h) in enumerate(zip(orig, hyb)) if o != h]
    stats = {}
    for line in orig:
        op, res = line.split("\t", 1)
        s = stats.setdefault(op, [0, 0])
        s[0] += 1
        s[1] += res.startswith("EXC")
    print(json.dumps({"seed": a.seed, "ops": a.n, "diffs": len(diffs),
                      "per_op_total_and_exceptions": stats}, indent=1))
    for i, o, h in diffs[:20]:
        print(f"#{i}\n  original: {o}\n  hybrid:   {h}")
    sys.exit(1 if diffs else 0)


if __name__ == "__main__":
    main()
