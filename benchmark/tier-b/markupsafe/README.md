# Case study: pallets/markupsafe (Python → Rust)

Port of [pallets/markupsafe](https://github.com/pallets/markupsafe) at `4e11127`, done
with the `port-to-rust` skill. markupsafe already has a seam for native code: an optional
C module, `markupsafe._speedups`. The Rust module is installed **at that seam**, and
`Markup.striptags` is rebound to Rust's tag scanner and whitespace collapse. Upstream's
conftest runs every test once per backend, so the unmodified suite exercises both the
Python fallback and Rust.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **79 / 79** (each test against `_native` and Rust) |
| Differential testing | **2,000,000 inputs, 0 diffs** against pure Python **and** against upstream's C module |
| Mutation check (4 plausible porting bugs) | original suite caught **1 of 4**; differential caught **all 4** |
| Speed vs pure Python | escape 1.3–1.6×, striptags 2.0×; vs upstream's C module: escape on par, striptags 2.1× |

## Semantic traps

1. **Python whitespace is not Rust whitespace.** `" ".join(value.split())` splits on
   U+001C..U+001F too; `char::is_whitespace` doesn't. Using it passes the original suite.
2. **Unclosed markup stops the scan.** An unclosed tag or comment and everything after
   it are kept as text.
3. **`<!-->` is not a comment.** The search for `-->` starts after `<!--`.
4. **Identity and storage kind.** When nothing needs escaping, the C seam returns the
   same object; results keep the input's storage kind. The Rust module does both.
5. **Module init is tested.** `test_ext_init` re-imports the extension and expects a new
   module object (PEP 489 multi-phase init). PyO3 0.25 fails it; PyO3 0.30 passes.

## Reproduce
```bash
git clone https://github.com/pallets/markupsafe /tmp/markupsafe && git -C /tmp/markupsafe checkout 4e11127
export MARKUPSAFE_SRC=/tmp/markupsafe
harness/run_original_suite.sh          # upstream pytest, pure Python and against the shim
harness/diff_test.sh 200000 1          # Python (and CEXT_DIR's C module) vs Rust
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
