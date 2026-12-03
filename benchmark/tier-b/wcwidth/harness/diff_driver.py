"""Print wcwidth()/wcswidth()/width() results for seeded random inputs.

Run once against upstream (pure Python) and once against the shim; the outputs
must be identical. usage: diff_driver.py N SEED (with the package on sys.path)
"""
import random
import sys

import wcwidth

# Code points chosen around the decisions wcswidth makes.
POOL = (
    [chr(c) for c in range(0x20, 0x7f)] + ["\x00", "\x01", "\x1b", "\x7f", "\x85", "\x9f", "\xa0", "\xad"]
    + ["\u0300", "\u0301", "\u0903", "\u093e", "\u094d", "\u0915", "\u0937", "\u0d4d", "\u0d15"]  # Devanagari/Malayalam, Mc, virama
    + ["\u1100", "\u115f", "\u3000", "\u3042", "\u4e00", "\uac00", "\uff01", "\uffe0"]  # wide
    + ["\u00a1", "\u00b1", "\u2460", "\u25a0", "\u2605", "\u0391"]  # ambiguous
    + ["\u200b", "\u200c", "\u200d", "\u200d", "\ufe0e", "\ufe0f", "\ufe0f", "\u20e3"]
    + ["\u2764", "\u263a", "\u2639", "\u231a", "\u2b50", "#", "1"]  # VS15/VS16 bases
    + ["\U0001f600", "\U0001f468", "\U0001f469", "\U0001f466", "\U0001f3fb", "\U0001f3ff", "\U0001f44d"]
    + ["\U0001f1fa", "\U0001f1f8", "\U0001f1ef", "\U0001f1f5"]  # regional indicators
    + ["\U000e0001", "\U000e0067", "\U0001d167", "\U00020000", "\U0010ffff"]
    + ["\ud800", "\udfff", "\udbff"]  # lone surrogates
)
AMB = [1, 1, 1, 2, 2, 0, 3, -5, 10**30, True, 1.0, "2", None]
NS = [None, None, None, 0, 1, 2, 3, 5, -1, -10**30, 10**30, True, 2.0, "3"]


def call(f, *a, **k):
    try:
        return repr(f(*a, **k))
    except Exception as e:  # noqa: BLE001 - the exception is the observable result
        return f"{type(e).__name__}: {e}"


def main():
    n, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        # wcwidth() is lru_cached and 1.0 == True == 1 as cache keys, so a bad
        # ambiguous_width can return a cached answer instead of raising. Python's
        # wcswidth() fills that cache, Rust's does not: clear it so each case is
        # independent of call history (finding recorded in results.json).
        wcwidth.wcwidth.cache_clear()
        k = rng.choice((0, 1, 1, 2, 3, 5, 8, 13, 30))
        s = "".join(rng.choice(POOL) for _ in range(k))
        if rng.random() < 0.1:
            s = s.encode("ascii", "ignore").decode().replace("\x7f", "")
        amb = rng.choice(AMB)
        nn = rng.choice(NS)
        r = [call(wcwidth.wcswidth, s, nn, "auto", amb),
             call(wcwidth.wcswidth, s),
             call(wcwidth.wcswidth, s, ambiguous_width=amb),
             call(wcwidth.wcwidth, s[:1], ambiguous_width=amb),
             call(wcwidth.wcwidth, s)]
        if rng.random() < 0.3:
            r.append(call(wcwidth.width, s, ambiguous_width=amb if isinstance(amb, int) else 1))
        if rng.random() < 0.02:
            r.append(call(wcwidth.wcswidth, list(s)))
            r.append(call(wcwidth.wcwidth, ord(s[0]) if s else 0))
        out.append("|".join(r))
    sys.stdout.write("\n".join(out) + "\n")


main()
