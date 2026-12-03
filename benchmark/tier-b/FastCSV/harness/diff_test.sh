#!/usr/bin/env bash
# Differential test: the same random CSV inputs and settings through upstream
# FastCSV and through the shim (Rust scanner via JNI); outputs compared.
# usage: diff_test.sh [N] [SEED]   needs FASTCSV_SRC (and FASTCSV_DEPS, see run_original_suite.sh)
set -euo pipefail
N="${1:-20000}"; SEED="${2:-1}"
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${FASTCSV_SRC:?set FASTCSV_SRC}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p fastcsv-jni)
lib="$(cd "${CARGO_TARGET_DIR:-$here/../target}" && pwd)/release/libfastcsv_jni.so"
python3 "$here/harness/make_shim.py" "$FASTCSV_SRC" "$work/up" --upstream
python3 "$here/harness/make_shim.py" "$FASTCSV_SRC" "$work/shim" > /dev/null
for side in up shim; do
  mkdir -p "$work/$side/out"
  javac -nowarn --release 17 -encoding UTF-8 -d "$work/$side/out" \
    $(find "$work/$side/src/main" -name '*.java' ! -name module-info.java) "$here/harness/DiffDriver.java" 2>/dev/null
  java -XX:-OmitStackTraceInFastThrow -Dfastcsv.rs.lib="$lib" -cp "$work/$side/out" DiffDriver "$N" "$SEED" "$work/$side.txt" 2>&1 | grep -v '^Picked up' || true
done
python3 - "$work/up.txt" "$work/shim.txt" "$SEED" <<'PY'
import sys
a = open(sys.argv[1]).read().split("\n")[:-1]; b = open(sys.argv[2]).read().split("\n")[:-1]
diffs = [(i, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y]
for i, x, y in diffs[:5]:
    print(f"case {i}\n  upstream: {x[:500]}\n  shim:     {y[:500]}")
errors = sum(x.count("Exception:") for x in a)
print(f"seed={sys.argv[3]} cases={len(a)} reads={2 * len(a)} exceptions={errors} diffs={len(diffs) + abs(len(a) - len(b))}")
PY
