# Porting C++ to Rust

Everything in `c.md` applies too. This file covers C++-specific constructs.

## Contents
1. Type and library mapping
2. Classes, inheritance, polymorphism
3. RAII, ownership, smart pointers
4. Templates and generics
5. Exceptions
6. Operators and special members
7. Concurrency
8. Incremental migration with `cxx`
9. Pitfalls

---

## 1. Type and library mapping
| C++ | Rust |
|-----|------|
| `std::string` | `String` (if UTF-8 guaranteed) or `Vec<u8>` |
| `std::string_view` | `&str` / `&[u8]` |
| `std::vector<T>` | `Vec<T>` |
| `std::array<T,N>` | `[T; N]` |
| `std::span<T>` | `&[T]` / `&mut [T]` |
| `std::map` / `std::set` | `BTreeMap` / `BTreeSet` |
| `std::unordered_map/set` | `HashMap` / `HashSet` |
| `std::deque` / `std::list` | `VecDeque` / `Vec` or arena |
| `std::priority_queue` | `BinaryHeap` (max-heap; `Reverse` for min). Tie order may differ |
| `std::pair` / `std::tuple` | tuples or named structs |
| `std::optional<T>` | `Option<T>` |
| `std::variant<A,B>` | `enum { A(A), B(B) }` |
| `std::function<R(A)>` | `Box<dyn Fn(A) -> R>` or generic `F: Fn(A) -> R` |
| `std::unique_ptr<T>` | `Box<T>` |
| `std::shared_ptr<T>` / `weak_ptr` | `Arc<T>`/`Rc<T>` + `Weak<T>` |
| `T&` / `const T&` | `&mut T` / `&T` |
| `std::thread`, `std::mutex`, `std::atomic` | `std::thread`, `std::sync::Mutex`, `std::sync::atomic` |
| `std::chrono` | `std::time` (+ `chrono` for calendar) |
| `std::filesystem` | `std::fs` / `std::path` |
| `std::regex` (ECMAScript grammar default) | `regex`/`fancy-regex`; check grammar flags |
| iostreams | `std::io::{BufRead, Write}` + `format!`; replicate manipulators (`setw`, `setprecision`, `fixed`) exactly |

## 2. Classes, inheritance, polymorphism
- Class with data + methods → `struct` + `impl`.
- Abstract base class / interface → `trait`.
- Closed hierarchy (all subclasses known) → `enum` with variants + `match`. Preferred:
  faster, exhaustive, no heap allocation.
- Open hierarchy (plugins, user extension) → `Box<dyn Trait>`.
- Implementation inheritance (base class with shared fields/logic) → composition:
  embed the base struct as a field; default methods in the trait for shared behavior.
- Virtual calls in constructors/destructors call the base version in C++ — replicate
  if observable.
- `protected` → `pub(crate)` or module privacy.
- `friend` → same-module access.
- Multiple inheritance → multiple traits; diamond → shared state via composition.
- `dynamic_cast` → `enum` matching or `Any::downcast_ref`.
- Static members → associated consts/functions or module-level statics.

## 3. RAII, ownership, smart pointers
- Destructors → `impl Drop`. Rust drop order: locals in reverse declaration order;
  struct fields in **declaration order** (C++ destroys members in reverse). If drop
  side effects are observable (logging, file flush, unlock order), reorder fields or
  drop explicitly.
- Copy constructor → `#[derive(Clone)]` (explicit `.clone()` calls). Implicit copies
  in C++ become explicit clones; check that copies vs moves are preserved where it matters.
- Move semantics → Rust moves by default; moved-from C++ objects remain valid
  (often empty) — code using moved-from objects needs `std::mem::take`.
- Raw `new`/`delete` → `Box`.
- Object graphs with `shared_ptr` cycles → arena + indices, or `Rc` + `Weak` back-edges.

## 4. Templates and generics
- Function/class templates → generics with trait bounds. The C++ template's
  implicit requirements (operators used) become explicit bounds (`T: Add<Output = T> + Copy`).
- Template specialization → separate trait impls; partial specialization may need
  a helper trait or a macro.
