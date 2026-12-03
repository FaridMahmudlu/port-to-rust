#!/usr/bin/env bash
# Speed: upstream pure Python, upstream C speedups (if CEXT_DIR has them built
# in place under src/), and the shim (Rust).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${MARKUPSAFE_SRC:?set MARKUPSAFE_SRC to a clone of pallets/markupsafe}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && PYO3_PYTHON=python3 cargo build -q --release -p markupsafe-py)
python3 -I "$here/harness/make_shim.py" "$MARKUPSAFE_SRC/src/markupsafe" \
  "${CARGO_TARGET_DIR:-$here/../target}/release/lib_speedups.so" "$out/shim" > /dev/null
mkdir -p "$out/pure"; cp -r "$MARKUPSAFE_SRC/src/markupsafe" "$out/pure/"; rm -f "$out/pure/markupsafe/"*.so
PYTHONPATH="$out/pure" python3 -P "$here/harness/bench_run.py" > "$out/py"
PYTHONPATH="$out/shim" python3 -P "$here/harness/bench_run.py" > "$out/rs"
if [ -n "${CEXT_DIR:-}" ]; then PYTHONPATH="$CEXT_DIR/src" python3 -P "$here/harness/bench_run.py" > "$out/c"
else cut -f1 "$out/py" | sed 's/$/\t-/' > "$out/c"; fi
printf '%-34s %12s %12s %12s %9s %9s\n' case python_ns c_ext_ns rust_ns vs_python vs_c
paste "$out/py" "$out/c" "$out/rs" | awk -F'\t' '{printf "%-34s %12s %12s %12s %8.1fx %8.2fx\n", $1, $2, $4, $6, $2/$6, ($4=="-"?0:$4/$6)}'
