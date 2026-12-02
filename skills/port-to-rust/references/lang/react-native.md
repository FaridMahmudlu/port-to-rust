# Porting React Native Projects to Rust

## The honest scope

A React Native app is UI (React components rendered to native views) plus logic.
Rust has no drop-in replacement for React Native's UI layer, so **"port the app to
Rust without changing functionality" means: move the logic into a shared Rust core,
keep the React Native UI.** State this to the user at the start.

What moves to Rust (good candidates):
- business rules, validation, calculations, pricing, state machines
- data parsing/serialization, sync engines, offline storage logic
- cryptography, signing, compression, image/audio processing
- networking/API clients (optional: keeping them in JS is also valid)

What stays in TypeScript/JavaScript:
- React components, navigation, styling, animations, gestures
- platform UI APIs and most third-party RN UI libraries

Alternative (only on explicit user request): a full rewrite with a Rust UI framework
(Dioxus mobile, Tauri v2 mobile, Slint). This changes look, feel, and behavior — it is
a rewrite, not a port, and the equivalence guarantees of this skill only cover logic.

## Contents
1. Architecture
2. Tooling
3. Steps
4. Type mapping across the boundary
5. Async, threading, and state
6. Build and release
7. Testing

---

## 1. Architecture
```
app/
├── src/                     # React Native (TS) — UI, unchanged
│   └── core/                # thin TS facade: same function names/types as before
├── rust/
│   └── crates/
│       ├── core/            # pure Rust logic, #![forbid(unsafe_code)]
│       └── mobile/          # UniFFI exports (thin)
├── ios/  android/           # generated bindings + native build integration
```
The TS facade keeps the exact signatures the UI used before, so UI code does not change.

## 2. Tooling
- **UniFFI** (Mozilla): generates Kotlin + Swift bindings from Rust.
- **uniffi-bindgen-react-native** (Mozilla): generates a Turbo Module + TS bindings
  from UniFFI, so JS calls Rust directly with typed, async-capable APIs (New
  Architecture / JSI).
- Targets: `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-apple-ios`,
  `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`,
  `i686-linux-android`. Android builds via `cargo-ndk`; iOS via XCFramework.
- Verify current versions and setup steps in each tool's docs before starting; this
  area moves quickly.

## 3. Steps
1. Phase 0 analysis on the `src/` tree: classify each module as UI or logic. Logic =
   no imports from `react`, `react-native`, or UI libraries.
2. Capture behavior: run Jest tests for logic modules; add fixture-based tests where
   missing (inputs → outputs, including thrown errors).
3. Port logic modules to `crates/core` (see `typescript.md` for all semantics).
4. Expose them via `crates/mobile` with `#[uniffi::export]`.
5. Generate the Turbo Module; implement the TS facade re-exporting with the original
   names; for sync functions that become async across the bridge, decide with the user
   (UniFFI can export sync functions; long work should be async to avoid blocking JS).
6. Run the unchanged Jest suite against the facade (using a Node build of the core via
   napi-rs or WASM for tests, or on-device test runners), plus on-device E2E tests
   (Detox/Maestro) for flows that touch the ported logic.

## 4. Type mapping across the boundary
| Rust (UniFFI) | TS |
|--------------|----|
| `String` | `string` |
| `i32`/`u32`/`f64` | `number` |
| `i64`/`u64` | `bigint` — check every consumer; JS code may expect `number` |
| `bool` | `boolean` |
| `Vec<T>` | `Array<T>` |
| `HashMap<K, V>` | `Map<K, V>` (not a plain object!) — adapt in the facade if the UI expects objects |
| `Option<T>` | `T \| undefined` |
| `#[derive(uniffi::Record)] struct` | object type |
| `#[derive(uniffi::Enum)] enum` | tagged union |
| `#[derive(uniffi::Error)]` error | thrown error class |
| `#[derive(uniffi::Object)]` | class with methods (Arc-managed; call `uniffiDestroy` or rely on GC) |

The facade converts where the original API used different shapes (e.g. `Map` → plain
object, `bigint` → `number` when proven safe), so UI code sees the same types.

## 5. Async, threading, and state
- JS thread must not block: long Rust work → `async` exports.
- Shared mutable state in Rust objects → `Mutex`/`RwLock` (calls may arrive from
  multiple threads).
- Callbacks from Rust to JS (events, progress) → UniFFI callback interfaces / foreign
  traits; keep event order identical.
- Persistent storage: if the original used AsyncStorage/MMKV/SQLite from JS, either
  keep it in JS and pass data to Rust, or move to Rust (`rusqlite`) with a data
  migration plan — the latter is a behavior-affecting decision for the user.

## 6. Build and release
- Add Rust builds to Gradle (via `cargo-ndk`) and Xcode (build phase or prebuilt
  XCFramework). Cache Rust builds in CI.
- Release profile: `opt-level = "z"` or `"s"`, `lto = true`, `strip = true` to limit
  app size impact; report the size delta.
- Expo: requires a development build / config plugin; Expo Go cannot load custom
  native code.

## 7. Testing
- Logic equivalence: run the same fixtures against the original TS and the Rust core
  (Node build) with `scripts/diff_test.py` or a Jest test calling both.
- Device: run E2E flows on iOS and Android, both debug and release builds.
- Performance: measure cold start, bridge call latency, and the ported hot paths.
