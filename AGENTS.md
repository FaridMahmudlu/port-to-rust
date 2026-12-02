# AGENTS.md

Instructions for AI coding agents.

## If you are using this repository to port a project to Rust
Read and follow [`skills/port-to-rust/SKILL.md`](skills/port-to-rust/SKILL.md) and the
reference files it links to. Run scripts with paths relative to that skill directory.

## If you are working on this repository itself
- The skill lives in `skills/port-to-rust/`. Keep `SKILL.md` short (under 500 lines);
  put details in `references/`.
- Keep the skill agent-neutral: no vendor-specific tool names in instructions; scripts
  use only the Python 3.8+ standard library and Bash.
- Frontmatter may only use portable keys: `name`, `description`, `license`,
  `compatibility`, `metadata`, `allowed-tools`.
- Before committing, run:
  ```bash
  python3 tools/validate_skill.py
  bash -n skills/port-to-rust/scripts/verify.sh install.sh
  for f in evals/fixtures/*/; do python3 skills/port-to-rust/scripts/analyze_project.py "$f" > /dev/null; done
  ```
- Fixture behavior is defined by the recorded goldens; do not edit `expected_*` files
  by hand.
- Keep the version in sync across `SKILL.md` metadata, `.claude-plugin/plugin.json`,
  `.claude-plugin/marketplace.json`, and `CHANGELOG.md`.
