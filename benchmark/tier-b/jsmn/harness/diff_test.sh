#!/usr/bin/env bash
# Differential test: upstream C jsmn vs the Rust port, same process, all four
# build configurations. Usage: JSMN_SRC=... harness/diff_test.sh N SEED
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${JSMN_SRC:?set JSMN_SRC to a jsmn checkout}"
n="${1:-100000}"; seed="${2:-1}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p jsmn-ffi)
objs=()
for v in default strict links strict_links; do
  case $v in
    default) f="";; strict) f="-DJSMN_STRICT=1";;
    links) f="-DJSMN_PARENT_LINKS=1";; strict_links) f="-DJSMN_STRICT=1 -DJSMN_PARENT_LINKS=1";;
  esac
  # shellcheck disable=SC2086
  printf '#include "jsmn.h"\n' | cc -O2 -x c $f -I"$src" -Djsmn_parse=c_parse_$v -Djsmn_init=c_init_$v \
    -c - -o "$out/c_$v.o"
  objs+=("$out/c_$v.o")
done
cc -O2 -Wall -I"$src" "$here/harness/diff_driver.c" "${objs[@]}" \
  "${CARGO_TARGET_DIR:-$here/../target}/release/libjsmn_ffi.a" -lpthread -ldl -lm -o "$out/driver"
python3 "$here/harness/gen_cases.py" "$n" "$seed" > "$out/cases.bin"
"$out/driver" "$out/cases.bin" "$seed" | sed "s/^/seed=$seed /"
