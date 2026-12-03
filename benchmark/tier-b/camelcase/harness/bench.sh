#!/usr/bin/env bash
# Speed: upstream camelcase (V8 regex engine + JIT) vs the shim (Rust addon).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${CAMELCASE_SRC:?set CAMELCASE_SRC to a clone of sindresorhus/camelcase}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p camelcase-node)
node "$here/harness/make_shim.mjs" "$CAMELCASE_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libcamelcase_node.so" "$out/shim" > /dev/null
node "$here/harness/bench_run.mjs" "$CAMELCASE_SRC" > "$out/js"
node "$here/harness/bench_run.mjs" "$out/shim" > "$out/rs"
printf '%-30s %10s %10s %8s\n' case js_ns rust_ns speedup
paste "$out/js" "$out/rs" | awk -F'\t' '{printf "%-30s %10s %10s %7.2fx\n", $1, $2, $4, $2/$4}'
