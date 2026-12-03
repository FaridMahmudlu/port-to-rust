#!/usr/bin/env python3
"""Generate the README images in docs/assets/ (light and dark variants).

Tier B numbers are read from benchmark/tier-b/*/results.json; the case-study totals in
STATS come from case-studies/*/MIGRATION_LOG.md. Re-run after either changes:
    python3 tools/make_readme_assets.py
Standard library only.
"""
from __future__ import annotations

import json
import math
import os
from html import escape

OUT = os.path.join(os.path.dirname(__file__), "..", "docs", "assets")
FONT = "system-ui, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"

THEMES = {
    "light": dict(surface="#ffffff", page="#f6f8fa", ink="#191919", ink2="#666666",
                  grid="#e7e7e7", axis="#c2c2c2", border="#d0d7de",
                  blue="#257de0", red="#ec4647", neutral="#9a9a9a", good="#006c10",
                  rust="#c2410c", rustbox="#c2410c", fillblue="#257de0", chip="#eef2f6"),
    "dark": dict(surface="#161b22", page="#0d1117", ink="#efefef", ink2="#9c9c9c",
                 grid="#30363d", axis="#474747", border="#30363d",
                 blue="#338ced", red="#eb6263", neutral="#7d7d7d", good="#53c556",
                 rust="#fb923c", rustbox="#c2410c", fillblue="#257de0", chip="#21262d"),
}

# --- data ----------------------------------------------------------------------------
ROOT = os.path.join(os.path.dirname(__file__), "..")
TIER_B = [  # directory, display name, language (chart order)
    ("tiny-AES-c", "tiny-AES-c", "C"), ("jsmn", "jsmn", "C"),
    ("picojson", "picojson", "C++"), ("utfcpp", "utfcpp", "C++"),
    ("wcwidth", "wcwidth", "Python"), ("markupsafe", "markupsafe", "Python"),
    ("bytes.js", "bytes.js", "JavaScript"), ("camelcase", "camelcase", "JavaScript"),
    ("i18n-js", "i18n-js", "TypeScript"), ("react-navigation", "react-navigation", "TypeScript"),
    ("go-humanize", "go-humanize", "Go"), ("go-version", "go-version", "Go"),
    ("semver4j", "semver4j", "Java"), ("FastCSV", "FastCSV", "Java"),
]
KEEP_IN_HOST = {"bytes.js", "semver4j", "FastCSV"}  # verdicts in their READMEs


def load_tier_b():
    rows = []
    for d, name, lang in TIER_B:
        with open(os.path.join(ROOT, "benchmark", "tier-b", d, "results.json"), encoding="utf-8") as fh:
            r = json.load(fh)
        muts = r["mutation"] if isinstance(r["mutation"], list) else [r["mutation"]]
        ratios = [b["original_ns"] / b["rust_ns"] for b in r["bench"]]
        rows.append(dict(name=name, lang=lang, tests=r["original_tests"]["passed"],
                         suite=[m["original_suite"].startswith("caught") for m in muts],
                         diff=[m["differential"].startswith("caught") for m in muts],
                         lo=min(ratios), hi=max(ratios)))
    return rows


ROWS = load_tier_b()
CASE_STUDY_TESTS, CASE_STUDY_INPUTS = 759, 2.6e6  # case-studies/*/MIGRATION_LOG.md
TIER_B_INPUTS = 31e6  # benchmark/tier-b/README.md
STATS = [
    (str(len(ROWS) + 3), "real projects, 7 languages"),
    (f"{(CASE_STUDY_INPUTS + TIER_B_INPUTS) / 1e6:.1f}M", "differential inputs"),
    ("0", "behavior differences"),
    (f"{CASE_STUDY_TESTS + sum(r['tests'] for r in ROWS):,}", "original tests passing on Rust"),
]
PHASES = [
    ("0", "Recon", "analysis report"),
    ("1", "Capture", "golden baseline"),
    ("2", "Design", "user approves plan"),
    ("3", "Strategy", "big-bang or strangler"),
    ("4", "Translate", "clippy -D warnings"),
    ("5", "Prove", "0 diffs vs original"),
    ("6", "Harden", "unsafe + deps audit"),
    ("7", "Finalize", "benchmarks + report"),
]


def text_w(s: str, size: float, weight: int = 400) -> float:
    """Rough width of sans text, for layout checks."""
    narrow = sum(1 for c in s if c in "il.,:;|!'· ")
    wide = sum(1 for c in s if c in "mwMW@%")
    k = 0.56 if weight < 600 else 0.6
    return size * (k * (len(s) - narrow - wide) + 0.3 * narrow + 0.85 * wide)


