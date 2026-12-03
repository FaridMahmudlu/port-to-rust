#!/usr/bin/env bash
# Run i18n-js's vitest suite, unmodified, against upstream and against the
# shim (a copy of the repo whose number helpers call Rust).
# needs: I18N_SRC=<clone of fnando/i18n with `npm install` done>
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
: "${I18N_SRC:?set I18N_SRC to a clone of fnando/i18n (npm install done)}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
(cd "$here/.." && cargo build -q --release -p i18n-numbers-node)
node "$here/harness/make_shim.mjs" "$I18N_SRC" "${CARGO_TARGET_DIR:-$here/../target}/release/libi18n_numbers_node.so" "$work/shim" > /dev/null
(cd "$I18N_SRC/__tests__" && find . -name '*.ts' | sort | xargs sha256sum | sha256sum | sed 's/-$/__tests__\/ (all files)/')
count() { grep -aE '^ +Tests ' | sed 's/  */ /g'; }
echo "upstream:$(cd "$I18N_SRC" && npx vitest run 2>&1 | count || true)"
line="$(cd "$work/shim" && npx vitest run 2>&1 | count || true)"
echo "shim:    $line"
pass=$(grep -oE '[0-9]+ passed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
fail=$(grep -oE '[0-9]+ failed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
echo "pass=${pass} fail=${fail}"
