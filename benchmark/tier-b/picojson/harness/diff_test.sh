#!/usr/bin/env bash
# Differential test: upstream picojson.h vs the Rust port, double and INT64
# builds. Usage: PICOJSON_SRC=... harness/diff_test.sh N SEED
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${PICOJSON_SRC:?set PICOJSON_SRC to a picojson checkout}"
n="${1:-100000}"; seed="${2:-1}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p picojson --example diff_driver)
rs="${CARGO_TARGET_DIR:-$here/../target}/release/examples/diff_driver"
g++ -O2 -std=c++17 -I"$src" "$here/harness/diff_driver.cc" -o "$out/cc"
g++ -O2 -std=c++17 -DPICOJSON_USE_INT64 -I"$src" "$here/harness/diff_driver.cc" -o "$out/cc64"
python3 "$here/harness/gen_cases.py" "$n" "$seed" > "$out/cases.bin"
total=0
for mode in double int64; do
  if [ $mode = int64 ]; then "$out/cc64" "$out/cases.bin" > "$out/c.txt"; else "$out/cc" "$out/cases.bin" > "$out/c.txt"; fi
  "$rs" "$out/cases.bin" $mode > "$out/r.txt"
  d=$(paste -d'\n' "$out/c.txt" "$out/r.txt" | paste - - | awk -F'\t' '$1 != $2' | wc -l)
  if [ "$d" != 0 ] && [ "${SHOW:-0}" = 1 ]; then
    paste -d'\n' "$out/c.txt" "$out/r.txt" | paste - - | awk -F'\t' '$1 != $2' | head -3
  fi
  total=$((total + d))
done
echo "seed=$seed cases=$n builds=2 diffs=$total"
