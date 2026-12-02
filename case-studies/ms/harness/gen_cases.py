#!/usr/bin/env python3
"""Generate language-neutral differential test cases for `ms` (deterministic)."""
import json
import os
import random
import sys

OUT = sys.argv[1] if len(sys.argv) > 1 else "golden"
UNITS = ["milliseconds", "millisecond", "msecs", "msec", "ms", "seconds", "second", "secs", "sec", "s",
         "minutes", "minute", "mins", "min", "m", "hours", "hour", "hrs", "hr", "h", "days", "day", "d",
         "weeks", "week", "w", "months", "month", "mo", "years", "year", "yrs", "yr", "y"]
SPANS = {"ms": 1, "s": 1000, "m": 60000, "h": 3600000, "d": 86400000, "w": 604800000,
         "mo": 2629800000, "y": 31557600000}


def write(name, reqs):
    d = os.path.join(OUT, name)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "stdin"), "w", encoding="utf-8") as fh:
        for r in reqs:
            fh.write(json.dumps(r, ensure_ascii=True) + "\n")


def P(s, fn="parse"):
    return {"fn": fn, "arg": s}


def F(n, long=None, fn="format"):
    r = {"fn": fn, "num": n}
    if long is not None:
        r["long"] = long
    return r


rng = random.Random(20261202)

# 1. units in every casing and spacing
reqs = []
for u in UNITS:
    for form in (u, u.upper(), u.capitalize(), u.swapcase()[:1] + u[1:]):
        for num in ("1", "2.5", ".5", "-1", "-.5", "0", "100"):
            reqs += [P(num + form), P(num + " " + form), P(num + "   " + form)]
write("001-units", reqs)

# 2. malformed and edge inputs
edge = ["", " ", "1", "-1", ".", "-", "1.", "1..5", "1.5.5", "--1", "+1", "1e3", "1E3s", "Infinity",
        "NaN", "0x10", " 1s", "1s ", "1\ts", "1\ns", "1s\n", "\n1s", "1 s s", "s", "ms", "1sec s",
        "1msec", "1msecs", "1 mo", "1mon", "1mos", "1yrss", "☃", "1☃", "000000000001s", "-0", "-0ms",
        "1" * 99, "1" * 100, "1" * 101, "9" * 100, "0." + "9" * 98,
        "\U0001F600" * 49 + "1", "\U0001F600" * 50, "\U0001F600" * 51, "é" * 100, "é" * 101,
        "1ſ", "1ſec", "1K", "1ｓ", "١s", "1٫5s", "1 s", "1 s", "1\u0000s",
        'say "hi"', "back\\slash", "\u0001\u001f\u007f", "tab\there", "  ", "1İ"]
# JSON.stringify escaping in error messages (inputs longer than 100 UTF-16 units)
edge += [c * 101 for c in ['"', "\\", "\n", "\t", "\b", "\f", "\r", "\u0000", "\u0001", "\u001f", "\u007f",
                           "\u0080", " ", " ", "﻿", "\U0001F600", "/", "<", "'"]]
edge += ["x" * 50 + '"\\\n\u0007' + "y" * 50]
write("002-parse-edge", [P(s) for s in edge] + [P(s, "parseStrict") for s in edge] + [P(s, "ms") for s in edge])

# 3. random grammar-based parse strings
reqs = []
alphabet = "0123456789.- smhdwoyrecinlSMHDWOYRECINL\t"
for _ in range(3000):
    k = rng.random()
    if k < 0.6:
        num = rng.choice(["", "-"]) + rng.choice(["", str(rng.randint(0, 10**rng.randint(0, 18)))]) + \
            rng.choice(["", "."]) + str(rng.randint(0, 10**rng.randint(0, 6)))
        sp = " " * rng.choice([0, 0, 1, 2])
        u = rng.choice(UNITS + [""])
        u = "".join(c.upper() if rng.random() < 0.3 else c for c in u)
        reqs.append(P(num + sp + u))
    else:
        reqs.append(P("".join(rng.choice(alphabet) for _ in range(rng.randint(1, 12)))))
write("003-parse-random", reqs)

# 4. format boundaries and rounding
reqs = []
nums = ["0", "-0", "1", "-1", "1.5", "-1.5", "0.1", "1e-7", "-1e-7", "5e-324", "999", "999.5", "999.9999",
        "1e21", "-1e21", "1.7976931348623157e308", "-1.7976931348623157e308", "NaN", "Infinity", "-Infinity",
        "123456789", "0.000001", "0.0000001", "1e300"]
for span in SPANS.values():
    for mult in (1, 1.5, 2, 2.5, 3.5, 0.5, 1.4999999999):
        for sign in (1, -1):
            for delta in (-1, 0, 1):
                nums.append(repr(sign * span * mult + delta))
for n in nums:
    reqs += [F(n), F(n, True), F(n, False), F(n, fn="ms"), F(n, True, fn="ms")]
write("004-format-boundaries", reqs)

# 5. random format values across magnitudes
reqs = []
for _ in range(3000):
    mag = 10 ** rng.uniform(-3, 13)
    v = rng.choice([1, -1]) * mag
    if rng.random() < 0.3:
        v = float(round(v))
    reqs.append(F(repr(v), rng.choice([True, False, None])))
write("005-format-random", reqs)

# 6. round trip: parse output of format
reqs = []
for _ in range(500):
    v = repr(rng.choice([1, -1]) * rng.randint(0, 10**12))
    reqs.append(F(v, rng.choice([True, False])))
write("006-format-ints", reqs)
