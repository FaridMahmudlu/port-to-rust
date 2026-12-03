#!/usr/bin/env bash
# Runs utfcpp's own tests, unmodified, against the strangler shim: upstream
# headers whose checked-API bodies call the Rust port (harness/make_shim.py).
# The unchecked API is not ported; its test cases still run (against C++) and
# are reported separately.
# Usage: UTFCPP_SRC=/path/to/utfcpp harness/run_original_suite.sh
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${UTFCPP_SRC:?set UTFCPP_SRC to a utfcpp checkout}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p utf8cpp-ffi)
lib="${CARGO_TARGET_DIR:-$here/../target}/release/libutf8cpp_ffi.a"
python3 "$here/harness/make_shim.py" "$src" "$out/shim"
(cd "$src/tests" && sha256sum ./*.cpp ./*.h | sed 's|\./|tests/|')
for t in negative:11 apitests:11 test_cpp11:11 test_cpp17:17 test_cpp20:20; do
  name=${t%%:*}; std=${t##*:}
  f="$src/tests/$name.cpp"
  g++ -std=c++$std -O1 -w -I"$out/shim" "$f" "$lib" -lpthread -ldl -lm -o "$out/$name"
  "$out/$name" > "$out/$name.log" || true
done
cat "$out"/*.log > "$out/all.log"
rs_ok=$(grep '\[       OK \]' "$out/all.log" | grep -vc 'UnCheck' || true)
rs_fail=$(grep '\[  FAILED  \]' "$out/all.log" | grep -vc 'UnCheck' || true)
cc_ok=$(grep '\[       OK \]' "$out/all.log" | grep -c 'UnCheck' || true)
grep '\[  FAILED  \]' "$out/all.log" || true
echo "unchecked API (not ported, runs against C++): $cc_ok test cases ok"
echo "original suite against Rust (checked API, test cases): pass=$rs_ok fail=$rs_fail"
[ "$rs_fail" = 0 ]
