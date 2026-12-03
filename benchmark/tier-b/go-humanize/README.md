# Case study: dustin/go-humanize (Go → Rust)

Port of [dustin/go-humanize](https://github.com/dustin/go-humanize) at `056ccdc`, done with
the `port-to-rust` skill using the **strangler** strategy over cgo. The 19 exported
functions of `bytes.go`, `comma.go`, `ftoa.go`, `si.go`, `number.go` and `ordinals.go` run in
Rust. `big.*`, `times.go` and `english/` stay in Go.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **86 / 86** pass |
| Original fuzz target `FuzzComma` against Rust | 5.8M executions, 0 failures |
| Differential testing, Go vs Rust | **2,000,000 cases, 0 diffs** (10 seeds) |
| Mutation check (tie-rounding bug) | original suite **missed** it; differential **caught** it |
| Speed (native Rust vs native Go) | 0.8×–3.6×; see `results.json` |

## Semantic traps found (each fixed and kept as a regression case)

1. **`math.Log` on amd64 is assembly** that skips subnormal normalization. Unit choice
   uses `floor(Log(x)/Log(base))`, so one ulp changes the output. The assembly is
   ported instruction by instruction.
2. **`math.Pow` / `math.Pow10`** use Go's own algorithms, not libm. Both are ported.
3. **Shortest float digits, ties.** On an exact tie Go picks the even digit and Rust
   rounds up: `800762955373780.25` prints `…780.2` in Go and `…780.3` in Rust. Found by
   differential testing; the original suite passes either way.
4. **`ParseInt` reports the first error in scan order.** Overflow before an invalid `.`
   is a range error, not a syntax error.
5. **`math.NaN()` bits are `0x7FF8000000000001`.**
6. **`strconv.Quote` uses Go's Unicode 15 `IsPrint` table.** The table is generated
   from Go (`harness/gen_isprint.go`).
7. **`\v` is whitespace for Go's `TrimSpace`, not for Rust's `trim_ascii`.** This one
   was a bug in my own fast path, found by review. The generator lacked `\v`, so the
   differential test could not have caught it. The generator now covers it.
8. **Case mapping.** Go's simple mapping turns `İ` into `i`, so `"1 KİB"` parses as KiB.
   Invalid UTF-8 decodes per byte. `ParseBytes` counts runes but slices bytes.
9. **RE2 rules.** `.` stops at a newline and `\s` is ASCII only, which affects
   `ParseSI`'s unit.
10. **`int64(NaN)` is `MinInt64` on amd64.** Rust's `as` gives 0.

## Reproduce
```bash
git clone https://github.com/dustin/go-humanize /tmp/go-humanize && git -C /tmp/go-humanize checkout 056ccdc
export GO_HUMANIZE_SRC=/tmp/go-humanize
harness/run_original_suite.sh          # unmodified Go tests against Rust (cgo shim)
harness/diff_test.sh 200000 1          # Go vs Rust on generated cases
harness/mutation_check.sh              # inject a bug, see which net catches it
harness/bench.sh                       # speed, same inputs
```
