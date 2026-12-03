# Case study: hashicorp/go-version (Go → Rust)

Port of [hashicorp/go-version](https://github.com/hashicorp/go-version) at `5ca63ba`, done
with the `port-to-rust` skill using the **strangler** strategy over cgo. Version parsing,
`Compare`, constraint parsing and checking, and constraint sorting run in Rust. The
`Version`/`Constraint` structs, `String()` and the JSON/SQL glue stay in Go.

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **37 / 37** pass |
| Differential testing, Go vs Rust | **2,000,000 cases, 0 diffs** (10 seeds) |
| Mutation check (2 plausible porting bugs) | original suite **missed both**; differential **caught both** |
| Speed (native Rust vs native Go) | 0.7×–11.4×; see `results.json` |

## Semantic traps found

1. **`Compare` is not transitive** for some prerelease inputs. Go's `sort.Stable`
   (insertion sort + SymMerge) just produces some order; Rust's `sort_by` detects the
   broken total order and **panics**. `sort.Stable` is ported exactly (`go_stable`).
   The original suite passes with `sort_by`; the differential run crashes on it.
2. **`\s` differs between RE2 and the `regex` crate.** RE2's `\s` is `[\t\n\f\r ]`; the
   crate's ASCII `\s` also matches `\v`. The class is spelled out. The original suite
   passes either way; the differential finds ~1,100 diffs per 100k cases.
3. **Bytes, not strings.** Go's `regexp` accepts invalid UTF-8, so the patterns run
   with `regex::bytes` and `(?-u)`.
4. **Error text is API.** Segment overflow returns the `strconv.ParseInt` message;
   it is reproduced byte for byte (shared with the go-humanize port).
5. **Old toolchains.** `go.mod` says `go 1.16`, so the bridge cannot use
   `unsafe.StringData` and reads the string header instead.

## Reproduce
```bash
git clone https://github.com/hashicorp/go-version /tmp/go-version && git -C /tmp/go-version checkout 5ca63ba
export GO_VERSION_SRC=/tmp/go-version
harness/run_original_suite.sh          # unmodified Go tests against Rust (cgo shim)
harness/diff_test.sh 200000 1          # Go vs Rust on generated cases
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed, same inputs
```
