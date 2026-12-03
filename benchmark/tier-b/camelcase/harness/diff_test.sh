#!/usr/bin/env bash
# Differential test: the same seeded inputs through upstream camelcase and the
# shim (Rust addon). usage: CAMELCASE_SRC=... harness/diff_test.sh N SEED
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${CAMELCASE_SRC:?set CAMELCASE_SRC to a clone of sindresorhus/camelcase}"
n="${1:-100000}"; seed="${2:-1}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p camelcase-node)
node "$here/harness/make_shim.mjs" "$CAMELCASE_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libcamelcase_node.so" "$out/shim" > /dev/null
node "$here/harness/diff_driver.mjs" "$CAMELCASE_SRC" "$n" "$seed" > "$out/js.txt"
node "$here/harness/diff_driver.mjs" "$out/shim" "$n" "$seed" > "$out/rs.txt"
d=$(paste -d'\n' "$out/js.txt" "$out/rs.txt" | paste - - | awk -F'\t' '$1 != $2' | wc -l)
if [ "$d" != 0 ] && [ "${SHOW:-0}" = 1 ]; then paste -d'\n' "$out/js.txt" "$out/rs.txt" | paste - - | awk -F'\t' '$1 != $2' | head -4 | tr '\t' '\n'; fi
echo "seed=$seed cases=$n diffs=$d"
