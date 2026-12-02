#!/usr/bin/env bash
# Build the Rust-backed python-semver in a scratch directory and run the ORIGINAL test suite.
#   SEMVER_SRC=/path/to/python-semver-checkout  WORK=/tmp/semver-work  bash build_hybrid.sh
# Needs: git, cargo, a Python venv with pytest, pytest-cov and maturin active.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${SEMVER_SRC:?set SEMVER_SRC to a python-semver checkout}"
WORK="${WORK:-$(mktemp -d)}"
commit=72734e6af3e0b30ce131e5e9147af342d7f9b462

rm -rf "$WORK/hybrid" && mkdir -p "$WORK/hybrid"
git -C "$SEMVER_SRC" archive "$commit" | tar -x -C "$WORK/hybrid"
patch -d "$WORK/hybrid" -p1 < "$here/version.patch"

(cd "$here/../rust/crates/semver-native" && maturin build --release -o "$WORK/wheels")
pip install --force-reinstall --no-deps "$WORK"/wheels/semver_native-*.whl

cd "$WORK/hybrid"
PYTHONPATH=src python -c 'import semver.version as v; assert v._rs is not None, "native backend not loaded"'
# Coverage gating is off: with the backend loaded, the Python fallback lines are not run.
PYTHONPATH=src python -m pytest -q -p no:cacheprovider --no-cov
echo "hybrid tree: $WORK/hybrid"
