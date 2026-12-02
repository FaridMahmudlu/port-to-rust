# Migration Log: python-semver → Rust

## Baseline
| Command | Result |
|---------|--------|
| `PYTHONPATH=src pytest` (original @ `72734e6`) | 599 passed, 1 skipped, 100% coverage |

## Progress
| Module | Phase | Gates (build/clippy/tests/suite/diff) | Notes |
|--------|-------|---------------------------------------|-------|
| `version.py` algorithms → `semver-core` | 4–5 | ✅/✅/✅/599 passed/0 diffs | first build passed the unchanged suite |
| `semver-native` (PyO3) + `harness/version.patch` | 5 | ✅/✅/—/599 passed/0 diffs in 1,000,000 ops | 4 seeds × 250,000 operations |
| workspace | 6 | `verify.sh --no-miri`: fmt, build, clippy, tests, docs, audit, deny ✅ | no `unsafe` blocks; Miri not needed |
| same | 7 | benchmarks: see Performance | boundary granularity limits the gain |

## Decisions
| Decision | Reason |
|----------|--------|
| Keep the Python `Version` class as the shell | its contract is Python-level (`SupportsInt` coercion, `TypeError`s, `NotImplemented`, warnings, subclass hooks); re-implementing it in Rust adds risk without a measured need |
| Pass digits as strings, never as `u64` | Python ints are unbounded (`"9"*40` must increment exactly) |
| `Nd` table generated from the running Python's `unicodedata` | a Rust Unicode crate may ship a different Unicode version (Python 3.13 = 15.1.0); same table ⇒ same answers |
| Lone surrogates fall back to Python | Rust strings are UTF-8 only; PyO3's `UnicodeEncodeError` is caught in the shell |
| Rust path only for the base class's patterns and `_nat_cmp` | preserves subclass overrides |
| Coverage gate off for the hybrid suite run | with the backend loaded, the fallback lines are not executed by the suite; they are exercised by the differential test's surrogate inputs and by the original run |
| `fast_semver_rs_backend` hook untouched, package not installed | unknown third-party package (supply-chain risk) |

## Mutation check (does the evidence catch real bugs?)
| Injected bug in `semver-core` | Original pytest suite | Differential (100,000 ops) |
|-------------------------------|-----------------------|----------------------------|
| M1: ignore Python's "`$` matches before a final `\n`" | **599 passed (missed)** | 1,045 diffs |
| M2: ASCII-only `isdecimal` | 5 failed | 443 diffs |

M1 is the same lesson as the inih `\v` case: a 100%-coverage suite does not pin down every
semantic, the differential harness does.

## Performance (CPython 3.13, best of 5, 1000-item batches)
| Operation | Original | Hybrid | Change |
|-----------|---------:|-------:|-------:|
| `_nat_cmp` (single call) | 1206 ns | 340 ns | 3.5× faster |
| `compare` (prerelease differs) | 1.80 ms | 1.03 ms | 1.7× faster |
| `bump_build` | 3.61 ms | 2.88 ms | 1.25× faster |
| `bump_prerelease` | 2.79 ms | 2.57 ms | ~8% faster |
| `sort` 1000 versions | 6.81 ms | 6.94 ms | same (noise) |
| `parse` | 3.76 ms | 3.78 ms | same |
| `match(">=1.2.3")` | 4.05 ms | 4.32 ms | ~6% slower |

Honest reading: where an algorithm dominates the call (`_nat_cmp`, `compare`), Rust wins
clearly. `parse` does not improve because 57% of its time is `Version.__init__` (Python), and
the regex step it replaced (~780 ns) became ~640 ns in Rust (`regex` captures + PyO3 tuple).
`match` gets slightly slower: one extra FFI call for a 2-character split. The next step, if
speed is the goal, is moving the boundary outward (a `#[pyclass]` for `Version` including
`__init__` and `parse`), with the same suite and differential harness as the gate.
