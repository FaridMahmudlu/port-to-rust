#!/usr/bin/env bash
# Run upstream's pytest suite, unmodified: against the pure-Python package, and
# against the shim. Upstream's conftest runs every test once per backend
# (_native and _speedups); in the shim _speedups is the Rust module.
# needs: MARKUPSAFE_SRC=<clone of pallets/markupsafe>
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${MARKUPSAFE_SRC:?set MARKUPSAFE_SRC to a clone of pallets/markupsafe}"
work="${WORK:-$(mktemp -d)}"
(cd "$here/.." && PYO3_PYTHON=python3 cargo build -q --release -p markupsafe-py)
so="${CARGO_TARGET_DIR:-$here/../target}/release/lib_speedups.so"
python3 -I "$here/harness/make_shim.py" "$MARKUPSAFE_SRC/src/markupsafe" "$so" "$work/shim" >/dev/null
mkdir -p "$work/pure"; rm -rf "$work/pure/markupsafe"
cp -r "$MARKUPSAFE_SRC/src/markupsafe" "$work/pure/"; rm -f "$work/pure/markupsafe/"*.so
rm -rf "$work/tests"; cp -r "$MARKUPSAFE_SRC/tests" "$work/tests"; rm -rf "$work/tests/__pycache__"
(cd "$MARKUPSAFE_SRC/tests" && sha256sum ./*.py | sed 's|\./|tests/|')
run() { (cd "$work" && PYTHONPATH="$1" python3 -m pytest -q -p no:cacheprovider -c /dev/null --rootdir . -rs tests 2>&1) || true; }
echo "upstream (pure Python): $(run "$work/pure" | tail -1)"
out="$(run "$work/shim")"
line="$(tail -1 <<<"$out")"
echo "shim (Rust _speedups):  $line"
grep -q "speedups unavailable" <<<"$out" && { echo "Rust _speedups was not loaded"; exit 1; }
pass=$(grep -oE '[0-9]+ passed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
fail=$(grep -oE '[0-9]+ (failed|error)' <<<"$line" | grep -oE '^[0-9]+' | awk '{s+=$1} END {print s+0}' || true)
echo "pass=${pass} fail=${fail:-0}"
