//! C ABI for the inih Rust port: exports the functions declared in the original `ini.h`
//! (`ini_parse`, `ini_parse_file`, `ini_parse_stream`, `ini_parse_string`,
//! `ini_parse_string_length`) so existing C callers link against Rust unchanged.
//!
//! Configure exactly like the C library, with the same flags:
//! `INIH_CFLAGS="-DINI_MAX_LINE=20 -DINI_ALLOW_MULTILINE=0" cargo build -p inih-ffi`.
//!
//! All `unsafe` code in the port lives in this file.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/config.rs"));
}

/// `ini_handler` without line numbers (`INI_HANDLER_LINENO=0`).
pub type Handler = unsafe extern "C" fn(
    user: *mut c_void,
    section: *const c_char,
    name: *const c_char,
    value: *const c_char,
) -> c_int;

/// `ini_handler` with line numbers (`INI_HANDLER_LINENO=1`).
pub type HandlerLineno = unsafe extern "C" fn(
    user: *mut c_void,
    section: *const c_char,
    name: *const c_char,
    value: *const c_char,
    lineno: c_int,
) -> c_int;

/// `ini_reader` (`fgets`-compatible).
pub type Reader =
    unsafe extern "C" fn(str: *mut c_char, num: c_int, stream: *mut c_void) -> *mut c_char;

unsafe extern "C" {
    fn fopen(filename: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(file: *mut c_void) -> c_int;
    fn fgets(s: *mut c_char, n: c_int, stream: *mut c_void) -> *mut c_char;
    fn ferror(stream: *mut c_void) -> c_int;
}

#[cfg(ini_custom_allocator)]
unsafe extern "C" {
    fn ini_malloc(size: usize) -> *mut c_void;
    fn ini_free(ptr: *mut c_void);
    fn ini_realloc(ptr: *mut c_void, size: usize) -> *mut c_void;
}

/// Calls the user's `ini_malloc`/`ini_realloc`/`ini_free` at the same points as `ini.c`.
#[cfg(ini_custom_allocator)]
struct CustomAlloc(*mut c_void);

#[cfg(ini_custom_allocator)]
impl inih::AllocHooks for CustomAlloc {
    fn malloc(&mut self, size: usize) -> bool {
        // SAFETY: `ini_malloc` is provided by the C program with malloc's contract.
        self.0 = unsafe { ini_malloc(size) };
        !self.0.is_null()
    }
    fn realloc(&mut self, size: usize) -> bool {
        // SAFETY: `self.0` came from `ini_malloc`/`ini_realloc` and has not been freed.
        let p = unsafe { ini_realloc(self.0, size) };
        if p.is_null() {
            return false; // the caller then calls `free`, which frees the old block
        }
        self.0 = p;
        true
    }
    fn free(&mut self) {
        // SAFETY: `self.0` is the live block from `ini_malloc`/`ini_realloc`.
        unsafe { ini_free(self.0) };
        self.0 = std::ptr::null_mut();
    }
}

/// [`inih::LineReader`] over a C `ini_reader` callback.
struct CReader {
    reader: Reader,
    stream: *mut c_void,
    buf: Vec<u8>,
}

impl inih::LineReader for CReader {
    fn read_chunk(&mut self, out: &mut Vec<u8>, num: usize) -> bool {
        let Ok(n) = c_int::try_from(num) else {
            return false;
        };
        self.buf.clear();
        self.buf.resize(num.max(1), 0);
        // SAFETY: `buf` is writable for `num` bytes, as the reader contract requires;
        // `stream` is the caller's stream pointer, passed through unchanged.
        let r = unsafe { (self.reader)(self.buf.as_mut_ptr().cast(), n, self.stream) };
        if r.is_null() {
            return false;
        }
        // Only the bytes up to the NUL terminator are meaningful (C string).
        let len = self
            .buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(self.buf.len());
        out.extend_from_slice(&self.buf[..len]);
        true
    }
}

/// Calls the C handler with NUL-terminated copies of the event fields.
fn call_handler(handler: *const c_void, user: *mut c_void, e: &inih::Event<'_>) -> bool {
    let cstr = |s: &[u8]| {
        let mut v = Vec::with_capacity(s.len() + 1);
        v.extend_from_slice(s);
        v.push(0);
        v
    };
    let section = cstr(e.section);
    let name = e.name.map(cstr);
    let mut value = e.value.map(cstr); // mutable: callers may modify the value in place
    let name_ptr = name
        .as_ref()
        .map_or(std::ptr::null(), |v| v.as_ptr().cast::<c_char>());
    let value_ptr = value.as_mut().map_or(std::ptr::null(), |v| {
        v.as_mut_ptr().cast::<c_char>().cast_const()
    });
    let rc = if generated::HANDLER_LINENO {
        // SAFETY: built with INI_HANDLER_LINENO=1, so callers pass a 5-argument handler.
        let h: HandlerLineno =
            unsafe { std::mem::transmute::<*const c_void, HandlerLineno>(handler) };
        // SAFETY: all string pointers are NUL-terminated and live for the call.
        unsafe { h(user, section.as_ptr().cast(), name_ptr, value_ptr, e.lineno) }
    } else {
        // SAFETY: built with INI_HANDLER_LINENO=0, so callers pass a 4-argument handler.
        let h: Handler = unsafe { std::mem::transmute::<*const c_void, Handler>(handler) };
        // SAFETY: all string pointers are NUL-terminated and live for the call.
        unsafe { h(user, section.as_ptr().cast(), name_ptr, value_ptr) }
    };
    rc != 0
}

/// Runs the core parser; aborts instead of unwinding across the C boundary.
fn run(reader: &mut dyn inih::LineReader, handler: *const c_void, user: *mut c_void) -> c_int {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let config = generated::config();
        let on_event = |e: &inih::Event<'_>| call_handler(handler, user, e);
        #[cfg(ini_custom_allocator)]
        let code = inih::parse_stream_code(
            reader,
            &config,
            &mut CustomAlloc(std::ptr::null_mut()),
            on_event,
        );
        #[cfg(not(ini_custom_allocator))]
        let code = inih::parse_stream_code(reader, &config, &mut inih::NoHooks, on_event);
        code
    }));
    result.unwrap_or_else(|_| std::process::abort())
}

