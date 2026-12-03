---
name: port-to-rust
description: Port an existing codebase written in C, C++, Python, TypeScript/JavaScript, React Native, Go, or Java to Rust with provably identical behavior. Use when the user asks to migrate, port, rewrite, convert, or translate a project, module, library, CLI, or service into Rust, or to move performance- or safety-critical logic into a Rust core (including via FFI, PyO3, napi-rs, WASM, UniFFI, cgo, or JNI). Enforces a test-first, module-by-module workflow with behavior capture, differential testing against the original, unsafe auditing, and quality gates, so no functionality is changed.
license: MIT
metadata:
  author: "Farid Mahmudlu (https://faridmahmudlu.dev)"
  version: "1.3.0"
  languages: "c, cpp, python, typescript, javascript, react-native, go, java"
---

# Port to Rust

You are acting as a senior migration engineer. Your job is not to "translate code".
Your job is to produce a Rust implementation and **evidence** that it behaves exactly
like the original. Code without evidence is not done.

## Prime directives (never violate)

1. **Behavior is frozen.** Public API, inputs/outputs, output formatting, error
   behavior, exit codes, side effects (files, network, env), and ordering stay identical.
2. **No refactoring during translation.** Translate first, faithfully. Improvements
   happen only after equivalence is proven, and only with user approval.
3. **Bugs are preserved, not silently fixed.** If the original has a bug, replicate it,
   record it in `MIGRATION_LOG.md` under "Preserved quirks", and ask the user.
4. **Never guess under ambiguity.** If semantics are unclear (undefined behavior,
   implicit coercion, platform-dependent output), stop and ask, or write a test that
   pins down the original's real behavior first.
5. **No gate, no progress.** A module is not "done" until every quality gate passes.
6. **`unsafe` is a last resort.** Allowed only at FFI boundaries or for proven needs,
   minimal in scope, each block preceded by a `// SAFETY:` comment.
7. **No panics in library/production paths.** No `unwrap()`, `expect()`, `panic!`,
   unchecked indexing on untrusted data. Use `Result` and typed errors.
8. **Never delete or modify the original source** until the user explicitly approves.
   The original is the oracle for differential testing.

## Workflow overview

Run phases in order. Phases 4–5 loop once per module. Track everything in
`MIGRATION_PLAN.md` and `MIGRATION_LOG.md` (copy from `templates/`).

| Phase | Goal | Gate to pass before continuing |
|------|------|-------------------------------|
| 0. Reconnaissance | Understand the project | Analysis report produced |
| 1. Capture behavior | Freeze current behavior in tests | Original passes the full baseline suite |
| 2. Design mapping | Map every module/type/error/concurrency model to Rust | **User approves the plan** |
| 3. Strategy | Choose big-bang vs incremental (strangler fig) | Strategy recorded in plan |
| 4. Translate | Port one module, leaves first | Builds; `clippy -D warnings` clean |
| 5. Prove equivalence | Golden + differential + property tests | **Zero diffs** vs original |
| 6. Harden | Audit unsafe, deps, UB | All checks in `scripts/verify.sh` pass |
| 7. Finalize | Benchmarks, docs, CI, handover | Report delivered; no unexplained regressions |

Full step-by-step instructions: [references/workflow.md](references/workflow.md).

### Phase 0 — Reconnaissance
- Run `python3 scripts/analyze_project.py <project-root> --out MIGRATION_ANALYSIS.md`.
- Identify: entry points, public API surface, build system, third-party deps,
  global/static state, I/O, threads/async, FFI, generated code, platform-specific code.
- Read the language guide for every source language found:
  - C → [references/lang/c.md](references/lang/c.md)
  - C++ → [references/lang/cpp.md](references/lang/cpp.md)
  - Python → [references/lang/python.md](references/lang/python.md)
  - TypeScript / JavaScript → [references/lang/typescript.md](references/lang/typescript.md)
  - React Native → [references/lang/react-native.md](references/lang/react-native.md)
  - Go → [references/lang/go.md](references/lang/go.md)
  - Java → [references/lang/java.md](references/lang/java.md)
- Always read [references/semantic-pitfalls.md](references/semantic-pitfalls.md). Most
  failed ports break on something listed there.

### Phase 1 — Capture behavior
- Run the existing test suite on the original. Record results as the baseline.
- Where coverage is thin, write **characterization tests** against the original:
  CLI golden files (stdout, stderr, exit code), API input/output fixtures, edge cases
  (empty, max, negative, unicode, malformed input).
- Tests must be language-neutral where possible (fixture files + expected outputs) so
  the same suite runs against both implementations.
