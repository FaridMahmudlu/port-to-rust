#!/usr/bin/env bash
# Runs jsmn's own test/tests.c, unmodified, against the Rust port in all four
# build configurations (the same four the upstream Makefile runs).
# Usage: JSMN_SRC=/path/to/jsmn harness/run_original_suite.sh
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${JSMN_SRC:?set JSMN_SRC to a jsmn checkout}"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT

(cd "$here/.." && cargo build -q --release -p jsmn-ffi)
lib="${CARGO_TARGET_DIR:-$here/../target}/release/libjsmn_ffi.a"

# The tests must be the upstream bytes: record their hashes.
sha256sum "$src/test/tests.c" "$src/test/test.h" "$src/test/testutil.h" "$src/jsmn.h" | sed "s|$src/||"

declare -A flags=(
  [default]=""
  [strict]="-DJSMN_STRICT=1"
  [links]="-DJSMN_PARENT_LINKS=1"
  [strict_links]="-DJSMN_STRICT=1 -DJSMN_PARENT_LINKS=1"
)
fail=0
passed=0; failed=0
for v in default strict links strict_links; do
  # JSMN_HEADER: jsmn.h only declares; the definitions come from Rust.
  # shellcheck disable=SC2086
  cc -O1 -Wall ${flags[$v]} -DJSMN_HEADER \
     -Djsmn_parse=jsmn_parse__$v -Djsmn_init=jsmn_init__$v \
     "$src/test/tests.c" "$lib" -lpthread -ldl -lm -o "$out/test_$v"
  if nm "$out/test_$v" | grep -q ' t jsmn_parse_string'; then
    echo "C jsmn code was linked in; the test would not exercise Rust" >&2; exit 1
  fi
  res="$("$out/test_$v" | tail -2 | tr '\n' ' ')"
  echo "$v: $res"
  passed=$((passed + $(sed -E 's/.*PASSED: ([0-9]+).*/\1/' <<< "$res")))
  failed=$((failed + $(sed -E 's/.*FAILED: ([0-9]+).*/\1/' <<< "$res")))
  "$out/test_$v" >/dev/null || fail=1
done
echo "original suite against Rust (4 configs): pass=$passed fail=$failed"
exit $fail
