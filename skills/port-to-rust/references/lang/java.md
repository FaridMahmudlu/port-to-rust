# Porting Java to Rust

## Contents
1. Before you start
2. Type mapping
3. Classes, inheritance, interfaces
4. null, Optional, equality
5. Exceptions
6. Numeric semantics
7. Strings, formatting, locale
8. Collections and ordering
9. Concurrency
10. Frameworks and ecosystem
11. Incremental migration (JNI, FFM, UniFFI)
12. Testing specifics

---

## 1. Before you start
- Record the JDK version and vendor. Behavior changed across releases: since JDK 19,
  `Double.toString` returns the shortest digits (earlier JDKs sometimes printed extra
  digits); helpful `NullPointerException` messages arrived in JDK 14; `file.encoding`
  defaults to UTF-8 since JDK 18.
- Record the default `Locale`, time zone, and `stdout.encoding`. Methods without an
  explicit `Locale` depend on them (§7).
- Find reflection (`Class.forName`, `getDeclaredMethod`, annotations processed at
  runtime), dependency injection (Spring, Guice), dynamic proxies, serialization
  (`Serializable`), `native` methods, and bytecode generation (Lombok, MapStruct). Each
  needs an explicit design decision.
- Java code often has deep class hierarchies and package cycles; the analyzer groups
  cycles into one porting unit.

## 2. Type mapping
| Java | Rust | Notes |
|------|------|-------|
| `int`, `long`, `short`, `byte` | `i32`, `i64`, `i16`, `i8` | `byte` is **signed** (`(byte) 200 == -56`) |
| `char` | `u16` | A UTF-16 code unit, not a code point |
| `float`, `double` | `f32`, `f64` | |
| `boolean` | `bool` | |
| `Integer`, `Long` (boxed) | `Option<i32>`, `Option<i64>` when null is possible | |
| `String` | `String` (or `Vec<u16>` when lone surrogates are possible) | UTF-16 internally (§7) |
| `T[]` | `Vec<T>` / `Box<[T]>` | Arrays are reference types: aliasing is visible |
| `List<T>` (`ArrayList`) | `Vec<T>` | |
| `LinkedList` / `ArrayDeque` | `VecDeque<T>` | |
| `HashMap<K, V>` | `HashMap<K, V>`; see §8 for iteration order | |
| `LinkedHashMap` | `IndexMap` | |
| `TreeMap` / `TreeSet` | `BTreeMap` / `BTreeSet` (check the `Comparator`) | |
| `Optional<T>` | `Option<T>` | |
| `enum` (with fields/methods) | `enum` + `impl`; `ordinal()`/`name()` as methods | `values()` order = declaration order |
| `record` | `struct` with derives | `toString`: `Point[x=1, y=2]` |
| `BigInteger` | `num_bigint::BigInt` | |
| `BigDecimal` | `bigdecimal::BigDecimal` | Scale matters: `1.10` ≠ `1.1` in `equals`; `rust_decimal` has max 28 digits |
| `java.time.Instant` / `LocalDate` / `ZonedDateTime` | `jiff` or `chrono` types | Match the time-zone database version |
| `Function<A, R>`, lambdas | `impl Fn(A) -> R` / `Box<dyn Fn>` | |
| `Stream` pipelines | iterator chains | Laziness and short-circuiting match; parallel streams → `rayon` |

## 3. Classes, inheritance, interfaces
- Interfaces → traits; default methods → trait default methods.
- Class inheritance → composition + traits. Abstract base with shared fields → a struct
  holding the shared part plus a trait for the overridable methods. Virtual dispatch
  that tests rely on (overrides in subclasses) → `dyn Trait`.
- Overloading (`remove(int index)` vs `remove(Object o)`) → separate functions with
  distinct names. Resolve each call site by its **static** argument types.
- Static fields/initializers → `static` with `LazyLock`/`OnceLock`. Class
  initialization order can be observable; port it deliberately.
- `equals`/`hashCode`/`compareTo`/`toString` overrides → `PartialEq`/`Hash`/`Ord`/
  `Display` with the **same** logic and output.
- Builders, getters/setters, Lombok `@Data` → plain structs with public fields or
  methods; keep the observable API only.

## 4. null, Optional, equality
- Every reference can be `null`. For each field and parameter, decide from the code
  and tests whether `null` is possible → `Option<T>` only where it is.
- String concatenation prints `null` (`"a" + null == "anull"`); `String.valueOf(null)`
  and `Objects.toString(null)` give `"null"`.
- `==` on objects compares identity. On boxed integers, it is `true` only inside the
  cache range (−128..127): `Integer x = 128, y = 128; x == y` is `false`. If the
  original compares boxed values with `==`, replicate the observed result, record it,
  and ask the user.
- `Double.equals` treats `NaN` as equal to itself and `0.0` as different from `-0.0`;
  primitive `==` does the opposite. Pick the right one per call site.

