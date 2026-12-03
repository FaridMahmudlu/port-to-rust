# Semantic Pitfalls

Differences that silently change behavior during a port. Check every item that applies
to the source language before declaring a module equivalent.

## Contents
1. Integers
2. Floating point
3. Strings and text
4. Collections and ordering
5. Errors and control flow
6. Null / absent values
7. Time, dates, locale
8. Randomness and hashing
9. Regular expressions
10. I/O, paths, processes
11. Concurrency and memory model
12. Serialization (JSON etc.)
13. Evaluation order and side effects

---

## 1. Integers

| Source | Behavior | Rust faithful equivalent |
|-------|----------|-------------------------|
| C/C++ signed overflow | Undefined behavior | Determine observed behavior; usually `wrapping_*` on target. Ask user |
| C/C++ unsigned overflow | Wraps modulo 2^N | `wrapping_add` etc., or `std::num::Wrapping<T>` |
| Rust default | Panics in debug, wraps in release | Never rely on it: use explicit `wrapping_`/`checked_`/`saturating_` |
| Python `int` | Arbitrary precision | `i64` only if range is proven; else `num-bigint::BigInt` |
| JS `number` | IEEE-754 `f64`; integers exact only to 2^53 | `f64`, or `i64` if all values are proven integral and < 2^53 |
| JS bitwise ops | Operands converted to **i32** | `(x as i64 as i32)` semantics; `>>>` → cast to `u32` |
| JS `BigInt` | Arbitrary precision | `num-bigint` |
| Go / Java integer overflow | Wraps silently (defined) | `wrapping_*` or `Wrapping<T>` |

Division and remainder:
- C/C++/Rust/JS/Go/Java: integer division truncates toward zero; `%` takes the sign of the dividend.
- **Python `//` floors and `%` takes the sign of the divisor.** `-7 // 2 == -4`,
  `-7 % 2 == 1`. Use `i64::div_euclid` / `rem_euclid` only for positive divisors;
  in general implement floor division explicitly.
- Division by zero: C UB, Python raises `ZeroDivisionError`, JS gives `Infinity`/`NaN`,
  Rust integer panics. Map to the original's behavior explicitly.

Shifts: shifting by ≥ bit width is UB in C, masked in JS and Java (`x << 33 == x << 1`),
**zero** in Go (`1 << 64 == 0`), panics in debug Rust. Use `wrapping_shl` to match
masking, `checked_shl(n).unwrap_or(0)` to match Go.

Casts: `as` in Rust saturates float→int and truncates int→int. C float→int out of range
is UB; JS `|0` wraps modulo 2^32. Replicate deliberately.

`char` in C may be signed or unsigned depending on platform. Check the target.

## 2. Floating point

- Formatting differs everywhere. Python `repr(0.1+0.2)` → `0.30000000000000004`;
  JS `String(1e21)` → `"1e+21"`; C `printf("%g")` has its own rules; Rust `{}` prints
  shortest round-trip but different exponent rules (`1e21` → `1000000000000000000000`).
  Write a formatter replicating the original when output is user-visible. Test it with
  many values including `-0.0`, `NaN`, `inf`, subnormals, 1e±16..1e±21.
- Rounding: Python `round()` uses banker's rounding (`round(2.5) == 2`); JS
  `Math.round` rounds half up toward +∞ (`Math.round(-2.5) == -2`); Rust `f64::round`
  rounds half away from zero. Use `round_ties_even` for Python.
- Shortest round-trip digits can **tie**: when two shortest decimals are equally close
  to the binary value, JS and Python pick the even last digit, Rust `{}`/`{:?}`/`{:e}`
  may not (`-252687581194786.125`: JS/Python `…786.12`, Rust `…786.13`). Found by
  differential testing in the `ms` case study. Fix: re-render with `{:.(k-1)e}` (exact
  half-even) and keep it only if it round-trips; test with random IEEE-754 bit patterns.
- `pow` is not always correctly rounded. V8's `10 ** 26 !== 1e26` (also k = 29, 34,
  36, …), while Rust's `powf` and the literal agree. Every power of ten up to 1e22 is an
  exact double and safe; beyond that, results depend on the engine. Fall back to the
  original there, or port the engine's algorithm (Go's `math.Pow` was ported in the
  go-humanize case study).
