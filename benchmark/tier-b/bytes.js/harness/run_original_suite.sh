#!/usr/bin/env bash
# Run bytes.js's own mocha suite, unmodified, against upstream and against the
# shim (test/ requires '..', so the tests are copied next to the shim's index.js).
# needs: BYTES_SRC=<clone of visionmedia/bytes.js> with mocha installed there
# (npm install --no-save mocha@9.2.0)
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${BYTES_SRC:?set BYTES_SRC to a clone of visionmedia/bytes.js}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p bytes-node)
node "$here/harness/make_shim.js" "$BYTES_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libbytes_node.so" "$work/shim" > /dev/null
cp -r "$BYTES_SRC/test" "$work/shim/test"
(cd "$BYTES_SRC/test" && sha256sum ./*.js | sed 's|\./|test/|')
mocha="$BYTES_SRC/node_modules/.bin/mocha"
count() { grep -aoE '[0-9]+ (passing|failing)' | tr '\n' ' '; }
echo "upstream: $(cd "$BYTES_SRC" && "$mocha" --check-leaks --reporter dot 2>&1 | count)"
line="$(cd "$work/shim" && "$mocha" --check-leaks --reporter dot 2>&1 | count || true)"
echo "shim:     $line"
pass=$(grep -oE '[0-9]+ passing' <<<"$line" | grep -oE '[0-9]+' || echo 0)
fail=$(grep -oE '[0-9]+ failing' <<<"$line" | grep -oE '[0-9]+' || echo 0)
echo "pass=${pass} fail=${fail}"
