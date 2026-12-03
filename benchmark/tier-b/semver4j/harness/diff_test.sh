#!/usr/bin/env bash
# Differential test: the same random versions through upstream semver4j and
# through the shim (Rust parser via JNI); outputs compared line by line.
# usage: diff_test.sh [N] [SEED]   needs SEMVER4J_SRC
set -euo pipefail
N="${1:-20000}"; SEED="${2:-1}"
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
    $(find "$work/$side/src/main" -name '*.java') "$here/harness/DiffDriver.java" 2>/dev/null
  # fast-throw would make JIT-compiled code throw message-less NPEs at a
  # timing-dependent point: turn it off so both sides report the same
  java -XX:-OmitStackTraceInFastThrow -Dsemver4j.rs.lib="$lib" -cp "$work/$side/classes" DiffDriver "$N" "$SEED" "$work/$side.txt" 2>&1 | grep -v '^Picked up' || true
done
python3 - "$work/up.txt" "$work/shim.txt" "$SEED" <<'PY'
import sys
a = open(sys.argv[1], encoding="utf-8", errors="surrogateescape").read().split("\n")[:-1]
b = open(sys.argv[2], encoding="utf-8", errors="surrogateescape").read().split("\n")[:-1]
diffs = [(i, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y]
for i, x, y in diffs[:5]:
    print(f"case {i}\n  upstream: {x[:400]!r}\n  shim:     {y[:400]!r}")
parsed = sum(1 for x in a if "Exception:" not in x.split(" || ")[0])
print(f"seed={sys.argv[3]} cases={len(a)} parsed={parsed} diffs={len(diffs) + abs(len(a) - len(b))}")
PY
