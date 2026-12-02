# Library → Crate Mapping

Common replacements. Before adopting any crate: check maintenance (recent releases),
license compatibility (`cargo deny`), and **behavioral differences** against the
original library. A crate that "does the same thing" often formats, rounds, or orders
differently — cover it with golden tests.

## Contents
- Core / std-level
- Errors and logging
- Text, parsing, serialization
- CLI and config
- Async, networking, HTTP
- Databases
- Concurrency and parallelism
- Math, numerics, data
- Crypto and security
- Time and dates
- Filesystem and OS
- Testing and tooling
- Per-language quick map

## Core / std-level
| Need | Crate |
|-----|-------|
| Insertion-ordered map/set | `indexmap` |
| Arena / graph with cycles | `slotmap`, `typed-arena`, `petgraph` |
| Small-vector optimization | `smallvec`, `arrayvec` |
| Lazy statics | `std::sync::LazyLock` / `OnceLock` (std) |
| Bit flags | `bitflags` |
| Byte strings (non-UTF-8) | `bstr` |
| Big integers / decimals | `num-bigint`, `rust_decimal` |

## Errors and logging
| Need | Crate |
|-----|-------|
| Library error enums | `thiserror` |
| Application errors with context | `anyhow` (binaries only) |
| Logging facade | `log` + `env_logger`, or `tracing` + `tracing-subscriber` |

## Text, parsing, serialization
| Need | Crate |
|-----|-------|
| JSON | `serde` + `serde_json` (enable `preserve_order` to keep key order) |
| YAML / TOML / CSV / MessagePack | a maintained serde YAML crate (`serde_yaml` is archived; verify the current choice) / `toml` / `csv` / `rmp-serde` |
| Protobuf / gRPC | `prost` / `tonic` |
| Regex | `regex`; with look-around/backrefs: `fancy-regex` |
| Parser combinators / generators | `nom`, `winnow`, `pest`, `lalrpop` |
| Unicode segmentation / normalization | `unicode-segmentation`, `unicode-normalization` |
| Templating | `minijinja` (Jinja2-compatible), `askama`, `handlebars` |
| Markdown | `pulldown-cmark`, `comrak` |
| Base64 / hex | `base64`, `hex` |

## CLI and config
| Need | Crate |
|-----|-------|
| Argument parsing | `clap` (derive). Replicate original help/usage text if goldens cover it |
| Env / config layering | `config`, `figment`, `dotenvy` |
| Terminal colors / progress | `anstream`/`owo-colors`, `indicatif` |

## Async, networking, HTTP
| Need | Crate |
|-----|-------|
| Async runtime | `tokio` |
| HTTP client | `reqwest` (async/blocking) or `ureq` (sync, small) |
| HTTP server | `axum` (on `hyper`/`tower`); `actix-web` |
| WebSocket | `tokio-tungstenite` |
| TLS | `rustls` |
| GraphQL | `async-graphql` |

## Databases
| Need | Crate |
|-----|-------|
| SQL (async, compile-time checked) | `sqlx` |
| ORM | `diesel` (sync), `sea-orm` (async) |
| SQLite | `rusqlite` |
| Redis | `redis` |
| MongoDB | `mongodb` |

## Concurrency and parallelism
| Need | Crate |
|-----|-------|
| Data parallelism | `rayon` (only if the original was parallel) |
| Channels | `std::sync::mpsc`, `crossbeam-channel`, `tokio::sync` |
| Faster locks | `parking_lot` |
| Concurrent map | `dashmap` |

## Math, numerics, data
| Need | Crate |
|-----|-------|
| N-d arrays (NumPy) | `ndarray` |
| Linear algebra (Eigen) | `nalgebra`, `faer` |
| DataFrames (pandas) | `polars` — semantics differ substantially; golden-test heavily |
| Random | `rand`; exact MT19937 (Python `random`) `rand_mt` |
| Statistics | `statrs` |
| Complex numbers | `num-complex` |

## Crypto and security
| Need | Crate |
|-----|-------|
| Hashes | RustCrypto `sha2`, `sha1`, `md-5`, `blake3` |
| AEAD / symmetric | `aes-gcm`, `chacha20poly1305`, or `ring` |
| Password hashing | `argon2`, `bcrypt`, `scrypt` |
| JWT | `jsonwebtoken` |
| Random for secrets | `rand::rngs::OsRng` / `getrandom` |

