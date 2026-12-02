#!/usr/bin/env python3
"""Validate skills/*/SKILL.md against the Agent Skills format (portable subset).

Checks: frontmatter present; `name` matches directory, lowercase-hyphen, <= 64 chars;
`description` present, <= 1024 chars; only portable top-level keys; body length;
every relative Markdown link in SKILL.md and references resolves to a file.
Standard library only.
"""
from __future__ import annotations

import os
import re
import sys

ALLOWED_KEYS = {"name", "description", "license", "compatibility", "metadata", "allowed-tools"}
NAME_RE = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
LINK_RE = re.compile(r"\]\(([^)#\s]+)(#[^)]*)?\)")


def parse_frontmatter(text: str):
    if not text.startswith("---\n"):
        return None, text
    end = text.find("\n---", 4)
    if end < 0:
        return None, text
    raw, body = text[4:end], text[end + 4:]
    data, current = {}, None
    for line in raw.splitlines():
        if not line.strip():
            continue
        if not line.startswith((" ", "\t")) and ":" in line:
            key, val = line.split(":", 1)
            current = key.strip()
            data[current] = val.strip().strip('"').strip("'")
        elif current:
            data[current] = (data[current] + " " + line.strip()).strip()
    return data, body


def check_skill(skill_dir: str) -> list:
    errs = []
    path = os.path.join(skill_dir, "SKILL.md")
    if not os.path.isfile(path):
        return [f"{skill_dir}: missing SKILL.md"]
    text = open(path, encoding="utf-8").read()
    fm, body = parse_frontmatter(text)
    if fm is None:
        return [f"{path}: missing YAML frontmatter"]
    name = fm.get("name", "")
    if name != os.path.basename(os.path.normpath(skill_dir)):
        errs.append(f"{path}: name '{name}' must equal directory name")
    if not NAME_RE.match(name) or len(name) > 64:
        errs.append(f"{path}: invalid name '{name}'")
    desc = fm.get("description", "")
    if not desc:
        errs.append(f"{path}: description is required")
    elif len(desc) > 1024:
        errs.append(f"{path}: description is {len(desc)} chars (max 1024)")
    extra = set(fm) - ALLOWED_KEYS
    if extra:
        errs.append(f"{path}: non-portable frontmatter keys: {sorted(extra)}")
    n_lines = body.count("\n")
    if n_lines > 500:
        errs.append(f"{path}: body has {n_lines} lines (keep under 500; move detail to references/)")
    for root, _, files in os.walk(skill_dir):
        for fn in files:
            if not fn.endswith(".md"):
                continue
            fp = os.path.join(root, fn)
            for m in LINK_RE.finditer(open(fp, encoding="utf-8").read()):
                target = m.group(1)
                if "://" in target or target.startswith("mailto:"):
                    continue
                if not os.path.exists(os.path.normpath(os.path.join(root, target))):
                    errs.append(f"{fp}: broken link -> {target}")
    return errs


def main() -> int:
    base = sys.argv[1] if len(sys.argv) > 1 else "skills"
    skills = [os.path.join(base, d) for d in sorted(os.listdir(base)) if os.path.isdir(os.path.join(base, d))]
    errors = [e for s in skills for e in check_skill(s)]
    for e in errors:
        print("ERROR", e)
    print(f"{len(skills)} skill(s) checked, {len(errors)} error(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