## 5. Exceptions
- Checked exceptions (`throws IOException`) → `Result<T, E>` with a typed error enum.
- Unchecked exceptions the program catches → `Result` too. Unchecked exceptions that
  crash the program → print the same message and exit like the JVM (status 1, stack
  trace on stderr).
- Keep messages identical where they are printed or compared:
  - `ArithmeticException`: `/ by zero`
  - `ArrayIndexOutOfBoundsException`: `Index 5 out of bounds for length 3`
  - `NumberFormatException`: `For input string: " 7"`
  - Helpful NPE messages name variables only when compiled with `-g`; otherwise
    `"<local1>"`.
- `try`/`finally` and try-with-resources → RAII (`Drop`) or explicit cleanup; the
  close order is reverse declaration order.
- Exception class hierarchies in `catch` order → `match` arms in the same order.

## 6. Numeric semantics
- `int`/`long` arithmetic wraps silently → `wrapping_*`. `Integer.MIN_VALUE / -1 ==
  Integer.MIN_VALUE` and `Math.abs(Integer.MIN_VALUE) == Integer.MIN_VALUE`; Rust
  panics → `wrapping_div`, `wrapping_abs`. `Math.addExact` etc. throw → `checked_*`.
- Integer division by zero throws `ArithmeticException`; float division gives
  `Infinity`/`NaN`.
- `/` truncates toward zero and `%` takes the dividend's sign, as in Rust.
  `Math.floorDiv`/`floorMod` → `div_euclid`-style helpers (check negative divisors).
- Shift counts are masked (`1 << 33 == 2`, `1L << 65 == 2`) = Rust `wrapping_shl`.
  `>>>` is the unsigned shift → cast to unsigned, shift, cast back.
- Narrowing casts: `(int) 3e9 == Integer.MAX_VALUE` and `(int) NaN == 0`. These
  saturating rules match Rust `as` for float → int. `(byte) 200 == -56`, as with `as i8`.
- `char` arithmetic promotes to `int`: `'a' + 1 == 98`, while `"" + c + 1` appends `"1"`.
- `Math.round(x)` is `floor(x + 0.5)` (half toward +∞): `Math.round(-2.5) == -2`; Rust
  `round` gives `-3`. `Math.rint` = `round_ties_even`.
- `float` literals and `(double)(float) 0.1 == 0.10000000149011612`: keep `f32` where
  the original uses `float`.

## 7. Strings, formatting, locale
- `String.length()`, `charAt`, `substring`, `indexOf` work on UTF-16 code units:
  `"😀".length() == 2`. `compareTo` compares UTF-16 units, so the order of characters
  outside the BMP differs from Rust's code point order. Port with
  `encode_utf16().cmp(...)` when ordering is observable.
- `Double.toString` / string concatenation of doubles: `1.0`, `1.0E7` (exponent from 1e7
  up), `1.0E-4` (below 1e-3), `NaN`, `Infinity`, `-0.0`. Rust prints `1`, `10000000`,
  `0.0001`, `inf` → write a `java_double_to_string` helper. `float` has its own
  shortest digits (`(float) 0.1` prints `0.1`).
- `String.format("%.2f")` rounds **HALF_UP on the decimal string of the double**, not on
  the exact binary value:
  - `String.format("%.2f", 1.005)` → `1.01`; Rust `{:.2}` → `1.00`.
  - `%.2f` of `0.125` → `0.13`; Rust → `0.12`.

  Implement it as "shortest decimal digits, then half-up", and test with goldens.
  `%g` never strips zeros (`0.000123400`); `%,d` uses the locale's grouping separator.
- Locale-sensitive defaults: `toUpperCase()`/`toLowerCase()` without a `Locale` use the
  default locale (Turkish: `"TITLE".toLowerCase()` → `"tıtle"`); `String.format` uses
  the default locale's decimal separator. Pin `Locale.ROOT` behavior in tests, or port
  the locale-dependent behavior explicitly.
- `"ß".toUpperCase() == "SS"`, like Rust.
- `split(regex)` takes a **regex** (`"a.b".split(".")` is empty) and drops
  **trailing** empty strings but keeps leading ones (`",a".split(",")` → `["", "a"]`);
  `"".split(",")` has length 1. Write a `java_split` helper.
- `trim()` removes chars ≤ U+0020 only (not NBSP); `strip()` removes Unicode whitespace.
- `Character.isDigit` and `Integer.parseInt` accept Unicode digits
  (`Integer.parseInt("١٢") == 12`); `parseInt` accepts a leading `+` and rejects
  whitespace.
- `System.out` encodes with `stdout.encoding` (from the OS locale): under the POSIX
  locale, non-ASCII prints as `?`. Record the encoding when capturing goldens.
- `StringBuilder.reverse()` keeps surrogate pairs together.

