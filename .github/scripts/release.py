#!/usr/bin/env python3
"""Create a GitHub release for every CHANGELOG.md version that has none yet.

The tag vX.Y.Z is placed on the first commit whose .claude-plugin/plugin.json
declares that version. Runs in GitHub Actions with GH_TOKEN set. Standard library only.
"""
import re
import subprocess
import sys

REPO_URL = "https://github.com/FaridMahmudlu/port-to-rust"


def sh(*args, check=True):
    r = subprocess.run(args, capture_output=True, text=True)
    if check and r.returncode != 0:
        sys.exit(f"command failed ({r.returncode}): {' '.join(args[:3])}\n{r.stderr.strip()}")
    return r


def sections(text):
    parts = re.split(r"^## (\d+\.\d+\.\d+)\s*$", text, flags=re.M)
    return [(parts[i], parts[i + 1].strip()) for i in range(1, len(parts), 2)]


def commit_for(version):
    out = sh("git", "log", "--reverse", "--format=%H", "-S", f'"version": "{version}"',
             "--", ".claude-plugin/plugin.json").stdout.split()
    return out[0] if out else None


def main():
    with open("CHANGELOG.md", encoding="utf-8") as fh:
        versions = sections(fh.read())
    if not versions:
        sys.exit("no versions found in CHANGELOG.md")
    newest = versions[0][0]
    for version, body in reversed(versions):  # oldest first
        tag = f"v{version}"
        if sh("gh", "release", "view", tag, check=False).returncode == 0:
            print(f"{tag}: release exists")
            continue
        sha = commit_for(version)
        if not sha:
            print(f"{tag}: no commit declares this version yet, skipped")
            continue
        notes = (f"{body}\n\n**Install / update:** see the [README]({REPO_URL}#installation).\n"
                 f"**Full changelog:** [CHANGELOG.md]({REPO_URL}/blob/{tag}/CHANGELOG.md)\n")
        # Create the tag with git first: the releases API refuses to create tags
        # for GITHUB_TOKEN in some repositories, but a git push of a tag works.
        if sh("git", "ls-remote", "--exit-code", "--tags", "origin", tag, check=False).returncode != 0:
            sh("git", "tag", tag, sha)
            sh("git", "push", "origin", tag)
        sh("gh", "release", "create", tag, "--verify-tag", "--title", f"port-to-rust {tag}",
           "--notes", notes, f"--latest={'true' if version == newest else 'false'}")
        print(f"{tag}: created on {sha[:7]}")


if __name__ == "__main__":
    main()
