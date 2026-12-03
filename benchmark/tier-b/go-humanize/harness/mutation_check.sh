#!/usr/bin/env bash
# Mutation check: inject a plausible porting bug into a copy of the Rust code and
# see which safety net catches it: the original test suite, the differential test, or neither.
# Usage: GO_HUMANIZE_SRC=... harness/mutation_check.sh
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
cp -r "$here/../../Cargo.toml" "$work/"
mkdir -p "$work/go-humanize"; cp -r "$here/../rust" "$here/../rust-ffi" "$here" "$work/go-humanize/"
rm -rf "$work/go-humanize/rust/target"
sed -i 's/members = .*/members = ["go-humanize\/rust", "go-humanize\/rust-ffi"]/' "$work/Cargo.toml"
# The mutant: shortest float formatting without Go's tie rule (plain Rust `{}`),
# the most natural way to write strconv.FormatFloat(f, 'f', -1, 64) in Rust.
python3 - "$work/go-humanize/rust/src/gostrconv.rs" <<'PY'
import sys
p = sys.argv[1]; s = open(p).read()
s = s.replace("        shortest_f(f)\n", "        format!(\"{f}\")\n")
open(p, "w").write(s)
PY
export CARGO_TARGET_DIR="$work/target"
echo "== mutant: FormatFloat(f, 'f', -1) without Go's tie-to-even rule"
bash "$work/go-humanize/harness/run_original_suite.sh" "$work" | head -3
seeds_caught=0
for seed in 1 2 3; do
  out=$(bash "$work/go-humanize/harness/diff_test.sh" 200000 "$seed" 2>&1 | grep -o 'diffs=[0-9]*')
  echo "differential seed=$seed: $out"
done
