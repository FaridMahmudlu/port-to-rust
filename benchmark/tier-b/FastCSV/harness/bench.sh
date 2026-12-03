#!/usr/bin/env bash
# Speed: upstream FastCSV (HotSpot JIT) vs the shim (Rust scanner via JNI).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${FASTCSV_SRC:?set FASTCSV_SRC}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p fastcsv-jni)
lib="$(cd "${CARGO_TARGET_DIR:-$here/../target}" && pwd)/release/libfastcsv_jni.so"
python3 "$here/harness/make_shim.py" "$FASTCSV_SRC" "$work/up" --upstream
python3 "$here/harness/make_shim.py" "$FASTCSV_SRC" "$work/shim" > /dev/null
for side in up shim; do
  mkdir -p "$work/$side/classes"
  javac -nowarn --release 17 -encoding UTF-8 -d "$work/$side/classes" \
    $(find "$work/$side/src/main" -name '*.java' ! -name module-info.java) "$here/harness/BenchRun.java" 2>/dev/null
  java -Dfastcsv.rs.lib="$lib" -cp "$work/$side/classes" BenchRun 2>&1 | grep -v '^Picked up' > "$work/$side.tsv"
done
printf '%-30s %10s %10s %8s\n' case java_ns rust_ns speedup
paste "$work/up.tsv" "$work/shim.tsv" | awk -F'\t' '{printf "%-30s %10s %10s %7.2fx\n", $1, $2, $4, $2/$4}'
