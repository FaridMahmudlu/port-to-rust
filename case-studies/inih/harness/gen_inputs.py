#!/usr/bin/env python3
"""Deterministic random INI-like inputs (length-prefixed records) for differential fuzzing."""
import random
import struct
import sys

out, n, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
r = random.Random(seed)
TOKENS = [b"[", b"]", b"=", b":", b";", b"#", b" ", b"  ", b"\t", b"\x0b", b"\x0c", b"\r", b"\n", b"\n", b"\n",
          b"\r\n", b"\x00", b"\xef\xbb\xbf", b"name", b"value", b"sec", b"user", b"parse_error", b"a", b"b",
          b"x" * 15, b"y" * 40, b"z" * 120, "é".encode(), "😀".encode(), b"\xff", b"\x80", b"\\", b"\""]
LINES = [b"[section]\n", b"name = value\n", b"  continued\n", b"; comment\n", b"# comment\n",
         b"key: v ; inline\n", b"key=v;not\n", b"novalue\n", b"[bad\n", b"user=parse_error\n", b"\n",
         b"[" + b"s" * 60 + b"]\n", b"n" * 60 + b"=v\n", b"k=" + b"v" * 250 + b"\n"]
with open(out, "wb") as f:
    for _ in range(n):
        parts = []
        for _ in range(r.randint(0, 25)):
            parts.append(r.choice(LINES) if r.random() < 0.4 else r.choice(TOKENS))
        if r.random() < 0.2:
            parts.insert(0, b"\xef\xbb\xbf")
        data = b"".join(parts)
        f.write(struct.pack("<I", len(data)) + data)
