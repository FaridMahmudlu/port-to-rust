# Detailed Workflow

This file expands each phase in `SKILL.md` into concrete steps. Follow them in order.

## Contents
- Phase 0 — Reconnaissance
- Phase 1 — Capture behavior
- Phase 2 — Design mapping
- Phase 3 — Strategy
- Phase 4 — Translate
- Phase 5 — Prove equivalence
- Phase 6 — Harden
- Phase 7 — Finalize
- Handling problems

---

## Phase 0 — Reconnaissance

1. Run the analyzer:
   ```bash
   python3 <skill>/scripts/analyze_project.py <project-root> --out MIGRATION_ANALYSIS.md
   ```
   Add `--json analysis.json` if you want machine-readable output.
2. Confirm the build works **before** touching anything. Build and run the original
   exactly as its README/CI does. If it does not build, stop and tell the user: you
   cannot prove equivalence against something that does not run.
3. Make an inventory of:
   - **Public surface**: exported functions/classes, CLI flags and subcommands, HTTP
     routes, file formats read/written, env vars read, config files.
   - **Side effects**: filesystem, network, subprocesses, signals, time, randomness.
   - **State**: globals, singletons, statics, caches, thread-locals.
   - **Concurrency**: threads, async/event loop, locks, atomics, callbacks.
   - **Platform-specific code**: `#ifdef`, `sys.platform`, `Platform.OS`.
   - **Generated code**: protobuf, ORMs, codegen — port the generator input, not the output.
4. Read the matching `references/lang/*.md` and `references/semantic-pitfalls.md`.
5. Estimate size and risk per module (LOC, fan-in, unsafe-ish patterns, I/O heaviness).

**Output:** `MIGRATION_ANALYSIS.md`.

## Phase 1 — Capture behavior

Goal: a test suite that defines "correct" independent of implementation language.

1. Run existing tests; save the result summary to `MIGRATION_LOG.md` as the baseline.
   Flaky tests: mark them, never use them as gates.
2. Measure coverage if tooling exists (`gcov/llvm-cov`, `coverage.py`, `c8/istanbul`).
3. Write characterization tests for uncovered public behavior:
   - **CLI**: one directory per case: `cmd` (args), `stdin`, `expected_stdout`,
     `expected_stderr`, `expected_exit`. Generate expectations by running the original.
   - **Library**: JSON/CBOR fixtures of `{input, output}` or `{input, error}` per
     public function; a thin harness in the original language produces them.
   - **Services**: record request/response pairs (status, headers that matter, body).
4. Cover edge cases deliberately: empty input, single element, very large input,
   negative numbers, zero, `NaN`/`Infinity`, unicode (combining marks, emoji, RTL),
   invalid UTF-8, malformed input, missing files, permission errors.
5. Make non-determinism deterministic: fixed seeds, frozen time (`TZ=UTC`, fixed
   clock injection), sorted directory listings — but only where the original allows
   it without code changes. Otherwise compare with normalizers (see
   `testing-equivalence.md`).

**Gate:** the original passes 100% of the baseline suite, run twice (detects flakiness).

## Phase 2 — Design mapping

For **every** module produce a row in the plan:

| Field | Questions to answer |
|------|---------------------|
| Rust location | Which crate/module? (`project-structure.md`) |
| Types | Struct/enum per class/record/union; newtypes for IDs/units |
| Ownership | Who owns each object? Borrowed vs owned vs `Rc`/`Arc`? Cycles? |
| Errors | Which `thiserror` enum? Map every exception/errno/rejection |
| Concurrency | Threads → `std::thread`/`rayon`; async → `tokio`; locks → `Mutex`/`RwLock` |
| Dependencies | Replacement crates (`crate-mapping.md`) with license check |
| Risks | Pitfalls from `semantic-pitfalls.md` that apply |
| Tests | Which golden fixtures cover it |

Rules:
- Keep the module structure 1:1 where possible. Reviewers must be able to compare.
- Prefer `enum` over trait objects for closed sets (tagged unions, variant classes).
- Avoid `Rc<RefCell<_>>` webs. If the original is a graph with cycles, use an arena
  (`Vec` + indices, or `slotmap`) and record the decision.
- Decide numeric types per value from its real range in the original, not by habit.

Order modules by a topological sort of the dependency graph (leaves first). Cycles in
the original graph are ported together as one unit.

**Gate:** present `MIGRATION_PLAN.md` to the user; wait for explicit approval.

## Phase 3 — Strategy

| Situation | Strategy |
|----------|----------|
| < ~5k LOC, good tests, single binary/library | Big-bang: port all, then switch |
| Large codebase, production service | Strangler fig via FFI / bindings |
| Library with external users | Rust core + bindings keeping the original API (PyO3, napi-rs, C ABI) |
| React Native app | Rust core for logic via UniFFI; UI stays in RN (`lang/react-native.md`) |

For strangler fig:
1. Create the Rust workspace next to the original (do not move original files).
2. Expose each ported module through the binding layer with the **same** signature.
3. Switch the original's call sites to the binding, one module at a time, behind a
   build flag or env var so you can A/B the two implementations.