- SFINAE / concepts → trait bounds.
- Variadic templates → macros, tuples, or slices.
- `constexpr` → `const fn`; compile-time tables → `const` arrays or `build.rs` codegen.
- CRTP → trait with default methods.
- Template metaprogramming generating types → `macro_rules!` or proc macros (rarely needed).

## 5. Exceptions
- Each exception class → variant of a `thiserror` enum; `what()` → `Display` with the
  identical message.
- `try/catch` → `match` on `Result`; `catch (...)` → handle all variants.
- Exceptions that cross many frames → `?`.
- `noexcept` functions → infallible Rust functions.
- `std::bad_alloc` → Rust aborts on OOM; document it. Use `try_reserve` only where
  the original actually handled allocation failure.
- Exception safety guarantees (strong guarantee: state rolled back) must be
  preserved: compute new state first, then commit.

## 6. Operators and special members
- Operator overloading → `std::ops` traits (`Add`, `Index`, `Neg`, …),
  comparison → `PartialEq`, `Eq`, `PartialOrd`, `Ord` (implement manually if the C++
  comparator is custom; `<=>` maps to `Ord::cmp`).
- `operator<<` for streams → `impl Display`.
- `operator()` → closures or a named method (`Fn` traits cannot be implemented on stable).
- Implicit conversions (single-arg constructors, conversion operators) → explicit
  `From`/`Into` calls. Find every implicit conversion site: the compiler applied them
  silently in C++.
- `std::hash` specialization → `impl Hash`.

## 7. Concurrency
- `std::mutex` protecting data → `Mutex<Data>` (data inside the mutex).
- `std::condition_variable` → `Condvar`.
- `std::async`/`std::future` → threads + channels, or `tokio` tasks.
- Memory orders map 1:1 (`memory_order_acquire` → `Ordering::Acquire`), except
  `consume` (use `Acquire`).
- Thread-local → `thread_local!`.
- Boost.Asio / libuv event loops → `tokio`.

## 8. Incremental migration with `cxx`
```rust
#[cxx::bridge]
mod ffi {
    extern "Rust" {
        fn normalize(input: &str) -> String;       // new Rust implementation
    }
    unsafe extern "C++" {
        include!("legacy/geometry.h");
        type Polygon;                               // still in C++
        fn area(p: &Polygon) -> f64;
    }
}
```
- Replace one class or subsystem at a time; keep the C++ interface header stable so
  callers are untouched.
- Use `autocxx` for large headers; `corrosion` for CMake integration.
- Run the original gtest/Catch2 suite against the mixed build after every step.

## 9. Pitfalls
- `std::sort` is unstable and its equal-element order is implementation-specific.
- Iterator invalidation bugs in C++ become borrow-check errors in Rust — the fix is a
  behavior decision if the original "worked by accident".
- `std::map::operator[]` inserts a default value on read → `entry().or_default()`.
- `size()` returns unsigned; `size() - 1` on empty wraps → replicate or guard (log).
- Integer promotions: `uint8_t + uint8_t` is computed as `int` in C++. Rust stays `u8`
  and can overflow — widen explicitly.
- Static initialization order and global constructors → explicit init in `main` or
  `LazyLock`.
- Floating-point: `std::cout` default precision is 6 significant digits.
  `printf("%.17g")` is not shortest round-trip (`0.1` → `0.10000000000000001`); write it
  with Rust's `{:.16e}` and reformat like `%g`.
- `strtod`-based number grammars accept what `strtod` accepts (`01`, `1.`, `-.5`,
  hex floats, `inf`) and depend on the C locale. Port the grammar, not JSON's.
- Exceptions thrown from deep inside (`std::overflow_error` from a value constructor)
  escape the function's documented error path. Map them separately.
- Two code paths that "do the same thing" can disagree (utfcpp's validator and decoder
  classify `"\xC0"` differently). Port each one; never merge them into a shared helper.
- When a function throws, iterators and output it already advanced or appended stay
  that way. Keep it.
- Header-only libraries: the C++ tests include the header, so port the implementation
  and keep a thin header that forwards to Rust, or translate the tests one for one and
  check the test count matches the C++ run.
