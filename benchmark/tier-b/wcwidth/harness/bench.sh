#!/usr/bin/env bash
# Speed: upstream pure Python vs the shim (Rust core); if CEXT_DIR points at a
# copy of the clone with the optional C extension built in place
# (python3 setup.py build_ext --inplace), it is timed too.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${WCWIDTH_SRC:?set WCWIDTH_SRC to a clone of jquast/wcwidth}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && PYO3_PYTHON=python3 cargo build -q --release -p wcwidth-py)
python3 -I "$here/harness/make_shim.py" "$WCWIDTH_SRC/wcwidth" \
  "${CARGO_TARGET_DIR:-$here/../target}/release/lib_wcwidth_rs.so" "$out/shim" > /dev/null
WCWIDTH_PYTHON=1 PYTHONPATH="$WCWIDTH_SRC" python3 -P "$here/harness/bench_run.py" > "$out/py"
WCWIDTH_PYTHON=1 PYTHONPATH="$out/shim" python3 -P "$here/harness/bench_run.py" > "$out/rs"
if [ -n "${CEXT_DIR:-}" ]; then PYTHONPATH="$CEXT_DIR" python3 -P "$here/harness/bench_run.py" > "$out/c"
else cut -f1 "$out/py" | sed 's/$/\t-/' > "$out/c"; fi
printf '%-28s %12s %12s %12s %9s\n' case python_ns c_ext_ns rust_ns vs_python
paste "$out/py" "$out/c" "$out/rs" | awk -F'\t' '{printf "%-28s %12s %12s %12s %8.1fx\n", $1, $2, $4, $6, $2/$6}'