def svg(w: int, h: int, body: str, title: str, t: dict) -> str:
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" '
            f'viewBox="0 0 {w} {h}" role="img" aria-label="{escape(title)}">'
            f'<title>{escape(title)}</title>'
            f'<rect x="0.5" y="0.5" width="{w - 1}" height="{h - 1}" rx="12" '
            f'fill="{t["surface"]}" stroke="{t["border"]}"/>{body}</svg>\n')


def txt(x, y, s, t, size=14, color="ink", weight=400, anchor="start", font=FONT, extra=""):
    return (f'<text x="{x:.1f}" y="{y:.1f}" font-family="{font}" font-size="{size}" '
            f'font-weight="{weight}" fill="{t[color]}" text-anchor="{anchor}"{extra}>'
            f'{escape(s)}</text>')


def bar_h(x, y, w, h, color, r=4):
    """Horizontal bar: square at the baseline (left), 4px rounded data end (right)."""
    if w <= 0:
        return ""
    r = min(r, w, h / 2)
    return (f'<path d="M{x:.1f},{y:.1f} h{w - r:.1f} a{r},{r} 0 0 1 {r},{r} v{h - 2 * r:.1f} '
            f'a{r},{r} 0 0 1 -{r},{r} h-{w - r:.1f} z" fill="{color}"/>')


def bar_h_left(x_end, y, w, h, color, r=4):
    """Bar growing leftwards from a baseline at x_end: rounded end on the left."""
    if w <= 0:
        return ""
    r = min(r, w, h / 2)
    x = x_end - w
    return (f'<path d="M{x_end:.1f},{y:.1f} h-{w - r:.1f} a{r},{r} 0 0 0 -{r},{r} v{h - 2 * r:.1f} '
            f'a{r},{r} 0 0 0 {r},{r} h{w - r:.1f} z" fill="{color}"/>')


# --- charts ---------------------------------------------------------------------------

def chart_mutation(t):
    W, row, top, left = 880, 28, 112, 232
    n = len(ROWS)
    H = top + row * n + 74
    sq, gap = 14, 5
    col_a, col_b = left + 30, left + 330
    caught_a = sum(sum(r["suite"]) for r in ROWS)
    caught_b = sum(sum(r["diff"]) for r in ROWS)
    total = sum(len(r["suite"]) for r in ROWS)
    b = [txt(28, 38, "Injected porting bugs: which test net catches them?", t, 18, weight=650),
         txt(28, 60, "Each square is one plausible porting bug, injected into a finished port one at "
                     "a time.", t, 13, "ink2"),
         txt(col_a, top - 18, "Original test suite (unmodified)", t, 13, weight=650),
         txt(col_b, top - 18, "Differential testing", t, 13, weight=650)]

    def square(x, y, caught):
        if caught:
            return f'<rect x="{x:.1f}" y="{y:.1f}" width="{sq}" height="{sq}" rx="3" fill="{t["blue"]}"/>'
        return (f'<rect x="{x + 0.75:.1f}" y="{y + 0.75:.1f}" width="{sq - 1.5}" height="{sq - 1.5}" '
                f'rx="3" fill="none" stroke="{t["red"]}" stroke-width="1.5"/>')

    for i, r in enumerate(ROWS):
        y = top + i * row
        if i and r["lang"] != ROWS[i - 1]["lang"]:
            b.append(f'<line x1="28" y1="{y - 6:.1f}" x2="{W - 28}" y2="{y - 6:.1f}" stroke="{t["grid"]}"/>')
        if i == 0 or r["lang"] != ROWS[i - 1]["lang"]:
            b.append(txt(28, y + 12, r["lang"], t, 12, "ink2"))
        b.append(txt(left, y + 12, r["name"], t, 13, weight=600, anchor="end"))
        for col, key in ((col_a, "suite"), (col_b, "diff")):
            for j, c in enumerate(r[key]):
                b.append(square(col + j * (sq + gap), y, c))
            k = len(r[key])
            b.append(txt(col + k * (sq + gap) + 6, y + 12, f"{sum(r[key])} / {k}", t, 12, "ink2"))
    y = top + row * n + 8
    b.append(f'<line x1="28" y1="{y:.1f}" x2="{W - 28}" y2="{y:.1f}" stroke="{t["axis"]}"/>')
    b.append(txt(left, y + 26, "All 14 libraries", t, 14, weight=700, anchor="end"))
    b.append(txt(col_a, y + 26, f"{caught_a} of {total} caught ({100 * caught_a / total:.0f}%)", t, 15, weight=700))
    b.append(txt(col_b, y + 26, f"{caught_b} of {total} caught", t, 15, "good", 700))
    lx = W - 250
    b.append(square(lx, 22, True) + txt(lx + 22, 34, "caught", t, 12, "ink2"))
    b.append(square(lx + 96, 22, False) + txt(lx + 118, 34, "missed", t, 12, "ink2"))
    return svg(W, H, "".join(b), f"Mutation check on 14 ports: original suites caught {caught_a} of "
                                 f"{total} injected bugs, differential testing caught {caught_b}", t)


