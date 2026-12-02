# Migration Plan: python-semver → Rust

> Status: APPROVED (case study; the user approved running this end-to-end)

## 1. Summary
- **Source:** [python-semver/python-semver](https://github.com/python-semver/python-semver) @ `72734e6`
  (3.2.0 line): pure-Python package, `Version` class in `src/semver/version.py` (~900 LOC),
  599 pytest tests + doctests, 100% coverage.
- **Target:** Rust 2024 workspace: `semver-core` (pure Rust, `#![forbid(unsafe_code)]`) +
  `semver-native` (PyO3 extension module, abi3 for CPython ≥ 3.10).
- **Strategy:** incremental / strangler fig. The Python `Version` class stays the public shell
  (its type checks, `int()` coercion, warnings, operator dispatch and subclassing hooks are
  Python-level behavior). Its algorithms move to Rust behind `semver_native`. The shell keeps
  the original code as the fallback, so the package still works without the extension.
- **Out of scope:** `semver.cli`, `_deprecated.py` (thin wrappers over `Version`, unchanged),
  docs. The upstream file already imports an optional third-party backend
  (`fast_semver_rs_backend`); it was **not installed** (unknown package, supply-chain risk) and
  the hook is left untouched.

## 2. Surface moved to Rust
| Python (`Version.…`) | Rust (`semver_core::…`) | Exposed as |
|----------------------|-------------------------|------------|
| `_REGEX.match` / `_REGEX_OPTIONAL_MINOR_AND_PATCH.match` in `parse` | `parse_parts(&str, bool)` | `semver_native.parse_parts` |
| `_validate_identifiers` with `_PRERELEASE_IDENTIFIER` / `_BUILD_IDENTIFIER` | `identifiers_valid(&str, IdentifierKind)` | `prerelease_identifiers_valid`, `build_identifiers_valid` |
| `_prerelease_key`, `_nat_cmp` | `prerelease_key`, `nat_cmp` | `nat_cmp` |
| prerelease part of `compare` | `compare_prerelease` | `compare_prerelease` |
| `_increment_prerelease` | `increment_prerelease` | same name |
| `_increment_string` | `increment_string` | same name |
| `re.fullmatch(f"{token}(\d+)", …)` in `next_version` | `token_number` | same name |
| operator split in `match` | `split_match_expr` → `MatchOp` | `split_match_expr` |

The shell uses Rust only when the original would run *the base class's* code: a subclass that
overrides `_REGEX`, `_PRERELEASE_IDENTIFIER`, `_BUILD_IDENTIFIER` or `_nat_cmp` keeps the
Python path, exactly as before.

## 3. Baseline
- `PYTHONPATH=src pytest`: 599 passed, 1 skipped; coverage 100%.

## 4. Risks (from semantic-pitfalls.md and lang/python.md)
| Pitfall | Where | Faithful Rust |
|---------|-------|---------------|
| Python `\d` and `str.isdecimal()` are Unicode `Nd` (e.g. `"١٢"`), not ASCII | `_LAST_NUMBER`, `_LAST_PRERELEASE`, `_prerelease_key`, `next_version` | `Nd` table generated from the **same** Python's `unicodedata` (`harness/gen_nd_table.py`); `UNIDATA_VERSION` exported |
| Patterns compiled with `re.ASCII` are ASCII-only | `_REGEX`, identifier patterns | `regex` crate with Unicode features off, `[0-9]` |
| `$` also matches before a final `\n`; `.` excludes `\n` | `_LAST_PRERELEASE` (`re.search`) | strip one trailing `\n`, reject bodies containing `\n` |
| `int()` is unbounded | digits → `str(int(x) + 1)` | decimal-string increment, no fixed-width integers |
| `str` length/slicing is in code points | `_increment_string` slice arithmetic, `match_expr[:2]` | operate on `char`s, not bytes |
| `str` ordering is by code point | `_prerelease_key` tuples | UTF-8 byte order = code point order |
| Python `str` may hold lone surrogates; Rust `&str` cannot | every string argument | PyO3 raises `UnicodeEncodeError`; the shell catches it and runs the original Python code |
| Truthiness: `None` and `""` are both falsy | `compare` | `compare_prerelease` treats both as "no prerelease" |

## 5. Verification
1. Unchanged upstream pytest suite against the hybrid (Phase 5 gate).
2. Differential: same seeded random operations in the original and the hybrid interpreter,
   results and exception messages compared (`harness/diff_semver.py`).
3. Mutation check: inject known-plausible bugs and confirm the harness catches them.
4. `verify.sh` on the Rust workspace; benchmarks with `harness/bench.py`.
