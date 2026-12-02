# Migration Plan: benhoyt/inih → Rust

> Status: APPROVED (case study; the user approved running this end-to-end)

## 1. Summary
- **Source:** [benhoyt/inih](https://github.com/benhoyt/inih) @ `18d8e28`: C library `ini.c`/`ini.h` (~350 LOC),
  16 test configurations with golden `baseline_*.txt` files.
- **Target:** Rust 2024 workspace: `inih` (safe core, `#![forbid(unsafe_code)]`) + `inih-ffi` (drop-in C ABI).
- **Strategy:** incremental / strangler fig. The C ABI keeps every existing C caller working
  unchanged, and lets the original C test programs run against the Rust code.
- **Out of scope:** the C++ wrapper `cpp/INIReader` (a separate consumer of the C API; it can be
  linked against `inih-ffi` unchanged), examples, the fuzzing driver.

## 2. Public surface to preserve
| C API | Rust (safe) | C ABI (`inih-ffi`) |
|-------|-------------|--------------------|
| `ini_parse(filename, handler, user)` | `inih::parse(path, &Config, FnMut(&Event) -> bool)` | same symbol |
| `ini_parse_file(FILE*, …)` | `inih::parse_file(impl Read, …)` | same symbol (uses `fgets`/`ferror`) |
| `ini_parse_stream(reader, stream, …)` | `inih::parse_stream(&mut impl LineReader, …)` | same symbol |
| `ini_parse_string(str, …)` | `inih::parse_string(&[u8], …)` (stops at NUL) | same symbol |
| `ini_parse_string_length(str, len, …)` | `inih::parse_string_length(&[u8], …)` | same symbol |
| Return codes `0`, line, `-1`, `-2`, `-3` | `Result<(), Error>`, `Error::code()` | identical ints |
| 15 `INI_*` compile-time macros | `Config` fields (`Config::default()` = C defaults) | same `-D` flags via `INIH_CFLAGS` at build time |
| `INI_CUSTOM_ALLOCATOR` hooks | `AllocHooks` trait | calls the user's `ini_malloc`/`ini_realloc`/`ini_free` |

## 3. Baseline
- Original suite: 16/16 configurations match their `baseline_*.txt` (built with gcc).

## 4. Risks (from semantic-pitfalls.md and lang/c.md)
| Pitfall | Where | Faithful Rust |
|---------|-------|---------------|
| §3 C strings are bytes; truncation may split UTF-8 | section/name truncation (`strncpy0`) | expose `&[u8]`, not `&str` |
| C `isspace` includes `\v` | `ini_lskip`/`ini_rstrip` | `c_isspace`, not `u8::is_ascii_whitespace` |
| `strchr(s, '\0')` finds the terminator | start-comment check | blank line counts as a "comment" |
| `fgets` + `strlen`: NUL ends the logical line; chunks of `num-1` bytes | read loop, abyss loop | emulate chunked reads + `strlen` exactly |
| Long-line handling (`abyss`) and the realloc growth loop | `ini_parse_stream` | ported statement by statement |
| `int lineno` overflow is UB | line counter | `wrapping_add` (documented) |
| `assert()` on NULL arguments | C ABI | abort, never unwind across FFI |
