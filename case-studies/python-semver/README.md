# Case study: python-semver (Python → Rust via PyO3)

Port of the algorithmic core of [python-semver](https://github.com/python-semver/python-semver)
@ `72734e6` following the `port-to-rust` skill, using the strangler-fig strategy: the Python
`Version` class stays the public shell, its algorithms run in Rust.

| Path | Content |
|------|---------|
| `MIGRATION_PLAN.md`, `MIGRATION_LOG.md` | plan, pitfalls, decisions, evidence, mutation check, performance |
| `rust/crates/semver-core` | safe Rust port (`#![forbid(unsafe_code)]`) with exact Python semantics |
| `rust/crates/semver-native` | PyO3 extension module `semver_native` (abi3, CPython ≥ 3.10) |
| `harness/version.patch` | the only change to upstream: `version.py` calls `semver_native`, original code kept as fallback |
| `harness/build_hybrid.sh` | applies the patch to a clean checkout, builds the wheel, runs the **unchanged** upstream suite |
| `harness/diff_semver.py` | differential test, original vs hybrid (results and exception messages) |
| `harness/gen_nd_table.py` | generates the Unicode `Nd` table from Python's own `unicodedata` |
| `harness/bench.py` | micro-benchmarks |

## Results
- **599/599** upstream tests pass against the hybrid (1 skipped, as upstream).
- **1,000,000** differential operations (4 seeds; parse, compare, match, bumps, next_version,
  sort, Unicode digits, lone surrogates, huge numbers): 0 diffs.
- Mutation check: a "`$` before final newline" bug passes the upstream suite but is caught by the
  differential test (1,045 diffs).
- Performance: `_nat_cmp` 3.5× and `compare` 1.7× faster; `parse` unchanged because the Python
  `__init__` dominates. See `MIGRATION_LOG.md`.

## Reproduce
```bash
git clone https://github.com/python-semver/python-semver /tmp/semver && (cd /tmp/semver && git checkout 72734e6)
python3 -m venv /tmp/venv && . /tmp/venv/bin/activate && pip install pytest pytest-cov maturin
SEMVER_SRC=/tmp/semver WORK=/tmp/semver-work bash harness/build_hybrid.sh
python3 harness/diff_semver.py --original /tmp/semver/src --hybrid /tmp/semver-work/hybrid/src --n 250000 --seed 1
(cd rust && bash ../../../skills/port-to-rust/scripts/verify.sh . --no-miri)
```