def chart_speed(t):
    W, row, top, left, right = 880, 28, 92, 232, 150
    n = len(ROWS)
    H = top + row * n + 48
    lo, hi = 0.25, 64.0
    plot_w = W - left - right

    def X(v):
        return left + plot_w * (math.log(v) - math.log(lo)) / (math.log(hi) - math.log(lo))

    b = [txt(28, 38, "Speed vs the original: the full range per library", t, 18, weight=650),
         txt(28, 60, "Original time ÷ Rust time across each library's benchmark cases, log scale. "
                     "Left of 1× is slower; nothing is hidden.", t, 13, "ink2")]
    for g in (0.25, 0.5, 1, 2, 4, 8, 16, 32, 64):
        x = X(g)
        b.append(f'<line x1="{x:.1f}" y1="{top - 10}" x2="{x:.1f}" y2="{top + row * n - 4}" '
                 f'stroke="{t["axis"] if g == 1 else t["grid"]}" stroke-width="1"/>')
        b.append(txt(x, top + row * n + 14, f"{g:g}×", t, 11, "ink2", anchor="middle"))
    for i, r in enumerate(ROWS):
        y = top + i * row + 6
        if i == 0 or r["lang"] != ROWS[i - 1]["lang"]:
            b.append(txt(28, y + 4, r["lang"], t, 12, "ink2"))
        b.append(txt(left - 14, y + 4, r["name"], t, 13, weight=600, anchor="end"))
        a, z = X(r["lo"]), X(r["hi"])
        one = X(1.0)
        if a < one:
            b.append(f'<line x1="{a:.1f}" y1="{y}" x2="{min(z, one):.1f}" y2="{y}" stroke="{t["red"]}" '
                     f'stroke-width="6" stroke-linecap="round"/>')
        if z > one:
            b.append(f'<line x1="{max(a, one):.1f}" y1="{y}" x2="{z:.1f}" y2="{y}" stroke="{t["blue"]}" '
                     f'stroke-width="6" stroke-linecap="round"/>')
        for v in (r["lo"], r["hi"]):
            c = t["blue"] if v >= 1 else t["red"]
            b.append(f'<circle cx="{X(v):.1f}" cy="{y}" r="5" fill="{c}" stroke="{t["surface"]}" stroke-width="2"/>')
        lab = f"{r['lo']:.1f}–{r['hi']:.1f}×" if r["hi"] < 10 else f"{r['lo']:.1f}–{r['hi']:.0f}×"
        b.append(txt(W - right + 14, y + 4, lab, t, 12, weight=600))
        if r["name"] in KEEP_IN_HOST:
            b.append(txt(W - right + 76, y + 4, "keep in host", t, 11, "ink2"))
    return svg(W, H, "".join(b), "Speed of each Rust port relative to the original, as a range "
                                 "over its benchmark cases", t)


def stats_strip(t):
    W, H = 880, 120
    n = len(STATS)
    cw = W / n
    b = []
    for i, (v, lab) in enumerate(STATS):
        cx = cw * i + cw / 2
        if i:
            b.append(f'<line x1="{cw * i:.1f}" y1="24" x2="{cw * i:.1f}" y2="{H - 24}" '
                     f'stroke="{t["grid"]}"/>')
        color = "good" if v == "0" else "ink"
        b.append(txt(cx, 62, v, t, 36, color, 700, "middle"))
        b.append(txt(cx, 90, lab, t, 13, "ink2", anchor="middle"))
    return svg(W, H, "".join(b), "Key results: " + ", ".join(f"{v} {lab}" for v, lab in STATS), t)


