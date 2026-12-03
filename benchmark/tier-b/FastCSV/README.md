# Case study: osiegmar/FastCSV (Java → Rust)

Port of the hot loop of [osiegmar/FastCSV](https://github.com/osiegmar/FastCSV) at
`1e6c28f`, done with the `port-to-rust` skill: `StrictCsvParser.consume()`, the
record-scanning state machine, with `materialize` and `cleanDelimiters`. The Java method
calls a JNI library that scans the parser's `char[]` in place and writes events (field,
comment, empty line, error) to an `int[]`. Java replays the events to the callback
handler.

| | Result |
|---|---|
| Original tests (unit + integration), **unmodified**, against Rust | **934 / 934** |
| Differential testing | **1,000,000 inputs read 2 ways (2,000,000 reads), 0 diffs** |
| Mutation check (5 plausible porting bugs) | original suite caught **all 5**; differential caught **all 5** |
| Speed vs HotSpot | **0.6–1.0×**: slower. Keep in Java |

## Design at the boundary

- **No callbacks into Java.** The Java parser calls the handler once per field. Calling
  Java from native code is slow, so Rust records events and Java replays them in order.
- **Zero-copy.** The `char[]`, the state and the event array are accessed with
  `GetPrimitiveArrayCritical`. Escaped quotes are unescaped in the Java array in place,
  as `cleanDelimiters` does.
- **Bounded output.** When the event array is full, the port yields with its state saved
  as at a buffer end, and the parse loop calls it again.
- **Side effects before an exception.** `lines` and `firstField` are fields updated as
  the scan goes; `pos`, `begin` and `status` are written only at the end. On the
  "unexpected character" error, the port writes back exactly the former.

## Why it is slower

FastCSV's scanner is already tight JIT-compiled code. One JNI crossing per record
(pinning three arrays, then the event replay) costs as much as scanning the record. The
port proves equivalence; the numbers say to leave this code in Java.

## Notes

FastCSV's own suite is the strongest in this benchmark: it caught all five
state-machine mutants (most suites caught 0–1 of 5).

Gradle is not used. Main is compiled for Java 17, as upstream does. The tests are
compiled with JDK 21 `--enable-preview` because they use unnamed variables. Dependencies
come from `harness/test-deps.pom.xml`, with versions from `gradle/libs.versions.toml`.

## Reproduce
```bash
git clone https://github.com/osiegmar/FastCSV /tmp/FastCSV && git -C /tmp/FastCSV checkout 1e6c28f
export FASTCSV_SRC=/tmp/FastCSV
harness/run_original_suite.sh          # upstream unit + integration tests: upstream and shim
harness/diff_test.sh 100000 1          # Java vs Rust, String and chunked Reader input
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
