# Porting Go to Rust

## Contents
1. Before you start
2. Type mapping
3. Zero values, nil, and aliasing
4. Errors, panic, defer
5. Interfaces, embedding, generics
6. Goroutines, channels, sync
7. Numeric semantics
8. Strings, fmt, and JSON
9. Standard library and ecosystem
10. Incremental migration with cgo
11. Testing specifics

---

## 1. Before you start
- Record the Go version from `go.mod` (`go 1.xx`). Semantics changed across releases:
  per-iteration loop variables (1.22), randomly seeded global `math/rand` (1.20),
  `min`/`max` builtins (1.21).
- Run `go vet ./...` and `go test -race ./...` on the original. A data race the
  detector finds is undefined behavior you must not port.
- List goroutine entry points (`go f()`), `select` statements, `init()` functions,
  `//go:` directives, `import "C"` (cgo), `unsafe`, and `reflect`. Each needs an
  explicit design decision.
- Go packages are directories. Port package by package, leaves first.

## 2. Type mapping
| Go | Rust | Notes |
|----|------|-------|
| `int`, `uint` | `i64`, `u64` (64-bit targets) | Go `int` is platform-sized; check `GOARCH` of the shipped binary |
| `int32`, `byte`, `rune` | `i32`, `u8`, `char` (or `i32`) | `rune` can hold invalid code points; `char` cannot |
| `float64` | `f64` | |
| `string` | `Vec<u8>`/`bstr` if invalid UTF-8 is possible, else `String` | Go strings are byte sequences, **not** guaranteed UTF-8 |
| `[]T` (slice) | `Vec<T>` / `&[T]` / `&mut [T]` | See aliasing (§3) |
| `[N]T` (array) | `[T; N]` | Value type in both |
| `map[K]V` | `HashMap<K, V>`; `BTreeMap` when output is sorted | Iteration order is random in Go (§9) |
| `struct` | `struct` | Value semantics: assignment copies → `#[derive(Clone)]` + explicit `.clone()` |
| `*T` | `&T`, `&mut T`, `Box<T>`, `Rc<RefCell<T>>`, `Arc<Mutex<T>>` | Decide per use; Go pointers may alias freely |
| `interface{ M() }` | trait (`dyn Trait` or generics) | |
| `any` / `interface{}` | `enum` of the real runtime types | Enumerate types seen in tests |
| `error` | `Result<T, E>` with a typed `E` | §4 |
| `chan T` | `crossbeam_channel` / `std::sync::mpsc` / `tokio::sync::mpsc` | §6 |
| `func(A) R` | `impl Fn(A) -> R` / `Box<dyn Fn(A) -> R>` | Closures capture by reference in Go |
| `time.Time`, `time.Duration` | `jiff::Timestamp`/`chrono`, `std::time::Duration` | Go `Duration` is signed `int64` ns; std `Duration` is unsigned |
| `context.Context` | explicit cancellation token (`tokio_util::sync::CancellationToken`) + deadlines | |

## 3. Zero values, nil, and aliasing
- Every Go type has a zero value; uninitialized fields are valid. Implement `Default`
  and use `..Default::default()` where Go relies on it.
- Nil slice vs empty slice behave the same for `len`/`range`/`append`, but
  `encoding/json` prints `null` for nil and `[]` for empty. Model as `Option<Vec<T>>`
  when the output distinguishes them.
- A nil map can be read but not written (panics). A nil channel blocks forever.
- Typed nil: an interface holding a nil `*T` is **not** `== nil`. Find these checks
  and port their real behavior.
- **Slice aliasing:** `append` reuses the backing array when capacity allows. In the
  example below, both `b` and `c` observe the second write:
  ```go
  a := make([]int, 3, 10)
  b := append(a, 4)
  c := append(a, 5) // b[3] == 5 now
  ```
  If the original's output depends on this, model the shared buffer explicitly;
  otherwise record that the aliasing is not observable.
- Sub-slices `s[a:b]` share memory with the parent. Writes through one are visible
  through the other → borrow (`&mut s[a..b]`) or explicit indices, not copies.

## 4. Errors, panic, defer
- `(T, error)` → `Result<T, E>`. Keep error **messages** identical when they are
  printed or compared; `fmt.Errorf("x: %w", err)` → an error enum variant with
  `#[source]` and the same `Display` text (`"x: inner"`).
- `errors.Is` / `errors.As` → `matches!` on variants or `downcast_ref` on the source
  chain. Sentinel errors (`var ErrNotFound = errors.New(...)`) → unit variants.
- `strconv` errors have fixed texts (`strconv.Atoi: parsing "12a": invalid syntax`).
  Replicate them when they reach output.
- `panic` → return an error, unless the original deliberately crashes (then
  `std::process::exit(2)` after printing the same message: Go prints
  `panic: <msg>` plus a stack trace and exits with status 2).
- `recover()` in a deferred function → `catch_unwind` only at the same boundary;
  prefer converting the panicking path into `Result`.
