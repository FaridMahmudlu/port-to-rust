# Case study: vercel/ms (TypeScript → Rust)

Port of [vercel/ms](https://github.com/vercel/ms) @ `4ff48ce` (184 LOC, 167 Jest tests)
done by following the `port-to-rust` skill phase by phase.

| File | Content |
|------|---------|
| `MIGRATION_PLAN.md` | Phase 2 plan: surface, risks, mapping |
| `MIGRATION_LOG.md` | decisions, preserved quirks, evidence, performance |
| `harness/oracle.mjs` | runs the original on JSON-lines requests |
| `harness/gen_cases.py` | deterministic generator of the golden cases |
| `harness/port_jest_tests.py` | mechanical Jest → Rust test translation |
| `harness/bench.mjs` | benchmark of the original |
| `golden/` | 11,400+ requests with outputs recorded from the original |
| `rust/` | the Rust crate (`ms`), `ms-oracle` binary, ported tests, bench example |

## Results
- 144/144 ported tests, 0 diffs on 11,400+ golden requests and on 251,574 random stress requests.
- Real bug found by differential testing and fixed: Rust breaks shortest-float ties differently
  from JS/Python (`-252687581194786.125` → JS `…786.12`, Rust `…786.13`).
- Faithful port was slower than V8; after Phase 7: `parse` ~3× faster, `format` on par.

## Reproduce
```bash
git clone https://github.com/vercel/ms /tmp/ms && (cd /tmp/ms && git checkout 4ff48ce)
export MS_SRC=/tmp/ms/src/index.ts                       # Node 22+ (type stripping)
(cd rust && cargo test && cargo build --release --features oracle)
python3 ../../skills/port-to-rust/scripts/diff_test.py \
  --original "bash harness/run_original.sh" --rust rust/target/release/ms-oracle --cases golden
(cd rust && cargo run --release --example bench); node --experimental-strip-types harness/bench.mjs "$MS_SRC"
```
