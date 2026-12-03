#!/usr/bin/env bash
# Speed: upstream bytes.js (V8-JIT-compiled JavaScript) vs the shim (Rust addon).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${BYTES_SRC:?set BYTES_SRC to a clone of visionmedia/bytes.js}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p bytes-node)
node "$here/harness/make_shim.js" "$BYTES_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libbytes_node.so" "$out/shim" > /dev/null
node "$here/harness/bench_run.js" "$BYTES_SRC" > "$out/js"
node "$here/harness/bench_run.js" "$out/shim" > "$out/rs"
printf '%-32s %10s %10s %8s\n' case js_ns rust_ns speedup
paste "$out/js" "$out/rs" | awk -F'\t' '{printf "%-32s %10s %10s %7.2fx\n", $1, $2, $4, $2/$4}'
