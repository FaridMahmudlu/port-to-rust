# Case study: kokke/tiny-AES-c (C → Rust)

Port of [kokke/tiny-AES-c](https://github.com/kokke/tiny-AES-c) at `2385675` (AES-128/192/256
in ECB, CBC and CTR modes), done with the `port-to-rust` skill as a **drop-in C ABI**. The
key size is a compile-time choice in C, so every `AES_*` function is exported once per key
size (`__128`, `__192`, `__256`). A C program switches with `-D` renames and links the
staticlib instead of compiling `aes.c`.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **19 / 19** pass (3 key sizes) |
| Differential testing, C vs Rust | **6,000,000 call sequences, 27.0M API calls, 0 diffs** (10 seeds) |
| Mutation check (3 plausible porting bugs) | original suite **missed 2 of 3**; differential **caught all 3** |
| Speed (C -O2 vs Rust, same process) | 0.86×–1.26×; see `results.json` |

## Findings

1. **A bug in the upstream test.** `test_encrypt_ecb_verbose` passes a 16-byte key to
   the AES-192/256 builds, which read 24/32 bytes (AddressSanitizer:
   stack-buffer-overflow). Its output there depends on stack garbage, so it is compared
   only for AES-128; the 18 pass/fail verdicts are checked for all sizes.
2. **CBC rounds lengths up.** `AES_CBC_*_buffer` with a length that is not a multiple of
   16 processes the partial block as a whole one and touches the bytes past `length`.
   The safe Rust API rejects such lengths; the C ABI keeps C's footprint. A port that
   rounds down passes the original suite.
3. **CTR counter semantics.** The IV is a 128-bit big-endian counter that wraps to zero,
   and each call starts a fresh keystream block (leftover keystream is dropped). A
   64-bit counter passes the original suite; the differential test feeds IVs at the wrap.
4. **Performance trap.** Key expansion first ran 4–8× slower than C: the previous word
   was stored and read back each iteration, a loop-carried dependency through memory.
   Keeping it in a local fixed it (0.86× of C now).

Neither the original nor the port is constant-time. This is a porting benchmark, not a
recommendation to use either for new code.

## Reproduce
```bash
git clone https://github.com/kokke/tiny-AES-c /tmp/tiny-AES-c && git -C /tmp/tiny-AES-c checkout 2385675
export TINY_AES_SRC=/tmp/tiny-AES-c
harness/run_original_suite.sh          # upstream test.c against Rust, 3 key sizes
harness/diff_test.sh 200000 1          # C vs Rust, same process
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
python3 harness/gen_tables.py $TINY_AES_SRC/aes.c | diff - rust/src/tables.rs   # tables match aes.c
```