4. Run the full original test suite after each switch.
5. Send inputs the port does not model (rare argument types, locales, engine-dependent
   ranges) to the original code instead of guessing. Count how many calls Rust serves
   and report it.

**Worth-it check (do it before translating).** Each crossing costs ~50–150 ns through
PyO3, Node-API, cgo or JNI, and more when Rust builds host objects. Time one call of the
original function and one empty boundary call. If the function is small and its runtime
JIT-compiles it well (V8, HotSpot), a port cannot be faster at that boundary: move the
boundary up to a coarser API, or tell the user it is better left in the host language.
In the benchmark, 3 of 14 ports (bytes.js, semver4j, FastCSV) ended with that verdict;
the same check found 30–57× gains for pure-Python code (wcwidth).

## Phase 4 — Translate

Per module, in plan order:
1. Copy the module's signature list into a Rust skeleton (`todo!()` bodies are fine
   locally but must not survive the gate).
2. Port types first, then pure functions, then I/O-bound code.
3. Translate control flow faithfully. Preserve evaluation order where side effects
   exist (argument evaluation order differs between languages).
4. Port the module's unit tests; translate assertions exactly.
5. Add `// Ported from: path/to/file.ext:SymbolName` headers.
6. Run:
   ```bash
   cargo fmt --all
   cargo build --all-targets
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test
   ```

Do not:
- Rename public concepts, change parameter order, merge or split functions.
- "Fix" off-by-one, rounding, or ordering behavior.
- Replace an algorithm with a "better" one (sort stability, hash order, float
  summation order all change outputs).

## Phase 5 — Prove equivalence

1. Run the shared golden suite against the Rust build.
2. Run differential tests:
   ```bash
   python3 <skill>/scripts/diff_test.py \
     --original "python3 legacy/main.py" \
     --rust "./target/release/app" \
     --cases tests/golden
   ```
3. For pure functions, add `proptest` tests that call both implementations when
   possible (via a subprocess oracle or bindings), or at least assert invariants.
4. For parsers, decoders, and anything ported from C/C++, add a `cargo fuzz` target
   and run it for a bounded time (e.g. `-max_total_time=300`).
5. Record diff counts in the log. Fix Rust, re-run, until zero.
6. Scale: run millions of generated inputs over several seeds (the benchmark ports
   used 2M per library). Most semantic bugs show up at a rate of a few per 100k cases.
   Generators must include the traps from `semantic-pitfalls.md` (Unicode whitespace,
   lone surrogates, NUL, other scripts' digits, float ties, huge exponents).

**Gate:** 0 diffs. Any accepted difference must be listed under "Approved deviations"
in the log with the user's approval.

## Phase 6 — Harden

Run `bash <skill>/scripts/verify.sh <workspace-root>`. It checks:
- formatting, clippy (deny warnings), tests (all features), docs build
- `cargo miri test` when `unsafe` is present (nightly required; reported if missing)
- `cargo audit` (RUSTSEC advisories) and `cargo deny check` (licenses, bans, sources)
- counts `unsafe`, `unwrap(`, `expect(`, `panic!(`, `todo!(`, `unimplemented!(`

Miri cannot execute foreign calls: pass `--miri-exclude <crate>` for FFI crates and
run their tests under ASan/UBSan instead (see `unsafe-and-ffi.md`).

Fix every finding or record a justification.

Then run the mutation check (`testing-equivalence.md` §9): inject plausible semantic
bugs one at a time, confirm the golden/differential evidence catches each, restore,
and record the table in the log.

## Phase 7 — Finalize

1. Benchmarks: write `criterion` benches for hot paths; benchmark the original with
   its own tooling on the same inputs and machine. Report median and spread.
2. Documentation: crate-level docs, `README` for the Rust workspace, migration notes.
3. CI: copy `templates/ci/rust.yml` into `.github/workflows/` (or translate it to the
   user's CI system).
4. Final report (bottom of `MIGRATION_PLAN.md`): modules ported, evidence (test counts,
   diff counts, fuzz time), unsafe inventory, preserved quirks, approved deviations,
   performance, remaining work.
5. Ask the user before removing or archiving the original code.

## Handling problems

| Problem | Action |
|--------|--------|
| Original has undefined behavior (C/C++) | Pin down observed behavior with a test on the real target; ask user whether to replicate or define it |
| No Rust equivalent for a dependency | Options: bind the original via FFI, port the subset used, or pick a crate with a documented behavior diff. Ask user |
| Dynamic feature with no static equivalent (`eval`, monkey patching, reflection) | List all call sites, enumerate actual runtime uses, model them as an enum or registry |
| Performance regression | Profile (`cargo flamegraph`; for PyO3/napi hybrids, profile the host-language shell too) before changing anything; optimize only after equivalence holds, keep the faithful version as a test reference, and re-run all evidence |
| Test passes in original but is flaky | Exclude from gates, document, ask user |
| Scope creep request mid-port ("also add feature X") | Finish and prove the port first; do new features afterwards |
