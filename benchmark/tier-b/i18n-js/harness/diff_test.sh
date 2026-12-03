#!/usr/bin/env bash
# Differential test: N random calls through upstream formatNumber /
# numberToDelimited and through the Rust-backed shim, outputs compared.
# usage: diff_test.sh [N] [SEED]   needs I18N_SRC (fnando/i18n, npm install done)
set -euo pipefail
N="${1:-20000}"; SEED="${2:-1}"
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${I18N_SRC:?set I18N_SRC}"
work="${DIFF_WORK:-$(mktemp -d)}"
(cd "$here/.." && cargo build -q --release -p i18n-numbers-node)
node "$here/harness/make_shim.mjs" "$I18N_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libi18n_numbers_node.so" "$work/shim" > /dev/null
if [ ! -d "$work/up" ]; then
  mkdir -p "$work/up"
  (cd "$I18N_SRC" && tar --exclude=node_modules --exclude=.git -cf - .) | (cd "$work/up" && tar xf -)
  ln -s "$I18N_SRC/node_modules" "$work/up/node_modules"
fi
for side in up shim; do
  cp "$here/harness/diff_driver.test.ts" "$work/$side/__tests__/zz_port_diff.test.ts"
  (cd "$work/$side" && DIFF_N="$N" DIFF_SEED="$SEED" DIFF_OUT="$work/$side.jsonl" \
     npx vitest run __tests__/zz_port_diff.test.ts > "$work/$side.log" 2>&1) || { cat "$work/$side.log"; exit 1; }
done
python3 - "$work/up.jsonl" "$work/shim.jsonl" "$N" "$SEED" <<'PY'
import json, sys
a = open(sys.argv[1]).read().split("\n")[:-1]; b = open(sys.argv[2]).read().split("\n")[:-1]
hits = json.loads(b[-1])["rs_hits"]; a, b = a[:-1], b[:-1]
diffs = [(x, y) for x, y in zip(a, b) if x != y]
for x, y in diffs[:5]:
    print("upstream:", x); print("shim:    ", y)
print(f"seed={sys.argv[4]} cases={len(a)} rust_served={hits} diffs={len(diffs) + abs(len(a) - len(b))}")
PY