- `defer` → RAII (`Drop`) or `scopeguard::defer!`. Deferred calls run in LIFO order,
  and arguments are evaluated at the `defer` statement, not at exit.
- `os.Exit` skips deferred calls; `std::process::exit` skips `Drop`. Same behavior.

## 5. Interfaces, embedding, generics
- Interfaces are satisfied implicitly → write explicit `impl Trait for T`.
- Struct embedding promotes fields and methods → composition plus explicit delegating
  methods. Avoid `Deref` for this.
- Method sets: pointer receivers mutate, value receivers get a copy → `&mut self` vs
  `&self` (or `self` by value when the copy is observable).
- Type switches (`switch v := x.(type)`) → `match` on an enum; keep case order.
- Go generics with constraints → Rust generics with trait bounds (`num-traits` for
  numeric constraints).

## 6. Goroutines, channels, sync
| Go | Rust |
|----|------|
| `go f()` (CPU work) | `std::thread::spawn`, `std::thread::scope`, `rayon` |
| `go f()` (I/O, many tasks) | `tokio::spawn` |
| unbuffered `make(chan T)` (rendezvous) | `crossbeam_channel::bounded(0)` (tokio mpsc has no zero capacity) |
| buffered `make(chan T, n)` | `crossbeam_channel::bounded(n)` / `tokio::sync::mpsc::channel(n)` |
| `close(ch)`; `v, ok := <-ch` | drop all senders; `recv()` returns `Err` |
| `select { ... default: }` | `crossbeam_channel::select!` / `tokio::select!` (see note on fairness) |
| `sync.WaitGroup` | `thread::scope`, `JoinHandle`s, `tokio::task::JoinSet` |
| `sync.Mutex`, `RWMutex` | `std::sync::Mutex`, `RwLock` (or `parking_lot`) |
| `sync.Once` | `OnceLock` |
| `atomic.Int64` | `AtomicI64` (match the memory ordering; Go atomics are sequentially consistent → `SeqCst`) |

- Sending on a closed channel and closing twice panic in Go; in Rust the types make
  this impossible, so record where the original could panic.
- `select` with several ready cases picks one **at random** in Go. If output depends on
  the choice, the original is non-deterministic: normalize in tests and record it.
- Goroutine leaks (blocked forever) become threads/tasks that never finish; port the
  cancellation path (`ctx.Done()`) explicitly.

## 7. Numeric semantics
- Signed and unsigned overflow **wraps silently** (defined behavior) → `wrapping_*`
  ops or `std::num::Wrapping`. Rust debug builds panic on overflow.
- Integer `/` truncates toward zero and `%` takes the sign of the dividend: the same as
  Rust. Integer division by zero panics in both.
- Shifts: a count ≥ the width yields `0` (or `-1` for negative `>>`); a negative count
  panics. Rust `<<` panics in debug and **masks** the count with `wrapping_shl`. Write a
  helper: `x.checked_shl(n).unwrap_or(0)`.
- Float → int conversion of out-of-range or `NaN` values is implementation-defined in
  Go (amd64: `int64(NaN) == math.MinInt64`); Rust `as` saturates and maps `NaN` to 0.
  Pin the original's behavior on the target architecture with a test.
- `math.Round` rounds half away from zero (= Rust `round`); `math.RoundToEven` =
  `round_ties_even`.
- `strconv.ParseInt` returns the clamped value **and** a range error; `Atoi` rejects
  surrounding whitespace and `+`/`-` handling follows `ParseInt`.
- `strconv.ParseFloat` follows Go literal syntax, not Rust's `parse::<f64>`:
  - it accepts `"1_000"`, `"5."`, `"inf"`, `"+Inf"`, `"infinity"`, and hex floats with
    a `p` exponent (`"0x1.8p1"`);
  - it rejects `"0x10"` (no exponent), `"infin"`, `"+nan"`, and Unicode digits;
  - overflow returns `±Inf` **and** `value out of range`; underflow returns `0`
    without an error.
- `math.Log`, `Exp`, `Pow` and friends are implemented in Go, not taken from the C
  library, and may differ from Rust's `ln`/`powf` in the last bit. When results are
  floored, compared exactly, or printed with many digits (`Floor(Log(x)/Log(1000))`
  near exact powers), port Go's algorithm or prove equality with differential tests.

## 8. Strings, fmt, and JSON
- `len(s)` counts bytes; `for i, r := range s` yields byte offsets and runes; invalid
  bytes decode as U+FFFD with width 1.
- `string(65)` is `"A"` (a rune conversion), not `"65"`.
- Case mapping is per-rune without special casing: `strings.ToUpper("ß") == "ß"`,
  `strings.ToLower("İ") == "i"`. Rust `to_uppercase` gives `"SS"` and `"i̇"`. Port
  with `char::to_uppercase().next()`-style per-char mapping where it differs, and test.