- Summation order changes results. Keep the original loop order; do not switch to
  `iter().sum()` over parallel iterators.
- C/C++ may use x87 extended precision or `-ffast-math`. Check compiler flags.
- A comparator that is not a total order (non-transitive, as in go-version's prerelease
  compare) makes Rust's `sort`/`sort_by` **panic** (Rust 1.81+), while Go, Java and C
  just produce some order. Port the original sort algorithm when the comparator is
  suspect.
- `NaN` comparisons: Rust `f64` is `PartialOrd`; sorting needs `total_cmp`, which
  orders `NaN` differently than Python/JS sort. Replicate the original comparator.

## 3. Strings and text

| Source | Internal encoding | Length unit |
|-------|-------------------|-------------|
| C/C++ `char*`/`std::string` | Bytes (any encoding) | Bytes |
| Python 3 `str` | Unicode code points | Code points |
| JS/TS `string` | UTF-16 code units | UTF-16 units |
| Java `String` | UTF-16 code units | UTF-16 units |
| Go `string` | Bytes (usually UTF-8, not guaranteed) | Bytes |
| Rust `String`/`&str` | UTF-8 (guaranteed valid) | Bytes |

- `len()`/`.length` differ: `"é"` may be 1 or 2 code points; `"😀".length == 2` in JS.
  Use `s.chars().count()` for Python, `s.encode_utf16().count()` for JS.
- Indexing/slicing: Rust `&s[a..b]` uses byte offsets and panics off char boundaries.
  Convert indices explicitly.
- C strings may contain invalid UTF-8 → use `Vec<u8>`/`&[u8]`, `bstr`, or `OsString`,
  not `String`.
- Case conversion: Python `upper()`/Rust `to_uppercase()` are Unicode-aware (`ß` →
  `SS`); C `toupper` is ASCII/locale-based. Use `to_ascii_uppercase` to match C.
- `split()` without args in Python splits on runs of whitespace and drops empties —
  Rust: `split_whitespace()`. `str.split(",")` keeps empties — Rust: `split(',')`.
- `strip()`/`trim()` whitespace sets all differ. JS `trim()` strips U+FEFF and keeps
  U+0085; Rust `char::is_whitespace` does the reverse. Java `trim()` strips every code
  unit ≤ U+0020 (NUL included) and keeps NBSP. Python `str.split()` also splits on
  U+001C..U+001F. Write the exact predicate; in the case studies the original suites
  missed this every time.
- Lowercasing is contextual. JS `toLowerCase` and Python `lower()` turn a word-final
  `Σ` into `ς` (Final_Sigma); Rust `char::to_lowercase` cannot. `str::to_lowercase`
  handles it, per-character code does not.
- Unicode property classes: `\p{Lu}` is not `char::is_uppercase` (which adds
  Other_Uppercase: Roman numerals, circled letters), `\p{Nd}` is every script's digits.
- Comparison/sorting: byte order (Rust, C `strcmp`) vs UTF-16 order (JS default sort)
  differ for characters outside the BMP. JS `localeCompare` is locale-sensitive.
- Lone surrogates: Python `str` and JS strings can hold unpaired surrogates
  (`"\ud800"`); Rust `String` cannot. Decide per boundary: reject with the original's
  error, use `Vec<u16>`/`wtf8`-style storage, or (in a PyO3/napi strangler) fall back to
  the original code when the string does not encode as UTF-8.
