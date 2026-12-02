<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/banner-dark.svg">
  <img alt="port-to-rust: an agent skill that ports projects to Rust and proves nothing changed" src="docs/assets/banner-light.svg">
</picture>

[![CI](https://github.com/FaridMahmudlu/port-to-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/FaridMahmudlu/port-to-rust/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/FaridMahmudlu/port-to-rust?color=c2410c&label=release)](https://github.com/FaridMahmudlu/port-to-rust/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-6e40c9.svg)](skills/port-to-rust/SKILL.md)
[![Languages](https://img.shields.io/badge/from-C%20%C2%B7%20C%2B%2B%20%C2%B7%20Python%20%C2%B7%20TS%20%C2%B7%20RN%20%C2%B7%20Go%20%C2%B7%20Java-555.svg)](#supported-languages)

<sub>by <a href="https://faridmahmudlu.dev">Farid Mahmudlu</a></sub>

**[Why](#why) · [Evidence](#evidence) · [How it works](#how-it-works) · [Install](#installation) · [Usage](#usage) · [Case studies](case-studies/)**

</div>

---

## Why

Most "convert this to Rust" attempts fail quietly. Floor division rounds differently,
dictionary order changes, floats print differently, a `strtok` quirk disappears. The
code compiles, the happy path works, and the bug ships.

**port-to-rust** turns an AI coding agent into a careful migration engineer. Before it
writes any Rust, it records how the original behaves. Then it ports one module at a
time, and a module counts as done only when tests show it behaves exactly like the
original.

## Evidence

The skill was run end to end on three real open-source projects. Every number below
comes from the plans, logs and harnesses in [`case-studies/`](case-studies/).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/stats-dark.svg">
  <img alt="3 real projects, 2.6M differential comparisons, 0 behavior differences, 759 original tests passing on Rust" src="docs/assets/stats-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/evidence-dark.svg">
  <img alt="Differential testing: inih 1.34M comparisons, python-semver 1.00M, vercel/ms 263k; 0 differences in each" src="docs/assets/evidence-light.svg">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/speed-dark.svg">
  <img alt="Speed vs the original, log scale: python-semver _nat_cmp 3.5x faster, ms parse 3.4x, compare 1.7x, inih native 1.7x, C ABI and semver parse about the same, ms format 1.3x slower" src="docs/assets/speed-light.svg">
</picture>

<details>
<summary><b>Table view of the charts</b></summary>

| Project | Source | Strategy | Proof of equivalence | Performance vs original |
|---------|--------|----------|----------------------|-------------------------|
| [vercel/ms](case-studies/ms/) | TypeScript | full port, crate | 144/144 ported Jest tests; 0 diffs in 11,400 golden + 251,574 stress requests | `parse` 3.4× faster than Node; `format` ~1.3× slower (tens of ns either way) |
| [benhoyt/inih](case-studies/inih/) | C | strangler: safe core + drop-in C ABI | **unmodified** C test suite 16/16 against Rust; 1.34M differential parses, 0 diffs; ASan/UBSan clean | C ABI ≈ C; native Rust API 1.7× faster |
| [python-semver](case-studies/python-semver/) | Python | strangler via PyO3 | **unmodified** pytest suite 599/599 against the hybrid; 1M differential operations, 0 diffs | `compare` 1.7×, `_nat_cmp` 3.5× faster; `parse` unchanged (Python shell dominates) |

</details>

> [!IMPORTANT]
> **Mutation check.** In two of the three ports, a bug deliberately injected into the
> port passed the original test suite, even at 100% line coverage in
> python-semver. Only differential testing caught it. That is why the skill does not
> accept "the tests pass" as proof.

Findings that went back into the skill: float shortest-digit ties (Rust vs JS/Python),
JS `/i` case folding without `u`, C `isspace` and `\v`, Python `$` before a final
newline, Unicode `Nd` digits and Unicode-version mismatches, lone surrogates, and FFI
boundary granularity.

## How it works

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/workflow-dark.svg">
  <img alt="Eight phases: Recon, Capture, Design, Strategy, Translate, Prove, Harden, Finalize; each ends at a gate" src="docs/assets/workflow-light.svg">
</picture>

| Phase | What happens | Gate |
|------:|--------------|------|
| 0 | Analyze the project: languages, dependencies, module graph, risk markers | Report produced |
| 1 | Freeze behavior: baseline tests plus golden/characterization tests | Original passes 100% |
| 2 | Map every module, type, error, and dependency to Rust | **User approves the plan** |
| 3 | Choose a strategy: big-bang, or incremental via FFI / PyO3 / napi-rs / UniFFI / cgo / JNI | Recorded |
| 4 | Translate one module, leaves first, with no refactoring | Builds, `clippy -D warnings` clean |
| 5 | Prove equivalence: golden + differential + property tests, fuzzing | **0 diffs** |
| 6 | Harden: unsafe audit, Miri, `cargo audit`, `cargo deny` | All checks pass |
| 7 | Finalize: benchmarks, CI, final report | Delivered |

**Ground rules.** Behavior is frozen. No refactoring during translation. Bugs in the
original are preserved and reported, not silently fixed. The agent asks instead of
guessing. No `unsafe` without a `// SAFETY:` justification. The original is never
deleted.

## Supported languages

| Source | Typical strategy | Language guide |
|--------|------------------|----------------|
| C | strangler with a drop-in C ABI, or full port | [`lang/c.md`](skills/port-to-rust/references/lang/c.md) |
| C++ | `cxx` bridge, module by module | [`lang/cpp.md`](skills/port-to-rust/references/lang/cpp.md) |
| Python | PyO3 extension behind the existing API | [`lang/python.md`](skills/port-to-rust/references/lang/python.md) |
| TypeScript / JavaScript | full port, or napi-rs / WebAssembly | [`lang/typescript.md`](skills/port-to-rust/references/lang/typescript.md) |
| React Native | Rust core via UniFFI; the UI stays in RN | [`lang/react-native.md`](skills/port-to-rust/references/lang/react-native.md) |
| Go | full port per package, or cgo C ABI | [`lang/go.md`](skills/port-to-rust/references/lang/go.md) |
| Java | JNI / FFM / UniFFI, class by class | [`lang/java.md`](skills/port-to-rust/references/lang/java.md) |

Each guide lists the language's silent-behavior traps (integer overflow, string
formatting, map order, Unicode, error messages) with the Rust code that reproduces them.

## What's inside

```
skills/port-to-rust/
├── SKILL.md                        # entry point: directives, phases, gates
├── references/
│   ├── workflow.md                 # step-by-step for every phase
│   ├── semantic-pitfalls.md        # ~13 categories of silent behavior changes
│   ├── testing-equivalence.md      # golden, differential, property, fuzz testing
│   ├── unsafe-and-ffi.md           # strangler-fig migration, C ABI, PyO3, napi-rs, UniFFI
│   ├── crate-mapping.md            # library → crate equivalents
│   ├── project-structure.md        # workspace layout, lints, profiles
│   └── lang/{c,cpp,python,typescript,react-native,go,java}.md
├── scripts/
│   ├── analyze_project.py          # inventory + dependency graph + porting order
│   ├── diff_test.py                # original vs Rust: stdout/stderr/exit code
│   └── verify.sh                   # fmt, clippy, tests, docs, miri, audit, deny
└── templates/                      # MIGRATION_PLAN/LOG, Cargo workspace, lints, CI
```

The scripts need only Python 3.8+ (standard library) and Bash, so they run wherever
the agent does.

## Installation

The skill uses the open **Agent Skills** format (`SKILL.md` with YAML frontmatter).
Agents that support it discover it automatically.

### Any agent: one script

```bash
git clone https://github.com/FaridMahmudlu/port-to-rust.git
cd your-project
/path/to/port-to-rust/install.sh                 # this project, all agents
/path/to/port-to-rust/install.sh --global        # every project, current user
/path/to/port-to-rust/install.sh --agent codex   # a specific agent
```
On Windows: `.\install.ps1` (same options: `-Global`, `-Agent`, `-AgentsMd`, `-Uninstall`).

This installs the skill into `.agents/skills/port-to-rust/` (the shared, cross-agent
location) and links `.claude/skills/port-to-rust` to it.

| Agent | Where the skill is read from |
|-------|------------------------------|
| Claude Code | `.claude/skills/` · `~/.claude/skills/` · or as a plugin (below) |
| OpenAI Codex | `.agents/skills/` · `~/.agents/skills/` |
| Cursor | `.agents/skills/` · `.cursor/skills/` (also reads `.claude/skills/`) |
| Gemini CLI | `.gemini/skills/` or `.agents/skills/` |
| GitHub Copilot (agent mode / CLI) | `.github/skills/` · `.agents/skills/` · `.claude/skills/` · `~/.copilot/skills/` |
| Agents without skill support (Aider, Cline, Windsurf, …) | run `install.sh --agents-md`; adds a pointer to `AGENTS.md` |

Agent tools change quickly. If your agent does not pick up the skill, check its
documentation for its current skills folder and copy `skills/port-to-rust/` there.

### Claude Code plugin

```
/plugin marketplace add FaridMahmudlu/port-to-rust
/plugin install port-to-rust@port-to-rust
```

### Claude.ai / Claude API

Zip the `skills/port-to-rust` folder and upload it as a custom skill in Claude's
settings, or upload it through the Skills API.

## Usage

Just ask, for example:

> Port this project to Rust. Behavior must stay exactly the same.

> Move the pricing logic of our React Native app into a Rust core.

> Replace `src/parser.c` with Rust, keeping the C API so the rest still links.

The agent will analyze, show you a `MIGRATION_PLAN.md` for approval, and then work
module by module, reporting gate results as it goes.

You can also run the tools yourself:

```bash
python3 skills/port-to-rust/scripts/analyze_project.py path/to/project --out MIGRATION_ANALYSIS.md
python3 skills/port-to-rust/scripts/diff_test.py --original "python3 app.py" --cases tests/golden --record
python3 skills/port-to-rust/scripts/diff_test.py --original "python3 app.py" --rust ./target/release/app --cases tests/golden
bash    skills/port-to-rust/scripts/verify.sh path/to/rust-workspace
```

## Honest limits

- No tool can guarantee a bug-free translation. The skill's guarantee is narrower:
  behavior is identical **on everything the test suite covers**. That is why Phase 1
  invests heavily in tests and Phase 5 adds generated inputs and fuzzing.
- Undefined behavior in C/C++ has to become defined behavior in Rust. The agent asks
  you how each case should behave.
- React Native: the UI stays in React Native and the logic moves to Rust. A full
  Rust UI is a rewrite, not a port.

## Evals and contributing

`evals/` contains fixture projects with known semantic traps and pass criteria
(`evals/evals.json`). CI validates the skill format, checks links, runs the analyzer
on the fixtures, and checks the goldens. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Author

Created by **[Farid Mahmudlu](https://faridmahmudlu.dev)**.

## License

[MIT](LICENSE) © 2026 Farid Mahmudlu
