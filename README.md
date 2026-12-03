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

**[Why](#why) · [Evidence](#evidence) · [How it works](#how-it-works) · [Install](#installation) · [Usage](#usage) · [Benchmark](benchmark/)**

<br>

<a href="https://github.com/FaridMahmudlu/port-to-rust/blob/main/docs/media/port-to-rust-intro.mp4"><img src="docs/assets/promo-poster.jpg" width="720" alt="Watch the 90-second intro video"></a>

<sub>90-second intro: the problem, how it works, the evidence, and how to install and use it.</sub>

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

The skill was tested on **17 real open-source projects in 7 languages**: 14 libraries
in the [benchmark](benchmark/tier-b/) (2 per language) and 3 earlier
[case studies](case-studies/). Each port runs the project's own test suite against Rust,
then millions of generated inputs through the original and the port side by side.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/stats-dark.svg">
  <img alt="17 real projects in 7 languages, 33.6M differential inputs, 0 behavior differences, 5,205 original tests passing on Rust" src="docs/assets/stats-light.svg">
</picture>

### The original test suite is not enough

After each port was finished, plausible porting bugs were injected one at a time: a
whitespace set taken from Rust instead of the source language, an ASCII-only digit test,
a float tie rounded the other way. The project's own tests caught **18 of 56**.
Differential testing caught **all 56**. This is why the skill never accepts "the tests
pass" as proof.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/mutation-dark.svg">
  <img alt="Mutation check on 14 ports: original suites caught 18 of 56 injected bugs, differential testing caught 56 of 56" src="docs/assets/mutation-light.svg">
</picture>

### Rust is not always faster, and the skill says so

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/speed-dark.svg">
  <img alt="Speed range of each port vs the original, log scale, from 0.4x to 57x; bytes.js, semver4j and FastCSV are better left in their host language" src="docs/assets/speed-light.svg">
</picture>

Pure-Python code gained the most (wcwidth up to 57×). Small functions that V8 or HotSpot
already JIT-compile well got **slower** behind Node-API or JNI, because one call across
the boundary costs as much as the whole function. For three libraries the honest result
was "keep it in the host language". The skill now checks this before translating.

<details>
<summary><b>Table view of the charts</b></summary>

| Project | Language | Original tests on Rust | Differential | Bugs caught: original suite / differential | Speed vs original |
|---|---|---:|---|:---:|---|
| [tiny-AES-c](benchmark/tier-b/tiny-AES-c/) | C | 19 / 19 | 6M sequences, 0 diffs | 1 / 3 · **3 / 3** | 0.86–1.26× |
| [jsmn](benchmark/tier-b/jsmn/) | C | 64 / 64 | 2M, 0 diffs | 0 / 3 · **3 / 3** | 0.93–1.21× |
| [picojson](benchmark/tier-b/picojson/) | C++ | 254 / 254 | 2M × 2 builds, 0 diffs | 0 / 4 · **4 / 4** | 1.16–1.57× |
| [utfcpp](benchmark/tier-b/utfcpp/) | C++ | 76 / 76 | 2M, 0 diffs | 1 / 4 · **4 / 4** | 0.86–1.18× |
| [wcwidth](benchmark/tier-b/wcwidth/) | Python | 1975 / 1975 | 2M, 0 diffs | 1 / 4 · **4 / 4** | 3.7–57× |
| [markupsafe](benchmark/tier-b/markupsafe/) | Python | 79 / 79 | 2M, 0 diffs | 1 / 4 · **4 / 4** | 1.3–2.0× |
| [bytes.js](benchmark/tier-b/bytes.js/) | JavaScript | 30 / 30 | 2M, 0 diffs | 0 / 5 · **5 / 5** | 0.6–1.1× (keep in JS) |
| [camelcase](benchmark/tier-b/camelcase/) | JavaScript | 33 / 33 | 2M, 0 diffs | 4 / 5 · **5 / 5** | 1.4–2.1× |
| [i18n-js](benchmark/tier-b/i18n-js/) | TypeScript | 190 / 190 | 2M, 0 diffs | 0 / 5 · **5 / 5** | 1.2–2.0× |
| [react-navigation](benchmark/tier-b/react-navigation/) | TypeScript | 390 / 390 | 2M, 0 diffs | 4 / 5 · **5 / 5** | 0.4–9.3× |
| [go-humanize](benchmark/tier-b/go-humanize/) | Go | 86 / 86 | 2M, 0 diffs | 0 / 1 · **1 / 1** | 0.8–3.6× |
| [go-version](benchmark/tier-b/go-version/) | Go | 37 / 37 | 2M, 0 diffs | 0 / 2 · **2 / 2** | 0.7–11.4× |
| [semver4j](benchmark/tier-b/semver4j/) | Java | 279 / 279 | 2M, 0 diffs | 1 / 6 · **6 / 6** | 0.4–2.4× (keep in Java) |
| [FastCSV](benchmark/tier-b/FastCSV/) | Java | 934 / 934 | 2M reads, 0 diffs | 5 / 5 · **5 / 5** | 0.6–1.0× (keep in Java) |
| [vercel/ms](case-studies/ms/) | TypeScript | 144 / 144 ported | 263k, 0 diffs | | 0.8–3.4× |
| [benhoyt/inih](case-studies/inih/) | C | 16 / 16 | 1.34M, 0 diffs | | 1.0–1.7× |
| [python-semver](case-studies/python-semver/) | Python | 599 / 599 | 1M, 0 diffs | | 1.0–3.5× |

picojson's C++ test macros were translated one for one; every other suite runs unmodified.

</details>

Every trap these ports hit went back into the skill's references: Unicode whitespace sets
in each language, Final_Sigma, engine-generated Unicode tables, float formatting ties,
V8's `pow`, Java's `split`/`trim`/`Integer` cache, `decodeURIComponent`, NUL handling in
C, error-path side effects, Rust's `sort_by` panicking on non-transitive comparators,
and how to design a Node-API or JNI boundary that does not eat the speedup. The ports
also turned up real upstream bugs, such as semver4j's `isEqualTo` failing for versions
≥ 128 (Integer identity).

The analyzer was also run on [140 popular repositories](benchmark/#tier-a-analyzer-on-140-repositories)
(3.2M lines): 140/140 analyzed, and the 8 analyzer bugs it exposed are fixed.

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
│   ├── semantic-pitfalls.md        # 13 categories of silent behavior changes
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
