# Migration Plan: vercel/ms → Rust

> Status: APPROVED (case study; the user approved running this end-to-end)

## 1. Summary
- **Source:** [vercel/ms](https://github.com/vercel/ms) @ `4ff48ce` — TypeScript, 184 LOC (`src/index.ts`), 167 Jest tests, 100% coverage.
- **Target:** Rust 2024 crate `ms` (library) + `ms-oracle` binary for differential testing.
- **Strategy:** big-bang (single 184-LOC module).
- **Scope:** `ms`, `parse`, `parseStrict`, `format` and their observable behavior.
- **Out of scope:** the TS template-literal type `StringValue` (compile-time only; no runtime behavior).

## 2. Public surface to preserve
| Item | Behavior |
|------|----------|
| `parse(str)` | number of ms; `NaN` when not matched; throws when length is 0 or > 100 UTF-16 units |
| `parseStrict(str)` | same as `parse` |
| `format(ms, {long})` | short (`"2h"`) / long (`"2 hours"`) string; throws for non-finite |
| `ms(value, options)` | string → `parse`, number → `format` |
| Error messages | exact text, including `JSON.stringify(value)` |

## 3. Baseline
- `jest --env node`: 167/167 passed.
- Golden cases: 6 case directories, 11,400+ requests (`harness/gen_cases.py`), expectations recorded from the original via `harness/oracle.mjs`.

## 4. Module mapping
| Original | Rust | Decisions |
|----------|------|-----------|
| `src/index.ts` | `rust/src/lib.rs` | `number` → `f64`; overloads → `Value` / `Output` enums; thrown errors → `Error` enum with identical `Display`; `options?: {long?}` → `Option<Options>` |

## 5. Risks (from semantic-pitfalls.md)
| Pitfall | Where | Faithful Rust |
|---------|-------|---------------|
| §3 UTF-16 length | `str.length > 100` | `encode_utf16().count()` |
| §9 regex `\d` without `u` flag = ASCII | value group | `[0-9]` |
| §9 `/i` without `u` flag: no non-ASCII case folding (`ſ` ≠ `s`, `K` ≠ `k`) | unit group | `(?i-u)` ASCII-only case-insensitivity |
| §2 `Math.round` (ties toward +∞) | format | `js_round` helper |
| §2 JS `Number#toString` (exponent at ≥1e21 / <1e-6) | format, oracle output | `js_number_to_string` helper |
| §12 `JSON.stringify(string)` escaping | error messages | `js_json_quote` helper |
| §1 `-0` | `parse("-0")` | keep `-0.0` (prints `"0"` like JS) |

## 6. Dependencies
| Original | Rust | Notes |
|----------|------|-------|
| RegExp | `regex` | linear-time engine; same leftmost-first capture semantics for this pattern |
| — | `serde_json` (oracle binary only) | reads test requests |
