# Contributing

Contributions are welcome, especially:
- new entries in `references/semantic-pitfalls.md` (with a minimal reproducing example)
- new language guides (Go and Java are planned for v2)
- new eval fixtures with known traps and recorded goldens
- improvements to the scripts (keep them dependency-free)

## Guidelines
1. A pitfall entry must describe the behavior in the source language, the Rust
   default, and the faithful Rust equivalent.
2. A new language guide follows the structure of the existing ones: before you start,
   type mapping, idioms, errors, concurrency, incremental migration, testing. Link it
   from `SKILL.md` Phase 0.
3. Run the checks listed in `AGENTS.md` before opening a pull request.
4. Bump the version (see `AGENTS.md`) and add a `CHANGELOG.md` entry.
