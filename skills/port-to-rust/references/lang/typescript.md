# Porting TypeScript / JavaScript to Rust

## Contents
1. Before you start
2. Type mapping
3. Union types, narrowing, structural typing
4. Classes, modules, closures
5. Errors
6. Async and the event loop
7. Number and string semantics
8. Frameworks and runtime APIs
9. Incremental migration (napi-rs / WASM)
10. Testing specifics

---

## 1. Before you start
- Record runtime (Node version, Deno, Bun, browser) and `tsconfig` flags
  (`strict`, `strictNullChecks`, `target` — affects semantics such as class fields).
- For plain JS: add JSDoc types or run with `// @ts-check` to recover types; use
  runtime logging of shapes in tests where static types are missing.
- Inventory `any`, type assertions (`as`), non-null assertions (`!`), `JSON.parse`
  results: each hides a runtime shape you must define precisely.
- Check `package.json` `exports`/`bin`: those define the public surface.

## 2. Type mapping
| TS/JS | Rust | Notes |
|------|------|-------|
| `number` | `f64` by default; `i64`/`u32` only if proven integral and in range | All JS numbers are `f64` |
| `bigint` | `i128` / `num_bigint::BigInt` | |
| `string` | `String` / `&str` | UTF-16 vs UTF-8 (pitfalls §3) |
| `boolean` | `bool` | |
| `T[]` / `Array<T>` | `Vec<T>` | Sparse arrays/holes → `Vec<Option<T>>` |
| `[A, B]` tuple | `(A, B)` | |
| `Record<string, T>` / object as map | `IndexMap<String, T>` | Key order rules (pitfalls §4) |
| `Map<K, V>` / `Set<T>` | `IndexMap` / `IndexSet` | Insertion ordered |
| `interface` / object type | `struct` (+ `serde`) | Optional props `x?: T` → `Option<T>` |
| `T \| undefined` / `T \| null` | `Option<T>`; distinguish null vs undefined if observable | |
| String literal union `'a' \| 'b'` | `enum` with `#[serde(rename_all = …)]` | |
| Discriminated union | `enum` with `#[serde(tag = "kind")]` | |
| `enum` (numeric/string) | `enum` with explicit discriminants / serde renames | Numeric TS enums have reverse mappings |
| `unknown` / `any` | concrete type after analysis; else `serde_json::Value` | |
| `Promise<T>` | `async fn -> T` / `impl Future<Output = T>` | |
| `Date` | `chrono::DateTime<Utc>` | |
| `Uint8Array` / `Buffer` | `Vec<u8>` / `&[u8]` | |
| `RegExp` | `regex::Regex` / `fancy_regex::Regex` | Flags differ (pitfalls §9) |
| `Symbol` | unique newtype / enum | |
| Function type | closure / `Box<dyn Fn>` / trait | |

## 3. Union types, narrowing, structural typing
- `typeof x === "string"` / `in` / `instanceof` narrowing → `match` on an `enum`.
- Structural typing: two interfaces with the same shape are interchangeable in TS;
  in Rust use one struct or `From` conversions.
- Optional chaining `a?.b?.c` → `a.as_ref().and_then(|a| a.b.as_ref()).map(|b| &b.c)`.
- Nullish coalescing `a ?? b` → `a.unwrap_or(b)`; logical OR `a || b` → also
  replaces `0`, `""`, `false`, `NaN` — implement exactly.
- Spread `{...a, ...b}` → explicit struct update or map merge (later keys win, order
  follows first occurrence).
- Destructuring with defaults → `unwrap_or` per field (defaults apply only to
  `undefined`, not `null`).

## 4. Classes, modules, closures
- Class → `struct` + `impl`; `private`/`#private` → private fields.
- `static` members → associated functions/consts or module statics.
- Inheritance (`extends`) → traits + composition; closed hierarchies → `enum`.
- Getters/setters → methods.
- `this` rebinding bugs/behaviors (callbacks losing `this`) → pin down with tests.
- ES module top-level state (module singletons) → `LazyLock` or explicit context.
- Closures capturing mutable variables → `FnMut` closures or explicit state structs;
  shared mutable captures across callbacks → `Rc<RefCell<_>>` (single-threaded) or
  restructure.
