# Case study: kazuho/picojson (C++ → Rust)

Port of [kazuho/picojson](https://github.com/kazuho/picojson) at `111c9be`, a header-only
C++ JSON library, done with the `port-to-rust` skill. Header-only templates have no ABI to
swap, so this is a **rewrite**: value tree, parser (with its pluggable default and null
contexts), and serializer, for both the double-only and `PICOJSON_USE_INT64` builds.
`test.cc` is translated assertion by assertion.

| | Result |
|---|---|
| Original test suite, **translated**, against Rust | **254 / 254** (113 double + 141 INT64, same counts as the C++ run) |
| Differential testing, C++ vs Rust | **2,000,000 inputs × 2 builds, 0 diffs** (10 seeds) |
| Mutation check (4 plausible porting bugs) | original suite **missed all 4**; differential **caught all 4** |
| Speed (g++ -O2 vs Rust) | parse 1.16×, serialize 1.41×, prettify 1.57× |

## Semantic traps

1. **The depth limit is asymmetric.** The default context only spends depth on arrays;
   objects check the budget but never use it. The null context spends a level per
   object and gives one back per member. "Fixing" this passes the original suite.
2. **Overflow is an exception.** `1e999` makes `value(double)` throw
   `std::overflow_error` out of `parse()`; it is not a syntax error.
3. **The number grammar is strtod's.** Any run of `[0-9+-eE.]` that `strtod` consumes
   fully is a number, so `01`, `1.` and `-.5` parse. In the INT64 build `-0` becomes
   the integer `0`.
4. **Output format is `%.17g`,** not shortest round-trip: `0.1` serializes as
   `0.10000000000000001`. Integral values below 2^53 use `%.f`.
5. **Partial results are observable.** Trailing input is not an error (the stop offset
   is returned), and a failed parse leaves the partial tree in the output value.
6. **Strings are bytes.** Bytes ≥ 0x80 pass through unvalidated, `0x7f` is escaped, and
   object keys sort bytewise like `std::map<std::string>`.

## Reproduce
```bash
git clone https://github.com/kazuho/picojson /tmp/picojson && git -C /tmp/picojson checkout 111c9be
export PICOJSON_SRC=/tmp/picojson
harness/run_original_suite.sh          # C++ test.cc counts, then the translated suite against Rust
harness/diff_test.sh 200000 1          # C++ vs Rust, both builds
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
