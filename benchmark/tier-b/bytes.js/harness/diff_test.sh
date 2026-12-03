#!/usr/bin/env bash
# Differential test: the same seeded inputs through upstream bytes.js and the
# shim (Rust addon). usage: BYTES_SRC=... harness/diff_test.sh N SEED
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${BYTES_SRC:?set BYTES_SRC to a clone of visionmedia/bytes.js}"
n="${1:-100000}"; seed="${2:-1}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p bytes-node)
node "$here/harness/make_shim.js" "$BYTES_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libbytes_node.so" "$out/shim" > /dev/null
node "$here/harness/diff_driver.js" "$BYTES_SRC" "$n" "$seed" > "$out/js.txt"
node "$here/harness/diff_driver.js" "$out/shim" "$n" "$seed" > "$out/rs.txt"
d=$(paste -d'\n' "$out/js.txt" "$out/rs.txt" | paste - - | awk -F'\t' '$1 != $2' | wc -l)
if [ "$d" != 0 ] && [ "${SHOW:-0}" = 1 ]; then paste -d'\n' "$out/js.txt" "$out/rs.txt" | paste - - | awk -F'\t' '$1 != $2' | head -4 | tr '\t' '\n'; fi
echo "seed=$seed cases=$n diffs=$d"
