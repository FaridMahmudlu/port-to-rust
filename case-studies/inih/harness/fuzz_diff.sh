#!/usr/bin/env bash
# Differential fuzzing: dump.c linked with the original ini.c vs with the Rust inih-ffi,
# for every configuration of the original test suite, on the same random inputs.
# Usage: INIH_SRC=/path/to/inih bash harness/fuzz_diff.sh [records-per-variant] [seed]
set -uo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
: "${INIH_SRC:?set INIH_SRC}"
N="${1:-3000}"; SEED="${2:-1}"
OUT="${TMPDIR:-/tmp}/inih-fuzz"; mkdir -p "$OUT"
CC="${CC:-gcc}"
python3 "$HERE/harness/gen_inputs.py" "$OUT/inputs.bin" "$N" "$SEED"
VARIANTS='default|
max_line_20|-DINI_MAX_LINE=20
single|-DINI_ALLOW_MULTILINE=0
no_inline|-DINI_ALLOW_INLINE_COMMENTS=0
stop_first|-DINI_STOP_ON_FIRST_ERROR=1
lineno|-DINI_HANDLER_LINENO=1
heap|-DINI_USE_STACK=0
heap_small|-DINI_USE_STACK=0 -DINI_MAX_LINE=20 -DINI_INITIAL_ALLOC=20
realloc|-DINI_USE_STACK=0 -DINI_ALLOW_REALLOC=1 -DINI_INITIAL_ALLOC=5
realloc_small|-DINI_USE_STACK=0 -DINI_MAX_LINE=20 -DINI_ALLOW_REALLOC=1 -DINI_INITIAL_ALLOC=5
new_section|-DINI_CALL_HANDLER_ON_NEW_SECTION=1
no_value|-DINI_ALLOW_NO_VALUE=1
no_bom|-DINI_ALLOW_BOM=0
prefixes|-DINI_START_COMMENT_PREFIXES="#" -DINI_INLINE_COMMENT_PREFIXES=";#"
tiny_names|-DINI_MAX_SECTION=5 -DINI_MAX_NAME=3
everything|-DINI_ALLOW_NO_VALUE=1 -DINI_CALL_HANDLER_ON_NEW_SECTION=1 -DINI_HANDLER_LINENO=1 -DINI_MAX_LINE=40'
pass=0; fail=0
while IFS='|' read -r name flags; do
  [ -z "$name" ] && continue
  target="$OUT/target-$name"
  INIH_CFLAGS="$flags" cargo build -q --release -p inih-ffi --manifest-path "$HERE/rust/Cargo.toml" \
      --target-dir "$target" 2>"$OUT/$name.log" || { echo "FAIL $name (build)"; fail=$((fail+1)); continue; }
  # shellcheck disable=SC2086
  $CC -O1 -w $flags -I"$INIH_SRC" "$HERE/harness/dump.c" "$INIH_SRC/ini.c" -o "$OUT/c_$name" &&
  $CC -O1 -w $flags -I"$INIH_SRC" "$HERE/harness/dump.c" "$target/release/libinih_ffi.a" -lpthread -ldl -lm -o "$OUT/rs_$name" ||
      { echo "FAIL $name (cc)"; fail=$((fail+1)); continue; }
  "$OUT/c_$name" "$OUT/inputs.bin" > "$OUT/c_$name.out"
  "$OUT/rs_$name" "$OUT/inputs.bin" > "$OUT/rs_$name.out"
  if cmp -s "$OUT/c_$name.out" "$OUT/rs_$name.out"; then
    echo "OK   $name ($(grep -c '^e=' "$OUT/c_$name.out") parses, $(grep -c '^  ' "$OUT/c_$name.out") handler calls)"; pass=$((pass+1))
  else
    echo "FAIL $name"; diff "$OUT/c_$name.out" "$OUT/rs_$name.out" | head -20; fail=$((fail+1))
  fi
done <<< "$VARIANTS"
echo "$pass/$((pass+fail)) configurations: C and Rust outputs identical"
[ "$fail" -eq 0 ]
