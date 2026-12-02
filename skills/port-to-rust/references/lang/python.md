# Porting Python to Rust

## Contents
1. Before you start
2. Type mapping
3. Dynamic typing → static types
4. Classes, protocols, dataclasses
5. Errors
6. Iteration, generators, comprehensions
7. Async
8. Numeric and string semantics
9. Ecosystem and C extensions
10. Incremental migration with PyO3
11. Testing specifics

---

## 1. Before you start
- Record Python version and interpreter (CPython/PyPy); semantics differ across versions.
- Collect runtime type information: existing type hints, `mypy --strict` output,
  and if hints are missing, run tests with `MonkeyType` or `pyannotate` to record
  actual argument/return types. Types inferred from real runs beat guessing.
- Find dynamic features: `eval`, `exec`, `getattr`/`setattr` with computed names,
  `__getattr__`, metaclasses, monkey patching, `importlib`, decorators that change
  signatures, `**kwargs` forwarding. Each needs an explicit design decision.

## 2. Type mapping
| Python | Rust | Notes |
|-------|------|-------|
| `int` | `i64` if range proven; else `num_bigint::BigInt` | Python ints never overflow; enable `overflow-checks` or use `checked_*` and fail loudly |
| `float` | `f64` | |
| `bool` | `bool` | `bool` is a subclass of `int` in Python (`True + 1 == 2`) |
| `str` | `String` / `&str` | Indexing is by code point |
| `bytes` / `bytearray` | `Vec<u8>` / `&[u8]` | |
| `list[T]` | `Vec<T>` | |
| `tuple[A, B]` | `(A, B)` | |
| `dict[K, V]` | `IndexMap<K, V>` | Insertion order is observable |
| `set[T]` / `frozenset` | `IndexSet<T>` / `HashSet<T>` | Use `IndexSet` if iterated into output |
| `Optional[T]` | `Option<T>` | |
| `Union[A, B]` | `enum` | |
| `Any` / heterogeneous containers | `enum Value { … }` or `serde_json::Value` | Enumerate real runtime types |
| `Callable[[A], R]` | `impl Fn(A) -> R` / `Box<dyn Fn>` | |
| `Decimal` | `rust_decimal::Decimal` | Check precision/rounding context |
| `Fraction` | `num_rational::BigRational` | |
| `datetime` | `chrono::NaiveDateTime` / `DateTime<Tz>` | naive vs aware must match |
| `pathlib.Path` | `PathBuf` | |
| `Enum` | `enum` (`#[repr]` if `.value` used numerically) | |
| `TypedDict` / JSON-ish dict | `struct` with `serde` | |

## 3. Dynamic typing → static types
- Duck typing → traits. Group the methods actually called on the object.
- Functions accepting several types (`def f(x: int | str | list)`) → `enum` arg or
  separate functions. Preserve dispatch order of `isinstance` checks (note
  `isinstance(True, int)` is `True`).
- `**kwargs` / default arguments → a config struct with `Default` + builder, or
  explicit `Option` params. Keep default values identical.
- Mutable default arguments (`def f(acc=[])`) retain state across calls; if relied on,
  model as explicit state.
- `getattr(obj, name)` with computed names → `match name { … }` over the finite set.
- Truthiness: replace `if x:` with the precise check (`!x.is_empty()`, `x != 0`,
  `x.is_some()`), per the value's real type.
- `None` returned implicitly at end of function → make it explicit `Option`/`()`.

## 4. Classes, protocols, dataclasses
- `@dataclass` → `#[derive(Debug, Clone, PartialEq)] struct`. `frozen=True` → no `&mut`
  methods. `order=True` → derive `PartialOrd`/`Ord` (field order matters, same as Python).
- `__eq__`/`__hash__` → `PartialEq`/`Eq`/`Hash`; `__lt__` → `PartialOrd`/`Ord`.
- `__str__` → `Display`; `__repr__` → `Debug` (or a custom method if repr is output).
- `__iter__`/`__next__` → `Iterator`; `__len__` → `len()`; `__getitem__` → `Index` or `get()`.
- `__enter__`/`__exit__` → RAII guard with `Drop`, or closure-taking function.
- `@property` → getter methods. `@staticmethod`/`@classmethod` → associated functions.
- Inheritance → traits + composition; closed hierarchies → `enum`.
- Class-level mutable attributes are shared across instances → `static`/shared state.
- `abc.ABC` → `trait`.

## 5. Errors
- Each raised exception class → `thiserror` variant; preserve `str(exc)` messages
  when user-visible.
