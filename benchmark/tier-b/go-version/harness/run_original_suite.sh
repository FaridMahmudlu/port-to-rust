#!/usr/bin/env bash
# Runs go-version's own, unmodified test suite against the Rust port.
# Usage: GO_VERSION_SRC=/path/to/go-version harness/run_original_suite.sh [cargo-workspace]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
ws="${1:-$here/../..}"
src="${GO_VERSION_SRC:?set GO_VERSION_SRC to a go-version checkout at 5ca63ba}"
cargo build -q --release --manifest-path "$ws/Cargo.toml" -p goversion-ffi
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
python3 "$here/make_shim.py" "$src" "$work/shim" "$ws/target/release/libgoversion_ffi.a"
cd "$work/shim"
go test -count=1 -v ./... > "$work/log" 2>&1 && status=0 || status=$?
pass=$(grep -cE '^\s*--- PASS' "$work/log" || true)
fail=$(grep -cE '^\s*--- FAIL' "$work/log" || true)
echo "original suite against Rust: pass=$pass fail=$fail"
grep -E '^\s*--- FAIL' "$work/log" | head -20 || true
exit $status
