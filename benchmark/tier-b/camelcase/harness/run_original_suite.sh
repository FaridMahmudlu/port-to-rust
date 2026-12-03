#!/usr/bin/env bash
# Run camelcase's own node:test suite (test.js, unmodified) against upstream
# and against the shim. The xo lint and the type tests of `npm test` are not
# behavior and are not run. needs: CAMELCASE_SRC=<clone of sindresorhus/camelcase>
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${CAMELCASE_SRC:?set CAMELCASE_SRC to a clone of sindresorhus/camelcase}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p camelcase-node)
node "$here/harness/make_shim.mjs" "$CAMELCASE_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libcamelcase_node.so" "$work/shim" > /dev/null
sha256sum "$CAMELCASE_SRC/test.js" | sed "s|$CAMELCASE_SRC/||"
count() { grep -aE '^# (pass|fail) ' | tr '\n' ' '; }
echo "upstream: $(cd "$CAMELCASE_SRC" && node --test test.js 2>&1 | count || true)"
line="$(cd "$work/shim" && node --test test.js 2>&1 | count || true)"
echo "shim:     $line"
pass=$(grep -oE '# pass [0-9]+' <<<"$line" | grep -oE '[0-9]+' || echo 0)
fail=$(grep -oE '# fail [0-9]+' <<<"$line" | grep -oE '[0-9]+' || echo 0)
echo "pass=${pass} fail=${fail}"
