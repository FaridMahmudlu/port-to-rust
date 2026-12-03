"""Time wcswidth() and width() on fixed corpora with whichever wcwidth
package is on sys.path. Prints `name ns_per_call` lines. usage: bench_run.py"""
import random
import time

import wcwidth

rng = random.Random(7)


def corpus(alphabet, n=400, k=60):
    return ["".join(rng.choice(alphabet) for _ in range(k)) for _ in range(n)]


CJK = [chr(c) for c in range(0x4e00, 0x4e00 + 500)] + list("ａｂｃ、。") + list("abc ")
EMOJI = ["\U0001f600", "\U0001f44d\U0001f3fd", "\U0001f468‍\U0001f469‍\U0001f467",
         "\U0001f1fa\U0001f1f8", "❤️", "#️⃣", " ", "a"]
INDIC = ["क", "्", "ष", "ि", "ः", "न", "म", "स", "्", "त", "े", " "]
LATIN = list("The quick brown fox jumps over the lazy dog, café naïve résumé ñ ü ß ")
CASES = {
    "ascii (fast path)": corpus(list("abcdefghij klmnop,.")),
    "latin-1 mixed": corpus(LATIN),
    "CJK": corpus(CJK),
    "emoji sequences": corpus(EMOJI, k=25),
    "Devanagari": corpus(INDIC),
}


def best(fn, lines, rounds=7):
    t = []
    for _ in range(rounds):
        t0 = time.perf_counter_ns()
        for s in lines:
            fn(s)
        t.append(time.perf_counter_ns() - t0)
    return min(t) // len(lines)


for name, lines in CASES.items():
    print(f"wcswidth {name}\t{best(wcwidth.wcswidth, lines)}")
print(f"width() CJK+emoji\t{best(wcwidth.width, CASES['CJK'][:200] + CASES['emoji sequences'][:200])}")
