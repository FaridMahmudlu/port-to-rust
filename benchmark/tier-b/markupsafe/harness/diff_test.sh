#!/usr/bin/env bash
# Differential test: the same seeded inputs through upstream pure Python, the
# shim (Rust), and, if CEXT_DIR is set, upstream's C speedups.
# usage: MARKUPSAFE_SRC=... harness/diff_test.sh N SEED
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${MARKUPSAFE_SRC:?set MARKUPSAFE_SRC to a clone of pallets/markupsafe}"
n="${1:-100000}"; seed="${2:-1}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && PYO3_PYTHON=python3 cargo build -q --release -p markupsafe-py)
python3 -I "$here/harness/make_shim.py" "$MARKUPSAFE_SRC/src/markupsafe" \
  "${CARGO_TARGET_DIR:-$here/../target}/release/lib_speedups.so" "$out/shim" > /dev/null
mkdir -p "$out/pure"; cp -r "$MARKUPSAFE_SRC/src/markupsafe" "$out/pure/"; rm -f "$out/pure/markupsafe/"*.so
PYTHONPATH="$out/pure" python3 -P "$here/harness/diff_driver.py" "$n" "$seed" > "$out/py.txt"
PYTHONPATH="$out/shim" python3 -P "$here/harness/diff_driver.py" "$n" "$seed" > "$out/rs.txt"
PYTHONPATH="$out/shim" python3 -P -c 'import markupsafe as m, sys; sys.exit(m._escape_inner.__module__ != "markupsafe._speedups" or m.Markup.striptags.__code__.co_name != "_rs_striptags")'
cmp() { paste -d'\n' "$1" "$2" | paste - - | awk -F'\t' '$1 != $2' | wc -l; }
d=$(cmp "$out/py.txt" "$out/rs.txt")
if [ "$d" != 0 ] && [ "${SHOW:-0}" = 1 ]; then paste -d'\n' "$out/py.txt" "$out/rs.txt" | paste - - | awk -F'\t' '$1 != $2' | head -3 | tr '\t' '\n'; fi
extra=""
if [ -n "${CEXT_DIR:-}" ]; then
  PYTHONPATH="$CEXT_DIR/src" python3 -P "$here/harness/diff_driver.py" "$n" "$seed" > "$out/c.txt"
  extra=" diffs_vs_c=$(cmp "$out/c.txt" "$out/rs.txt")"
fi
echo "seed=$seed cases=$n diffs=$d$extra"