- Decorators (NestJS, TypeORM) → explicit registration code, derive macros, or
  framework equivalents (axum routers, sea-orm entities).

## 5. Errors
- `throw new XError(msg)` → `Err(Error::X(msg))`; keep `message` text identical.
- JS can throw any value (strings, objects) → model the real thrown values.
- Rejected promises → `Err` from async fns; unhandled rejections crash Node
  (since v15) with exit code 1.
- `try/catch/finally` → `match` + RAII guards.
- Express error middleware → axum error type implementing `IntoResponse` with the same
  status codes and JSON bodies.

## 6. Async and the event loop
- Node is single-threaded: callbacks never run in parallel. Use
  `#[tokio::main(flavor = "current_thread")]` (or `LocalSet`) to preserve ordering
  and avoid introducing races.
- `Promise.all` → `futures::future::try_join_all` (fails fast like `Promise.all`,
  results in input order); `Promise.allSettled` → `join_all` of `Result`s;
  `Promise.race` → `tokio::select!` / `futures::future::select`.
- `setTimeout`/`setInterval` → `tokio::time::sleep` / `interval`. Interval tick
  behavior on delay (`MissedTickBehavior`) must match.
- Microtask vs macrotask order: `await` continuations run before timers. Usually only
  matters if tests observe log ordering.
- `EventEmitter` → channels (`tokio::sync::broadcast`/`mpsc`) or callback registry;
  listeners run synchronously in registration order in Node.
- Streams → `tokio::io::AsyncRead/AsyncWrite` or `futures::Stream`.

## 7. Number and string semantics
- `parseInt("08abc")` → `8` (stops at first invalid char); `parseInt("0x1F")` → 31;
  `Number("")` → `0`; `Number("abc")` → `NaN`; `parseFloat("1e3x")` → 1000.
  Write exact replicas; Rust `parse` is strict.
- `toFixed(n)` uses its own rounding on the exact binary value; `(1.005).toFixed(2)` →
  `"1.00"`. Test goldens.
- `String(n)` / template literals: shortest round-trip, but exponent form for
  `>= 1e21` and `< 1e-6`. Rust `{}` differs → write a `js_number_to_string` helper
  (the `ryu-js` crate implements JS number formatting).
- Integer ops via bitwise (`x | 0`, `>>> 0`) are i32/u32 conversions.
- `Math.round` rounds .5 toward +∞; `Math.max()` of nothing is `-Infinity`;
  `Math.min/max` with `NaN` returns `NaN`.
- `str.length`, `charAt`, `slice`, `substring`, `charCodeAt` are UTF-16 based.
- `toUpperCase`/`toLowerCase` are Unicode-aware, and `toLowerCase` applies Final_Sigma
  (`"ΑΣ".toLowerCase() == "ας"`): use `str::to_lowercase`, not per-`char` mapping.
- `trim()` strips U+FEFF and keeps U+0085, unlike `char::is_whitespace`.
- `str.replace(string, string)` replaces the **first** match only, and the replacement
  is a pattern: `$&`, `` $` ``, `$'` and `$$` are expanded. Any user-supplied format or
  unit string that goes through `replace` needs a `js_replace_first` helper.
- `decodeURIComponent` throws `URIError` on overlong UTF-8, encoded surrogates and bad
  escapes. `String::from_utf8_lossy` is not a port. Code that catches the error and
  decodes piece by piece (query-string) depends on exactly when it throws.
- Lookups in a plain object (`UNITS[key]`) also find inherited keys: `constructor`,
  `toString`, `__proto__`. Model them, or send such keys to the original.
- `10 ** k` / `Math.pow` are not correctly rounded for large `k` (pitfalls §2).
- Regex backtracking is behavior: a greedy `[_.\- ]+` followed by `_` backtracks;
  an atomic hand-written scanner changes the result.
