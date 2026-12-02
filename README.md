# port-to-rust

**An agent skill that ports existing projects to Rust without changing what they do.**

Supported source languages: **C, C++, Python, TypeScript/JavaScript, React Native**
(Go and Java are planned for v2).

Most "convert this to Rust" attempts fail quietly: floor division rounds differently,
dictionary order changes, floats print differently, a `strtok` quirk disappears. This
skill turns an AI coding agent into a careful migration engineer. Before it writes any
Rust, it records how the original behaves. Then it ports one module at a time, and a
module counts as done only when tests show it behaves the same as the original.

## What the agent does

| Phase | What happens | Gate |
|------:|--------------|------|
| 0 | Analyze the project: languages, dependencies, module graph, risk markers | Report produced |
| 1 | Freeze behavior: baseline tests plus golden/characterization tests | Original passes 100% |
| 2 | Map every module, type, error, and dependency to Rust | **User approves the plan** |
| 3 | Choose a strategy: big-bang, or incremental via FFI / PyO3 / napi-rs / UniFFI | Recorded |
| 4 | Translate one module, leaves first, with no refactoring | Builds, `clippy -D warnings` clean |
| 5 | Prove equivalence: golden + differential + property tests, fuzzing | **0 diffs** |
| 6 | Harden: unsafe audit, Miri, `cargo audit`, `cargo deny` | All checks pass |
| 7 | Finalize: benchmarks, CI, final report | Delivered |

Ground rules the agent follows: behavior is frozen; no refactoring during
translation; bugs in the original are preserved and reported, not silently fixed;
the agent asks instead of guessing; it adds no `unsafe` without a `// SAFETY:`
justification; and it never deletes the original.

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
│   └── lang/{c,cpp,python,typescript,react-native}.md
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

## Tested on real projects

The skill was run end to end on three real open-source projects. Each port has its plan,
log, harness and Rust code in [`case-studies/`](case-studies/):

| Project | Source | Strategy | Evidence | Performance vs original |
|---------|--------|----------|----------|-------------------------|
| [vercel/ms](case-studies/ms/) | TypeScript | full port, crate | 144/144 ported Jest tests; 0 diffs in 11,400 golden + 251,574 stress requests | parse ~3× faster than Node; format slightly slower (32–34 vs 19–31 ns) |
| [benhoyt/inih](case-studies/inih/) | C | strangler: safe core + drop-in C ABI | **unmodified** C test suite 16/16 against Rust; 1.34M differential parses, 0 diffs; ASan/UBSan clean | C ABI ≈ C; native Rust API 1.7× faster |
| [python-semver](case-studies/python-semver/) | Python | strangler via PyO3 | **unmodified** pytest suite 599/599 against the hybrid; 1M differential operations, 0 diffs | `compare` 1.7×, `_nat_cmp` 3.5× faster; `parse` unchanged (Python shell dominates) |

Findings that went back into the skill: float shortest-digit ties (Rust vs JS/Python),
JS `/i` case folding without `u`, C `isspace` and `\v`, Python `$` before a final
newline, Unicode `Nd` digits and Unicode-version mismatches, lone surrogates, and FFI
boundary granularity. In two of the three ports, a bug injected for the mutation
check passed the original suite (100% coverage in python-semver). Only differential
testing caught it.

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

## License

[MIT](LICENSE)
