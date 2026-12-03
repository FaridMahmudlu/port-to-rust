"""Generate jsmn inputs: random JSON, then byte-level damage.

Output: for each case, a 4-byte little-endian length followed by the bytes.
Usage: python3 gen_cases.py N SEED > cases.bin
"""
import random
import struct
import sys

ALPHABET = (list(b'{}[]":,\\ \t\r\n') + list(b"0123456789-+.eEtrufalsn")
            + list(b"bfnrtu/") + list(b"aAfF09") + [0, 11, 1, 31, 127, 128, 200, 255])


def value(r, depth):
    k = r.random()
    if depth > 4 or k < 0.35:
        return scalar(r)
    if k < 0.65:
        return "[" + ",".join(value(r, depth + 1) for _ in range(r.randint(0, 4))) + "]"
    items = []
    for _ in range(r.randint(0, 4)):
        key = string(r) if r.random() < 0.9 else scalar(r)
        items.append(key + ws(r) + ":" + ws(r) + value(r, depth + 1))
    return "{" + ("," + ws(r)).join(items) + "}"


def ws(r):
    return r.choice(["", "", " ", "\n", "\t", " \r\n "])


def string(r):
    parts = []
    for _ in range(r.randint(0, 6)):
        k = r.random()
        if k < 0.6:
            parts.append(r.choice("abcxyz ÄöЖ€😀"))
        elif k < 0.8:
            parts.append("\\" + r.choice('"\\/bfnrt'))
        else:
            parts.append("\\u" + "".join(r.choice("0123456789abcdefABCDEF") for _ in range(4)))
    return '"' + "".join(parts) + '"'


def scalar(r):
    return r.choice([
        lambda: str(r.randint(-10**6, 10**6)),
        lambda: f"{r.uniform(-1e3, 1e3):.{r.randint(0, 5)}f}",
        lambda: f"{r.randint(1, 9)}e{r.randint(-20, 20)}",
        lambda: r.choice(["true", "false", "null"]),
        lambda: string(r),
        lambda: r.choice(["foo", "x1", "-", "tru", "nul"]),  # loose primitives
    ])()


def damage(r, b):
    b = bytearray(b)
    for _ in range(r.choice([0, 0, 1, 1, 2, 3, 6])):
        op = r.random()
        i = r.randint(0, len(b))
        if op < 0.35 and b:
            del b[min(i, len(b) - 1)]
        elif op < 0.7:
            b.insert(i, r.choice(ALPHABET))
        elif b:
            b[min(i, len(b) - 1)] = r.choice(ALPHABET)
    if r.random() < 0.15:
        b = b[: r.randint(0, len(b))]  # truncated document
    return bytes(b)


def main():
    n, seed = int(sys.argv[1]), int(sys.argv[2])
    r = random.Random(seed)
    out = sys.stdout.buffer
    for _ in range(n):
        if r.random() < 0.05:
            b = bytes(r.choice(ALPHABET) for _ in range(r.randint(0, 24)))
        else:
            b = damage(r, value(r, 0).encode())
        out.write(struct.pack("<I", len(b)) + b)


main()
