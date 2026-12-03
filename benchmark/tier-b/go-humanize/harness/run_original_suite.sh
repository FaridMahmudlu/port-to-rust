#!/usr/bin/env bash
# Runs go-humanize's own, unmodified test suite against the Rust port.
# Usage: GO_HUMANIZE_SRC=/path/to/go-humanize harness/run_original_suite.sh [cargo-workspace]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
ws="${1:-$here/../..}"
src="${GO_HUMANIZE_SRC:?set GO_HUMANIZE_SRC to a go-humanize checkout at 056ccdc}"
cargo build -q --release --manifest-path "$ws/Cargo.toml" -p humanize-ffi
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
python3 "$here/make_shim.py" "$src" "$work/shim" "$ws/target/release/libhumanize_ffi.a"
cd "$work/shim"
go test -count=1 -v ./... > "$work/log" 2>&1 && status=0 || status=$?
pass=$(grep -cE '^\s*--- PASS' "$work/log" || true)
fail=$(grep -cE '^\s*--- FAIL' "$work/log" || true)
echo "original suite against Rust: pass=$pass fail=$fail"
grep -E '^\s*--- FAIL' "$work/log" | head -20 || true
exit $status
