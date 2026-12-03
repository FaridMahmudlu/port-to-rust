#!/usr/bin/env bash
# Speed: upstream semver4j (HotSpot JIT) vs the shim (Rust parser via JNI).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${SEMVER4J_SRC:?set SEMVER4J_SRC}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p semver4j-jni)
lib="$(cd "${CARGO_TARGET_DIR:-$here/../target}" && pwd)/release/libsemver4j_jni.so"
python3 "$here/harness/make_shim.py" "$SEMVER4J_SRC" "$work/up" --upstream
python3 "$here/harness/make_shim.py" "$SEMVER4J_SRC" "$work/shim" > /dev/null
for side in up shim; do
  mkdir -p "$work/$side/classes"
  javac -nowarn -Xlint:-options --release 8 -encoding UTF-8 -d "$work/$side/classes" \
    $(find "$work/$side/src/main" -name '*.java') "$here/harness/BenchRun.java" 2>/dev/null
  java -Dsemver4j.rs.lib="$lib" -cp "$work/$side/classes" BenchRun 2>&1 | grep -v '^Picked up' > "$work/$side.tsv"
done
printf '%-30s %10s %10s %8s\n' case java_ns rust_ns speedup
paste "$work/up.tsv" "$work/shim.tsv" | awk -F'\t' '{printf "%-30s %10s %10s %7.2fx\n", $1, $2, $4, $2/$4}'