/// `int ini_parse_stream(ini_reader reader, void* stream, ini_handler handler, void* user)`
///
/// # Safety
/// `reader` must behave like `fgets` for `stream`; `handler` must be a valid
/// `ini_handler` matching the `INI_HANDLER_LINENO` setting this library was built with.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ini_parse_stream(
    reader: Option<Reader>,
    stream: *mut c_void,
    handler: *const c_void,
    user: *mut c_void,
) -> c_int {
    // ini.c asserts these; keep the same contract without unwinding.
    let Some(reader) = reader else {
        std::process::abort()
    };
    if stream.is_null() || handler.is_null() {
        std::process::abort();
    }
    run(
        &mut CReader {
            reader,
            stream,
            buf: Vec::new(),
        },
        handler,
        user,
    )
}

/// `fgets` with the `ini_reader` signature.
unsafe extern "C" fn fgets_reader(s: *mut c_char, n: c_int, stream: *mut c_void) -> *mut c_char {
    // SAFETY: forwarded unchanged from `ini_parse_stream`'s reader contract.
    unsafe { fgets(s, n, stream) }
}

/// `int ini_parse_file(FILE* file, ini_handler handler, void* user)`
///
/// # Safety
/// `file` must be a valid open `FILE*`; `handler` as for [`ini_parse_stream`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ini_parse_file(
    file: *mut c_void,
    handler: *const c_void,
    user: *mut c_void,
) -> c_int {
    // SAFETY: `fgets_reader` is fgets; `file` is a valid FILE* per this function's contract.
    let error = unsafe { ini_parse_stream(Some(fgets_reader), file, handler, user) };
    // SAFETY: `file` is a valid FILE*.
    if unsafe { ferror(file) } != 0 {
        -3
    } else {
        error
    }
}

/// `int ini_parse(const char* filename, ini_handler handler, void* user)`
///
/// # Safety
/// `filename` must be a NUL-terminated string; `handler` as for [`ini_parse_stream`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ini_parse(
    filename: *const c_char,
    handler: *const c_void,
    user: *mut c_void,
) -> c_int {
    // SAFETY: `filename` is NUL-terminated per contract; the mode literal is too.
    let file = unsafe { fopen(filename, c"r".as_ptr()) };
    if file.is_null() {
        return -1;
    }
    // SAFETY: `file` was just opened successfully.
    let error = unsafe { ini_parse_file(file, handler, user) };
    // SAFETY: `file` is open and not used afterwards.
    unsafe { fclose(file) };
    error
}

/// `int ini_parse_string(const char* string, ini_handler handler, void* user)`
///
/// # Safety
/// `string` must be NUL-terminated; `handler` as for [`ini_parse_stream`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ini_parse_string(
    string: *const c_char,
    handler: *const c_void,
    user: *mut c_void,
) -> c_int {
    // SAFETY: `string` is NUL-terminated per contract.
    let bytes = unsafe { CStr::from_ptr(string) }.to_bytes();
    run(&mut inih::BytesReader::new(bytes), handler, user)
}

/// `int ini_parse_string_length(const char* string, size_t length, ini_handler handler, void* user)`
///
/// # Safety
/// `string` must be readable for `length` bytes; `handler` as for [`ini_parse_stream`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ini_parse_string_length(
    string: *const c_char,
    length: usize,
    handler: *const c_void,
    user: *mut c_void,
) -> c_int {
    let bytes: &[u8] = if length == 0 {
        &[]
    } else {
        // SAFETY: `string` is readable for `length` (> 0) bytes per contract.
        unsafe { std::slice::from_raw_parts(string.cast::<u8>(), length) }
    };
    run(&mut inih::BytesReader::new(bytes), handler, user)
}
