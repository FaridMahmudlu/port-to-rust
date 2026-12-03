#!/usr/bin/env bash
# Differential test: upstream aes.c vs the Rust port, all three key sizes.
# Usage: TINY_AES_SRC=... harness/diff_test.sh N SEED   (N cases per key size)
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${TINY_AES_SRC:?set TINY_AES_SRC to a tiny-AES-c checkout}"
# shellcheck source=renames.sh
. "$here/harness/renames.sh"
n="${1:-100000}"; seed="${2:-1}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p tinyaes-ffi)
objs=()
for k in 128 192 256; do
  # shellcheck disable=SC2046
  cc -O2 -c $(keyflag $k) $(renames $k | sed 's/=AES_/=c_AES_/g') -I"$src" "$src/aes.c" -o "$out/aes_$k.o"
  objs+=("$out/aes_$k.o")
done
cc -O2 -Wall "$here/harness/diff_driver.c" "${objs[@]}" \
  "${CARGO_TARGET_DIR:-$here/../target}/release/libtinyaes_ffi.a" -lpthread -ldl -lm -o "$out/driver"
"$out/driver" "$n" "$seed" | sed "s/^/seed=$seed /"
