# Migration Log: <project name>

Append-only. Newest entries at the bottom of each section.

## Baseline
| Date | Command | Result |
|------|---------|--------|
| YYYY-MM-DD | `pytest -q` | 412 passed, 0 failed |

## Progress
| Date | Module | Phase | Gates (build/clippy/tests/golden/diff) | Notes |
|------|--------|-------|----------------------------------------|-------|
| YYYY-MM-DD | `util/strings` | 5 | ✅/✅/✅/✅/0 diffs | |

## Decisions
| Date | Decision | Reason | Approved by |
|------|----------|--------|-------------|
| | `HashMap` → `IndexMap` in `config` | output order observable | n/a (equivalence) |

## Preserved quirks (bugs replicated on purpose)
| Module | Original behavior | Evidence (test) | User decision |
|--------|-------------------|-----------------|---------------|
| | `parse("")` returns `0` instead of error | golden 017 | keep |

## Approved deviations (behavior intentionally changed)
| Module | Original | Rust | Reason | Approved by / date |
|--------|----------|------|--------|--------------------|

## Normalizers used in differential tests
| Normalizer | Cases | Justification |
|------------|-------|---------------|

## Mutation check (evidence catches real bugs)
| Injected bug | Ported/original tests | Golden | Differential / fuzz |
|--------------|-----------------------|--------|---------------------|

## Performance (same inputs, same machine)
| Operation | Original | Rust | Change |
|-----------|---------:|-----:|-------:|

## Open questions
- [ ] <question> — asked YYYY-MM-DD
