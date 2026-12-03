# Case study: react-navigation (TypeScript → Rust)

Port of two leaf modules of `@react-navigation/core` in
[react-navigation/react-navigation](https://github.com/react-navigation/react-navigation)
at `e67585d`, done with the `port-to-rust` skill: `getPatternParts` (the path-pattern
parser behind deep linking) and the bundled `query-string` `parse`/`stringify`. Both
modules call a Node-API addon. `getStateFromPath` and `getPathFromState` stay in
TypeScript, so all their tests run through Rust.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **390 / 390** |
| Differential testing | **2,000,000 inputs, 0 diffs** (84% of calls served by Rust) |
| Mutation check (5 plausible porting bugs) | original suite caught **4 of 5**; differential caught **all 5** |
| Speed vs V8 | pattern parsing **1.7–3.3×**, malformed queries **9.3×**; short queries and stringify **0.4–0.9×** |

## Semantic traps

1. **`decodeURIComponent` is strict.** It throws on overlong UTF-8 and on encoded
   surrogates, and query-string then decodes the value piece by piece. A lenient decoder
   (`from_utf8_lossy`) passes most of the suite.
2. **`trim()` whitespace.** JavaScript trims U+FEFF and keeps U+0085, the reverse of
   `char::is_whitespace`. This is the one mutant the original suite missed.
3. **Escapes inside a param regex.** `\)` does not close `:id(\d+\))`.
4. **`[]` is not `null`.** `stringify({a: []})` drops the key; `{a: null}` writes `a`.
5. **Null-prototype results.** `parse` returns `Object.create(null)` objects; the shim
   rebuilds them that way.

## Design at the boundary

The first binding returned `#[napi(object)]` structs and `Vec`s. It was correct, but
**4× slower than the JavaScript** it replaced: building JS objects from Rust costs more
than parsing. The final binding:

- **JS owns the output buffer.** A reusable `Int32Array` is passed in, and Rust writes 5
  integers per part (offsets, lengths, flags). If it is too small, Rust returns the
  needed size and JS retries.
- **One string back.** `parse` returns all keys and values concatenated; the `Int32Array`
  holds their lengths and JS slices.

The raw cost of `getPatternParts` fell from 1212 to 287 ns and `parse` from 2050 to 498 ns.

## Reproduce
```bash
git clone https://github.com/react-navigation/react-navigation /tmp/rn && git -C /tmp/rn checkout e67585d
export RN_SRC=/tmp/rn
harness/run_original_suite.sh          # upstream jest tests: upstream copy and shim
harness/diff_test.sh 200000 1          # TypeScript vs Rust, same jest pipeline
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
