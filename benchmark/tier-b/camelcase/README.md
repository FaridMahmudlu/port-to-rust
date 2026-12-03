# Case study: sindresorhus/camelcase (JavaScript → Rust)

Port of [sindresorhus/camelcase](https://github.com/sindresorhus/camelcase) at `3284282`,
done with the `port-to-rust` skill. The default export is wrapped. Root-locale calls go
to a Node-API addon. Locale-specific casing (Turkish, Azeri, Lithuanian, Greek), invalid
locales and non-string array elements stay in JavaScript.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **33 / 33** |
| Differential testing | **2,000,000 inputs, 0 diffs** |
| Mutation check (5 plausible porting bugs) | original suite caught **4 of 5**; differential caught **all 5** |
| Speed vs V8 | **1.4–2.1×** faster |

## Semantic traps

1. **Final sigma.** `toLowerCase` turns a word-final `Σ` into `ς`; `char::to_lowercase`
   works per character and does not.
2. **`\p{Lu}` is not `char::is_uppercase`.** The latter also includes Other_Uppercase
   (Roman numerals, circled letters).
3. **`\p{Nd}` covers every script's digits**, not just ASCII.
4. **Unicode version follows the engine.** The tables are generated from Node itself
   (ICU 78.3, Unicode 17.0) by `harness/gen_tables.mjs`, not taken from Rust's `char`.
5. **Regex backtracking is behavior.** A separator run followed by `_` backtracks in the
   original; an atomic match changes the output.
6. **`trim()` whitespace.** The JavaScript set includes U+FEFF and excludes U+0085,
   the reverse of `char::is_whitespace`.

## Reproduce
```bash
git clone https://github.com/sindresorhus/camelcase /tmp/camelcase && git -C /tmp/camelcase checkout 3284282
export CAMELCASE_SRC=/tmp/camelcase
harness/run_original_suite.sh          # upstream node:test suite against the shim
harness/diff_test.sh 200000 1          # JavaScript vs Rust
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
