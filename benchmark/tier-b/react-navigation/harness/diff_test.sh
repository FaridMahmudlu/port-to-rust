#!/usr/bin/env bash
# Differential test: N random calls to getPatternParts / queryString.parse /
# queryString.stringify through upstream and through the Rust-backed shim.
# usage: diff_test.sh [N] [SEED]   needs RN_SRC (see run_original_suite.sh)
set -euo pipefail
N="${1:-20000}"; SEED="${2:-1}"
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
  cp "$here/harness/diff_driver.test.tsx" "$work/$side/core/src/__tests__/zz_port_diff.test.tsx"
  (cd "$env_dir" && RN_RS_COUNT=1 TREE="$work/$side" SUITES=zz_port_diff DIFF_N="$N" DIFF_SEED="$SEED" DIFF_OUT="$work/$side.jsonl" \
     node node_modules/jest/bin/jest.js --config "$env_dir/jest.config.js" > "$work/$side.log" 2>&1) || { cat "$work/$side.log"; exit 1; }
done
python3 - "$work/up.jsonl" "$work/shim.jsonl" "$SEED" <<'PY'
import json, sys
a = open(sys.argv[1]).read().split("\n")[:-1]; b = open(sys.argv[2]).read().split("\n")[:-1]
hits = json.loads(b[-1])["rs_hits"]; a, b = a[:-1], b[:-1]
diffs = [(x, y) for x, y in zip(a, b) if x != y]
for x, y in diffs[:5]:
    print("upstream:", x[:600]); print("shim:    ", y[:600])
print(f"seed={sys.argv[3]} cases={len(a)} rust_served={hits} diffs={len(diffs) + abs(len(a) - len(b))}")
PY