- Built-in exceptions raised implicitly are behavior too: `KeyError` (dict lookup),
  `IndexError`, `ZeroDivisionError`, `ValueError` from `int("x")`, `StopIteration`.
  Find them and map each to an explicit error path.
- `try/except/else/finally` → `match` + RAII; respect `else` (runs only if no exception).
- Bare `except:` / `except Exception:` swallowing → replicate the swallowing (log it).
- Uncaught exception in a CLI: traceback on stderr, exit code 1. If goldens capture
  stderr, decide with the user how to treat tracebacks (usually: match exit code and
  last line `ValueError: message`).

## 6. Iteration, generators, comprehensions
- List comprehension → `iter().map().filter().collect()` (keep evaluation order).
- Generator → `impl Iterator` (lazy). Complex generators with `yield` in loops → a
  struct implementing `Iterator` with explicit state, or `std::iter::from_fn`.
- `enumerate`, `zip` (stops at shortest — same as Rust), `zip(strict=True)` → check lengths.
- `itertools` → `itertools` crate (`groupby` groups **consecutive** keys only, same as
  Rust `chunk_by`).
- `sorted(key=…)` → `sort_by_key` (stable, same as Python). `reverse=True` keeps
  stability among equals — **not** the same as sorting then reversing.
- `range(a, b, step)` with negative step → `(b+1..=a).rev().step_by(…)` carefully.
- `for … else` → explicit flag or `find`.

## 7. Async
- `asyncio` → `tokio`. A single event loop → `#[tokio::main(flavor = "current_thread")]`
  to preserve interleaving semantics.
- `asyncio.gather` → `futures::future::join_all` / `tokio::join!` (results in order).
- `asyncio.create_task` → `tokio::spawn` (requires `Send + 'static`) or `LocalSet`.
- Threads with GIL → threads with explicit `Mutex`; `multiprocessing` → `rayon` or
  processes, only if the original was parallel.

## 8. Numeric and string semantics
- `//` floors, `%` sign follows divisor, `**` with ints is exact, `/` always float.
- `round()` is banker's rounding → `f64::round_ties_even`; `round(x, n)` uses
  correctly-rounded decimal representation — test with goldens.
- `int(x)` truncates toward zero for floats; `int("  42 ")` accepts surrounding
  whitespace and underscores (`"1_000"`).
- `str(float)` uses shortest repr (`1e+16` for 1e16, `1e-05`); Rust differs → custom
  formatter. `f"{x:.2f}"` ≈ `format!("{x:.2}")` (both round-half-even on exact binary value).
- `str.split()` vs `split(sep)`; `strip()` strips Unicode whitespace; `str.lower()`
  is Unicode-aware; `str.isdigit()` accepts Unicode digits (e.g. `"²"`).
- `len(s)` counts code points; slicing `s[a:b]` clamps out-of-range indices silently.
- `print()` adds `\n`, separates args with spaces, writes to stdout with `str()`.
- `json.dumps` defaults: `", "`/`": "` separators, `ensure_ascii=True`. See pitfalls §12.

## 9. Ecosystem and C extensions
- NumPy vectorized code → `ndarray`; beware dtype promotion and broadcasting rules.
- pandas → `polars` changes semantics (null handling, dtypes, groupby order); for
  exact parity sometimes plain structs + iterators are safer.
- Packages that are C extensions (e.g. `lxml`, `cryptography`) → Rust crates with
  golden tests on real data.
- Settings via env/`.ini`/`.toml` → keep the same files and keys.

## 10. Incremental migration with PyO3
Strongly recommended for libraries and large apps:
1. Create `crates/py` with PyO3 + `maturin`; module name e.g. `mypkg._native`.
2. Port one hot or self-contained module to Rust (`crates/core`).
3. Replace the Python module's body with imports from `_native`, keeping the same
   function names, signatures, defaults, and exception types.
4. Run the **unchanged** Python test suite. Green = strong equivalence evidence.
5. Repeat until all modules are native; then (if desired) replace the Python entry
   point with a Rust binary and switch tests to goldens.

Type conversions: `Vec<T>` ↔ `list`, `HashMap`/`IndexMap` ↔ `dict` (enable the
`indexmap` feature of PyO3), `num-bigint` ↔ `int` (feature `num-bigint`),
`chrono` ↔ `datetime` (feature `chrono`).

## 11. Testing specifics
- Convert `pytest` fixtures and parametrize tables into `rstest` cases or JSON fixtures.
- Hypothesis tests → `proptest` with equivalent strategies.
- Generate library goldens by running a harness under the original interpreter:
  `python3 -c "import json, mypkg; ..." > fixtures.jsonl`.