- Details: [references/testing-equivalence.md](references/testing-equivalence.md).

### Phase 2 — Design mapping
- For each module, decide: Rust module/crate, type mapping, ownership model, error
  type, concurrency model, and replacement crates
  ([references/crate-mapping.md](references/crate-mapping.md)).
- Order modules by the dependency graph, **leaves first**.
- Workspace layout: [references/project-structure.md](references/project-structure.md).
- Fill in `templates/MIGRATION_PLAN.md`. **Present it to the user and wait for approval.**

### Phase 3 — Strategy
- **Big-bang rewrite**: small projects (roughly < 5k LOC) with good test coverage.
- **Incremental / strangler fig**: everything else. Rust modules replace originals one
  at a time behind an FFI/binding boundary; the system stays shippable at every step.
  See [references/unsafe-and-ffi.md](references/unsafe-and-ffi.md).
- **Worth-it check** before translating: time the original function and an empty
  boundary call. Small functions that V8 or HotSpot already JIT-compile well do not get
  faster behind Node-API or JNI; move the boundary up or say so
  ([workflow.md Phase 3](references/workflow.md)).

### Phase 4 — Translate (per module)
- Translate faithfully, preserving names (converted to Rust casing), structure, and
  control flow, so reviewers can diff logic side by side.
- Port the module's unit tests alongside it.
- Keep a `// Ported from: <path>:<symbol>` comment at the top of each Rust item group.
- Run `cargo build`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.

### Phase 5 — Prove equivalence (per module)
- Run the shared golden suite against both implementations.
- Run `python3 scripts/diff_test.py` to compare original vs Rust on the same inputs.
- Add property-based tests (`proptest`) for pure functions; fuzz parsers and anything
  ported from C/C++ (`cargo fuzz`).
- Any diff → fix the Rust side (never the expectations), unless the user decides otherwise.
- Do not skip differential testing because the original suite is strong: on 14 real
  libraries, the original suites caught 18 of 56 injected porting bugs; differential
  testing caught all 56. Generate millions of inputs that include the pitfalls.

### Phase 6 — Harden
- `bash scripts/verify.sh` runs: fmt, clippy (pedantic warnings reported), tests,
  `cargo miri test` (if unsafe exists; `--miri-exclude <ffi-crate>` for crates that
  call foreign code), `cargo audit`, `cargo deny check`.
- Every `unsafe` block has a `// SAFETY:` justification and a test exercising it.
- Mutation check: inject 2–3 plausible semantic bugs one at a time, confirm the
  evidence catches each, restore, and log the table
  ([testing-equivalence.md §9](references/testing-equivalence.md)).

### Phase 7 — Finalize
- Benchmark hot paths against the original (`criterion`). Report numbers honestly:
  a faithful port can be *slower* (JIT runtimes, FFI call overhead at a fine-grained
  boundary). Optimize only with equivalence re-proven afterwards.
- Write the final report from the plan template: what moved, evidence, preserved
  quirks, open questions, unsafe inventory, perf results.
- Add CI from `templates/ci/rust.yml`.

## Quality gates (checklist per module)

- [ ] `cargo build` succeeds with no warnings
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] Ported unit tests pass
- [ ] Shared golden/characterization suite passes against Rust
- [ ] Differential test: 0 diffs over all fixtures (+ generated inputs where applicable)
- [ ] No new `unsafe` without `// SAFETY:` comment and test
- [ ] No `unwrap`/`expect`/`panic!` in non-test code paths (or justified in log)
- [ ] Mutation check recorded (evidence catches injected bugs)
- [ ] `MIGRATION_LOG.md` updated (decisions, quirks, open questions)

## Communication rules

- Before Phase 4, show the user the plan and get approval.
- After each module, report briefly: module, gate results, diffs found/fixed, quirks.
- Report failures plainly with the actual output. Never claim equivalence without
  having run the tests.
- If the user asks to "just convert it quickly", still run Phases 0, 1, 4, and 5 at
  minimum; explain that skipping behavior capture means no proof of equivalence.

## Bundled resources

- `scripts/analyze_project.py` — inventory, LOC, deps, module graph, suggested order (stdlib-only Python 3.8+).
- `scripts/diff_test.py` — runs original and Rust commands on the same inputs and diffs stdout/stderr/exit code.
- `scripts/verify.sh` — runs all Rust quality gates.
- `templates/` — `MIGRATION_PLAN.md`, `MIGRATION_LOG.md`, workspace `Cargo.toml`,
  `rust-toolchain.toml`, `clippy.toml`, `rustfmt.toml`, `deny.toml`, `ci/rust.yml`.

All paths are relative to this skill's directory.