- `strings.ToLower`/`ToUpper` use simple per-rune mappings with no context: no final
  sigma (`ToLower("ΣΑΣ") == "σασ"`; Rust gives `"σας"`), and invalid UTF-8 bytes
  become U+FFFD. Go's Unicode tables have their own version (`unicode.Version`, 15.0.0
  in Go 1.24). Generate exact tables from the original toolchain when it matters.
- `strings.TrimSpace`/`Fields` use Unicode whitespace (NBSP, U+0085) = Rust `trim`/
  `split_whitespace`. `strings.Split(s, sep)` keeps empty fields; `Split("", ",")`
  returns `[""]`.
- `fmt` formatting has its own rules:
  - `%v` of a float is `%g` with shortest digits and an exponent from 1e+06 up and
    below 1e-04: `fmt.Println(1000000.0)` prints `1e+06`, `123456.0` prints
    `123456`. Rust prints `1000000`. Write a `go_format_g` helper.
  - `%.2f` rounds the exact binary value (`2.675` → `2.67`), like Rust.
  - `Println` separates operands with spaces; `Sprint` adds a space only between
    operands when **neither** is a string (`Sprint("a", 1, 2, "b")` → `a1 2b`).
  - Maps print with keys **sorted** (`map[a:1 b:2]`); structs print as `{1 x}`, pointers
    to structs as `&{1}`, nil as `<nil>`, `[]byte` with `%v` as `[104 105]`.
- `encoding/json`:
  - Struct fields in declaration order; map keys **sorted**.
  - HTML-escapes `<`, `>`, `&` as `\u003c` etc. by default.
  - Floats use exponent form below 1e-6 and from 1e21 up (`1e+21`, `1e-7`).
  - `omitempty` drops zero values; `[]byte` is base64.
  - `serde_json` does none of this by default: use `BTreeMap`, a custom formatter, and
    golden tests.

## 9. Standard library and ecosystem
| Go | Rust |
|----|------|
| map iteration (random) | if output depends on it, the original is non-deterministic: sort in tests, record it |
| `sort.Slice`, `sort.Strings`, `slices.Sort` (unstable pdqsort) | `sort_unstable_by` gives a **different** order for equal elements; `sort.SliceStable` → `sort_by` |
| `math/rand` with a fixed seed | port the exact generator only if outputs depend on the sequence |
| `regexp` (RE2: no backreferences) | `regex` (same family). `\d`, `\w`, `\s` are ASCII in Go → use `(?-u:\d)` or `[0-9]`; `(?i)` folds Unicode in both |
| `regexp.CompilePOSIX` (leftmost-longest) | no direct equivalent; test carefully or hand-write |
| `time.Format("2006-01-02")` layouts | translate each layout; test with goldens (fractional seconds trim trailing zeros in `RFC3339Nano`) |
| `net/http`, gin, echo, chi | `axum` + `tower-http` (status codes, headers, trailing-slash handling must match) |
| `cobra`, `flag` | `clap` (match help text, flag syntax: Go `flag` accepts `-flag` and `--flag`) |
| `log`, `slog`, `zap`, `logrus` | `tracing` (match the output format if logs are observable) |
| `database/sql`, `sqlx`, `gorm` | `sqlx`, `sea-orm`, `diesel` |
| gRPC, protobuf | `tonic`, `prost` |
| `testify` | `assert_eq!`, `pretty_assertions` |

## 10. Incremental migration with cgo
For large services, keep Go as the shell and move packages into a Rust `staticlib` that
Go calls through cgo:
```go
// #cgo LDFLAGS: -L${SRCDIR}/../rust/target/release -lcore -ldl -lm
// #include "core.h"
import "C"
```
- Export a C ABI from Rust (`#[unsafe(no_mangle)] pub extern "C" fn`), generate the
  header with `cbindgen`, and keep the Go package's exported API identical. The Go
  package's existing tests then run unchanged against Rust.
- Pass strings as pointer + length (`C.CBytes`/`unsafe.Pointer(&b[0])`, `len(b)`). Rust
  must not keep Go pointers after the call returns (cgo pointer-passing rules).
- Never unwind into Go: `catch_unwind` at every exported function.
- Each cgo call costs tens of nanoseconds or more. Put the boundary around coarse
  operations, and benchmark (`go test -bench`) before and after.
- Go strings may be invalid UTF-8: accept `&[u8]` at the boundary.

## 11. Testing specifics
- Table-driven tests → Rust table tests or `rstest` cases; keep case names.
- `Example` functions with `// Output:` comments are ready-made goldens: copy the
  expected output verbatim.
- `testdata/` golden files → reuse the same files from Rust tests.
- `go test -fuzz` targets (`testing.F`) → `cargo fuzz`; reuse the seed corpus
  (`testdata/fuzz/`).
- Benchmarks (`testing.B`) → `criterion`, same inputs.
- Record goldens for CLIs with `scripts/diff_test.py --original "./orig-binary"`.