- `localeCompare`, `Intl.*` → `icu` crates; pin locale.
- `Array.prototype.sort()` without comparator sorts by UTF-16 string value.
- `==` coercions: never port `==` mechanically; determine the actual types at each site.
- Shortest-digit ties (pitfalls §2): `String(-252687581194786.125)` is `…786.12` in
  JS; Rust prints `…786.13`. Differential-test number formatting with random bit
  patterns, not only "nice" values.
- Regex literals without `u`: `\d` is ASCII and `/i` folds ASCII-style only
  (pitfalls §9).
- Speed: V8's JIT is fast on small string/number code. In the `ms` case study, the
  faithful port (regex + `format!`) was **slower** than Node. A hand-written recognizer
  fixed it: parse got 3× faster than Node. The original regex was kept as a test
  reference, and a property test proved both agree. Always benchmark against the
  original; never assume Rust wins.

## 8. Frameworks and runtime APIs
| Node / browser | Rust |
|---------------|------|
| `fs`, `fs/promises` | `std::fs`, `tokio::fs` |
| `path` | `std::path` (Node `path.join` normalizes `..`; Rust `join` does not) |
| `process.env`, `process.argv`, `process.exit` | `std::env`, `std::process::exit` |
| `child_process` | `std::process::Command` / `tokio::process` |
| `crypto` | RustCrypto crates / `ring` |
| `http`/Express/Fastify/NestJS | `axum` (+ `tower-http` for CORS, compression, static) |
| `JSON.parse/stringify` | `serde_json` (`preserve_order`); `undefined` fields omitted → `#[serde(skip_serializing_if = "Option::is_none")]` |
| `console.log(obj)` | `util.inspect` formatting is hard to reproduce; only replicate if output is consumed |

Frontend (React, Vue, Angular, DOM code): porting UI to Rust is not a like-for-like
migration. Port logic into a Rust core compiled to WASM (`wasm-bindgen`) and keep the
UI framework, unless the user explicitly chooses a Rust UI framework (Leptos, Dioxus,
Yew) — which is a rewrite, not a port. Tell the user plainly.

## 9. Incremental migration (napi-rs / WASM)
1. Create `crates/node` with `napi-rs` (Node) or `wasm-bindgen` (browser/universal).
2. Port a module to `crates/core`; expose it with the exact TS signature. Check the
   generated `.d.ts` matches the original declaration.
3. Replace the TS module's implementation with a re-export from the native package.
4. Run the **unchanged** Jest/Vitest suite.
5. Repeat; finally replace the Node entry point with a Rust binary if desired.

Boundary cost decides whether the port pays off. One Node-API call costs ~100–150 ns,
and creating JS objects, arrays or strings from Rust costs more. In the
react-navigation case study the first binding (returning `#[napi(object)]` structs and
`Vec`s) was **4× slower than the JavaScript**; the same Rust code behind a lean
boundary was 1.7–3.3× faster:
- Let JS own the output: pass a reusable `Int32Array`, fill it from Rust (offsets,
  lengths, flags), return the count or the size needed.
- Return one concatenated string plus lengths and slice it in JS, instead of an array
  of strings.
- Build JS-visible objects (null-prototype objects, class instances) in the wrapper.
- Measure a minimal call first. A small function that V8 already compiles well (the
  bytes.js case study: ~200 ns per call) cannot get faster across the boundary.
  "Keep it in JavaScript" is a valid result; report it.

## 10. Testing specifics
- Jest/Vitest snapshot files are ready-made goldens: convert them to `insta` snapshots
  or fixture files.
- `fast-check` properties → `proptest`.
- Supertest HTTP tests → `axum` + `tower::ServiceExt::oneshot` or `reqwest` against a
  test server; compare status, relevant headers, and body bytes.
- Generate library fixtures with a small Node script calling the original exports.
- For TypeScript projects, run the differential driver **inside the project's own test
  runner** (vitest/jest): one driver file is copied into the upstream tree and into the
  shim tree, so both go through the same transpiler and module setup.
- Jest and Vitest output can contain control characters; `grep` then treats it as
  binary and prints nothing. Use `grep -a` in scripts that parse test counts.
