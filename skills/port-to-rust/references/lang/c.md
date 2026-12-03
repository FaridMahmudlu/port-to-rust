# Porting C to Rust

## Contents
1. Before you start
2. Type mapping
3. Memory and ownership
4. Error handling
5. Macros and the preprocessor
6. Common idioms
7. Undefined behavior
8. Build integration and incremental migration
9. Testing specifics

---

## 1. Before you start
- Record compiler, flags, and target (`-O2`, `-ffast-math`, `-fwrapv`, `-funsigned-char`,
  32 vs 64-bit, endianness). They define the behavior you must reproduce.
- Build with `-fsanitize=address,undefined` and run the baseline suite. Any UB found
  is a decision point for the user before porting.
- Generate `compile_commands.json` (`bear -- make`) — needed for `c2rust` and tooling.

## 2. Type mapping
| C | Rust | Notes |
|---|------|-------|
| `int`, `long` | `i32`, `i64`/`c_long` | `long` is 32-bit on Windows. Use `core::ffi::c_*` at boundaries |
| `size_t` / `ssize_t` | `usize` / `isize` | |
| `uint8_t`…`uint64_t` | `u8`…`u64` | |
| `char` | `u8` or `i8` (`c_char`) | Signedness is platform-dependent |
| `bool` (`_Bool`) | `bool` | |
| `float`/`double` | `f32`/`f64` | |
| `T*` owning | `Box<T>` / `Vec<T>` | Decide per pointer who owns it |
| `const T*` borrowed | `&T` / `&[T]` | |
| `T*` mutable borrowed | `&mut T` / `&mut [T]` | |
| `T*` nullable | `Option<&T>` / `Option<Box<T>>` | |
| `T arr[N]` | `[T; N]` | |
| `T* + size_t len` | `&[T]` / `Vec<T>` | Merge pointer+length pairs |
| `char*` string | `&[u8]`/`Vec<u8>`; `String` only if proven UTF-8 | |
| `struct` | `struct` (`#[repr(C)]` only if crossing FFI or layout-dependent) | |
| `union` | `enum` with data (tagged) | If the union has a separate tag field, fold it into the enum |
| `enum` | `enum` (`#[repr(i32)]` if numeric values observable) | C enums allow any int value; handle unknowns with `TryFrom` |
| function pointer | `fn(..)` / closure / trait | `Option<fn>` for nullable |
| `void*` user data | generics or `Box<dyn Any>` | Usually becomes a generic or closure capture |
| `FILE*` | `std::fs::File`, `BufReader`, `BufWriter`, `Stdout` | |
| global variable | `static` + `Mutex`/atomic, `LazyLock`, or pass explicit context | Prefer an explicit context struct |
| `static` local | `static` with `OnceLock`/atomics, or move into context | |

## 3. Memory and ownership
For every pointer, classify:
1. **Owns** (allocates/frees) → `Box`, `Vec`, `String`.
2. **Borrows temporarily** → reference with lifetime.
3. **Shared, multiple owners** → `Rc`/`Arc` (rare in idiomatic C; usually refcount struct).
4. **Graph/back-pointers** (doubly linked lists, parent pointers) → arena + indices
   (`Vec<Node>` + `usize`, or `slotmap`). Avoid `Rc<RefCell<>>` webs.

- `malloc`+`free` → scope ownership; `realloc` growth → `Vec::reserve`.
- Out-parameters (`int f(T* out)`) → return values or `Result<T, E>`.
- `memcpy`/`memmove`/`memset` → `copy_from_slice`, `copy_within`, `fill`.
- Intrusive linked lists → `Vec` or `VecDeque` (if order and complexity are preserved
  for observable behavior) or `std::collections::LinkedList` rarely.
- Arena allocators / memory pools → `bumpalo` or `typed-arena`.

## 4. Error handling
- Return codes (`-1`, `NULL`, `errno`) → `Result<T, Error>` with a `thiserror` enum.
  Keep a `fn code(&self) -> i32` if codes are observable (exit codes, ABI, logs).
- `goto cleanup` patterns → RAII (`Drop`) or early-return with `?`.
- `assert()` → `debug_assert!` (if compiled with `NDEBUG` in release) or real errors.
- `exit()` deep in the call stack → propagate an error to `main`, then exit with the
  same code. Flush output first.
- `setjmp`/`longjmp` → `Result` propagation.

