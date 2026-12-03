# Testing for Equivalence

The port is only as trustworthy as the evidence. Use several complementary layers.

## Contents
1. Evidence layers
2. Golden (characterization) tests
3. Differential testing with `diff_test.py`
4. Property-based testing
5. Fuzzing
6. Normalizers for legitimate non-determinism
7. Porting existing unit tests
8. Coverage
9. Mutation check: prove the evidence can fail

---

## 1. Evidence layers

| Layer | Catches | Required for |
|------|---------|--------------|
| Ported unit tests | Logic errors in small units | Every module |
| Golden tests | Observable behavior changes (output, errors, exit codes) | Every public entry point |
| Differential tests | Divergence on inputs nobody thought of | Every public entry point |
| Property tests | Edge cases in pure logic | Pure functions with non-trivial input space |
| Fuzzing | Crashes, panics, UB, parser divergence | Parsers, decoders, C/C++ ports |
| Miri | UB in `unsafe` Rust | Any crate containing `unsafe` |
| Mutation check | Evidence that is too weak to notice a real bug | Once per port, before sign-off |

## 2. Golden (characterization) tests

Golden expectations are produced **by running the original**, never written by hand.

Recommended layout (consumed by `scripts/diff_test.py`):
```
tests/golden/
  001-basic/
    args          # one argument per line (optional)
    stdin         # optional
    env           # KEY=VALUE per line (optional)
    expected_stdout   # optional, generated
    expected_stderr   # optional, generated
    expected_exit     # optional, generated
  002-empty-input/
    ...
```

Generate expectations:
```bash
python3 <skill>/scripts/diff_test.py --original "<cmd>" --cases tests/golden --record
```

Rust side: a test that iterates `tests/golden/*`, runs the binary (via
`assert_cmd`), and compares — so `cargo test` enforces goldens forever:

```rust
// tests/golden.rs
use std::{fs, path::Path};
use assert_cmd::Command;

#[test]
fn golden_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    for entry in fs::read_dir(&root).expect("golden dir") {
        let dir = entry.expect("entry").path();
        let read = |n: &str| fs::read(dir.join(n)).ok();
        let args: Vec<String> = read("args")
            .map(|b| String::from_utf8_lossy(&b).lines().map(str::to_owned).collect())
            .unwrap_or_default();
        let mut cmd = Command::cargo_bin(env!("CARGO_PKG_NAME")).expect("bin");
        cmd.args(&args);
        if let Some(stdin) = read("stdin") { cmd.write_stdin(stdin); }
        let out = cmd.output().expect("run");
        if let Some(exp) = read("expected_stdout") { assert_eq!(out.stdout, exp, "stdout: {}", dir.display()); }
        if let Some(exp) = read("expected_stderr") { assert_eq!(out.stderr, exp, "stderr: {}", dir.display()); }
        if let Some(exp) = read("expected_exit") {
            let code: i32 = String::from_utf8_lossy(&exp).trim().parse().expect("exit code");
            assert_eq!(out.status.code(), Some(code), "exit: {}", dir.display());
        }
    }
}
```
(`expect` is fine in test code.)

For libraries, use data fixtures:
```json
{"fn": "parse_price", "input": ["$1,234.50"], "output": 123450}
{"fn": "parse_price", "input": [""], "error": "EmptyInput"}
```
Generate them with a small harness in the original language; consume them in Rust
with `serde_json` in a table-driven test. Use the `insta` crate for snapshot tests of
complex structures.

## 3. Differential testing with `diff_test.py`

`diff_test.py` runs both implementations on every case and compares stdout, stderr,
and exit code byte-for-byte (optionally after normalizers).

```bash
python3 <skill>/scripts/diff_test.py \
  --original "python3 legacy/cli.py" \
  --rust "target/release/cli" \
  --cases tests/golden \
  [--normalize strip-trailing-ws] [--ignore-stderr] [--timeout 30] [--report diff_report.md]
```

Exit code is non-zero when any case differs, so it can gate CI.

