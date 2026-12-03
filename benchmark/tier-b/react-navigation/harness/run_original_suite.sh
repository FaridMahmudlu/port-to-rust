#!/usr/bin/env bash
# Run @react-navigation/core's linking tests, unmodified, against upstream and
# against the shim (getPatternParts and queryString backed by Rust).
# needs: RN_SRC=<clone of react-navigation/react-navigation>
# The React Native monorepo is not installed: harness/env holds the few
# packages these tests use (installed once into $RN_ENV, default ~/.cache).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${RN_SRC:?set RN_SRC to a clone of react-navigation/react-navigation}"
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
count() { grep -aE '^Tests:' | sed 's/  */ /g'; }
echo "upstream: $(cd "$env_dir" && TREE="$work/up" node "$env_dir/node_modules/jest/bin/jest.js" --config "$env_dir/jest.config.js" 2>&1 | count || true)"
line="$(cd "$env_dir" && TREE="$work/shim" node "$env_dir/node_modules/jest/bin/jest.js" --config "$env_dir/jest.config.js" 2>&1 | count || true)"
echo "shim:     $line"
pass=$(grep -oE '[0-9]+ passed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
fail=$(grep -oE '[0-9]+ failed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
echo "pass=${pass} fail=${fail}"
