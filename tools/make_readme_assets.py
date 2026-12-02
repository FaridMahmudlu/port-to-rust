#!/usr/bin/env python3
"""Generate the README images in docs/assets/ (light and dark variants).

All numbers come from the case studies' MIGRATION_LOG.md files; edit DATA below when
they change and re-run:  python3 tools/make_readme_assets.py
Standard library only.
"""
from __future__ import annotations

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

# --- data (from case-studies/*/MIGRATION_LOG.md) --------------------------------
DIFF = [  # project, language, differential comparisons
    ("benhoyt/inih", "C", 1_340_000),
    ("python-semver", "Python", 1_000_000),
    ("vercel/ms", "TypeScript", 262_974),
]
SPEED = [  # label, original/rust time ratio (>1 = Rust faster)
    ("python-semver · _nat_cmp", 1206 / 340),
    ("vercel/ms · parse", 147 / 43.5),
    ("python-semver · compare", 1.80 / 1.03),
    ("inih · native Rust API", 357 / 215),
    ("inih · drop-in C ABI", 222 / 215),
    ("python-semver · parse", 3.76 / 3.78),
    ("vercel/ms · format", 25 / 33),
]
STATS = [
    ("3", "real open-source projects"),
    ("2.6M", "differential comparisons"),
    ("0", "behavior differences"),
    ("759", "original tests passing on Rust"),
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

def chart_evidence(t):
    W, H = 880, 250
    left, right, top = 210, 150, 78
    row = 46
    maxv = 1_400_000
    plot_w = W - left - right
    b = [txt(28, 38, "Differential testing: Rust vs the original, same inputs", t, 18, weight=650),
         txt(28, 60, "Comparisons per case study. Every one returned identical output.", t, 13, "ink2")]
    for gx in (0, 500_000, 1_000_000):
        x = left + plot_w * gx / maxv
        b.append(f'<line x1="{x:.1f}" y1="{top - 6}" x2="{x:.1f}" y2="{top + row * len(DIFF)}" '
                 f'stroke="{t["grid"] if gx else t["axis"]}" stroke-width="1"/>')
        lab = "0" if gx == 0 else f"{gx / 1e6:g}M"
        b.append(txt(x, top + row * len(DIFF) + 18, lab, t, 11, "ink2", anchor="middle"))
    for i, (name, lang, v) in enumerate(DIFF):
        y = top + i * row
        b.append(txt(left - 14, y + 15, name, t, 14, weight=600, anchor="end"))
        b.append(txt(left - 14, y + 31, lang, t, 12, "ink2", anchor="end"))
        w = plot_w * v / maxv
        b.append(bar_h(left, y + 6, w, 24, t["blue"]))
        lab = f"{v / 1e6:.2f}M" if v >= 1e6 else f"{v / 1e3:.0f}k"
        b.append(txt(left + w + 10, y + 23, f"{lab}  ·  0 diffs", t, 13, weight=600))
    return svg(W, H, "".join(b), "Differential testing results per case study", t)


def chart_speed(t):
    W = 880
    row = 34
    top, left, right = 84, 250, 120
    H = top + row * len(SPEED) + 50
    lo, hi = 0.5, 4.0
    plot_w = W - left - right

    def X(v):
        return left + plot_w * (math.log(v) - math.log(lo)) / (math.log(hi) - math.log(lo))

    base = X(1.0)
    b = [txt(28, 38, "Speed vs the original (same inputs, same machine)", t, 18, weight=650),
         txt(28, 60, "Ratio of original time to Rust time, log scale. Right of 1× is faster; "
                     "slower results are shown, not hidden.", t, 13, "ink2")]
    for g in (0.5, 1, 2, 4):
        x = X(g)
        b.append(f'<line x1="{x:.1f}" y1="{top - 8}" x2="{x:.1f}" y2="{top + row * len(SPEED)}" '
                 f'stroke="{t["axis"] if g == 1 else t["grid"]}" stroke-width="1"/>')
        b.append(txt(x, top + row * len(SPEED) + 18, f"{g:g}×", t, 11, "ink2", anchor="middle"))
    for i, (name, r) in enumerate(SPEED):
        y = top + i * row
        b.append(txt(left - 14, y + 17, name, t, 13, anchor="end"))
        same = abs(r - 1) < 0.05
        color = t["neutral"] if same else (t["blue"] if r > 1 else t["red"])
        if r >= 1:
            b.append(bar_h(base, y + 5, max(X(r) - base, 3), 18, color))
            end = max(X(r), base + 3)
        else:
            b.append(bar_h_left(base, y + 5, base - X(r), 18, color))
            end = base
        if same:
            lab = "≈ same"
        elif r > 1:
            lab = f"{r:.1f}× faster"
        else:
            lab = f"{1 / r:.1f}× slower"
        b.append(txt(end + 10, y + 19, lab, t, 13, weight=600))
    return svg(W, H, "".join(b), "Rust speed relative to the original implementation", t)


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
    return svg(W, H, "".join(b), "Key results: 3 projects, 2.6M comparisons, 0 differences, "
                                 "759 original tests passing", t)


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
    for name, fn in [("banner", banner), ("stats", stats_strip), ("evidence", chart_evidence),
                     ("speed", chart_speed), ("workflow", workflow)]:
        for mode, t in THEMES.items():
            path = os.path.join(OUT, f"{name}-{mode}.svg")
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(fn(t))
            print("wrote", os.path.relpath(path))


if __name__ == "__main__":
    main()
