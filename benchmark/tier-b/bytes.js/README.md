# Case study: visionmedia/bytes.js (JavaScript → Rust)

Port of [visionmedia/bytes.js](https://github.com/visionmedia/bytes.js) at `9ddc13b`, done
with the `port-to-rust` skill. `bytes.format` and `bytes.parse` are rebound to a
Node-API addon (napi-rs); upstream's `index.js` is otherwise unchanged, and arguments of
types the library does not document go to the original functions.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **30 / 30** |
| Differential testing | **2,000,000 inputs, 0 diffs** |
| Mutation check (5 plausible porting bugs) | original suite caught **0 of 5**; differential caught **all 5** |
| Speed vs V8 | **0.6–1.1×**: slower. Keep this library in JavaScript |

## Semantic traps

1. **`toFixed` is not `{:.*}`.** It rounds the exact binary value, switches to exponent
   form at 1e21 and throws `RangeError` past 100 digits.
2. **`/i` without `u` is not Unicode case folding.** The Kelvin sign (U+212A) does not
   match `k` in JavaScript; it does with Rust's `(?i)`.
3. **The unit table is a plain object.** `'constructor'` is an inherited key and is
   accepted as a unit (`format` gives `NaNconstructor`).
4. **Upstream quirks a port must keep:** `format(1.2e30, {unit: 'b'})` is `'1.2e+3b'`,
   `'1.050KB'` keeps its trailing zero, `format(-0.001)` is `'-0B'`.

## Why it is slower

One Node-API call costs about 130 ns. V8 runs the whole JIT-compiled `format` in about
the same time. Rust only wins when the work per call is much larger than the boundary.
That is the skill's "is a port worth it" check working as intended.

## Reproduce
```bash
git clone https://github.com/visionmedia/bytes.js /tmp/bytes.js && git -C /tmp/bytes.js checkout 9ddc13b
(cd /tmp/bytes.js && npm install)
export BYTES_SRC=/tmp/bytes.js
harness/run_original_suite.sh          # upstream mocha suite against the shim
harness/diff_test.sh 200000 1          # JavaScript vs Rust
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed
```
