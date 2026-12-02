#!/usr/bin/env bash
# Runs inih's ORIGINAL, unmodified C test programs linked against the Rust port
# (inih-ffi staticlib), for every configuration in inih's tests/meson.build, and
# diffs the output with the original baseline_*.txt files.
#
# Usage: INIH_SRC=/path/to/inih bash harness/run_original_suite.sh
set -uo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
: "${INIH_SRC:?set INIH_SRC to a checkout of benhoyt/inih}"
TESTS="$INIH_SRC/tests"
OUT="${TMPDIR:-/tmp}/inih-suite"
mkdir -p "$OUT"
CC="${CC:-gcc}"

# name | test source | -D flags   (copied from inih tests/meson.build)
VARIANTS='multi|unittest.c|
multi_max_line|unittest.c|-DINI_MAX_LINE=20
single|unittest.c|-DINI_ALLOW_MULTILINE=0
disallow_inline_comments|unittest.c|-DINI_ALLOW_INLINE_COMMENTS=0
stop_on_first_error|unittest.c|-DINI_STOP_ON_FIRST_ERROR=1
handler_lineno|unittest.c|-DINI_HANDLER_LINENO=1
string|unittest_string.c|-DINI_MAX_LINE=20
heap|unittest.c|-DINI_USE_STACK=0
heap_max_line|unittest.c|-DINI_USE_STACK=0 -DINI_MAX_LINE=20 -DINI_INITIAL_ALLOC=20
heap_realloc|unittest.c|-DINI_USE_STACK=0 -DINI_ALLOW_REALLOC=1 -DINI_INITIAL_ALLOC=5
heap_realloc_max_line|unittest.c|-DINI_USE_STACK=0 -DINI_MAX_LINE=20 -DINI_ALLOW_REALLOC=1 -DINI_INITIAL_ALLOC=5
heap_string|unittest_string.c|-DINI_USE_STACK=0 -DINI_MAX_LINE=20 -DINI_INITIAL_ALLOC=20
call_handler_on_new_section|unittest.c|-DINI_CALL_HANDLER_ON_NEW_SECTION=1
allow_no_value|unittest.c|-DINI_ALLOW_NO_VALUE=1
alloc|unittest_alloc.c|-DINI_CUSTOM_ALLOCATOR=1 -DINI_USE_STACK=0 -DINI_ALLOW_REALLOC=1 -DINI_INITIAL_ALLOC=12
file_error|unittest_file_error.c|'

pass=0; fail=0
while IFS='|' read -r name src flags; do
  [ -z "$name" ] && continue
  target="$OUT/target-$name"
  if ! INIH_CFLAGS="$flags" cargo build -q --release -p inih-ffi \
        --manifest-path "$HERE/rust/Cargo.toml" --target-dir "$target" 2>"$OUT/$name.build.log"; then
    echo "FAIL $name (cargo build, see $OUT/$name.build.log)"; fail=$((fail+1)); continue
  fi
  # shellcheck disable=SC2086
  if ! $CC -Wall $flags "$TESTS/$src" "$target/release/libinih_ffi.a" -lpthread -ldl -lm \
        -o "$OUT/unittest_$name" 2>"$OUT/$name.cc.log"; then
    echo "FAIL $name (cc, see $OUT/$name.cc.log)"; fail=$((fail+1)); continue
  fi
  if (cd "$TESTS" && "$OUT/unittest_$name") | diff -u "$TESTS/baseline_$name.txt" - > "$OUT/$name.diff"; then
    echo "OK   $name"; pass=$((pass+1))
  else
    echo "FAIL $name"; head -20 "$OUT/$name.diff"; fail=$((fail+1))
  fi
done <<< "$VARIANTS"
echo "$pass/$((pass+fail)) original baselines reproduced by the Rust port"
[ "$fail" -eq 0 ]
