# Changelog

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
