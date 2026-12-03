# Case study: nemtrif/utfcpp (C++ → Rust)

Port of [nemtrif/utfcpp](https://github.com/nemtrif/utfcpp) at `161c216`, a header-only
C++ UTF-8/16/32 library, done with the `port-to-rust` skill. The checked API (`core.h`,
`checked.h`) is ported. Header-only templates have no ABI, so this uses a **strangler
shim**: `harness/make_shim.py` copies the upstream headers and replaces the bodies of 19
checked-API functions with calls into the Rust C ABI. Upstream's own tests compile
against the shim **unmodified**.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **76 / 76** test cases (checked API; the 22 unchecked-API cases run against C++) |
| Differential testing, C++ vs Rust | **2,000,000 inputs, 0 diffs** (10 seeds, every checked function per input) |
| Mutation check (4 plausible porting bugs) | original suite caught **1 of 4**; differential caught **all 4** |
| Speed (g++ -O2 vs Rust, 1 MB text) | replace_invalid 1.18×, utf8to16 1.14×, utf16to8 1.11×, is_valid 0.87×, distance 0.86× |

## Semantic traps

1. **Two decoders that disagree.** The validator (`find_invalid`, `is_valid`,
   `replace_invalid`) rejects an overlong 2-byte lead before it reads the trail byte;
   the decoder (`next`, `prior`, `distance`, conversions) reads the trail first. So
   `"\xC0"` is `invalid_utf8` to one and `not_enough_room` to the other. Merging them
   into one decoder passes the original suite.
2. **Failure moves the iterator.** When `prior()` throws, the iterator stays where the
   lead-byte search stopped. Restoring it looks safer and passes the suite.
3. **Payloads are part of the contract.** `invalid_code_point` from the validating path
   carries `0`, not the decoded value.
4. **Partial output is observable.** Conversions append as they go; when they throw,
   what was written stays written.

## Performance note

The two slower functions are the ones where the C++ loop is already minimal. `is_valid`
uses `std::str::from_utf8` (its `valid_up_to` equals `find_invalid` on every input, and
a reference implementation is kept and cross-checked); `distance` has an ASCII fast
path. Both stay within 15% of C++.

## Reproduce
```bash
git clone https://github.com/nemtrif/utfcpp /tmp/utfcpp && git -C /tmp/utfcpp checkout 161c216
export UTFCPP_SRC=/tmp/utfcpp
harness/run_original_suite.sh          # upstream tests/*.cpp, unmodified, against the shim
harness/diff_test.sh 200000 1          # C++ vs Rust
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
