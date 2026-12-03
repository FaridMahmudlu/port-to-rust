#!/usr/bin/env bash
# Speed: upstream picojson (g++ -O2) vs the Rust port (release) on a 158 KB document.
# Usage: PICOJSON_SRC=... harness/bench.sh
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${PICOJSON_SRC:?set PICOJSON_SRC to a picojson checkout}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p picojson --example bench)
g++ -O2 -std=c++17 -I"$src" "$here/harness/bench.cc" -o "$out/cc"
python3 "$here/harness/bench_doc.py" > "$out/doc.json"
"$out/cc" "$out/doc.json" > "$out/c.txt"
"${CARGO_TARGET_DIR:-$here/../target}/release/examples/bench" "$out/doc.json" > "$out/r.txt"
join "$out/c.txt" "$out/r.txt" | awk '{printf "%-10s c++=%9.0f ns  rust=%9.0f ns  speedup=%.2fx\n", $1, $2, $3, $2/$3}'
