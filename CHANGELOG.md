# Changelog

## 1.3.0
- **Benchmark on public code** ([`benchmark/`](benchmark/)):
  - Tier A: the analyzer on 140 popular repositories (7 languages, 3.2M lines), picked
    mechanically and pinned to commits. 140/140 analyzed. Every disagreement with GitHub
    was checked by hand.
  - Tier B: 14 libraries ported end to end, 2 per language. Upstream suites pass on
    Rust (4,446/4,446), and 31M differential inputs gave 0 diffs. In the mutation
    check, the original suites caught 18 of 56 injected porting bugs; differential
    testing caught all 56. Each port has a README, `results.json` and a reproducible
    harness.
- Skill updates from the benchmark findings:
  - Phase 3 has a **worth-it check**: measure the boundary cost before translating.
    3 of 14 ports were better left in the host language.
  - FFI boundary design for managed runtimes: caller-owned buffers, concatenated
    strings, event replay instead of callbacks, host-side object construction.
    Measured on Node-API and JNI.
  - Semantic pitfalls:
    - whitespace sets of JS `trim`, Java `trim` and Python `split`;
    - Final_Sigma, `\p{Lu}` vs `is_uppercase`;
    - V8 `pow` rounding;
    - error-path side effects and partial output;
    - `sort_by` panics on non-transitive comparators.
  - Language guides:
    - C: NUL inside a length, signed `char`, macro-configured header-only libraries.
    - C++: `%.17g`, `strtod` grammar, diverging decoders, state after a throw.
    - Python: `lru_cache` keys, `None` vs missing, introspection, PEP 489, existing
      C seams.
    - TypeScript: `replace` patterns, `decodeURIComponent`, inherited object keys,
      Node-API boundary numbers, drivers inside the project's test runner, `grep -a`.
    - Java: returning offsets, event replay, critical arrays,
      `OmitStackTraceInFastThrow`, old `--release` targets.
  - Testing: in-process differential drivers, mutants kept as a re-runnable script,
    measured suite-vs-differential numbers.
- `analyze_project.py` fixes found by Tier A:
  - C++ headers in mixed C/C++ projects.
  - MSBuild and Xcode projects.
  - `*Tests/` directories, `-test` C/C++ files and plain `test.js`/`tests.py` files
    counted as tests.
  - Non-source test files (SQL, TAP, shell) listed.
  - Objective-C/Swift/Kotlin reported.
  - ProGuard `.pro` no longer taken for qmake.
- README evidence redesigned around the benchmark; charts are generated from
  `results.json`.

## 1.2.0
- **Go and Java support.** New guides `lang/go.md` and `lang/java.md`: type mapping,
  zero values/nil and slice aliasing, errors/panic/defer, goroutines and channels,
  exceptions, null and boxed equality, numeric semantics, `fmt`/`encoding/json` and
  `Double.toString`/`String.format` rules, `HashMap` order, locale, frameworks, testing,
  and incremental migration through cgo, JNI, and the FFM API. Every behavior claim was
  checked against Go 1.24 and OpenJDK 21.
- Semantic pitfalls, crate mapping, and FFI references now cover Go and Java.
- `analyze_project.py`:
  - Go modules and packages (`go.mod`, import paths, package = porting unit).
  - Java packages, imports, and implicit same-package dependencies.
  - Dependencies from `go.mod`, `pom.xml`, and Gradle.
  - Go and Java risk markers and JMH benchmark detection.
  - Fixed: `com/example/...` package paths were treated as example code.
- Eval fixtures `go-cli` (11 goldens) and `java-cli` (8 goldens), recorded from the real
  toolchains, with eval prompts and CI checks.
- Release workflow: GitHub releases are created from this changelog.

## 1.1.0
- Case studies on real projects: vercel/ms (TypeScript), benhoyt/inih (C),
  python-semver (Python via PyO3), with plans, logs, harnesses, and Rust code.
- Semantic pitfalls: shortest-digit float ties, lone surrogates, Unicode-version
  mismatches, C whitespace sets, Python `$` before a final newline, JS `/i` without `u`,
  `re.ASCII`.
- Language guides: C `isspace`/`strchr`/`fgets` idioms and `-D` options as `Config`;
  Python `Nd` digits and PyO3 strangler lessons (boundary granularity, fallback,
  subclass hooks, big ints, coverage gates, untrusted native backends); TypeScript
  number formatting, regex flags, and performance against V8.
- New mutation-check step (testing-equivalence §9, Phase 6, quality gates, log template
  with mutation and performance tables).
- `analyze_project.py`: config, examples, fuzzing, benchmarks, and docs are listed
  separately and kept out of the porting order (`--include-aux` to override); new risk
  markers for regex, Unicode categories, C ctype/string scanning, JS number formatting.
- `verify.sh`: `--miri-exclude CRATE` for FFI crates.

## 1.0.0
- Initial release: workflow with 8 phases and quality gates; language guides for C,
  C++, Python, TypeScript/JavaScript, React Native; semantic pitfalls catalogue;
  analyzer, differential tester, and verification script; templates; cross-agent
  installers; Claude Code plugin and marketplace manifests; eval fixtures.
