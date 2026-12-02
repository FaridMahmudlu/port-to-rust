#!/usr/bin/env python3
"""Micro-benchmarks for python-semver; run once per source tree and compare.

    PYTHONPATH=ORIG/src   python3 bench.py
    PYTHONPATH=HYBRID/src python3 bench.py
"""
import random
import timeit

import semver.version as V
from semver import Version

rnd = random.Random(7)
strs = [
    f"{rnd.randint(0, 99)}.{rnd.randint(0, 99)}.{rnd.randint(0, 99)}"
    + (f"-{rnd.choice(['rc', 'alpha', 'beta'])}.{rnd.randint(0, 20)}" if rnd.random() < 0.6 else "")
    + (f"+build.{rnd.randint(0, 999)}" if rnd.random() < 0.3 else "")
    for _ in range(1000)
]
vers = [Version.parse(s) for s in strs]
same_core = [Version(1, 2, 3, f"rc.{rnd.randint(0, 20)}.{rnd.choice(['a', 'b', '1'])}") for _ in range(1000)]

cases = {
    "parse": lambda: [Version.parse(s) for s in strs],
    "compare (prerelease differs)": lambda: [a.compare(b) for a, b in zip(same_core, same_core[1:])],
    "sort 1000": lambda: sorted(vers),
    "bump_prerelease": lambda: [v.bump_prerelease() for v in vers],
    "bump_build": lambda: [v.bump_build() for v in vers],
    "match": lambda: [v.match(">=1.2.3") for v in vers],
}
print("backend:", "rust" if getattr(V, "_rs", None) else "python")
for name, f in cases.items():
    best = min(timeit.repeat(f, number=20, repeat=5)) / 20
    print(f"{name:30s} {best * 1e3:8.3f} ms per 1000-item batch")