For libraries, an in-process driver is faster than `diff_test.py`: one program (or test
file) seeds a PRNG, generates cases, calls the original and the port, and prints one
JSON line per case or only the differing ones. Compare return values, exception type
**and message**, and state left behind after errors. Run it inside the original's own
runtime and test runner, so both sides see the same transpiler, flags and locale.

To find inputs nobody thought of, generate extra case directories (random, boundary,
corpus files from production with user permission) and feed them through the same tool.

## 4. Property-based testing

Use `proptest` for pure functions:
- **Oracle property** (best): call the original via subprocess or binding on generated
  inputs and assert equality. Slow but decisive; use a modest case count.
- **Invariant properties**: round-trips (`decode(encode(x)) == x`), idempotence,
  ordering, bounds — when the original cannot be called.

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn floor_div_matches_python(a in any::<i32>(), b in any::<i32>().prop_filter("nonzero", |b| *b != 0)) {
        let (a, b) = (i64::from(a), i64::from(b));
        let (q, r) = (mylib::py_floor_div(a, b), mylib::py_mod(a, b));
        prop_assert_eq!(q * b + r, a);                      // division identity
        prop_assert!(r == 0 || (r < 0) == (b < 0));         // Python: remainder takes divisor's sign
        prop_assert!(r.abs() < b.abs());
    }
}
```
Commit `proptest-regressions/` files: they are minimized failing cases.

## 5. Fuzzing

```bash
cargo install cargo-fuzz            # needs nightly
cargo fuzz init
cargo fuzz add parse
cargo +nightly fuzz run parse -- -max_total_time=300
```
Fuzz target: feed bytes into the ported parser; must never panic. For differential
fuzzing, also run the original (linked via FFI for C/C++) and compare outputs.

## 6. Normalizers for legitimate non-determinism

Only normalize what is genuinely non-deterministic in the original:
- timestamps, durations, PIDs, temp paths, memory addresses
- hash-order-dependent output in the original (log it as a fragility)

`diff_test.py` normalizers: `strip-trailing-ws`, `crlf`, `timestamps`, `hex-addresses`,
`tmp-paths`, `sort-lines`. Every normalizer used must be listed in `MIGRATION_LOG.md`
with justification. Never normalize away real differences such as float formatting.

## 7. Porting existing unit tests

- Translate assertions exactly; keep test names (`test_parse_empty` → `parse_empty`).
- Python `pytest.raises(ValueError)` → `assert!(matches!(r, Err(Error::Value(_))))`.
- Jest `toEqual` (deep equality) → `assert_eq!` with `PartialEq` derives;
  `toBeCloseTo(x, 2)` → `assert!((a - b).abs() < 0.005)`.
- gtest `EXPECT_*` → `assert*!` (consider collecting failures with a soft-assert helper
  if many expectations per test).
- Mocks: replace with trait-based dependency injection. Do not change production
  signatures just for tests unless the plan says so.

## 8. Coverage

Run `cargo llvm-cov --html` and compare against the original's coverage. Rust
coverage should be ≥ the original on ported modules. Uncovered branches in ported
code require either a new golden case or a note in the log.

## 9. Mutation check: prove the evidence can fail

Green tests only matter if they would turn red on a wrong port. Before sign-off:
1. Inject 2–3 plausible semantic bugs into the Rust code, one at a time: an
   ASCII-only predicate where the original is Unicode-aware, a missing edge in a
   whitespace set, `$` without the trailing-newline rule, an off-by-one in a slice.
2. Run the ported/original test suite **and** the differential harness for each.
3. Restore the code (`git diff` must be empty) and record a table in `MIGRATION_LOG.md`:
   bug → caught by which layer.

Measured on 14 real libraries in 7 languages (`benchmark/tier-b/` in the skill's
repository): the original suites caught **18 of 56** injected porting bugs; differential
testing caught **all 56**. The bugs the suites missed were the typical ones: whitespace
sets, Unicode tables, float formatting ties, `split`/`trim` rules, error-path side
effects. Do not skip differential testing because the original suite is strong.

Pick mutants from the traps you actually handled in this port, not random operator
flips. Keep them as a script (`mutants.py`: file, exact old text, new text) so the check
can be re-run, and verify each anchor still matches after `cargo fmt`.
