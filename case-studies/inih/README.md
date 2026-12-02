# Case study: benhoyt/inih (C → Rust)

Port of [benhoyt/inih](https://github.com/benhoyt/inih) @ `18d8e28` following the
`port-to-rust` skill, using the strangler-fig strategy (safe core + drop-in C ABI).

| Path | Content |
|------|---------|
| `MIGRATION_PLAN.md`, `MIGRATION_LOG.md` | plan, decisions, evidence, mutation check, performance |
| `rust/crates/inih` | safe Rust port (`#![forbid(unsafe_code)]`), all `INI_*` options as `Config` |
| `rust/crates/inih-ffi` | same C symbols as `ini.h`; configured with the same `-D` flags |
| `harness/run_original_suite.sh` | links inih's **unmodified** C test programs to the Rust library, diffs all 16 baselines |
| `harness/fuzz_diff.sh`, `dump.c`, `gen_inputs.py` | differential fuzzing C vs Rust over 16 configurations |
| `harness/bench.c`, `rust/crates/inih/examples/bench.rs` | throughput benchmarks |

## Results
- **16/16** original baselines reproduced (including custom allocator call sequence and `-3` read error).
- **1.34M** differential parses across 16 configurations: 0 diffs. ASan+UBSan: 0 errors.
- Mutation check: a `\v`-whitespace bug passes the original suite but is caught by differential fuzzing.
- Performance: Rust via C ABI ≈ C (221 vs 215 MB/s); native Rust API 357 MB/s.

## Reproduce
```bash
git clone https://github.com/benhoyt/inih /tmp/inih && (cd /tmp/inih && git checkout 18d8e28)
export INIH_SRC=/tmp/inih
bash harness/run_original_suite.sh
bash harness/fuzz_diff.sh 3000 1
(cd rust && cargo test && bash ../../../skills/port-to-rust/scripts/verify.sh . --no-miri)
```
