# Roadmap

Planned updates, ordered by value. Not scheduled yet.

## 1. Reusable tools from the benchmark
Every Tier B port rebuilt the same harness by hand. Ship them with the skill:
- `scripts/mutation_check.py`: reads a `mutants.py` (file, exact old text, new text),
  applies each mutant, runs the original suite and the differential test, restores the
  code, prints the table, and checks every anchor still matches after `cargo fmt`.
- `scripts/boundary_probe/`: minimal PyO3, Node-API, JNI and cgo crossings to measure
  the boundary cost for the Phase 3 worth-it check.
- `templates/drivers/`: differential driver templates per language (JS inside
  vitest/jest, JNI, PyO3, cgo) with a seeded PRNG and generators that include the
  pitfalls (Unicode whitespace, lone surrogates, NUL, other scripts' digits, float ties).

## 2. Commands (Claude Code plugin `commands/`)
- `/port-to-rust:analyze`: Phase 0 only.
- `/port-to-rust:status`: modules and phases from `MIGRATION_LOG.md`.
- `/port-to-rust:prove <module>`: differential test plus mutation check.
- `/port-to-rust:verify`: run `verify.sh`.

## 3. Hooks
- Block edits to the original source (prime directive 8).
- Run `cargo clippy` after Rust files change.
- Reject `unsafe` blocks without a `// SAFETY:` comment.

## 4. Subagents
- Semantic reviewer: checks a ported module against `semantic-pitfalls.md`.
- Generator author: writes differential input generators that cover the pitfalls.

## 5. More source languages
C#, Kotlin, Swift, Ruby, PHP: a guide each, with 2 benchmark ports per language.

## 6. Automated evals
Run the skill with an agent on `evals/` fixtures and score it, to catch regressions
between versions.
