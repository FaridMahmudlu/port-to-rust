#!/usr/bin/env bash
# Differential test: the same seeded inputs through upstream (pure Python) and
# through the shim (Rust core). usage: WCWIDTH_SRC=... harness/diff_test.sh N SEED
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${WCWIDTH_SRC:?set WCWIDTH_SRC to a clone of jquast/wcwidth}"
n="${1:-100000}"; seed="${2:-1}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && PYO3_PYTHON=python3 cargo build -q --release -p wcwidth-py)
python3 -I "$here/harness/make_shim.py" "$WCWIDTH_SRC/wcwidth" \
  "${CARGO_TARGET_DIR:-$here/../target}/release/lib_wcwidth_rs.so" "$out/shim" > /dev/null
WCWIDTH_PYTHON=1 PYTHONPATH="$WCWIDTH_SRC" python3 -P "$here/harness/diff_driver.py" "$n" "$seed" > "$out/py.txt"
WCWIDTH_PYTHON=1 PYTHONPATH="$out/shim" python3 -P "$here/harness/diff_driver.py" "$n" "$seed" > "$out/rs.txt"
PYTHONPATH="$out/shim" WCWIDTH_PYTHON=1 python3 -P -c 'import wcwidth._wcswidth as m, sys; sys.exit(type(m.wcswidth).__name__ != "builtin_function_or_method")'
d=$(paste -d'\n' "$out/py.txt" "$out/rs.txt" | paste - - | awk -F'\t' '$1 != $2' | wc -l)
if [ "$d" != 0 ] && [ "${SHOW:-0}" = 1 ]; then paste -d'\n' "$out/py.txt" "$out/rs.txt" | paste - - | awk -F'\t' '$1 != $2' | head -3 | tr '\t' '\n'; fi
echo "seed=$seed cases=$n diffs=$d"
