#!/usr/bin/env bash
# Speed: upstream aes.c (-O2) vs the Rust port (release), same process.
# Usage: TINY_AES_SRC=... harness/bench.sh
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${TINY_AES_SRC:?set TINY_AES_SRC to a tiny-AES-c checkout}"
# shellcheck source=renames.sh
. "$here/harness/renames.sh"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p tinyaes-ffi)
for k in 128 256; do
  # shellcheck disable=SC2046
  cc -O2 -c $(keyflag $k) $(renames $k | sed 's/=AES_/=c_AES_/g') -I"$src" "$src/aes.c" -o "$out/aes_$k.o"
done
cc -O2 "$here/harness/bench.c" "$out"/aes_*.o \
  "${CARGO_TARGET_DIR:-$here/../target}/release/libtinyaes_ffi.a" -lpthread -ldl -lm -o "$out/bench"
"$out/bench"
