#!/usr/bin/env bash
# Mutation check: apply each mutant from mutants.py to a copy of the port and
# report whether the original test suite and the differential test catch it.
# Usage: MARKUPSAFE_SRC=... harness/mutation_check.sh
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
proj="$(basename "$(dirname "$here")")"
n=$(python3 -c "import sys; sys.path.insert(0, '$here'); from mutants import MUTANTS; print(len(MUTANTS))")
for i in $(seq 0 $((n - 1))); do
  work="$(mktemp -d)"
  cp -r "$here/../.." "$work/ws" 2>/dev/null; rm -rf "$work/ws/target"
  name=$(python3 - "$here" "$i" "$work/ws/$proj" <<'PY'
import sys
sys.path.insert(0, sys.argv[1])
from mutants import MUTANTS
name, f, old, new = MUTANTS[int(sys.argv[2])]
p = f"{sys.argv[3]}/{f}"; s = open(p).read()
assert old in s, f"mutant anchor not found: {name}"
open(p, "w").write(s.replace(old, new, 1))
print(name)
PY
)
  export CARGO_TARGET_DIR="$work/ws/target"
  suite=$(bash "$work/ws/$proj/harness/run_original_suite.sh" "$work/ws" 2>&1 | grep -o 'pass=[0-9]* fail=[0-9]*')
  diffs=""
  for seed in 1 2; do
    out=$(bash "$work/ws/$proj/harness/diff_test.sh" 100000 "$seed" 2>&1)
    d=$(grep -o 'diffs=[0-9]*' <<< "$out")
    if [ -z "$d" ]; then
      d="crashed($(grep -m1 -o 'panicked at.*\|does not correctly implement a total order' <<< "$out" | tail -1))"
    fi
    diffs+="$d "
  done
  echo "mutant: $name | original suite: $suite | differential: $diffs"
  rm -rf "$work"
done