## 5. Macros and the preprocessor
- Constant macros → `const`.
- Function-like macros → `#[inline] fn` or generic functions; `macro_rules!` only if
  they generate code that functions cannot (and watch for double-evaluation semantics
  — C macros evaluate arguments as many times as they appear).
- `#ifdef` platform → `#[cfg(target_os = "...")]`; feature flags → Cargo features.
- X-macros → `macro_rules!` or a `const` table.

## 6. Common idioms
| C idiom | Rust |
|--------|------|
| `for (i = 0; i < n; i++) a[i]` | `for x in &a` / `iter().enumerate()` |
| `strtok` | `split` (note: `strtok` merges adjacent delimiters → `split(..).filter(|s| !s.is_empty())`) |
| `atoi` | custom parse: `atoi` returns 0 on failure and accepts leading whitespace/trailing junk; `str::parse` does not |
| `strtol` | custom parse replicating base, whitespace, sign, overflow clamping to `LONG_MAX` + `ERANGE` |
| `sprintf("%5.2f")` | `format!("{:5.2}")` — verify rounding and `%g`/`%e` cases with goldens |
| `qsort` | `sort_by` / `sort_unstable_by`; equal-element order differs (see pitfalls) |
| `bsearch` | `binary_search_by` (which index is returned among equals may differ) |
| `rand()`/`srand()` | Port the libc PRNG only if outputs depend on it |
| `getopt` | `clap` or hand-rolled parser reproducing `getopt` permutation rules |
| bit-fields | explicit masks/shifts or `bitflags`; layout matters only at FFI |
| `isspace(c)` | `matches!(c, b' ' \| b'\t' \| b'\n' \| b'\x0b' \| b'\x0c' \| b'\r')` — `u8::is_ascii_whitespace` has no `\v` |
| `strchr(s, c)` | note `strchr(s, '\0')` returns a pointer to the terminator, never NULL |
| `fgets` + `strlen` | chunks of at most `n-1` bytes; an embedded NUL ends the logical line. Emulate when the original reads with `fgets` |
| `-DFEATURE=1` compile-time options | a `Config` struct (defaults = C defaults); for a drop-in C ABI, read the same `-D` flags in `build.rs` |

## 7. Undefined behavior
The Rust port forces you to define what was undefined. For each UB site found
(sanitizers, review, `c2rust` warnings):
1. Observe what the shipped binary actually does on the target platform.
2. Ask the user: replicate observed behavior, or treat as a bug and define it.
3. Record the decision in `MIGRATION_LOG.md`.
Common: signed overflow, out-of-bounds reads, uninitialized reads, use-after-free,
strict aliasing violations, shift overflow, null deref, data races.

## 8. Build integration and incremental migration
- `cc` crate in `build.rs` to compile remaining C into the Rust build, or keep the
  C build (Make/CMake) and link the Rust `staticlib`.
- CMake: `corrosion` integrates Cargo crates into CMake projects.
- Replace one `.c` file at a time: implement its header's functions in Rust with
  `#[no_mangle] extern "C"`, generate the header with `cbindgen`, remove the `.c`
  from the build, run the full C test suite. See `../unsafe-and-ffi.md`.
- `c2rust transpile compile_commands.json` gives a compiling unsafe baseline for very
  large codebases; then make each module safe while tests stay green.

Header-only libraries configured by macros (jsmn's `JSMN_STRICT`, `JSMN_PARENT_LINKS`):
export one set of symbols per configuration (`jsmn_parse__strict`, …) and let a C
caller pick one with `-Djsmn_parse=jsmn_parse__strict`; its source does not change. Work
on the caller's structs in place (`#[repr(C)]` mirrors) so incremental parsing and
"count only" modes keep working.

## 9. Testing specifics
- Link the original C into a Rust test crate via `cc` + `bindgen` and differential-
  test functions in-process with `proptest` — fast and precise.
- Fuzz parsers with `cargo fuzz`, comparing C and Rust outputs per input.
- Run the original C test suite against the Rust `staticlib` during incremental steps.
- Generate inputs with embedded NULs. C string code stops at the first NUL even when a
  length says there is more; a port that loops over a slice reads on, and suites rarely
  test it (jsmn case study).
- Compare the whole state after an error (token counters, cursors, output buffers), not
  only the return code: C error paths often allocate or advance first.
- Plain `char` is signed on x86 and unsigned on ARM; bytes ≥ 0x80 can take a different
  branch. Pin the target and test high bytes.
