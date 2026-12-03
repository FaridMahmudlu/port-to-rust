# Tier B: 14 full ports

For each of the 7 languages the skill supports, two real open-source libraries were ported
to Rust with the `port-to-rust` skill. Every port is checked the same way:

1. **Original tests.** Upstream's own test suite, unmodified, runs against the Rust code.
2. **Differential testing.** Millions of generated inputs go through the original and the
   port, and every output, error and side effect is compared.
3. **Mutation check.** Plausible porting bugs are injected into the Rust code. A test net
   that misses them would also miss them in a real port.
4. **Benchmark.** Same inputs, same process or runtime, best of several runs.

## Results

| Project | Language | Original tests | Differential | Bugs caught by original suite | Bugs caught by differential | Speed vs original |
|---|---|---:|---|:---:|:---:|---|
| [tiny-AES-c](tiny-AES-c/) | C | 19 / 19 | 6M sequences, 0 diffs | 1 / 3 | **3 / 3** | 0.86–1.26× |
| [jsmn](jsmn/) | C | 64 / 64 | 2M, 0 diffs | 0 / 3 | **3 / 3** | 0.93–1.21× |
| [picojson](picojson/) | C++ | 254 / 254 ¹ | 2M × 2 builds, 0 diffs | 0 / 4 | **4 / 4** | 1.16–1.57× |
| [utfcpp](utfcpp/) | C++ | 76 / 76 | 2M, 0 diffs | 1 / 4 | **4 / 4** | 0.86–1.18× |
| [wcwidth](wcwidth/) | Python | 1975 / 1975 | 2M, 0 diffs | 1 / 4 | **4 / 4** | **3.7–57×** |
| [markupsafe](markupsafe/) | Python | 79 / 79 | 2M, 0 diffs (vs Python **and** C) | 1 / 4 | **4 / 4** | 1.3–2.0× |
| [bytes.js](bytes.js/) | JavaScript | 30 / 30 | 2M, 0 diffs | 0 / 5 | **5 / 5** | 0.6–1.1× · keep in JS |
| [camelcase](camelcase/) | JavaScript | 33 / 33 | 2M, 0 diffs | 4 / 5 | **5 / 5** | 1.4–2.1× |
| [i18n-js](i18n-js/) | TypeScript | 190 / 190 | 2M, 0 diffs | 0 / 5 | **5 / 5** | 1.2–2.0× |
| [react-navigation](react-navigation/) | TypeScript | 390 / 390 | 2M, 0 diffs | 4 / 5 | **5 / 5** | 0.4–9.3× |
| [go-humanize](go-humanize/) | Go | 86 / 86 | 2M, 0 diffs | 0 / 1 | **1 / 1** | 0.8–3.6× |
| [go-version](go-version/) | Go | 37 / 37 | 2M, 0 diffs | 0 / 2 | **2 / 2** | 0.7–11.4× |
| [semver4j](semver4j/) | Java | 279 / 279 | 2M, 0 diffs | 1 / 6 | **6 / 6** | 0.4–2.4× · keep in Java |
| [FastCSV](FastCSV/) | Java | 934 / 934 | 2M reads, 0 diffs | **5 / 5** | **5 / 5** | 0.6–1.0× · keep in Java |
| **Total** | 7 languages | **4,446 / 4,446** | **31M inputs, 0 diffs** | **18 / 56** | **56 / 56** | |

¹ picojson's tests are C++ macros; they were translated one for one (same 254 checks).
All other suites run unmodified.

## What this shows

- **The original test suite is not enough.** It caught 18 of 56 realistic porting bugs
  (32%). Differential testing caught all 56. That is why the skill makes differential
  testing a required step, not an option.
- **Rust is not always faster.** Calls that cross a runtime boundary (Node-API, JNI) pay
  100–150 ns per call. For small functions that V8 or HotSpot already compile well
  (bytes.js, semver4j, FastCSV), the honest verdict is "keep it in the host language". The
  skill now checks this before porting.
- **The bugs are in semantics, not syntax.** Nearly every trap was a standard-library
  difference: whitespace sets, Unicode tables, float formatting ties, `split`, `trim`,
  integer caching, `decodeURIComponent`, NUL handling. Each one is now in the skill's
  references.

## Upstream issues found along the way

- **semver4j:** `new Semver("128.0.0", NPM).isEqualTo("128.0.0")` is `false` (Integer
  identity, outside the −128..127 cache), and `nextPatch()` on a LOOSE `"1.2"` throws
  `NullPointerException`.
- **i18n-js:** results for precision below −22 depend on the engine, because V8's
  `10 ** 26 !== 1e26`.
- **jsmn:** the default configuration is quadratic in the number of tokens. The port keeps
  this, because changing it would change behavior.

## Layout

Each directory has a `README.md` (results, traps, reproduction), a `results.json`
(machine-readable numbers), `rust/` (the port), a binding crate (`rust-node`, `rust-py`,
`rust-jni` or `rust-ffi`) and `harness/` (suite runner, differential driver, mutants,
benchmark). All crates build in one workspace:

```bash
cargo build --release && cargo test   # from this directory
```
