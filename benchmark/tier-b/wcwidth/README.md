# Case study: jquast/wcwidth (Python → Rust)

Port of the measuring core of [jquast/wcwidth](https://github.com/jquast/wcwidth) at
`9314851` (0.9.6): `wcwidth()` and the grapheme-aware `wcswidth()`, done with the
`port-to-rust` skill. This is a **strangler**: a PyO3 module replaces the two functions,
and `harness/make_shim.py` rebinds them inside an otherwise unchanged copy of the
package, so `width()`, `wrap()`, `clip()` and the rest call Rust too. The Unicode tables
are generated from the package itself (`harness/gen_tables.py`).

| | Result |
|---|---|
| Original test suite, **unmodified**, against Rust | **1975 / 1975** (53 skipped, same as upstream) |
| Differential testing, Python vs Rust | **2,000,000 inputs, 0 diffs** (10 seeds) |
| Mutation check (4 plausible porting bugs) | original suite caught **1 of 4**; differential caught **all 4** |
| Speed vs pure Python (per 60-char string) | **44–57×** on Latin/CJK, 30× emoji and Devanagari; on par with upstream's own C extension |

## Semantic traps

1. **The cache is part of the behavior.** `wcwidth()` is `lru_cache`d, and `1.0`, `True`
   and `1` are the same cache key. A bad `ambiguous_width=1.0` returns a cached answer
   if `(c, ambiguous_width=1)` was asked recently and raises `TypeError` otherwise. In
   upstream, `wcswidth()` refills that cache on every character; the Rust one does not.
   The differential clears the cache per case so results don't depend on history.
2. **`None` is not "missing".** `ambiguous_width=None` raises; an omitted one means 1.
   PyO3's `Option<T>` parameters can't tell them apart, so the binding parses raw
   `*args, **kwargs` and hands anything unusual to the original Python.
3. **Lone surrogates are measured,** not rejected: the binding reads the string's code
   units, not a UTF-8 copy.
4. **Introspection is tested.** Upstream asserts `wcwidth.__module__ == 'wcwidth._wcwidth'`.
5. **Negative `n` measures nothing.** An unsigned cast of `n` measures the whole string
   and passes the original suite.

## Performance note

The first version did two binary searches per character and ran 1.5–3× slower than the
C extension. A 64 K-entry BMP width table, built once from the same search function
(and checked against it for every code point in a test), made it equal or faster.
`width()` stays upstream Python that calls `wcwidth()` per character, so it gains less.

## Reproduce
```bash
git clone https://github.com/jquast/wcwidth /tmp/wcwidth && git -C /tmp/wcwidth checkout 9314851
export WCWIDTH_SRC=/tmp/wcwidth
harness/run_original_suite.sh          # upstream pytest, pure Python and against the shim
harness/diff_test.sh 200000 1          # Python vs Rust
harness/mutation_check.sh              # inject bugs, see which net catches them
harness/bench.sh                       # speed (CEXT_DIR=<clone with the C extension built> adds it)
```
