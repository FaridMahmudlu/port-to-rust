# Changelog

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
