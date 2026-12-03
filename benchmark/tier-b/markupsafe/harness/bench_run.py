"""Time markupsafe's escape() and Markup.striptags() with whichever package is
on sys.path. Prints `name<TAB>ns_per_call`."""
import random
import time

from markupsafe import Markup, escape

rng = random.Random(3)
words = ["lorem", "ipsum", "dolor", "sit", "amet", "<b>", "</b>", "&", "\"q\"", "it's", "a<b", "x>y"]
uni = ["caf\u00e9", "na\u00efve", "\u4e2d\u6587", "\U0001f600", "\u00df", "\u20ac"]
CASES = {
    "escape ascii, nothing to escape": ["".join(rng.choice("abcdef ghij") for _ in range(200)) for _ in range(300)],
    "escape ascii, html-ish": [" ".join(rng.choice(words) for _ in range(40)) for _ in range(300)],
    "escape unicode, html-ish": [" ".join(rng.choice(words + uni) for _ in range(40)) for _ in range(300)],
    "escape 64 KB document": [" ".join(rng.choice(words + uni) for _ in range(12000))],
}
DOC = Markup("".join(f"<p class='c{i}'>{' '.join(rng.choice(words[:5]) for _ in range(8))} &amp; more<!-- note {i} --></p>\n\t"
                     for i in range(300)))


def best(fn, items, rounds=7):
    t = []
    for _ in range(rounds):
        t0 = time.perf_counter_ns()
        for s in items:
            fn(s)
        t.append(time.perf_counter_ns() - t0)
    return min(t) // len(items)


for name, items in CASES.items():
    print(f"{name}\t{best(escape, items)}")
print(f"striptags 30 KB page\t{best(Markup.striptags, [DOC])}")
