# Migration Plan: <project name> → Rust

> Status: DRAFT — awaiting user approval (do not start Phase 4 before approval)

## 1. Summary
- **Source language(s):** <e.g. Python 3.11 (12k LOC), C (2k LOC)>
- **Target:** Rust <edition>, toolchain <version>, MSRV <version>
- **Strategy:** <big-bang | incremental strangler fig via PyO3 / napi-rs / C ABI / UniFFI>
- **Scope:** <what is ported; what explicitly stays (e.g. React Native UI)>
- **Out of scope:** <new features, refactors, perf work beyond equivalence>

## 2. Public surface to preserve
| Kind | Item | Notes |
|------|------|-------|
| CLI | `tool convert <in> <out> [--fast]` | exit codes 0/1/2; stderr messages |
| API | `parse(s: str) -> Doc` | raises `ValueError("...")` |
| File format | `*.cfg` reader/writer | key order preserved |
| Env vars | `TOOL_HOME` | |

## 3. Baseline (Phase 1)
- Existing tests: <N passing / M total> (command: `<cmd>`)
- Coverage: <x%> (tool: <tool>)
- Characterization/golden cases added: <N> in `tests/golden/`
- Flaky/excluded tests: <list or none>

## 4. Module mapping (in porting order, leaves first)
| # | Original | Rust location | Types / ownership | Errors | Concurrency | Crates | Risks (pitfalls §) | Golden cases |
|---|----------|---------------|-------------------|--------|-------------|--------|--------------------|--------------|
| 1 | `src/util/strings.py` | `core::util::strings` | `&str` in, `String` out | `StringsError` | none | — | §3 code-point slicing | 001–014 |
| 2 | ... | | | | | | | |

## 5. Dependency replacements
| Original dependency | Replacement crate | Behavior differences to test | License |
|---------------------|-------------------|------------------------------|---------|
| `requests` | `reqwest` (blocking) | redirects, default headers, timeouts | MIT/Apache-2.0 |

## 6. Key design decisions
- <e.g. Python `int` → `i64` for IDs (max observed 2^40); `BigInt` for `factorial()`>
- <e.g. dict outputs → `IndexMap` to keep insertion order>
- <e.g. single-threaded tokio runtime to keep event ordering>

## 7. Risks and open questions (need user input)
1. <e.g. Original crashes on empty input (IndexError). Replicate (exit 1 + message) or define?>
2. <...>

## 8. Verification plan
- Golden suite + `diff_test.py` per module (gate: 0 diffs)
- Property tests for: <functions>
- Fuzz targets for: <parsers>
- Miri: <yes/no — unsafe expected in: ...>
- Platforms: <linux/macos/windows/android/ios>

## 9. Milestones
| Milestone | Modules | Gate |
|-----------|---------|------|
| M1 | 1–3 | gates green, 0 diffs |
| M2 | ... | |
| Final | all | full suite, benchmarks, report |

---

## Final Report (fill in at Phase 7)
- Modules ported: <n/n>
- Tests: <ported unit tests> passing; <golden cases> passing; differential diffs: 0
- Property tests: <count>, cases per run: <n>; fuzzing: <targets × time>
- Unsafe inventory: <count, locations, justification>
- Preserved quirks: <see MIGRATION_LOG.md>
- Approved deviations: <list with approval reference>
- Performance (median, same machine): <original vs Rust per benchmark>
- Binary/artifact size: <before / after>
- Remaining work / recommendations: <...>
