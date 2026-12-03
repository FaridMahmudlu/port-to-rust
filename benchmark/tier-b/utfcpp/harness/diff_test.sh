#!/usr/bin/env bash
# Differential test: one driver, compiled against upstream utfcpp and against the
# shim (Rust). Usage: UTFCPP_SRC=... harness/diff_test.sh N SEED
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${UTFCPP_SRC:?set UTFCPP_SRC to a utfcpp checkout}"
n="${1:-100000}"; seed="${2:-1}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p utf8cpp-ffi)
python3 "$here/harness/make_shim.py" "$src" "$out/shim" > /dev/null
g++ -std=c++17 -O2 -I"$src/source" "$here/harness/diff_driver.cpp" -o "$out/cc"
g++ -std=c++17 -O2 -I"$out/shim" "$here/harness/diff_driver.cpp" \
  "${CARGO_TARGET_DIR:-$here/../target}/release/libutf8cpp_ffi.a" -lpthread -ldl -lm -o "$out/rs"
python3 "$here/harness/gen_cases.py" "$n" "$seed" > "$out/cases.bin"
"$out/cc" "$out/cases.bin" > "$out/c.txt"
"$out/rs" "$out/cases.bin" > "$out/r.txt"
d=$(paste -d'\n' "$out/c.txt" "$out/r.txt" | paste - - | awk -F'\t' '$1 != $2' | wc -l)
if [ "$d" != 0 ] && [ "${SHOW:-0}" = 1 ]; then paste -d'\n' "$out/c.txt" "$out/r.txt" | paste - - | awk -F'\t' '$1 != $2' | head -3 | tr '\t' '\n'; fi
echo "seed=$seed cases=$n diffs=$d"