## 8. Collections and ordering
- `HashMap`/`HashSet` iteration order is deterministic for a given JDK and insertion
  sequence. It follows `hashCode()` buckets, not insertion order:
  `{banana=6, date=4, apple=5, …}`, `[17, 1, 3, 100, 10]`.
  - If the output depends on it, either port Java's bucket order: `String.hashCode` is
    specified (`s[0]*31^(n-1) + …`), and the bucket index is
    `(h ^ (h >>> 16)) & (capacity - 1)`, with resizing at load factor 0.75. Treeified
    buckets also affect order.
  - Or ask the user to approve a deviation.
- `List.remove(int)` vs `remove(Object)`: overload resolution decides; port each site.
- `Collections.sort`/`List.sort`/`Arrays.sort(Object[])` are stable (TimSort) →
  `sort_by`. `Arrays.sort(int[])` is unstable but equal primitives are
  indistinguishable.
- `Comparator` chains (`comparing(...).thenComparing(...)`) → `cmp().then_with()`; check
  null handling (`nullsFirst`).
- Iterating while modifying throws `ConcurrentModificationException`; the borrow
  checker prevents it, so record any code path that relied on catching it.
- `toString()` of collections: `[1, null]`, `{a=1}`, `Optional.empty`,
  `Optional[x]`. Replicate when printed.

## 9. Concurrency
| Java | Rust |
|------|------|
| `synchronized`, `ReentrantLock` | `Mutex` (Rust mutexes are not reentrant: restructure reentrant locking) |
| `volatile` | atomics with `SeqCst` (or the ordering the original's happens-before requires) |
| `AtomicInteger` etc. | `AtomicI32` etc. |
| `ExecutorService`, thread pools | `rayon` (CPU) / `tokio` (I/O) / `std::thread::scope` |
| `CompletableFuture` | `async` + `tokio`, or `JoinHandle` |
| `ConcurrentHashMap` | `dashmap` or `Mutex<HashMap>` |
| `BlockingQueue` | `crossbeam_channel` |
| `ThreadLocal` | `thread_local!` |
| `wait`/`notify` | `Condvar` |

Run the original's concurrency tests many times; record any flaky ones before porting.

## 10. Frameworks and ecosystem
| Java | Rust |
|------|------|
| Spring Boot / Spring MVC, JAX-RS | `axum` + `tower` (match status codes, JSON error bodies, header casing) |
| Jackson / Gson | `serde_json` (check field order, null handling, `@JsonInclude`, date formats) |
| JDBC, Hibernate/JPA, MyBatis | `sqlx`, `sea-orm`, `diesel` (lazy loading has no equivalent; make queries explicit) |
| SLF4J/Logback/Log4j | `tracing` |
| Guava | `std`, `itertools`, `indexmap` |
| Apache Commons Lang/IO | `std` (check null-safe semantics of `StringUtils`) |
| `java.util.regex` (backtracking, look-around) | `fancy-regex` when needed, else `regex`; `\d`, `\w` are ASCII by default in Java → `(?-u:...)` |
| picocli, JCommander | `clap` |
| Netty | `tokio` + `hyper` |
| gRPC-java, protobuf | `tonic`, `prost` |
| JUnit 5, Mockito, AssertJ | `#[test]` + `rstest`, `mockall`, `assert_eq!`/`pretty_assertions` |
| jqwik / junit-quickcheck | `proptest` |
| JMH | `criterion` |

## 11. Incremental migration (JNI, FFM, UniFFI)
Keep the Java classes as the public shell and move logic behind native methods. The
original JUnit suite then runs unchanged against Rust.
- **JNI** with the `jni` crate:
  ```rust
  #[unsafe(no_mangle)]
  pub extern "system" fn Java_com_acme_Price_parse<'l>(
      mut env: jni::JNIEnv<'l>, _cls: jni::objects::JClass<'l>, s: jni::objects::JString<'l>,
  ) -> jni::sys::jlong { /* convert, call core, map errors to exceptions */ }
  ```
  - JNI strings are modified UTF-8. Let the `jni` crate convert them, and handle lone
    surrogates.
  - Throw the same Java exception class and message with `env.throw_new`.
  - Never unwind across JNI: `catch_unwind` in every exported function.
- **FFM API** (`java.lang.foreign`, final in JDK 22): call a plain C ABI exported by
  Rust without JNI glue. Same boundary rules as `unsafe-and-ffi.md` §3.
- **UniFFI** generates Kotlin bindings, usable from JVM code.
- JNI calls cost far more than a Java method call. Benchmark with JMH and keep the
  boundary coarse.

## 12. Testing specifics
- JUnit `@Test` → `#[test]`; `@ParameterizedTest` + `@CsvSource` → `rstest` cases;
  keep test names.
- `assertEquals(expected, actual, delta)` → tolerance asserts with the same delta.
- `assertThrows(X.class, ...)` → `matches!(r, Err(Error::X(_)))`, plus the message when
  the test checks it.
- Mockito mocks → trait-based injection (`mockall`).
- Capture CLI goldens with `scripts/diff_test.py --original "java -cp build App"`; pin
  `-Duser.language`, `-Duser.country`, `-Duser.timezone`, and `-Dstdout.encoding`.
