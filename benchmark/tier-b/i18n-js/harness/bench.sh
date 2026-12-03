#!/usr/bin/env bash
# Speed: upstream i18n-js number helpers (bignumber.js on V8) vs the shim.
# needs I18N_SRC (fnando/i18n, npm install done)
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${I18N_SRC:?set I18N_SRC}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p i18n-numbers-node)
node "$here/harness/make_shim.mjs" "$I18N_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libi18n_numbers_node.so" "$work/shim" > /dev/null
mkdir -p "$work/up"
(cd "$I18N_SRC" && tar --exclude=node_modules --exclude=.git -cf - .) | (cd "$work/up" && tar xf -)
ln -s "$I18N_SRC/node_modules" "$work/up/node_modules"
for side in up shim; do
  cp "$here/harness/bench_driver.test.ts" "$work/$side/__tests__/zz_port_bench.test.ts"
  (cd "$work/$side" && BENCH_OUT="$work/$side.tsv" npx vitest run __tests__/zz_port_bench.test.ts > "$work/$side.log" 2>&1) || { cat "$work/$side.log"; exit 1; }
done
printf '%-34s %10s %10s %8s\n' case js_ns rust_ns speedup
paste "$work/up.tsv" "$work/shim.tsv" | awk -F'\t' '{printf "%-34s %10s %10s %7.2fx\n", $1, $2, $4, $2/$4}'
