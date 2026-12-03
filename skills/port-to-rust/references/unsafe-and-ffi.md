# Unsafe Code and FFI

FFI is how an incremental (strangler fig) migration works: the original keeps running
while modules are replaced by Rust one at a time. It is also where most memory-safety
risk lives. Keep the unsafe surface small, documented, and tested.

## Contents
1. Rules for `unsafe`
2. Boundary design
3. Rust called from C / C++
4. C / C++ called from Rust
5. Rust called from Python (PyO3 + maturin)
6. Rust called from Node / TypeScript (napi-rs, WASM)
7. Rust called from mobile (UniFFI)
7a. Rust called from Go (cgo) and Java (JNI, FFM)
8. Panics, errors, and ownership across the boundary
9. Auditing checklist

---

## 1. Rules for `unsafe`

1. Unsafe only in a dedicated module (`ffi.rs`, `sys` crate). Business logic is 100%
   safe Rust.
2. Every `unsafe` block has a `// SAFETY:` comment stating which invariants hold and why.
3. Every `unsafe fn` has a `# Safety` doc section stating the caller's obligations.
4. Enable lints in the crate root:
   ```rust
   #![deny(unsafe_op_in_unsafe_fn)]
   #![warn(clippy::undocumented_unsafe_blocks, clippy::multiple_unsafe_ops_per_block)]
   ```
   Crates with no FFI: `#![forbid(unsafe_code)]`.
5. Test every unsafe path; run `cargo +nightly miri test` on code that does not call
   real foreign functions (Miri cannot execute foreign code — isolate pure parts).
6. Prefer generated bindings (bindgen, cxx, PyO3, napi-rs, UniFFI) over handwritten.

## 2. Boundary design

- Make the boundary **coarse**: few calls carrying a lot of work, not chatty
  per-element calls.
- Pass plain data (integers, byte buffers, flat structs) across the boundary; keep
  rich types on each side.
- One side allocates, the same side frees. Export `xxx_free` functions for every
  Rust-allocated object handed out.
- Into managed runtimes (Node, JVM, Python), building host objects is the expensive
  part. Prefer caller-owned buffers that Rust fills with numbers (offsets, lengths,
  flags), one concatenated string instead of many, and events the host replays instead
  of callbacks. Build the host's objects on the host side; that also keeps identity
  semantics (Java's `Integer` cache, `is` checks in Python). Measured numbers:
  `lang/typescript.md` §9, `lang/java.md` §11.
- Opaque handles: hand out `*mut Opaque` (boxed Rust object), never expose Rust
  struct layout unless `#[repr(C)]`.

## 3. Rust called from C / C++

```rust
// Ported from: src/tokenizer.c:tokenize
#[no_mangle]
pub extern "C" fn tok_count(ptr: *const u8, len: usize) -> i64 {
    if ptr.is_null() { return -1; }
    // SAFETY: caller guarantees `ptr` is valid for reads of `len` bytes for the
    // duration of this call (documented in tokenizer.h); null was checked above.
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    match std::panic::catch_unwind(|| crate::tokenizer::count(input)) {
        Ok(n) => i64::try_from(n).unwrap_or(i64::MAX),
        Err(_) => -2,
    }
}
```
- Crate type: `crate-type = ["staticlib", "cdylib"]`.
- Generate the header with `cbindgen` and keep the original header's function names
  and signatures, so existing C callers link unchanged.
- C++ interop: prefer `cxx` (safe, typed bridge for `std::string`, `std::vector`,
  `unique_ptr`). `autocxx` for large existing headers.

## 4. C / C++ called from Rust

- `bindgen` generates `-sys` crate bindings from headers; build the C code with the
  `cc` crate in `build.rs`.
- Wrap each raw binding in a safe function that validates inputs and converts errors.
- `c2rust` can produce a mechanical, unsafe translation of C. Use it only as a
  **starting point** for large C modules; then refactor to safe Rust module by module
  while differential tests stay green. Never ship c2rust output as the final result.

## 5. Rust called from Python (PyO3 + maturin)

```rust
use pyo3::prelude::*;

#[pyfunction]
fn parse_price(s: &str) -> PyResult<i64> {
    crate::price::parse(s).map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_price, m)?)?;
    Ok(())
}
```
- Keep the Python package's public API; implement it as a thin Python shim that
  imports from the native module. Existing Python tests then run unchanged against
  the Rust core — the strongest possible equivalence evidence.
- Map exceptions to the **same** Python exception types and messages.
- Release the GIL (`py.allow_threads`) only for long pure-Rust work.
- Build/publish with `maturin develop` / `maturin build --release`.

## 6. Rust called from Node / TypeScript

- **napi-rs** for Node native addons; generates `.d.ts` typings. Keep the original
  TS signatures; a TS wrapper can re-export with the same names.
- **wasm-bindgen / wasm-pack** for browsers and runtime-agnostic packages. Note:
  `u64`/`i64` map to JS `BigInt`; strings are copied across (UTF-8 ↔ UTF-16).
- Async: napi-rs supports returning Promises from Rust `async fn` (tokio runtime).
- Throw the same JS error class/messages the original threw.

## 7. Rust called from mobile (UniFFI)

- `uniffi` generates Kotlin and Swift bindings from Rust (proc-macro or UDL).
- For React Native, use a UniFFI-to-TurboModule generator (e.g.
  `uniffi-bindgen-react-native`) so JS/TS calls the Rust core with typed bindings.
- See `lang/react-native.md` for project layout and build targets.

## 7a. Rust called from Go (cgo) and Java (JNI, FFM)

- **Go:** build a Rust `staticlib` with a C ABI (section 3) and call it through cgo.
  Pass byte slices as pointer + length; never keep Go pointers after the call.
  Details: `lang/go.md` §10.
- **Java:** export `Java_<pkg>_<Class>_<method>` functions with the `jni` crate, or a
  plain C ABI for the FFM API (JDK 22+). Throw the original exception classes and
  messages. Details: `lang/java.md` §11.
- Both runtimes make each crossing expensive compared with a normal call: keep the
  boundary coarse and benchmark it.

## 8. Panics, errors, and ownership across the boundary

- **Panics must never unwind across `extern "C"`.** Wrap bodies in `catch_unwind`
  and convert to error codes, or set `panic = "abort"` in the profile for the FFI crate
  (and document it). PyO3 and napi-rs convert panics to exceptions automatically.
- Strings to C: `CString::new(s)?.into_raw()`; free with an exported
  `fn str_free(p: *mut c_char) { if !p.is_null() { unsafe { drop(CString::from_raw(p)) } } }`.
- Strings from C: `CStr::from_ptr(p).to_bytes()`; decide explicitly what to do with
  invalid UTF-8 (the original probably accepted any bytes).
- Callbacks from Rust into C: `extern "C" fn` pointers + `*mut c_void` user data;
  document thread and lifetime guarantees.
- Thread safety: objects handed to other runtimes must be `Send + Sync` or guarded.

## 9. Auditing checklist

- [ ] `grep -rn "unsafe" --include=*.rs` inventory recorded in the final report
- [ ] Every block has `// SAFETY:`; every `unsafe fn` has `# Safety` docs
- [ ] No unwinding across FFI
- [ ] Every allocation handed out has a matching free function, tested
- [ ] Null pointers, lengths, alignment validated at the boundary
- [ ] Miri clean for pure-Rust unsafe parts; sanitizers (`-Zsanitizer=address`) run on
      mixed builds where possible
- [ ] `cargo geiger` (optional) to report unsafe in dependencies
