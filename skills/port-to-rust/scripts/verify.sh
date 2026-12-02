#!/usr/bin/env bash
# Run every Rust quality gate for a ported workspace.
#
# Usage: bash verify.sh [workspace-root] [--strict] [--no-miri] [--no-audit]
#                       [--miri-exclude CRATE]...
#   --strict        treat missing optional tools (miri, cargo-audit, cargo-deny) as failures
#   --no-miri       skip Miri even if unsafe code exists
#   --miri-exclude  skip one crate under Miri (repeatable), e.g. an FFI crate whose tests
#                   call foreign code Miri cannot run; cover it with ASan/UBSan instead
#   --no-audit      skip cargo-audit and cargo-deny (e.g. offline)
#
# Exit status: 0 when all executed gates pass, 1 otherwise.
set -uo pipefail

ROOT="."
STRICT=0
MIRI=1
AUDIT=1
MIRI_EXCLUDE=()
while [ "$#" -gt 0 ]; do
  case "$1" in
    --strict) STRICT=1 ;;
    --no-miri) MIRI=0 ;;
    --no-audit) AUDIT=0 ;;
    --miri-exclude)
      [ "$#" -ge 2 ] || { echo "error: --miri-exclude needs a crate name" >&2; exit 1; }
      MIRI_EXCLUDE+=(--exclude "$2"); shift ;;
    -h|--help) sed -n '2,12p' "$0"; exit 0 ;;
    *) ROOT="$1" ;;
  esac
  shift
done

cd "$ROOT" || { echo "error: cannot cd to $ROOT" >&2; exit 1; }
if [ ! -f Cargo.toml ]; then
  echo "error: no Cargo.toml in $(pwd)" >&2
  exit 1
fi

PASS=()
FAIL=()
SKIP=()

gate() {
  local name="$1"; shift
  echo
  echo "==> $name"
  echo "    \$ $*"
  if "$@"; then
    PASS+=("$name")
  else
    FAIL+=("$name")
  fi
}

skip() {
  local name="$1" reason="$2"
  echo
  echo "==> $name: SKIPPED ($reason)"
  if [ "$STRICT" -eq 1 ]; then FAIL+=("$name (missing: $reason)"); else SKIP+=("$name ($reason)"); fi
}

have_cargo_sub() { cargo "$1" --version >/dev/null 2>&1 || cargo "$1" --help >/dev/null 2>&1; }

gate "format"  cargo fmt --all -- --check
gate "build"   env RUSTFLAGS="${RUSTFLAGS:-} -D warnings" cargo build --workspace --all-targets --all-features
gate "clippy"  cargo clippy --workspace --all-targets --all-features -- -D warnings
gate "tests"   cargo test --workspace --all-features
gate "docs"    env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features

# Informational: pedantic lints (reported, never fail the run)
echo
echo "==> clippy pedantic (informational)"
cargo clippy --workspace --all-targets --all-features -- -W clippy::pedantic 2>&1 \
  | grep -E '^(warning|error)' | sort | uniq -c | sort -rn | head -20 || true

# Source scan
echo
echo "==> source scan (non-test code)"
RS_FILES=$(find . -path ./target -prune -o -name '*.rs' -print | grep -Ev '/(tests|benches|examples|fuzz)/' || true)
count() { [ -z "$RS_FILES" ] && echo 0 && return; echo "$RS_FILES" | xargs grep -E -c "$1" 2>/dev/null | awk -F: '{s+=$NF} END {print s+0}'; }
UNSAFE=$(count '\bunsafe\b')
UNSAFE_BLOCKS=$(count '\bunsafe[[:space:]]*\{|\bunsafe[[:space:]]+impl\b')
SAFETY=$(count '// SAFETY:')
UNWRAP=$(count '\.unwrap\(\)')
EXPECT=$(count '\.expect\(')
PANIC=$(count '\bpanic!\(')
TODO=$(count '\b(todo|unimplemented)!\(')
printf '    unsafe: %s (blocks/impls: %s)   SAFETY comments: %s   unwrap(): %s   expect(): %s   panic!: %s   todo!/unimplemented!: %s\n' \
  "$UNSAFE" "$UNSAFE_BLOCKS" "$SAFETY" "$UNWRAP" "$EXPECT" "$PANIC" "$TODO"
echo "    (counts include #[cfg(test)] modules inside src; review each hit)"
if [ "$TODO" -gt 0 ]; then FAIL+=("todo!/unimplemented! present ($TODO)"); fi
if [ "$UNSAFE_BLOCKS" -gt "$SAFETY" ]; then
  echo "    WARNING: fewer '// SAFETY:' comments than unsafe blocks/impls"
  FAIL+=("unsafe block without SAFETY comment (blocks=$UNSAFE_BLOCKS, SAFETY=$SAFETY)")
fi

# Miri (only meaningful when unsafe exists)
if [ "$MIRI" -eq 1 ] && [ "$UNSAFE" -gt 0 ]; then
  if cargo +nightly miri --version >/dev/null 2>&1; then
    gate "miri" cargo +nightly miri test --workspace ${MIRI_EXCLUDE[@]+"${MIRI_EXCLUDE[@]}"}
  else
    skip "miri" "rustup +nightly component add miri"
  fi
fi

if [ "$AUDIT" -eq 1 ]; then
  if have_cargo_sub audit; then gate "cargo-audit" cargo audit; else skip "cargo-audit" "cargo install cargo-audit"; fi
  if have_cargo_sub deny; then
    if [ -f deny.toml ]; then gate "cargo-deny" cargo deny check; else skip "cargo-deny" "no deny.toml (copy templates/deny.toml)"; fi
  else
    skip "cargo-deny" "cargo install cargo-deny"
  fi
fi

echo
echo "================ summary ================"
for g in "${PASS[@]+"${PASS[@]}"}"; do echo "PASS  $g"; done
for g in "${SKIP[@]+"${SKIP[@]}"}"; do echo "SKIP  $g"; done
for g in "${FAIL[@]+"${FAIL[@]}"}"; do echo "FAIL  $g"; done
if [ "${#FAIL[@]}" -gt 0 ]; then
  echo "RESULT: FAILED (${#FAIL[@]} gate(s))"
  exit 1
fi
echo "RESULT: OK"
exit 0
