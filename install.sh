#!/usr/bin/env bash
# Install the port-to-rust skill for one or more AI coding agents.
#
# Usage:
#   ./install.sh [--project [DIR] | --global] [--agent NAME]... [--copy] [--agents-md] [--uninstall]
#
#   --project [DIR]  install into a project (default: current directory)
#   --global         install for the current user (home directory)
#   --agent NAME     universal | claude | codex | cursor | gemini | copilot | all   (default: all)
#   --copy           copy instead of symlinking agent-specific folders to the universal one
#   --agents-md      also add a pointer to AGENTS.md (for agents without skill support)
#   --uninstall      remove the installed skill
#
# Layout installed (default, --agent all):
#   <base>/.agents/skills/port-to-rust/   universal location (Codex, Cursor, Gemini CLI, Copilot, others)
#   <base>/.claude/skills/port-to-rust    -> symlink to the universal copy (Claude Code)
set -euo pipefail

SKILL=port-to-rust
SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/skills/$SKILL"
SCOPE=project
BASE="$PWD"
AGENTS=()
COPY=0
AGENTS_MD=0
UNINSTALL=0

while [ $# -gt 0 ]; do
  case "$1" in
    --project) SCOPE=project; if [ $# -gt 1 ] && [ "${2#-}" = "$2" ]; then BASE="$2"; shift; fi ;;
    --global) SCOPE=global; BASE="$HOME" ;;
    --agent) AGENTS+=("$2"); shift ;;
    --copy) COPY=1 ;;
    --agents-md) AGENTS_MD=1 ;;
    --uninstall) UNINSTALL=1 ;;
    -h|--help) sed -n '2,18p' "$0"; exit 0 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
  shift
done
[ ${#AGENTS[@]} -eq 0 ] && AGENTS=(all)
[ -f "$SRC/SKILL.md" ] || { echo "error: $SRC/SKILL.md not found (run from the repository)" >&2; exit 1; }
BASE="$(cd "$BASE" && pwd)"

# Agent -> skills directory (relative to BASE). Universal path first.
dir_for() {
  case "$1" in
    universal|codex|cursor|gemini) echo ".agents/skills" ;;
    claude) echo ".claude/skills" ;;
    copilot) if [ "$SCOPE" = global ]; then echo ".copilot/skills"; else echo ".github/skills"; fi ;;
    *) echo "unknown agent: $1" >&2; exit 2 ;;
  esac
}

TARGETS=()
for a in "${AGENTS[@]}"; do
  if [ "$a" = all ]; then
    TARGETS+=(".agents/skills" ".claude/skills")   # Copilot also reads .agents/skills and .claude/skills
  else
    TARGETS+=("$(dir_for "$a")")
  fi
done
# de-duplicate, universal first
mapfile -t TARGETS < <(printf '%s\n' "${TARGETS[@]}" | awk '!seen[$0]++' | awk '$0==".agents/skills"{print; next} {rest[++n]=$0} END{for(i=1;i<=n;i++) print rest[i]}')

UNIVERSAL="$BASE/.agents/skills/$SKILL"

if [ "$UNINSTALL" -eq 1 ]; then
  for t in "${TARGETS[@]}"; do
    p="$BASE/$t/$SKILL"
    if [ -L "$p" ] || [ -e "$p" ]; then rm -rf "$p"; echo "removed $p"; fi
  done
  exit 0
fi

install_copy() {
  local dest="$1"
  rm -rf "$dest"
  mkdir -p "$(dirname "$dest")"
  cp -R "$SRC" "$dest"
  chmod +x "$dest"/scripts/*.py "$dest"/scripts/*.sh 2>/dev/null || true
  echo "installed $dest"
}

for t in "${TARGETS[@]}"; do
  dest="$BASE/$t/$SKILL"
  if [ "$t" = ".agents/skills" ] || [ "$COPY" -eq 1 ] || [ ! -d "$UNIVERSAL" ]; then
    install_copy "$dest"
  else
    rm -rf "$dest"
    mkdir -p "$(dirname "$dest")"
    rel="$(python3 -c 'import os,sys; print(os.path.relpath(sys.argv[1], sys.argv[2]))' "$UNIVERSAL" "$(dirname "$dest")" 2>/dev/null || echo "$UNIVERSAL")"
    ln -s "$rel" "$dest"
    echo "linked    $dest -> $rel"
  fi
done

if [ "$AGENTS_MD" -eq 1 ]; then
  md="$BASE/AGENTS.md"
  [ "$SCOPE" = global ] && { echo "note: --agents-md applies to projects; skipped for --global"; exit 0; }
  if ! grep -q "port-to-rust" "$md" 2>/dev/null; then
    cat >> "$md" <<'MD'

## Porting to Rust
When asked to port, migrate, rewrite, or convert code to Rust, read and follow
`.agents/skills/port-to-rust/SKILL.md` and the files it references.
MD
    echo "updated  $md"
  fi
fi
echo "done. Restart your agent session so it discovers the skill."
