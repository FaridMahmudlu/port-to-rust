#!/usr/bin/env python3
"""Tier A: run analyze_project.py on every repo in benchmark/corpus.json.

Read-only: repos are fetched at their pinned commit and only analyzed; no project
code is built or executed. Writes benchmark/results/tier-a.json.

Usage: python3 benchmark/run_tier_a.py WORKDIR [--jobs N] [--only owner/name ...]
"""
import argparse
import json
import os
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
ANALYZER = os.path.join(ROOT, "skills", "port-to-rust", "scripts", "analyze_project.py")
LANG_OF = {"C": "c", "C++": "cpp", "Python": "python", "TypeScript": "typescript",
           "JavaScript": "typescript", "Go": "go", "Java": "java"}


def fetch(repo, sha, dest):
    if os.path.isdir(os.path.join(dest, ".git")):
        head = subprocess.run(["git", "-C", dest, "rev-parse", "HEAD"], capture_output=True, text=True)
        if head.stdout.strip() == sha:
            return
    os.makedirs(dest, exist_ok=True)
    for cmd in (["git", "init", "-q"], ["git", "remote", "add", "origin", f"https://github.com/{repo}"],
                ["git", "fetch", "-q", "--depth", "1", "origin", sha], ["git", "checkout", "-q", "FETCH_HEAD"]):
        subprocess.run(cmd, cwd=dest, capture_output=True)


def run(entry, workdir):
    dest = os.path.join(workdir, entry["repo"].replace("/", "__"))
    fetch(entry["repo"], entry["sha"], dest)
    out = os.path.join(workdir, entry["repo"].replace("/", "__") + ".analysis.json")
    t0 = time.perf_counter()
    p = subprocess.run([sys.executable, "-I", ANALYZER, dest, "--out", os.devnull, "--json", out],
                       capture_output=True, text=True, timeout=900)
    secs = time.perf_counter() - t0
    res = {"repo": entry["repo"], "lang": entry["lang"], "sha": entry["sha"],
           "github_language": entry["github_language"], "ok": p.returncode == 0,
           "seconds": round(secs, 2)}
    if p.returncode != 0:
        res["error"] = p.stderr.strip().splitlines()[-1:] if p.stderr else ["exit %d" % p.returncode]
        return res
    a = json.load(open(out))
    langs = a["languages"]
    prod = {k: v["loc"] for k, v in langs.items()}
    primary = max(prod, key=prod.get) if prod else None
    expected = LANG_OF.get(entry["github_language"])
    files = a["files"]
    local_edges = sum(len(f["imports"]) for f in files.values() if not f["test"] and not f["aux"])
    prod_files = sum(1 for f in files.values() if not f["test"] and not f["aux"])
    res.update({
        "primary_language": primary,
        "language_match": primary == expected or (expected == "typescript" and primary in ("typescript", "javascript")),
        "react_native_detected": a["react_native"],
        "production_files": prod_files,
        "production_loc": a["total_production_loc"],
        "test_files": sum(v["test_files"] for v in langs.values()),
        "test_loc": sum(v["test_loc"] for v in langs.values()),
        "build_systems": sorted(a["build_systems"]),
        "declared_dependencies": sum(len(v) for v in a["declared_dependencies"].values()),
        "local_import_edges": local_edges,
        "porting_units": len(a["porting_order"]),
        "cycles": sum(1 for u in a["porting_order"] if u["cycle"]),
        "risk_markers": sum(sum(v.values()) for v in a["risk_totals"].values()),
        "strategy": a["suggested_strategy"],
    })
    return res


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("workdir")
    ap.add_argument("--jobs", type=int, default=6)
    ap.add_argument("--only", nargs="*")
    args = ap.parse_args()
    corpus = json.load(open(os.path.join(HERE, "corpus.json")))["repos"]
    if args.only:
        corpus = [e for e in corpus if e["repo"] in args.only]
    os.makedirs(args.workdir, exist_ok=True)
    with ThreadPoolExecutor(args.jobs) as ex:
        results = list(ex.map(lambda e: run(e, args.workdir), corpus))
    out = os.path.join(HERE, "results", "tier-a.json")
    if args.only and os.path.exists(out):
        old = {(r["lang"], r["repo"]): r for r in json.load(open(out))["results"]}
        for r in results:
            old[(r["lang"], r["repo"])] = r
        results = [old[(e["lang"], e["repo"])] for e in json.load(open(os.path.join(HERE, "corpus.json")))["repos"]
                   if (e["lang"], e["repo"]) in old]
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "w") as fh:
        json.dump({"results": results}, fh, indent=1)
        fh.write("\n")
    ok = sum(r["ok"] for r in results)
    print(f"{ok}/{len(results)} analyzed without error")


if __name__ == "__main__":
    main()
