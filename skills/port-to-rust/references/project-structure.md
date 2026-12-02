# Rust Project Structure for Ports

## Recommended layout

Keep the original untouched; put the Rust workspace beside it.

```
project/
├── <original sources, unchanged>
├── MIGRATION_PLAN.md
├── MIGRATION_LOG.md
├── tests/golden/                 # shared, language-neutral golden cases
└── rust/
    ├── Cargo.toml                # workspace (templates/Cargo.toml)
    ├── rust-toolchain.toml
    ├── clippy.toml, rustfmt.toml, deny.toml
    └── crates/
        ├── core/                 # pure logic, #![forbid(unsafe_code)]
        ├── cli/                  # binary: arg parsing, I/O, exit codes
        ├── ffi/                  # C ABI / cbindgen (only if incremental)
        ├── py/                   # PyO3 bindings (only if Python callers remain)
        ├── node/                 # napi-rs bindings (only if JS callers remain)
        └── mobile/               # UniFFI bindings (React Native)
```

Small single-binary projects may use a single crate (`src/lib.rs` + `src/main.rs`).
Keep logic in `lib.rs` so it is testable; `main.rs` only parses args, calls the
library, prints, and sets the exit code.

## Module mapping

Mirror the original structure so reviewers can compare side by side:

| Original | Rust |
|---------|------|
| `src/utils/strings.c` + `.h` | `crates/core/src/utils/strings.rs` |
| `pkg/parser/__init__.py` | `crates/core/src/parser/mod.rs` |
| `src/services/user.service.ts` | `crates/core/src/services/user_service.rs` |
| C++ namespace `a::b` | module `a::b` |

Naming: `snake_case` functions/modules, `CamelCase` types, `SCREAMING_SNAKE_CASE`
constants. Keep the original names otherwise (do not rename `calcTotal` to
`compute_sum`; use `calc_total`).

## Visibility
- Public in the original (exported, in a header, no leading underscore) → `pub`.
- Internal → `pub(crate)` or private.
- Do not widen the public API.

## Cargo profiles
```toml
[profile.release]
lto = "thin"
codegen-units = 1
# overflow-checks = true   # enable if the original raised on overflow (e.g. Python ints)
# panic = "abort"          # FFI crates where unwinding must never cross the boundary
```

## Features
Map compile-time switches (`#ifdef FEATURE_X`, optional Python extras, optional npm
deps) to Cargo features with the same meaning; keep defaults identical.

## Edition and MSRV
Use the latest stable edition supported by the user's toolchain (2024 at the time of
writing) and pin the toolchain in `rust-toolchain.toml` for reproducibility. Record
`rust-version` (MSRV) in `Cargo.toml`.
