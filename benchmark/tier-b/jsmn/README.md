# Case study: zserge/jsmn (C → Rust)

Port of [zserge/jsmn](https://github.com/zserge/jsmn) at `25647e6`, a header-only JSON
tokenizer, done with the `port-to-rust` skill as a **drop-in C ABI**. jsmn is configured by
macros, so the Rust library exports `jsmn_init`/`jsmn_parse` once per configuration
(`__default`, `__strict`, `__links`, `__strict_links`). A C program switches by compiling
with `-DJSMN_HEADER -Djsmn_parse=jsmn_parse__strict ...` and linking the staticlib; its
source does not change.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **64 / 64** pass (16 tests × 4 configurations) |
| Differential testing, C vs Rust | **2,000,000 inputs, 29.8M parse calls, 0 diffs** (10 seeds) |
| Mutation check (3 plausible porting bugs) | original suite **missed all 3**; differential **caught all 3** |
| Speed (C -O2 vs Rust, same process) | 0.93×–1.21×; see `results.json` |

## Semantic traps

1. **NUL ends the input**, even when `len` says there is more. A port that turns
   `(js, len)` into a slice and loops over it reads on. The original suite passes anyway.
2. **Error paths have side effects.** In strict mode the token for `{` is allocated
   before the "object can't be a key" check returns `INVAL`, so `toknext` has moved.
   Reordering the check (cleaner code) passes the original suite; the differential
   test compares the whole parser state and catches it.
3. **`PART` vs `INVAL`.** A `\u` escape cut off by the end of input means "more data
   may come", not "invalid". Requiring four hex digits up front changes the answer.
4. **Signed `char`.** On x86, bytes ≥ 0x80 inside a primitive compare as negative and
   are rejected like control bytes.
5. **The caller owns the state.** The port works on the C `jsmn_parser` and token array
   in place, so incremental parsing and the `tokens == NULL` counting mode keep working.

## Reproduce
```bash
git clone https://github.com/zserge/jsmn /tmp/jsmn && git -C /tmp/jsmn checkout 25647e6
export JSMN_SRC=/tmp/jsmn
harness/run_original_suite.sh          # upstream tests.c against Rust, 4 configurations
harness/diff_test.sh 200000 1          # C vs Rust, same process
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
