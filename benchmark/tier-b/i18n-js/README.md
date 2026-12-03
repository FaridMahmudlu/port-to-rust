# Case study: fnando/i18n (TypeScript → Rust)

Port of the number helpers of [fnando/i18n](https://github.com/fnando/i18n) (i18n-js) at
`a570c03`, done with the `port-to-rust` skill: `formatNumber` and `numberToDelimited`,
with the parts of bignumber.js they use (parsing, `toFixed` with 7 rounding modes,
`toString`). These two helpers sit under `numberToCurrency`, `numberToPercentage`,
`numberToHuman`, `numberToHumanSize` and `numberToRounded`. A copy of the repository has
the helpers call a Node-API addon. The originals stay, renamed, for inputs the port does
not model.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **190 / 190** |
| Differential testing | **2,000,000 inputs, 0 diffs** (96% of calls served by Rust) |
| Mutation check (5 plausible porting bugs) | original suite caught **0 of 5**; differential caught **all 5** |
| Speed vs V8 + bignumber.js | **1.2–2.0×** faster |

## Semantic traps

1. **Shortest float digits can tie.** `-1390513421501964.2` lies exactly halfway between
   two 17-digit decimals. JavaScript picks the even digit (`…964.2`); Rust's `{:e}` rounds
   up (`…964.3`). Found by the differential test; fixed with `ryu-js`, which follows the
   ECMAScript rule.
2. **V8's `10 ** k` is not correctly rounded.** `10 ** 26 !== 1e26` (also k = 29, 34,
   36, …). The original builds its negative-precision rounder from it, so results above
   1e22 depend on the engine. The port leaves those calls to JavaScript.
3. **`String.prototype.replace` patterns.** Format, unit and separator strings pass
   through `replace`, so `$&`, `` $` ``, `$'` and `$$` inside them are substitution
   patterns. A unit of `$&` prints `%u`.
4. **`replace('-', '')` replaces once.** An exponent's `-` survives when the number has
   no sign.
5. **A float inside an exact pipeline.** `digitCount` uses `Math.log10` on a double.

## Reproduce
```bash
git clone https://github.com/fnando/i18n /tmp/i18n && git -C /tmp/i18n checkout a570c03
(cd /tmp/i18n && npm install)
export I18N_SRC=/tmp/i18n
harness/run_original_suite.sh          # upstream vitest suite: upstream copy and shim
harness/diff_test.sh 200000 1          # TypeScript vs Rust, same vitest pipeline
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
