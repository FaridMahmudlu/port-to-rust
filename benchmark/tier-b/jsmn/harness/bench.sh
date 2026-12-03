#!/usr/bin/env bash
# Speed: upstream C jsmn (-O2) vs the Rust port (release), same process.
# Usage: JSMN_SRC=... harness/bench.sh
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
src="${JSMN_SRC:?set JSMN_SRC to a jsmn checkout}"
out="$(mktemp -d)"; trap 'rm -rf "$out"' EXIT
(cd "$here/.." && cargo build -q --release -p jsmn-ffi)
printf '#include "jsmn.h"\n' | cc -O2 -x c -I"$src" -Djsmn_parse=c_parse_default -Djsmn_init=c_init_default -c - -o "$out/a.o"
printf '#include "jsmn.h"\n' | cc -O2 -x c -I"$src" -DJSMN_STRICT=1 -DJSMN_PARENT_LINKS=1 \
  -Djsmn_parse=c_parse_strict_links -Djsmn_init=c_init_strict_links -c - -o "$out/b.o"
cc -O2 -I"$src" "$here/harness/bench.c" "$out/a.o" "$out/b.o" \
  "${CARGO_TARGET_DIR:-$here/../target}/release/libjsmn_ffi.a" -lpthread -ldl -lm -o "$out/bench"
python3 "$here/harness/bench_doc.py" > "$out/doc.json"
echo "document: $(wc -c < "$out/doc.json") bytes"
"$out/bench" "$out/doc.json" 50
