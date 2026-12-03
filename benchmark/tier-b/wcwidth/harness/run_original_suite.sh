#!/usr/bin/env bash
# Run upstream's own pytest suite twice: against the pure-Python package, and
# against the shim (same tests, wcwidth()/wcswidth() served by Rust).
# needs: WCWIDTH_SRC=<clone of jquast/wcwidth>
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${WCWIDTH_SRC:?set WCWIDTH_SRC to a clone of jquast/wcwidth}"
work="${WORK:-$(mktemp -d)}"
(cd "$here/.." && PYO3_PYTHON=python3 cargo build -q --release -p wcwidth-py)
so="${CARGO_TARGET_DIR:-$here/../target}/release/lib_wcwidth_rs.so"
# Tests read repo files (bin/, docs/), so each run gets a full copy of the clone.
for d in upstream shim; do
  rm -rf "$work/$d"; mkdir -p "$work/$d"
  (cd "$WCWIDTH_SRC" && tar --exclude=.git --exclude=__pycache__ -cf - .) | tar -xf - -C "$work/$d"
done
python3 -I "$here/harness/make_shim.py" "$WCWIDTH_SRC/wcwidth" "$so" "$work/shim" >/dev/null
# test_package_version reads installed metadata (the clone is not installed).
desel=(--deselect tests/test_core.py::test_package_version)
run() {
  (cd "$work/$1" && WCWIDTH_PYTHON=1 PYTHONPATH=. python3 -m pytest -q -p no:cacheprovider \
     -c /dev/null --rootdir . "${desel[@]}" tests 2>&1 | tail -1) || true
}
echo "upstream (pure Python): $(run upstream)"
line="$(run shim)"
echo "shim (Rust core):       $line"
pass=$(grep -oE '[0-9]+ passed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
fail=$(grep -oE '[0-9]+ (failed|error)' <<<"$line" | grep -oE '^[0-9]+' | awk '{s+=$1} END {print s+0}' || true)
python3 -I - "$work/shim" <<'PY'
import sys; sys.path.insert(0, sys.argv[1])
import os; os.environ["WCWIDTH_PYTHON"] = "1"
import wcwidth, wcwidth._wcwidth as a, wcwidth._wcswidth as b
assert type(b.wcswidth).__name__ == "builtin_function_or_method", b.wcswidth
assert a.wcwidth.__wrapped__.__module__ == "_wcwidth_rs" or "builtin" in type(a.wcwidth.__wrapped__).__name__
PY
echo "pass=${pass} fail=${fail:-0}"
