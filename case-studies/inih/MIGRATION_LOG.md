# Migration Log: benhoyt/inih → Rust

## Baseline
| Command | Result |
|---------|--------|
| inih `tests/unittest.sh` configurations (16) with gcc | 16/16 match `baseline_*.txt` |

## Progress
| Module | Phase | Gates | Notes |
|--------|-------|-------|-------|
| `ini.c` → `crates/inih` (safe) | 4–5 | ✅ build/clippy/tests | statement-by-statement port of `ini_parse_stream` |
| C ABI → `crates/inih-ffi` | 4–5 | ✅ | strangler-fig layer; all `unsafe` lives here (16 blocks, 16 `SAFETY` comments) |
| Original suite vs Rust | 5 | ✅ **16/16 baselines** | unmodified `unittest*.c` linked against `libinih_ffi.a`, first run |
| Differential fuzzing | 5 | ✅ 0 diffs | 16 configurations × (3,000 + 25,000 records) × 3 APIs = **1.34M parses** |
| Hardening | 6 | ✅ fmt, build, clippy, tests, docs, cargo-audit, cargo-deny | Miri n/a (see Decisions); ASan+UBSan fuzz: 0 errors |
| Performance | 7 | ✅ no regression | see Performance |

## Decisions
| Decision | Reason |
|----------|--------|
| Byte slices (`&[u8]`) for section/name/value | C truncates at byte counts and passes arbitrary bytes; `&str` would change behavior or panic |
| Compile-time macros → runtime `Config` (core) and build-time config (FFI) | the core is testable in one build; the FFI keeps C's compile-time configuration with the same `-D` flags |
| Allocation strategy reproduced only where observable | chunk sizes requested from the reader, effective max line, and custom-allocator calls (`-2` on failure); Rust's own allocation failures abort (documented) |
| `int lineno` wraps | C overflow is UB; Rust must not panic |
| Miri not applicable; ASan+UBSan instead | the core has no `unsafe` (`forbid`); every `unsafe` block in `inih-ffi` calls C (`fgets`, handlers, allocator), which Miri cannot execute. The C harness was built with `-fsanitize=address,undefined` and fuzzed against the Rust library: 225,000 parses, 0 errors |
| `indexing_slicing` lint not enabled | all indices derive from the same slice (`position`, `len`); fuzzing found no panic. The skill template does not enable it either |

## Mutation check (does the evidence catch typical porting mistakes?)
| Injected bug | Original suite | Differential fuzzing |
|--------------|----------------|----------------------|
| `u8::is_ascii_whitespace` instead of C `isspace` (drops `\v`) | **not detected** (16/16 pass) | detected in 16/16 configurations |
| Blank line not treated as a comment | detected (12 of 16 fail) | detected in 16/16 configurations |

The original test suite alone would have accepted a wrong port. This is why the skill requires
differential testing on generated inputs in addition to the existing tests.

## Preserved quirks
| Behavior | Evidence |
|----------|----------|
| Long line: first `max_line - 1` bytes are parsed as a line, rest discarded, error reported only if more data follows | baselines `long_line`, fuzzing |
| `ini_parse_string` stops at the first NUL; `ini_parse_string_length` treats NUL as a line terminator for that line only | fuzzing (`string` vs `length` modes) |
| Section names keep text after `]` ignored; `[a ;b]` is an error (inline comment hides `]`) | fuzzing |

## Performance (8.39 MB document, best of 20, same machine)
| Version | Throughput |
|---------|-----------:|
| C `ini.c` (gcc -O2) | 215 MB/s |
| Rust via the C ABI (`inih-ffi`) | 221–225 MB/s |
| Rust native API | 356–359 MB/s |

All three produce the same event count and checksum. The native API is not a like-for-like
comparison (Rust slices carry their length, so the handler needs no `strlen`), but it shows
there is no regression; the C ABI layer, which copies strings per event, matches C.
