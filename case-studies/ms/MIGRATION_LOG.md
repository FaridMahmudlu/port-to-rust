# Migration Log: vercel/ms → Rust

## Baseline
| Command | Result |
|---------|--------|
| `jest --env node` (original @ `4ff48ce`) | 167/167 passed, 100% coverage |
| `diff_test.py --record` with `harness/oracle.mjs` | 6 case dirs, 11,400+ requests recorded |

## Progress
| Module | Phase | Gates (build/clippy/tests/golden/diff) | Notes |
|--------|-------|----------------------------------------|-------|
| `src/index.ts` → `rust/src/lib.rs` | 4–5 | ✅/✅/✅ 144 ported tests/✅/1 diff → 0 | diff fixed: float shortest-digit tie (see Decisions) |
| same | 6 | `verify.sh`: fmt, build, clippy, tests, docs ✅; unsafe 0 | cargo-audit/deny: run separately |
| same | 7 | perf regression found and fixed, re-proven: 0 diffs | see Performance |

## Decisions
| Decision | Reason |
|----------|--------|
| `[0-9]` instead of `\d`; ASCII-only case folding | JS regex without `u` flag: `\d` ASCII, `/i` does not fold `ſ`→`s` or `K`→`k`. Rust `regex` defaults are Unicode-aware |
| Length check via `encode_utf16().count()` | JS `str.length` counts UTF-16 units (`"😀".length == 2`) |
| `js_round` helper | `Math.round` rounds half toward +∞ (`-2.5` → `-2`); Rust `round` rounds half away from zero |
| `js_number_to_string` helper | `String(n)`: exponent form at ≥1e21 and <1e-6, `-0` prints `0` |
| **Shortest-digit ties broken to even** | Found by differential testing: `-252687581194786.125` prints `…786.12` in JS (and Python), but Rust `{}`/`{:?}`/`{:e}` print `…786.13`. Fixed by re-rendering with `{:.(k-1)e}` (half-even on the exact value) and checking round-trip |
| `js_json_quote` helper | error messages embed `JSON.stringify(value)` |
| Overloads → `Value`/`Output` enums | `ms(string)` / `ms(number)` |
| Hand-written recognizer instead of `regex` (Phase 7) | regex captures cost ~200 ns/op. The faithful regex is kept as the test reference; a property test (40,000 cases) proves both agree, and the full golden + stress suites still give 0 diffs |

## Preserved quirks
| Behavior | Evidence |
|----------|----------|
| Error says "length between 1 and 99" but 100 is accepted | golden `002-parse-edge` (`"1" * 100`) |
| `parse` returns `NaN` (no error) for unrecognized input | golden `002`, `003` |
| `parse("-0")` returns `-0` | golden `002` (prints `0`, as `String(-0)`) |

## Not ported (type system)
23 Jest assertions pass ill-typed arguments (`undefined`, `null`, `[]`, `{}`, numbers to `parse`, strings to `format`). They are rejected at compile time in Rust, so there is no runtime behavior to port. Listed at the bottom of `rust/tests/ported_jest.rs`.

## Evidence summary
- 144/144 ported Jest tests (285 assertions), generated mechanically by `harness/port_jest_tests.py`.
- Golden/differential: 6 case dirs, 11,400+ requests: 0 diffs.
- Stress differential (not committed, regenerable): 251,574 requests (random IEEE-754 bit patterns for `format`, random strings for `parse`): 0 diffs.
- Property tests: hand-written recognizer ≡ original regex on 40,000 generated strings.

## Performance (1M ops, same inputs, same machine, 3 runs)
| Version | parse ns/op | format ns/op |
|---------|------------:|-------------:|
| Original (Node 22, V8 JIT) | 131–163 | 19–31 |
| Rust, first faithful port (regex + `format!`) | 254–274 | 256–267 |
| Rust, after Phase 7 optimization | 42–45 | 32–34 |

Honest reading: the faithful port was *slower* than V8. After optimizing (no regex, no
intermediate allocations, integer fast path) `parse` is ~3× faster and `format` is on
par with V8's highly optimized number-to-string path. Checksums of both benchmarks are
identical.
