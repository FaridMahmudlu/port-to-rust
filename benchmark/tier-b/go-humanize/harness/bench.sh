#!/usr/bin/env bash
# Go original vs Rust port, same inputs, same machine. Prints name, Go ns/op, Rust ns/op, ratio.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
cp -r "$here/go-bench" "$work/b"
printf 'module bench\ngo 1.21\nrequire github.com/dustin/go-humanize v1.0.1\nreplace github.com/dustin/go-humanize => %s\n' "${GO_HUMANIZE_SRC:?}" > "$work/b/go.mod"
(cd "$work/b" && go build -o "$work/go-bench" .)
cargo build -q --release --manifest-path "$here/../../Cargo.toml" -p humanize --example bench
"$work/go-bench" > "$work/go.txt"
"$here/../../target/release/examples/bench" > "$work/rust.txt"
join "$work/go.txt" "$work/rust.txt" | awk '{ printf "%-12s go=%6.1f ns  rust=%6.1f ns  speedup=%.2fx\n", $1, $2, $3, $2/$3 }'
