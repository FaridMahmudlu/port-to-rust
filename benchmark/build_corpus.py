#!/usr/bin/env python3
"""Select the Tier A corpus: popular, small-to-medium public repos per language.

Selection is mechanical, not hand-picked: GitHub search, sorted by stars, filtered
by size and a name blocklist (lists, tutorials, books). Every entry is pinned to the
default-branch commit at selection time so the run is reproducible.
Needs the `gh` CLI. Writes benchmark/corpus.json.
"""
import json
import re
import subprocess
import sys

PER_LANG = 20
QUERIES = {
    "c": "language:c stars:>1500 size:<20000 archived:false fork:false",
    "cpp": "language:cpp stars:>1500 size:<20000 archived:false fork:false",
    "python": "language:python stars:>1500 size:<20000 archived:false fork:false",
    "typescript": "language:typescript stars:>1500 size:<20000 archived:false fork:false",
    "react-native": "topic:react-native stars:>1000 size:<20000 archived:false fork:false",
    "go": "language:go stars:>1500 size:<20000 archived:false fork:false",
    "java": "language:java stars:>1500 size:<20000 archived:false fork:false",
}
SKIP = re.compile(r"awesome|tutorial|interview|book|course|leetcode|learn|guide|"
                  r"example|demo|cheat|roadmap|resource|list|notes|template|dotfiles|"
                  r"boilerplate|starter|homework|exercise|algorithm", re.I)

# Repos the keyword filter misses, excluded by hand. Each has a reason.
EXCLUDED = {
    "SamyPesse/How-to-Make-a-Computer-Operating-System": "tutorial",
    "Light-City/CPlusPlusThings": "learning material",
    "521xueweihan/HelloGitHub": "curated list",
    "unknwon/the-way-to-go_ZH_CN": "book",
    "hollischuang/toBeTopJavaer": "learning material",
    "wuyouzhuguli/SpringAll": "tutorial samples",
    "yudaocode/SpringBoot-Labs": "tutorial samples",
    "type-challenges/type-challenges": "puzzle collection",
    "justjavac/wechat-miniapp-radar": "curated list",
    "anthropics/skills": "prompt collection",
    "nextlevelbuilder/ui-ux-pro-max-skill": "prompt collection",
    "blader/humanizer": "prompt collection",
    "google-labs-code/design.md": "specification",
    "gentilkiwi/mimikatz": "offensive security tool",
    "Z4nzu/hackingtool": "offensive security tool",
}


def gh(*args):
    return json.loads(subprocess.run(["gh", "api", *args], check=True,
                                     capture_output=True, text=True).stdout)


def main():
    corpus = []
    seen = set()
    for lang, q in QUERIES.items():
        picked = []
        page = 1
        while len(picked) < PER_LANG and page <= 5:
            res = gh("-X", "GET", "search/repositories", "-f", f"q={q}", "-f", "sort=stars",
                     "-f", "order=desc", "-f", "per_page=50", "-f", f"page={page}")
            for it in res["items"]:
                text = f"{it['full_name']} {it.get('description') or ''}"
                if (SKIP.search(text) or not it.get("language") or it["full_name"] in EXCLUDED
                        or it["full_name"] in seen):
                    continue
                if lang == "react-native" and it["language"] not in ("TypeScript", "JavaScript"):
                    continue
                ls = subprocess.run(["git", "ls-remote", f"https://github.com/{it['full_name']}",
                                     f"refs/heads/{it['default_branch']}"],
                                    capture_output=True, text=True)
                if ls.returncode != 0 or not ls.stdout:
                    continue
                sha = ls.stdout.split()[0]
                seen.add(it["full_name"])
                picked.append({"lang": lang, "repo": it["full_name"], "sha": sha,
                               "github_language": it["language"], "stars": it["stargazers_count"],
                               "size_kb": it["size"]})
                print(lang, it["full_name"], file=sys.stderr)
                if len(picked) == PER_LANG:
                    break
            page += 1
        corpus += picked
    with open("benchmark/corpus.json", "w") as fh:
        json.dump({"selection": QUERIES, "blocklist": SKIP.pattern, "excluded": EXCLUDED, "repos": corpus}, fh, indent=1)
        fh.write("\n")


if __name__ == "__main__":
    main()
