# Case study: vdurmont/semver4j (Java → Rust)

Port of the version parser of [vdurmont/semver4j](https://github.com/vdurmont/semver4j)
at `7653e41` (the `Semver` constructor, for all five version types), done with the
`port-to-rust` skill. `new Semver(value, type)` calls a JNI library. Rust returns numbers
and offsets in an `int[]`, and Java slices the original `String`. Every field, exception
message and `Integer` object is built exactly as before.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **279 / 279** |
| Differential testing | **2,000,000 inputs, 0 diffs** (parse results and 10 API calls each) |
| Mutation check (6 plausible porting bugs) | original suite caught **1 of 6**; differential caught **all 6** |
| Speed vs HotSpot | **0.4–0.9×** for plain versions; **2.4×** for NPM wildcards. Keep in Java |

## Semantic traps

1. **`String.split` drops trailing empty strings.** `"1.2.3."` is a valid STRICT version.
2. **`Integer.valueOf` takes any Unicode Nd digit.** `"١.٢.٣"` parses as 1.2.3. The digit
   table is generated from the JDK itself (`harness/GenTables.java`).
3. **`String.trim()` is not Unicode trimming.** It strips every code unit ≤ U+0020
   (NUL included) and keeps NBSP.
4. **A `-` inside the build is not a pre-release.** The first `-` counts only if it
   comes before the first `+`.
5. **Upstream bug, kept on purpose.** `isEqualTo` compares `Integer` objects with `!=`.
   `Integer.valueOf` caches −128..127, so
   `new Semver("128.0.0", NPM).isEqualTo("128.0.0")` is **false** (127.0.0 is true). A
   port that hands back `int`s and compares values would silently "fix" it. The shim
   boxes with `Integer.valueOf`, like the original.
6. **Differential testing on the JVM.** After many exceptions, C2's
   `OmitStackTraceInFastThrow` throws message-less `NullPointerException`s at a
   timing-dependent point. Both sides run with `-XX:-OmitStackTraceInFastThrow`.

## Build notes

The pom targets Java 1.7, which current JDKs cannot compile. The harness compiles with
`javac --release 8` against the pom's own test dependencies. mockito-all 1.10 needs
`--add-opens java.base/java.lang=ALL-UNNAMED` on JDK 17+; without it, 6 tests fail on
upstream too.

## Reproduce
```bash
git clone https://github.com/vdurmont/semver4j /tmp/semver4j && git -C /tmp/semver4j checkout 7653e41
export SEMVER4J_SRC=/tmp/semver4j
harness/run_original_suite.sh          # upstream JUnit suite: upstream and shim
harness/diff_test.sh 200000 1          # Java vs Rust
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
