#!/usr/bin/env bash
# Speed: upstream getPatternParts/queryString (V8) vs the shim (Rust addon),
# both run under the same jest/babel setup. needs RN_SRC (see run_original_suite.sh)
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${RN_SRC:?set RN_SRC}"
env_dir="${RN_ENV:-$HOME/.cache/port-to-rust/rn-linking-env}"
if [ ! -d "$env_dir/node_modules/jest" ]; then
  mkdir -p "$env_dir" && cp "$here/harness/env/"* "$env_dir/"
  (cd "$env_dir" && npm install --silent --no-audit --no-fund)
fi
cp "$here/harness/env/"*.js "$env_dir/"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p rn-linking-node)
node "$here/harness/make_shim.mjs" "$RN_SRC" - "$work/up" --upstream
node "$here/harness/make_shim.mjs" "$RN_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/librn_linking_node.so" "$work/shim" > /dev/null
for side in up shim; do
  cp "$here/harness/bench_driver.test.tsx" "$work/$side/core/src/__tests__/zz_port_bench.test.tsx"
  (cd "$env_dir" && TREE="$work/$side" SUITES=zz_port_bench BENCH_OUT="$work/$side.tsv" \
     node node_modules/jest/bin/jest.js --config "$env_dir/jest.config.js" > "$work/$side.log" 2>&1) || { cat "$work/$side.log"; exit 1; }
done
printf '%-46s %10s %10s %8s\n' case js_ns rust_ns speedup
paste "$work/up.tsv" "$work/shim.tsv" | awk -F'\t' '{printf "%-46s %10s %10s %7.2fx\n", $1, $2, $4, $2/$4}'
