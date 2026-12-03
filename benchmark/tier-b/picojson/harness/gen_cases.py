"""picojson inputs: random JSON with awkward numbers, escapes and nesting,
then byte-level damage. Output: 4-byte LE length + bytes per case.
Usage: python3 gen_cases.py N SEED > cases.bin"""
import random
import struct
import sys

NUMS = ["0", "-0", "1", "-1", "01", "00", "1.", "-.5", ".5", "1e5", "1E+05", "1e-400", "1e999", "-1e999",
        "9007199254740992", "9007199254740993", "123456789012345678901234567890", "1.7976931348623157e+308",
        "9223372036854775807", "9223372036854775808", "-9223372036854775808", "-9223372036854775809",
        "4.9406564584124654e-324", "2.2250738585072011e-308", "0.1", "1e+", "1-2", "--1", "-", "1e5.5",
        "3.14159", "1.5e300", "0.30000000000000004", "100000000000000000000", "1e17", "123e-20"]
ESC = ['\\"', '\\\\', '\\/', '\\b', '\\f', '\\n', '\\r', '\\t', '\\u0000', '\\u001f', '\\u007f', '\\u00e9',
       '\\u20ac', '\\ud83d\\ude00', '\\ud800', '\\udc00', '\\ud800x', '\\ud800\\u0041', '\\uZZZZ', '\\u12', '\\x']


def rnum(r):
    k = r.random()
    if k < 0.4:
        return r.choice(NUMS)
    if k < 0.6:
        return str(r.randint(-2**70, 2**70))
    if k < 0.8:
        return repr(r.uniform(-1e6, 1e6))
    m = r.choice(["1", "-2.5", "7.000001", "9.999999999999999"])
    return f"{m}e{r.randint(-330, 330)}"


def rstr(r):
    parts = []
    for _ in range(r.randint(0, 6)):
        k = r.random()
        if k < 0.5:
            parts.append(r.choice(["a", "key", " ", "é", "€", "😀", "/"]))
        elif k < 0.85:
            parts.append(r.choice(ESC))
        else:
            parts.append(chr(r.choice([1, 9, 10, 0x7f])))
    return '"' + "".join(parts) + '"'


def ws(r):
    return r.choice(["", "", "", " ", "\n", "\t", "\r\n  "])


def value(r, depth):
    k = r.random()
    if depth > 6 or k < 0.45:
        return r.choice([lambda: rnum(r), lambda: rstr(r), lambda: r.choice(["true", "false", "null", "nul", "tru"])])()
    if k < 0.7:
        return "[" + ws(r) + ("," + ws(r)).join(value(r, depth + 1) for _ in range(r.randint(0, 4))) + ws(r) + "]"
    keys = [r.choice(['"a"', '"b"', '"\\u0061"', '"z"', '"é"', '""']) if r.random() < 0.6 else rstr(r)
            for _ in range(r.randint(0, 4))]
    return "{" + ws(r) + ",".join(k + ws(r) + ":" + ws(r) + value(r, depth + 1) for k in keys) + ws(r) + "}"


def deep(r):
    n = r.randint(95, 130)
    opens = [r.choice("[{") for _ in range(n)]
    s = "".join(o if o == "[" else '{"k":' for o in opens) + rnum(r)
    return s + "".join("]" if o == "[" else "}" for o in reversed(opens))


def damage(r, b):
    b = bytearray(b)
    alphabet = b'{}[]":,\\ \t\n0123456789-+.eEuntrfals' + bytes([0, 1, 0x7f, 0x80, 0xc3, 0xff])
    for _ in range(r.choice([0, 0, 0, 1, 2, 4])):
        i = r.randint(0, len(b))
        op = r.random()
        if op < 0.35 and b:
            del b[min(i, len(b) - 1)]
        elif op < 0.7:
            b.insert(i, r.choice(alphabet))
        elif b:
            b[min(i, len(b) - 1)] = r.choice(alphabet)
    if r.random() < 0.1:
        b = b[: r.randint(0, len(b))]
    if r.random() < 0.1:
        b += r.choice([b" trailing", b"abc", b"\n\n]"])
    return bytes(b)


def main():
    n, seed = int(sys.argv[1]), int(sys.argv[2])
    r = random.Random(seed)
    out = sys.stdout.buffer
    for _ in range(n):
        doc = deep(r) if r.random() < 0.03 else ws(r) + value(r, 0) + ws(r)
        b = damage(r, doc.encode("utf-8"))
        out.write(struct.pack("<I", len(b)) + b)


main()