## Time and dates
| Need | Crate |
|-----|-------|
| Dates/times | `chrono` or `time`; `jiff` for TZ-correct arithmetic |
| Time zones | `chrono-tz` / `jiff` |

## Filesystem and OS
| Need | Crate |
|-----|-------|
| Directory walking | `walkdir`, `ignore` |
| Glob | `glob`, `globset` |
| Temp files | `tempfile` |
| Home/config dirs | `dirs`, `directories` |
| File watching | `notify` |
| Subprocesses | `std::process` |
| Memory-mapped files | `memmap2` |

## Testing and tooling
| Need | Crate / tool |
|-----|-------------|
| CLI testing | `assert_cmd`, `predicates` |
| Snapshot tests | `insta` |
| Property tests | `proptest` |
| Fuzzing | `cargo-fuzz` (libFuzzer), `arbitrary` |
| Benchmarks | `criterion`, `divan` |
| HTTP mocking | `wiremock`, `mockito` |
| Trait mocking | `mockall` |
| Coverage | `cargo-llvm-cov` |
| Supply chain | `cargo-audit`, `cargo-deny`, `cargo-vet` |

## Per-language quick map

**C / C++**: `glib`/`uthash` → std collections; `pthread` → `std::thread`;
`libcurl` → `reqwest`; `openssl` → `rustls`/RustCrypto (or `openssl` crate if exact
OpenSSL behavior is required); `zlib` → `flate2`; `sqlite3` → `rusqlite`;
`Boost.Asio` → `tokio`; `fmt`/`spdlog` → `format!`/`tracing`; `nlohmann/json` →
`serde_json`; `Qt` (non-UI parts) → per-feature crates.

**Python**: `requests`/`httpx` → `reqwest`; `flask`/`fastapi` → `axum`;
`pydantic` → `serde` + `validator`/`garde`; `click`/`argparse` → `clap`;
`sqlalchemy` → `sqlx`/`diesel`/`sea-orm`; `numpy` → `ndarray`; `pandas` → `polars`;
`asyncio` → `tokio`; `logging` → `tracing`; `datetime` → `chrono`/`jiff`;
`re` → `regex`/`fancy-regex`; `json` → `serde_json`; `pathlib` → `std::path`;
`jinja2` → `minijinja`; `pytest` → `cargo test` + `rstest`.

**TypeScript / JavaScript**: `express`/`fastify`/`nestjs` → `axum`; `axios`/`fetch` →
`reqwest`; `zod`/`joi` → `serde` + `garde`; `lodash` → std iterators/`itertools`;
`moment`/`dayjs`/`date-fns` → `chrono`/`jiff`; `commander`/`yargs` → `clap`;
`prisma`/`typeorm` → `sqlx`/`sea-orm`; `ws`/`socket.io` → `tokio-tungstenite`
(socket.io protocol: `socketioxide`); `uuid` → `uuid`; `jest`/`vitest` → `cargo test`.

**Go**: `net/http`/gin/echo/chi → `axum`; `encoding/json` → `serde_json` (sorted map
keys, HTML escaping: see `lang/go.md`); `cobra`/`flag` → `clap`; `viper` → `figment`/
`config`; `slog`/`zap`/`logrus` → `tracing`; `database/sql`/`gorm` → `sqlx`/`sea-orm`;
`grpc-go` → `tonic`; `regexp` → `regex` (ASCII `\d`); goroutines/channels →
`tokio`/`crossbeam-channel`; `testify` → `assert_eq!`/`pretty_assertions`.

**Java**: Spring Boot/JAX-RS → `axum`; Jackson/Gson → `serde_json`; JDBC/Hibernate →
`sqlx`/`sea-orm`/`diesel`; SLF4J/Logback → `tracing`; Guava → `std`/`itertools`/`indexmap`;
`BigDecimal` → `bigdecimal`; `java.time` → `jiff`/`chrono`; `java.util.regex` →
`fancy-regex`/`regex`; picocli → `clap`; Netty → `tokio`; JUnit 5/Mockito → `rstest`/
`mockall`; JMH → `criterion`.