def workflow(t):
    W, H = 880, 214
    n = len(PHASES)
    pad = 24
    gap = 10
    bw = (W - 2 * pad - gap * (n - 1)) / n
    y = 70
    b = [txt(28, 38, "Eight phases. Each one ends at a gate.", t, 18, weight=650)]
    for i, (num, name, gate) in enumerate(PHASES):
        x = pad + i * (bw + gap)
        hot = num in ("1", "5")
        fill = t["fillblue"] if hot else t["chip"]  # white text needs >= 4:1
        ink = "#ffffff" if hot else t["ink"]
        b.append(f'<rect x="{x:.1f}" y="{y}" width="{bw:.1f}" height="56" rx="8" fill="{fill}"/>')
        b.append(f'<text x="{x + bw / 2:.1f}" y="{y + 22}" font-family="{FONT}" font-size="11" '
                 f'fill="{ink}" text-anchor="middle" opacity="0.8">PHASE {num}</text>')
        b.append(f'<text x="{x + bw / 2:.1f}" y="{y + 42}" font-family="{FONT}" font-size="14" '
                 f'font-weight="650" fill="{ink}" text-anchor="middle">{escape(name)}</text>')
        words = gate.split(" ")
        lines, cur = [], ""
        for wd in words:
            if cur and text_w(cur + " " + wd, 11) > bw - 4:
                lines.append(cur)
                cur = wd
            else:
                cur = (cur + " " + wd).strip()
        lines.append(cur)
        for j, ln in enumerate(lines):
            b.append(txt(x + bw / 2, y + 76 + j * 14, ln, t, 11, "ink2", anchor="middle"))
        if i < n - 1:
            ax = x + bw + 1
            b.append(f'<path d="M{ax:.1f},{y + 28} l{gap - 3},0 m-4,-4 l4,4 l-4,4" '
                     f'stroke="{t["axis"]}" stroke-width="1.5" fill="none"/>')
    b.append(txt(W / 2, H - 14, "Phases 4–5 repeat for every module. A module is done only "
                               "when its gates pass.", t, 12, "ink2", anchor="middle"))
    return svg(W, H, "".join(b), "Workflow: eight phases with quality gates", t)


def banner(t):
    W, H = 1280, 360
    langs = ["C", "C++", "Python", "TypeScript", "React Native", "Go", "Java"]
    b = [f'<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">'
         f'<stop offset="0" stop-color="{t["surface"]}"/><stop offset="1" stop-color="{t["page"]}"/>'
         f'</linearGradient></defs>',
         f'<rect x="1" y="1" width="{W - 2}" height="{H - 2}" rx="12" fill="url(#g)"/>',
         txt(72, 150, "port-to-rust", t, 72, weight=800, extra=' letter-spacing="-1.5"'),
         txt(74, 200, "An agent skill that ports projects to Rust", t, 26, weight=500),
         txt(74, 236, "and proves nothing changed.", t, 26, "rust", 600),
         txt(74, 290, "Claude Code · Codex · Cursor · Gemini CLI · GitHub Copilot · any AGENTS.md agent",
             t, 15, "ink2")]
    # language chips -> Rust
    cx, cy = 820, 70
    chip_h, gap = 34, 10
    for i, lang in enumerate(langs):
        y = cy + i * (chip_h + gap) - 18 + (0 if i < 7 else 0)
        w = text_w(lang, 14, 600) + 28
        x = cx + 150 - w
        b.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{chip_h}" rx="17" '
                 f'fill="{t["chip"]}" stroke="{t["border"]}"/>')
        b.append(txt(x + w / 2, y + 22, lang, t, 14, weight=600, anchor="middle"))
        b.append(f'<path d="M{cx + 156},{y + chip_h / 2:.1f} C{cx + 200},{y + chip_h / 2:.1f} '
                 f'{cx + 200},{H / 2:.1f} {cx + 238},{H / 2:.1f}" stroke="{t["axis"]}" '
                 f'stroke-width="1.5" fill="none"/>')
    rx, ry = cx + 240, H / 2 - 62
    b.append(f'<rect x="{rx}" y="{ry:.1f}" width="150" height="124" rx="16" fill="{t["rustbox"]}"/>')
    b.append(f'<text x="{rx + 75}" y="{ry + 56:.1f}" font-family="{FONT}" font-size="30" '
             f'font-weight="800" fill="#ffffff" text-anchor="middle">Rust</text>')
    b.append(f'<text x="{rx + 75}" y="{ry + 88:.1f}" font-family="{MONO}" font-size="14" '
             f'fill="#ffffff" text-anchor="middle">0 diffs ✓</text>')
    return svg(W, H, "".join(b), "port-to-rust: port projects to Rust and prove nothing changed", t)


def main():
    os.makedirs(OUT, exist_ok=True)
    for name, fn in [("banner", banner), ("stats", stats_strip), ("mutation", chart_mutation),
                     ("speed", chart_speed), ("workflow", workflow)]:
        for mode, t in THEMES.items():
            path = os.path.join(OUT, f"{name}-{mode}.svg")
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(fn(t))
            print("wrote", os.path.relpath(path))


if __name__ == "__main__":
    main()
