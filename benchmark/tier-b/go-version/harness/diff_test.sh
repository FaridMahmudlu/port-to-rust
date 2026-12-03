#!/usr/bin/env bash
# Differential test: original go-version vs Rust port on generated cases.
# Usage: GO_VERSION_SRC=/path/to/go-version harness/diff_test.sh [N] [SEED]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
n="${1:-100000}"; seed="${2:-1}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
cp -r "$here/go-driver" "$work/driver"
cat > "$work/driver/go.mod" <<MOD
module diffdriver
go 1.21
require github.com/hashicorp/go-version v1.7.0
replace github.com/hashicorp/go-version => ${GO_VERSION_SRC:?set GO_VERSION_SRC}
MOD
(cd "$work/driver" && go build -o "$work/go-driver" .)
cargo build -q --release --manifest-path "$here/../../Cargo.toml" -p goversion --example diff_driver
rust="$here/../../target/release/examples/diff_driver"
python3 "$here/gen_cases.py" "$n" "$seed" > "$work/cases.tsv"
"$work/go-driver" < "$work/cases.tsv" > "$work/go.out"
"$rust" < "$work/cases.tsv" > "$work/rust.out"
diffs=$(paste "$work/cases.tsv" "$work/go.out" "$work/rust.out" | awk -F'\t' '{ if ($(NF-1) != $NF) c++ } END { print c+0 }')
echo "cases=$n seed=$seed diffs=$diffs"
if [ "$diffs" != 0 ]; then
  paste -d'|' "$work/cases.tsv" "$work/go.out" "$work/rust.out" | awk -F'|' '$2 != $3' | head -20
  exit 1
fi
