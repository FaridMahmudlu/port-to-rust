"""utfcpp inputs: valid UTF-8 mixed with every kind of broken sequence.
Output: 4-byte LE length + bytes per case. Usage: python3 gen_cases.py N SEED"""
import random
import struct
import sys

PIECES = [b"a", b"Z", b"\x00", b"\x7f", "é".encode(), "€".encode(), "😀".encode(), "\U0010ffff".encode(),
          b"\xef\xbb\xbf",  # BOM
          b"\x80", b"\xbf", b"\xc0", b"\xc1\xbf", b"\xc0\x80", b"\xc2", b"\xe0\x80\x80", b"\xe0\x9f\xbf",
          b"\xe0\xa0", b"\xed\xa0\x80", b"\xed\x9f\xbf", b"\xed\xa0\x41", b"\xf0\x8f\xbf\xbf", b"\xf0\x90\x80",
          b"\xf4\x90\x80\x80", b"\xf4\x8f\xbf\xbf", b"\xf5\x80\x80\x80", b"\xf7\xbf\xbf\xbf", b"\xf8\x88\x80\x80\x80",
          b"\xfe", b"\xff", b"\xe2\x82", b"\xe2\x82\xac", b"\xf0\x9f\x98"]


def main():
    n, seed = int(sys.argv[1]), int(sys.argv[2])
    r = random.Random(seed)
    out = sys.stdout.buffer
    for _ in range(n):
        if r.random() < 0.15:
            b = bytes(r.randrange(256) for _ in range(r.randint(0, 24)))
        else:
            b = b"".join(r.choice(PIECES) for _ in range(r.randint(0, 10)))
        out.write(struct.pack("<I", len(b)) + b)


main()
