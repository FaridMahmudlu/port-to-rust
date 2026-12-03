"""Print markupsafe results for seeded random inputs through the public API.

Run against upstream pure Python, upstream's C speedups and the shim (Rust);
outputs must be identical. usage: diff_driver.py N SEED
"""
import random
import sys

import markupsafe
from markupsafe import Markup, escape, escape_silent, soft_str

PIECES = (list("abcxyz 019") + ["&", "<", ">", "'", '"', "&amp;", "&lt;", "&#39;", "&#x27;", "&raquo;", "&nbsp;"]
          + ["<b>", "</b>", "<a href='x'>", "<!--", "-->", "<!-- c -->", "<", ">", "<<", ">>", "< >"]
          + [" ", "  ", "\t", "\n", "\r\n", "\x0b", "\x0c", "\x1c", "\x1d", "\x1e", "\x1f", "\x85", "\xa0"]
          + ["\u1680", "\u2000", "\u200b", "\u2028", "\u3000", "\ufeff", "\u180e"]
          + ["\u00e9", "\u00df", "\xff", "\u0100", "\u20ac", "\u4e2d", "\U0001f600", "\U00010000", "\ud800", "\udfff"])


class Html:
    def __init__(self, s):
        self.s = s

    def __html__(self):
        return self.s


class S(str):
    pass


class StrSub:
    def __init__(self, s):
        self.s = s

    def __str__(self):
        return S(self.s)


def r(f, *a):
    try:
        v = f(*a)
        return f"{type(v).__name__}:{v!r}"
    except Exception as e:  # noqa: BLE001 - the exception is the observable result
        return f"{type(e).__name__}: {e}"


def main():
    n, seed = int(sys.argv[1]), int(sys.argv[2])
    rng = random.Random(seed)
    out = []
    for _ in range(n):
        s = "".join(rng.choice(PIECES) for _ in range(rng.choice((0, 1, 2, 4, 8, 16, 40))))
        res = [r(escape, s), r(escape_silent, s), r(soft_str, s),
               r(lambda: Markup(s).striptags()), r(lambda: escape(s).striptags())]
        k = rng.randrange(8)
        if k == 0:
            res += [r(escape, Html(s)), r(escape, StrSub(s)), r(escape, S(s)), r(escape, 42), r(escape_silent, None)]
        elif k == 1:
            res += [r(lambda: Markup("<i>%s</i>") % s), r(lambda: Markup("<i>%s|%r</i>") % (s, s)),
                    r(lambda: Markup("<i>{0}</i>").format(s)), r(lambda: Markup("{x!r}").format(x=s))]
        elif k == 2:
            parts = s.split(" ")
            res += [r(lambda: Markup("<br>").join(parts)), r(lambda: Markup(s) + s), r(lambda: s + Markup(s)),
                    r(lambda: Markup.escape(s)), r(lambda: Markup(s).unescape())]
        elif k == 3:
            res += [r(lambda: Markup(s).split("<")), r(lambda: Markup(s).partition("&")),
                    r(lambda: Markup(s) * 2), r(lambda: Markup(s)[1:5])]
        out.append("|".join(res))
    sys.stdout.write("\n".join(out) + "\n")


main()
