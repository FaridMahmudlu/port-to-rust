"""Extract sbox, rsbox and Rcon from aes.c into rust/src/tables.rs.
Usage: python3 harness/gen_tables.py $TINY_AES_SRC/aes.c > rust/src/tables.rs"""
import re
import sys

src = open(sys.argv[1]).read()
print("//! Tables extracted from tiny-AES-c's aes.c by `harness/gen_tables.py`, not retyped.")
for name, rust in [("sbox", "SBOX"), ("rsbox", "RSBOX"), ("Rcon", "RCON")]:
    body = re.search(r"static const uint8_t %s\[(\d+)\] = \{(.*?)\};" % name, src, re.S)
    n, vals = body.group(1), re.findall(r"0x[0-9a-fA-F]{2}", re.sub(r"//[^\n]*", "", body.group(2)))
    assert len(vals) == int(n), name
    print(f"\npub static {rust}: [u8; {n}] = [")
    for i in range(0, len(vals), 16):
        print("    " + ", ".join(vals[i:i+16]) + ",")
    print("];")
