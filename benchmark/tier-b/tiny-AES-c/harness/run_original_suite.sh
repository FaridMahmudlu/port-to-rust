#!/usr/bin/env bash
# Runs tiny-AES-c's own test.c, unmodified, against the Rust port for each key
# size (the upstream Makefile builds one size per run: AES192=1 / AES256=1).
# Usage: TINY_AES_SRC=/path/to/tiny-AES-c harness/run_original_suite.sh
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${TINY_AES_SRC:?set TINY_AES_SRC to a tiny-AES-c checkout}"
# shellcheck source=renames.sh
. "$here/harness/renames.sh"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p tinyaes-ffi)
lib="${CARGO_TARGET_DIR:-$here/../target}/release/libtinyaes_ffi.a"
sha256sum "$src/test.c" "$src/aes.h" | sed "s|$src/||"
passed=0; failed=0
for k in 128 192 256; do
  # aes.c is not compiled: every AES_* call resolves to Rust.
  # shellcheck disable=SC2046
  cc -O1 -Wall $(keyflag $k) $(renames $k) -I"$src" "$src/test.c" "$lib" -lpthread -ldl -lm -o "$out/test_$k"
  if nm "$out/test_$k" | grep -q ' t KeyExpansion'; then echo "C AES code linked in" >&2; exit 1; fi
  log="$("$out/test_$k")" && rc=0 || rc=$?
  p=$(grep -c 'SUCCESS!' <<< "$log" || true); f=$(grep -c 'FAILURE!' <<< "$log" || true)
  # test_encrypt_ecb_verbose prints ciphertext instead of a verdict. For AES-128
  # compare it with the C build. For 192/256 it is undefined behaviour upstream
  # (a 16-byte key array read as 24/32 bytes; ASan: stack-buffer-overflow), so
  # its output depends on stack garbage and is not compared.
  if [ "$k" = 128 ]; then
    cc -O1 -I"$src" "$src/test.c" "$src/aes.c" -o "$out/c_$k"
    if [ "$(sed -n '/ECB encrypt verbose/,$p' <<< "$log")" = "$("$out/c_$k" | sed -n '/ECB encrypt verbose/,$p')" ]; then
      p=$((p + 1)); else f=$((f + 1)); fi
  fi
  echo "AES$k: SUCCESS=$p FAILURE=$f exit=$rc"
  passed=$((passed + p)); failed=$((failed + f))
done
echo "original suite against Rust (3 key sizes): pass=$passed fail=$failed"
[ "$failed" = 0 ]
