#!/usr/bin/env python3
"""Differential cases for go-version. FN<TAB>hex-args... (strings hex-encoded).
Usage: gen_cases.py N SEED > cases.tsv"""
import random
import sys

N, SEED = int(sys.argv[1]), int(sys.argv[2])
rnd = random.Random(SEED)
ALNUM = "0123456789abcxyzABCZ-~"


def num():
    k = rnd.random()
    if k < 0.6:
        return str(rnd.randint(0, 12))
    if k < 0.8:
        return rnd.choice(["0", "00", "01", "007", "10", "999"])
    return str(rnd.getrandbits(rnd.randint(40, 70)))


def ident():
    k = rnd.random()
    if k < 0.3:
        return num()
    if k < 0.5:
        return rnd.choice(["alpha", "beta", "rc", "pre", "dev", "SNAPSHOT", "a1", "1a", "-", "~", "x-y"])
    return "".join(rnd.choice(ALNUM) for _ in range(rnd.randint(1, 5)))


def clean_version():
    s = rnd.choice(["", "", "", "v"]) + ".".join(str(rnd.choice([0, 0, 1, 1, 2, 3, 10])) for _ in range(rnd.choice([1, 2, 3, 3, 3, 4])))
    if rnd.random() < 0.35:
        s += "-" + ".".join(rnd.choice(["alpha", "beta", "rc", "1", "2", "10", "a1", "pre"]) for _ in range(rnd.randint(1, 2)))
    if rnd.random() < 0.15:
        s += "+" + rnd.choice(["build", "1", "sha.abc"])
    return s


def related(v):
    """A version close to v: equal-ish, trailing zeros, other prerelease..."""
    k = rnd.random()
    if k < 0.2:
        return v
    if k < 0.4:
        return v.split("+")[0] + rnd.choice(["", "+x", "+build.2"])
    if k < 0.6:
        base = v.split("-")[0].split("+")[0]
        return base + rnd.choice([".0", ".0.0", "", "-alpha", "-1", ".0-beta"])
    if k < 0.8:
        return v.split("-")[0].split("+")[0] + "-" + rnd.choice(["alpha", "alpha.1", "beta", "rc.1", "1", "01", "a"])
    return clean_version()


def version():
    if rnd.random() < 0.5:
        return clean_version()
    if rnd.random() < 0.08:
        return rnd.choice(["", "v", "1", "1.", ".1", "1..2", "v1.2.3", "1.2.3-", "1.2.3+", "1.2.3-+",
                           "1.2.3--", "1.2.3.beta", "1.2beta", "1.2-beta", "1.2.3~1", "1.0.0-0.0",
                           "1.2.3 ", " 1.2.3", "1.2.3\n", "1.2.3-é", "1.2.3+\xff", "١.٢.٣",
                           "18446744073709551616.0", "9223372036854775807.1", "1.2.3+a.b..c"])
    s = rnd.choice(["", "", "", "v"]) + ".".join(num() for _ in range(rnd.choice([1, 2, 3, 3, 3, 4, 5])))
    k = rnd.random()
    if k < 0.45:
        s += rnd.choice(["-", "-", ""]) + ".".join(ident() for _ in range(rnd.randint(1, 3)))
    if rnd.random() < 0.25:
        s += "+" + ".".join(ident() for _ in range(rnd.randint(1, 3)))
    if rnd.random() < 0.03:
        i = rnd.randint(0, len(s))
        s = s[:i] + rnd.choice(["!", " ", "_", "\x00", ".."]) + s[i:]
    return s


def enc(s):
    # Sometimes latin-1 encoded, which makes invalid UTF-8 out of \xff and é.
    latin = all(ord(c) <= 0xff for c in s) and any(ord(c) >= 0x80 for c in s) and rnd.random() < 0.5
    b = s.encode("latin-1") if latin else s.encode("utf-8", "surrogatepass")
    return b.hex() or "-"


WS = ["", "", " ", "  ", "\t", "\v", "\n", "\f", " "]


def constraint(base=None):
    parts = []
    noisy = rnd.random() < 0.15
    for _ in range(rnd.choice([1, 1, 2, 3, 4, 22, 45])):
        op = rnd.choice(["", "=", "!=", ">", "<", ">=", "<=", "~>", "~>", ">=", "<"] + (["~", "==", "=>"] if noisy else []))
        ws = WS if noisy else ["", "", " "]
        v = version() if noisy else (related(base) if base and rnd.random() < 0.7 else clean_version())
        parts.append(rnd.choice(ws) + op + rnd.choice(ws) + v + rnd.choice(ws))
    return ",".join(parts)


for _ in range(N):
    k = rnd.random()
    if k < 0.25:
        print("NewVersion", enc(version()), enc(rnd.choice(["", "", "", "v", "release-", "x"])), sep="\t")
    elif k < 0.35:
        print("NewSemver", enc(version()), sep="\t")
    elif k < 0.6:
        a = version()
        print("Compare", enc(a), enc(related(a) if rnd.random() < 0.7 else version()), sep="\t")
    elif k < 0.85:
        v = clean_version() if rnd.random() < 0.8 else version()
        print("Check", enc(constraint(v)), enc(v), sep="\t")
    else:
        c = constraint(clean_version())
        parts = c.split(",")
        rnd.shuffle(parts)
        other = ",".join(parts) if rnd.random() < 0.6 else constraint(clean_version())
        print("Equals", enc(c), enc(other), sep="\t")
