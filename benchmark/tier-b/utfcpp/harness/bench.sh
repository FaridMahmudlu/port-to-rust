#!/usr/bin/env bash
# Speed: upstream utfcpp (g++ -O2) vs the Rust port's native API (release).
# Usage: UTFCPP_SRC=... harness/bench.sh
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${UTFCPP_SRC:?set UTFCPP_SRC to a utfcpp checkout}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p utf8cpp --example bench)
g++ -std=c++17 -O2 -I"$src/source" "$here/harness/bench.cpp" -o "$out/cc"
python3 "$here/harness/bench_text.py" > "$out/text"
echo "text: $(wc -c < "$out/text") bytes"
"$out/cc" "$out/text" > "$out/c.txt"
"${CARGO_TARGET_DIR:-$here/../target}/release/examples/bench" "$out/text" > "$out/r.txt"
join "$out/c.txt" "$out/r.txt" | awk '{printf "%-16s c++=%10.0f ns  rust=%10.0f ns  speedup=%.2fx\n", $1, $2, $3, $2/$3}'
