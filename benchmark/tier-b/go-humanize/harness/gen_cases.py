#!/usr/bin/env python3
"""Generate differential cases for go-humanize. One case per line:
FN<TAB>ARG... where u64/i64 are decimal, floats are 16-hex-digit IEEE bits and
strings are hex bytes. Deterministic for a given seed.

Usage: gen_cases.py N SEED > cases.tsv
"""
import random
import struct
import sys

N, SEED = int(sys.argv[1]), int(sys.argv[2])
rnd = random.Random(SEED)


def fbits(x):
    return struct.pack(">d", x).hex()


def h(b):
    if isinstance(b, str):
        b = b.encode("utf-8", "surrogatepass")
    return b.hex() or "-"


SPECIAL_F = [0.0, -0.0, float("inf"), float("-inf"), float("nan"), 5e-324, 2.2250738585072014e-308,
             1.7976931348623157e308, 1e-30, 1e30, 1e300, -1e-300, 0.5, 1.5, 2.5, 0.125, 1e21, 1e-7,
             999.9999999, 1000.0, 999999.5, 0.000000001, -0.000000001, 1e-9, 9.995, 1.005]
UNITS = ["b", "kb", "kib", "mb", "mib", "gb", "gib", "tb", "tib", "pb", "pib", "eb", "eib", "k", "ki",
         "m", "mi", "g", "gi", "t", "ti", "p", "pi", "e", "ei", "", "KB", "KİB", "Kİb", "MiB ", " gb",
         "\tGB\n", "\vkb\v", "\x0cMB\r", "\x1cMB", "\u0085kb", "bytes", "kß", "ＭＢ", " MB ", "zb"]
NUM_CHARS = "0123456789.,_-+eExXpP"
UNI_DIGITS = ["٣", "٠", "۵", "१", "０", "𝟘", "²", "½", "Ⅻ"]
SI_CHARS = list("qryzafpnµmkMGTPEZYRQμ") + ["", "", "x", "μ"]


def rand_float():
    k = rnd.random()
    if k < 0.15:
        return rnd.choice(SPECIAL_F)
    if k < 0.35:  # around powers of ten / thousand
        base = 10.0 ** rnd.randint(-35, 35)
        return base * rnd.choice([1, 1 - 1e-16, 1 + 1e-15, 0.9999999, 1.0000001, 999.5, 0.9995]) * rnd.choice([1, -1])
    if k < 0.5:
        return struct.unpack(">d", rnd.getrandbits(64).to_bytes(8, "big"))[0]
    if k < 0.75:
        return round(rnd.uniform(-1e6, 1e6), rnd.randint(0, 9))
    return rnd.uniform(-1, 1) * 10.0 ** rnd.randint(-12, 20)


def rand_u64():
    k = rnd.random()
    if k < 0.3:
        b = rnd.choice([1000, 1024])
        e = rnd.randint(0, 6)
        v = b ** e * rnd.choice([1, 999, 1000, 1023, 9995, 99949, 99950, 999499, 999500]) // rnd.choice([1, 1, 10, 100])
        return max(0, min(2**64 - 1, v + rnd.randint(-2, 2)))
    if k < 0.4:
        return rnd.choice([0, 1, 9, 10, 2**53, 2**53 + 1, 2**63, 2**64 - 1, 2**64 - 2])
    if k < 0.7:
        return rnd.getrandbits(rnd.randint(1, 64))
    return rnd.randint(0, 10**rnd.randint(1, 19))


def rand_i64():
    k = rnd.random()
    if k < 0.2:
        return rnd.choice([0, 7, 8, -1, -8, 999, 1000, -1000, 2**63 - 1, -(2**63), -(2**63) + 1])
    v = rnd.getrandbits(rnd.randint(1, 63))
    return -v if rnd.random() < 0.5 else v


