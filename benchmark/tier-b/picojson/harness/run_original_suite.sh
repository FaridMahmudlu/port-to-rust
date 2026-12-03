#!/usr/bin/env bash
# picojson's test.cc, translated assertion by assertion (rust/tests/upstream_test_cc.rs),
# for both builds. The C++ suite has 113 + 141 = 254 assertions; so does this one.
# Also builds and runs the C++ test.cc itself, to show the upstream count.
set -uo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
if [ -n "${PICOJSON_SRC:-}" ]; then
  out="$(mktemp -d)"
  for f in "" -DPICOJSON_USE_INT64; do
    # shellcheck disable=SC2086
    g++ -w $f -I"$PICOJSON_SRC" "$PICOJSON_SRC/test.cc" "$PICOJSON_SRC/picotest/picotest.c" -o "$out/t" &&
      echo "upstream C++ test.cc ${f:-(double)}: $("$out/t" | grep -c '^ok') ok"
  done
  rm -rf "$out"
fi
log=$(cd "$here/.." && cargo test -q -p picojson --test upstream_test_cc 2>&1)
failed=$(grep -o '"[0-9]* - [^"]*"' <<< "$log" | wc -l)
if grep -q 'test result: ok' <<< "$log"; then failed=0; elif [ "$failed" = 0 ]; then failed=1; fi
echo "original suite (translated) against Rust: pass=$((254 - failed)) fail=$failed"
[ "$failed" = 0 ]