- Unicode **version**: Python, Node/ICU, and Rust crates each ship a Unicode database
  of some version. Category-based behavior (`isdecimal`, `\d`, `\w`, case mapping) can
  differ on recently added characters. When exactness matters, generate the table
  from the original runtime (e.g. from Python's `unicodedata`) and record its
  version.
- Whitespace sets differ: C `isspace` includes `\v` and `\f`; Rust
  `u8::is_ascii_whitespace` excludes `\v`; Python `str.strip()` and JS `trim()` are
  Unicode-aware. Write the exact predicate.
- Newlines: Windows text mode translates `\r\n` in C/Python; Rust never does.

## 4. Collections and ordering

- Python `dict` (3.7+) and JS `Map`/object string keys preserve insertion order.
  Rust `HashMap` does not → use `indexmap::IndexMap`.
- JS object keys: integer-like keys are enumerated first, ascending, then strings in
  insertion order. Replicate if output depends on it.
- Python `set` and JS `Set`: Python set iteration order is arbitrary but deterministic
  for ints; JS `Set` preserves insertion order → `IndexSet`.
- C++ `std::map`/`std::set` are ordered → `BTreeMap`/`BTreeSet`.
  `std::unordered_map` order is unspecified → if output depends on it, the original is
  fragile; record it.
- Sorting stability: Python `sorted`, JS `Array.prototype.sort` (ES2019+), and Rust
  `sort`/`sort_by` are stable; C `qsort` and C++ `std::sort` are **not**. Rust
  `sort_unstable` ≠ C `qsort` order either. If output depends on the order of equal
  elements, reproduce the exact algorithm.
- JS default `sort()` compares as strings: `[10, 9, 1].sort()` → `[1, 10, 9]`.
- Negative indices: Python `a[-1]`; Rust needs `a[a.len()-1]` with bounds handling.
- Out-of-bounds: C UB, Python `IndexError`, JS `undefined`, Rust panic → use `.get()`.

## 5. Errors and control flow

- Map every exception type to a variant of a `thiserror` enum; preserve messages
  exactly when they are user-visible (stderr, HTTP body, logs that are parsed).
- Exceptions crossing several frames → `?` propagation. Do not swallow errors that
  the original propagated, or propagate ones it swallowed.
- `finally`/destructors: use RAII guards (`Drop`) or explicit cleanup; ensure cleanup
  order matches (Rust drops locals in reverse declaration order).
- C `errno`/return codes: keep the numeric codes if they are observable (exit codes,
  C ABI); internally use `Result`.
- Exit codes: Python uncaught exception → exit 1 with traceback on stderr; Rust panic
  → exit 101. Replicate with explicit `std::process::exit(code)`.
- Generators/iterators: Python generators are lazy; ensure Rust iterators are lazy
  too, or side-effect order changes.

## 6. Null / absent values

- Python `None`, JS `null` and `undefined` (two distinct values!), C `NULL`,
  C++ `nullptr`/`std::optional`.
- JS `undefined` vs `null` vs missing key can all be observably different in JSON
  output. Model with an explicit enum if needed, e.g.
  `enum Field<T> { Missing, Null, Value(T) }`.
- Falsy values: Python (`0`, `""`, `[]`, `{}`, `None`), JS (`0`, `""`, `NaN`, `null`,
  `undefined`, `false`, `-0`). `if x:` must become the exact predicate.
- JS `??` vs `||`: different for `0`/`""`.

## 7. Time, dates, locale

- Python `datetime` naive vs aware; JS `Date` is always UTC internally but formats in
  local time; C `localtime` depends on `TZ`. Use `chrono`/`time` + `chrono-tz` and
  replicate the exact zone handling.
- JS `Date` months are 0-based. `Date.parse` is implementation-specific for
  non-ISO formats.
- Monotonic vs wall clock: `time.monotonic()` → `Instant`; `time.time()` → `SystemTime`.
- Locale-dependent formatting (`printf("%'d")`, `toLocaleString`, Python `locale`):
  pin the locale in tests; replicate with `icu4x`/`num-format` if needed.

## 8. Randomness and hashing

- You cannot reproduce Python's Mersenne Twister or V8's xorshift128+ sequences with
  `rand` defaults. If outputs depend on seeded sequences, port the exact PRNG
  (e.g. `rand_mt` for MT19937) and seeding procedure.
- Python `hash()` of str is randomized per process; JS has no hash; Rust `HashMap`
  uses random SipHash keys. Never let output depend on hash order.
- Crypto: replace with audited crates (`ring`, `rustls`, RustCrypto). Compare outputs
  byte-for-byte with test vectors.

## 9. Regular expressions

- Rust `regex` has no look-around or backreferences, and guarantees linear time.
  Use `fancy-regex` when the original needs them, and note the ReDoS characteristics.
- Default flags differ: Python `re` `\d` matches Unicode digits in str patterns; JS
  `\d` is ASCII only without the `u` flag; Rust `regex` `\d` is Unicode by default →
  use `(?-u:\d)` or `[0-9]` to match JS.
- `^`/`$` multiline defaults, `.` matching `\n`, `\w` Unicode-ness, `\b` semantics —
  check each pattern. Python `$` also matches **before a final `\n`**:
  `re.search(r"(\d+)$", "rc.1\n")` matches. Rust `$` does not; use `\z` and handle
  the trailing `\n` explicitly. (A 100%-coverage suite missed this in a case study;
  the differential test caught it.)
- JS `/i` without the `u` flag folds ASCII-style only: `/s/i` does not match `ſ`
  (U+017F) and `/k/i` does not match `K` (U+212A). Rust `(?i)` folds Unicode → use
  `(?i-u)` or explicit `[sS]` classes.
- Python patterns compiled with `re.ASCII` are ASCII-only; without it `\d`, `\w`,
  `\s` are Unicode in `str` patterns.
- Python `re.match` anchors at start only; `re.fullmatch` anchors both ends; JS
  `test` is unanchored; Rust `is_match` is unanchored.
- JS global regexes keep `lastIndex` state across calls.

## 10. I/O, paths, processes

- Buffering: C `stdout` is line-buffered on TTYs and fully buffered on pipes; Python
  similar; Rust `println!` is line-buffered via `LineWriter` and locks each call. If
  stdout and stderr interleave in the original's golden output, compare them
  separately.
- Flush on exit: Rust `std::process::exit` does not run destructors → flush first.
- Paths: use `PathBuf`/`OsStr`; do not assume UTF-8 paths.
- Directory listing order (`os.listdir`, `readdir`, `fs.readdirSync`) is filesystem-
  dependent; Rust `read_dir` also. If the original sorts, sort; if not, note fragility.
- File modes, permissions, newline translation, `O_APPEND` semantics, symlink handling.
- Environment variables may be non-UTF-8 → `std::env::var_os`.
- Signals (SIGINT/SIGPIPE): Rust ignores SIGPIPE by default, so writes to a closed
  pipe return `EPIPE` errors, while C/Python processes die silently. Replicate
  (e.g. handle `BrokenPipe` by exiting quietly).

## 11. Concurrency and memory model

- Python GIL hides data races; a faithful Rust port may need `Mutex` where Python
  needed nothing. Do not introduce parallelism the original did not have — it changes
  ordering of side effects.
- JS is single-threaded with an event loop: microtasks (promises) run before
  macrotasks (timers, I/O). Map to a single-threaded `tokio` runtime
  (`current_thread`) when ordering matters.
- C/C++ data races are UB; the Rust compiler will reject them. Resolving them is a
  behavior decision — log it.
- C++ `std::shared_ptr` → `Arc` (thread-safe refcount) or `Rc`; `weak_ptr` → `Weak`.

## 12. Serialization (JSON etc.)

- Key order: Python `json.dumps` preserves dict order (or sorts with `sort_keys`);
  JS `JSON.stringify` preserves insertion order; `serde_json` with the
  `preserve_order` feature preserves order — enable it.
- Whitespace: Python default separators are `", "` and `": "`; JS has none;
  `serde_json::to_string` has none. Use a custom formatter to match Python.
- Python `json.dumps` escapes non-ASCII by default (`ensure_ascii=True`); JS and
  `serde_json` do not.
- Numbers: Python serializes `1.0` as `1.0`, JS as `1`. Big integers lose precision
  in JS. `NaN` is emitted by Python (invalid JSON), rejected/`null` in JS.
- `undefined` fields are dropped by `JSON.stringify`; `None` → `null` in Python.

## 13. Evaluation order and side effects

- C/C++ argument evaluation order is unspecified; Rust is left-to-right. If the
  original depends on the compiler's choice, pin behavior with a test.
- Error paths have side effects. A C parser that allocates a token and then returns an
  error, or a C++ iterator that has moved when it throws, leaves observable state.
  Reordering a check ("validate first") passes most suites; compare the whole state
  after errors, not only the return value.
- Partial output is observable: appended output, a partly built tree, a counter
  incremented before an exception. Keep it.
- Short-circuit operators are the same, but Python `and`/`or` return operands, not
  booleans (`x or default`).
- Default mutable arguments in Python (`def f(x=[])`) persist across calls — a real,
  observable behavior that must be reproduced if relied upon.
- Static initialization order (C++), module import side effects (Python, JS): move to
  explicit init functions (`std::sync::OnceLock`/`LazyLock`) and preserve ordering.