def num_string():
    k = rnd.random()
    if k < 0.3:
        s = f"{rnd.uniform(0, 10**rnd.randint(0, 22)):.{rnd.randint(0, 4)}f}"
        if rnd.random() < 0.3:  # thousands separators
            ip, _, fp = s.partition(".")
            ip = f"{int(ip):,}"
            s = ip + ("." + fp if fp else "")
        return s
    if k < 0.45:
        return str(rnd.getrandbits(rnd.randint(1, 80)))
    if k < 0.6:
        return rnd.choice(["", ".", "..", "1.2.3", "1,,000", "0x1p4", "1_000", "_1", "1__0", "1e400",
                           "1e-400", "inf", "Infinity", "nan", "-0", "+5", "5.", ".5", "1e", "0x", "0x1",
                           "0x1.8p1", "1e99999", "0." + "0" * 10005 + "1e10010", "18446744073709551615",
                           "18446744073709551616", "9223372036854775807", "-9223372036854775808",
                           "9223372036854775808", "18,446,744,073,709,551,615"])
    if k < 0.75:
        return "".join(rnd.choice(NUM_CHARS) for _ in range(rnd.randint(1, 12)))
    s = str(rnd.randint(0, 10**6))
    i = rnd.randint(0, len(s))
    return s[:i] + rnd.choice(UNI_DIGITS) + s[i:]


def maybe_invalid(b):
    if rnd.random() < 0.05:
        i = rnd.randint(0, len(b))
        b = b[:i] + rnd.choice([b"\xff", b"\xe2\x82", b"\xc0\xaf", b"\xed\xa0\x80"]) + b[i:]
    return b


def fmt_string():
    k = rnd.random()
    if k < 0.5:
        return rnd.choice(["", "#,###.##", "#,###.", "#,###", "# ###,##", "#.###,######", "#,##0.###",
                           "+#,###.##", "#0.", "#0", "#.##########", "+#.###,#", "x#", "#,##.##", "#.#",
                           "+", "# ###.#", "#'###.##"])
    return "".join(rnd.choice("#0.,+ ' x") for _ in range(rnd.randint(1, 14)))


def case():
    fn = rnd.choice(["Bytes", "BytesN", "IBytes", "IBytesN", "ParseBytes", "Comma", "Commaf",
                     "CommafWithDigits", "ParseComma", "ParseCommaf", "Ftoa", "FtoaWithDigits",
                     "ComputeSI", "SI", "SIWithDigits", "ParseSI", "FormatFloat", "FormatInteger",
                     "Ordinal"])
    if fn in ("Bytes", "IBytes"):
        return [fn, str(rand_u64())]
    if fn in ("BytesN", "IBytesN"):
        return [fn, str(rand_u64()), str(rnd.choice([-1, 0, 1, 2, 3, 4, 5, 6, 10, 17, 30, 400]))]
    if fn == "ParseBytes":
        s = num_string() + rnd.choice(["", " ", "  ", "\t", "\v", "\u00a0", "\u3000"]) + rnd.choice(UNITS)
        return [fn, h(maybe_invalid(s.encode()))]
    if fn in ("Comma", "Ordinal"):
        return [fn, str(rand_i64())]
    if fn == "FormatInteger":
        return [fn, h(fmt_string()), str(rand_i64())]
    if fn in ("Commaf", "Ftoa", "ComputeSI"):
        return [fn, fbits(rand_float())]
    if fn in ("CommafWithDigits", "FtoaWithDigits"):
        return [fn, fbits(rand_float()), str(rnd.choice([-2, 0, 1, 2, 3, 6, 9, 12]))]
    if fn in ("ParseComma", "ParseCommaf"):
        return [fn, h(maybe_invalid(num_string().encode()))]
    if fn == "SI":
        return [fn, fbits(rand_float()), h(rnd.choice(["B", "F", "", "Hz", "ß", "\n"]))]
    if fn == "SIWithDigits":
        return [fn, fbits(rand_float()), str(rnd.choice([-1, 0, 1, 2, 5, 9])), h(rnd.choice(["B", "F", "m"]))]
    if fn == "ParseSI":
        s = num_string() + rnd.choice(["", " ", "\t", "\n", "\v", "  "]) + rnd.choice(SI_CHARS) + \
            rnd.choice(["F", "B", "Hz", "", "F\nx", "Ω"])
        return [fn, h(maybe_invalid(s.encode()))]
    return ["FormatFloat", h(fmt_string()), fbits(rand_float())]


out = sys.stdout
for _ in range(N):
    out.write("\t".join(case()) + "\n")
