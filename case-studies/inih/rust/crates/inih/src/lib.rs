//! Rust port of [`benhoyt/inih`](https://github.com/benhoyt/inih) (`ini.c`/`ini.h` @ 18d8e28).
//!
//! Parsing behavior is identical to the C library, including its edge cases:
//! - lines are read in chunks of at most `max_line - 1` bytes (like `fgets`); longer
//!   lines are truncated, the rest of the line is discarded and reported as an error;
//! - a NUL byte ends the logical line (C string semantics);
//! - whitespace is C-locale `isspace` (which includes `\v`, unlike
//!   [`u8::is_ascii_whitespace`]);
//! - section names and (in multiline mode) names are truncated to `max_section - 1` /
//!   `max_name - 1` **bytes**, which can split a UTF-8 sequence. Names, sections and
//!   values are therefore exposed as byte slices.
//!
//! The C library's compile-time options (`INI_*` macros) are fields of [`Config`];
//! [`Config::default`] equals the C defaults.

#![forbid(unsafe_code)]

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

/// One callback invocation. Ported from: the `ini_handler` arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event<'a> {
    /// Current section (`""` before the first section header).
    pub section: &'a [u8],
    /// Name; `None` only for the new-section callback (`call_handler_on_new_section`).
    pub name: Option<&'a [u8]>,
    /// Value; `None` for the new-section callback and for no-value lines (`allow_no_value`).
    pub value: Option<&'a [u8]>,
    /// 1-based line number (`INI_HANDLER_LINENO`). Counts reader chunks, like the C code.
    pub lineno: i32,
}

/// Line buffer strategy. Ported from: `INI_USE_STACK`, `INI_INITIAL_ALLOC`, `INI_ALLOW_REALLOC`.
///
/// Only the observable effects are reproduced: the chunk sizes requested from the reader,
/// the effective maximum line length, and the allocation hooks ([`AllocHooks`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineBuffer {
    /// `INI_USE_STACK=1` (default): a fixed buffer of `max_line` bytes.
    Stack,
    /// `INI_USE_STACK=0`: a heap buffer of `initial_alloc` bytes, optionally grown up to
    /// `max_line` bytes when `allow_realloc` is set.
    Heap {
        /// `INI_INITIAL_ALLOC` (default 200).
        initial_alloc: usize,
        /// `INI_ALLOW_REALLOC` (default false).
        allow_realloc: bool,
    },
}

/// Parser options. Ported from: the `INI_*` configuration macros in `ini.h`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "mirrors the C configuration macros"
)]
pub struct Config {
    /// `INI_ALLOW_MULTILINE` (default true).
    pub allow_multiline: bool,
    /// `INI_ALLOW_BOM` (default true).
    pub allow_bom: bool,
    /// `INI_START_COMMENT_PREFIXES` (default `";#"`).
    pub start_comment_prefixes: Vec<u8>,
    /// `INI_ALLOW_INLINE_COMMENTS` (default true).
    pub allow_inline_comments: bool,
    /// `INI_INLINE_COMMENT_PREFIXES` (default `";"`).
    pub inline_comment_prefixes: Vec<u8>,
    /// `INI_USE_STACK` / `INI_INITIAL_ALLOC` / `INI_ALLOW_REALLOC`.
    pub line_buffer: LineBuffer,
    /// `INI_MAX_LINE` (default 200). Must be at least 2.
    pub max_line: usize,
    /// `INI_MAX_SECTION` (default 50). Must be at least 1.
    pub max_section: usize,
    /// `INI_MAX_NAME` (default 50). Must be at least 1.
    pub max_name: usize,
    /// `INI_STOP_ON_FIRST_ERROR` (default false).
    pub stop_on_first_error: bool,
    /// `INI_CALL_HANDLER_ON_NEW_SECTION` (default false).
    pub call_handler_on_new_section: bool,
    /// `INI_ALLOW_NO_VALUE` (default false).
    pub allow_no_value: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            allow_multiline: true,
            allow_bom: true,
            start_comment_prefixes: b";#".to_vec(),
            allow_inline_comments: true,
            inline_comment_prefixes: b";".to_vec(),
            line_buffer: LineBuffer::Stack,
            max_line: 200,
            max_section: 50,
            max_name: 50,
            stop_on_first_error: false,
            call_handler_on_new_section: false,
            allow_no_value: false,
        }
    }
}

/// Errors. [`Error::code`] returns the C library's return value.
#[derive(Debug)]
pub enum Error {
    /// Parse error; `line` is the first line with an error (`ini_parse` returns it).
    Parse {
        /// Line number of the first error.
        line: i32,
    },
    /// File could not be opened (`-1`).
    Open(io::Error),
    /// An [`AllocHooks`] call failed (`-2`). The default hooks never fail.
    Alloc,
    /// Reading failed (`-3`, `ferror` set in C).
    Read(io::Error),
}

impl Error {
    /// The value the C function returns for this error.
    #[must_use]
    pub fn code(&self) -> i32 {
        match self {
            Self::Parse { line } => *line,
            Self::Open(_) => -1,
            Self::Alloc => -2,
            Self::Read(_) => -3,
        }
    }

    /// Converts a C return code into a `Result` (`0` is success).
    fn from_code(code: i32) -> Result<(), Self> {
        match code {
            0 => Ok(()),
            -2 => Err(Self::Alloc),
            line => Err(Self::Parse { line }),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse { line } => write!(f, "parse error on line {line}"),
            Self::Open(e) => write!(f, "cannot open file: {e}"),
            Self::Alloc => f.write_str("memory allocation failed"),
            Self::Read(e) => write!(f, "read error: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Open(e) | Self::Read(e) => Some(e),
            Self::Parse { .. } | Self::Alloc => None,
        }
    }
}

/// Source of input chunks. Ported from: `ini_reader` (`fgets`-compatible).
pub trait LineReader {
    /// Like `fgets(str, num, stream)`: append at most `num - 1` bytes to `out`, stopping
    /// after a `b'\n'`. Return `false` if nothing could be read (end of input or error).
    fn read_chunk(&mut self, out: &mut Vec<u8>, num: usize) -> bool;
}

/// Reader over an in-memory buffer. Ported from: `ini_reader_string`.
#[derive(Debug, Clone)]
pub struct BytesReader<'a> {
    rest: &'a [u8],
}

impl<'a> BytesReader<'a> {
    /// Reads from `data` (NUL bytes are passed through, like `ini_parse_string_length`).
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        Self { rest: data }
    }
}

impl LineReader for BytesReader<'_> {
    fn read_chunk(&mut self, out: &mut Vec<u8>, num: usize) -> bool {
        if self.rest.is_empty() || num < 2 {
            return false;
        }
        let limit = (num - 1).min(self.rest.len());
        let n = self.rest[..limit]
            .iter()
            .position(|&c| c == b'\n')
            .map_or(limit, |i| i + 1);
        let (chunk, rest) = self.rest.split_at(n);
        out.extend_from_slice(chunk);
        self.rest = rest;
        true
    }
}

/// `fgets` over any [`Read`]. Ported from: `ini_parse_file`'s use of `fgets`.
#[derive(Debug)]
pub struct IoReader<R> {
    inner: BufReader<R>,
    error: Option<io::Error>,
}

impl<R: Read> IoReader<R> {
    /// Wraps `inner`.
    pub fn new(inner: R) -> Self {
        Self {
            inner: BufReader::new(inner),
            error: None,
        }
    }

    /// The read error that stopped reading, if any (`ferror`).
    pub fn take_error(&mut self) -> Option<io::Error> {
        self.error.take()
    }
}

impl<R: Read> LineReader for IoReader<R> {
    fn read_chunk(&mut self, out: &mut Vec<u8>, num: usize) -> bool {
        if num < 2 || self.error.is_some() {
            return false;
        }
        let mut want = num - 1;
        let mut got = 0usize;
        let start = out.len();
        while want > 0 {
            let buf = match self.inner.fill_buf() {
                Ok(b) => b,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    // fgets returns NULL on a read error; contents are indeterminate.
                    self.error = Some(e);
                    out.truncate(start);
                    return false;
                }
            };
            if buf.is_empty() {
                break; // EOF
            }
            let limit = want.min(buf.len());
            let (n, newline) = buf[..limit]
                .iter()
                .position(|&c| c == b'\n')
                .map_or((limit, false), |i| (i + 1, true));
            out.extend_from_slice(&buf[..n]);
            self.inner.consume(n);
            got += n;
            want -= n;
            if newline {
                break;
            }
        }
        got > 0
    }
}

/// Allocation hooks. Ported from: `INI_CUSTOM_ALLOCATOR` (`ini_malloc`/`ini_realloc`/`ini_free`).
///
/// Called only for [`LineBuffer::Heap`], at the same points and with the same sizes as the
/// C code. Returning `false` makes parsing fail with [`Error::Alloc`] (`-2`).
pub trait AllocHooks {
    /// `ini_malloc(size)` for the initial line buffer.
    fn malloc(&mut self, _size: usize) -> bool {
        true
    }
    /// `ini_realloc(line, size)` when the line buffer grows.
    fn realloc(&mut self, _size: usize) -> bool {
        true
    }
    /// `ini_free(line)` when parsing ends (also after a failed realloc).
    fn free(&mut self) {}
}

/// Hooks that do nothing (the global allocator is used).
#[derive(Debug, Clone, Copy, Default)]
pub struct NoHooks;
impl AllocHooks for NoHooks {}

/// C-locale `isspace`: space, `\t`, `\n`, `\v`, `\f`, `\r`.
fn c_isspace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// Ported from: `ini_lskip`.
fn lskip(s: &[u8]) -> &[u8] {
    let n = s.iter().take_while(|&&c| c_isspace(c)).count();
    &s[n..]
}

/// Ported from: `ini_rstrip`.
fn rstrip(s: &[u8]) -> &[u8] {
    let n = s.iter().rev().take_while(|&&c| c_isspace(c)).count();
    &s[..s.len() - n]
}

/// `strlen` of a buffer that may contain NUL bytes.
fn strlen(s: &[u8]) -> usize {
    s.iter().position(|&c| c == 0).unwrap_or(s.len())
}

/// Ported from: `ini_strncpy0` (copy at most `size - 1` bytes).
fn strncpy0(dest: &mut Vec<u8>, src: &[u8], size: usize) {
    dest.clear();
    dest.extend_from_slice(&src[..src.len().min(size.saturating_sub(1))]);
}

/// Ported from: `ini_find_chars_or_comment`. Returns the index of the first byte in
/// `chars`, or of an inline comment prefix preceded by whitespace, or `s.len()`.
fn find_chars_or_comment(s: &[u8], chars: &[u8], config: &Config) -> usize {
    let mut was_space = false;
    for (i, &c) in s.iter().enumerate() {
        if chars.contains(&c)
            || (config.allow_inline_comments
                && was_space
                && config.inline_comment_prefixes.contains(&c))
        {
            return i;
        }
        was_space = c_isspace(c);
    }
    s.len()
}

const BOM: &[u8] = b"\xEF\xBB\xBF";
const ABYSS_LEN: usize = 16;

/// Parse from any [`LineReader`]. Ported from: `ini_parse_stream`.
///
/// `handler` returns `true` on success; `false` records an error on that line.
///
/// # Errors
/// [`Error::Parse`] with the first error line; [`Error::Alloc`] if an allocation hook fails.
pub fn parse_stream<R, H>(reader: &mut R, config: &Config, handler: H) -> Result<(), Error>
where
    R: LineReader + ?Sized,
    H: FnMut(&Event<'_>) -> bool,
{
    Error::from_code(parse_stream_code(reader, config, &mut NoHooks, handler))
}

/// Like [`parse_stream`] with allocation hooks, returning the C return code.
#[allow(
    clippy::too_many_lines,
    reason = "faithful translation of a single C function"
)]
pub fn parse_stream_code<R, A, H>(
    reader: &mut R,
    config: &Config,
    hooks: &mut A,
    mut handler: H,
) -> i32
where
    R: LineReader + ?Sized,
    A: AllocHooks + ?Sized,
    H: FnMut(&Event<'_>) -> bool,
{
    let (mut max_line, heap, allow_realloc) = match config.line_buffer {
        LineBuffer::Stack => (config.max_line, false, false),
        LineBuffer::Heap {
            initial_alloc,
            allow_realloc,
        } => (initial_alloc, true, allow_realloc),
    };
    if heap && !hooks.malloc(max_line) {
        return -2;
    }
    let mut line: Vec<u8> = Vec::with_capacity(max_line);
    let mut abyss: Vec<u8> = Vec::with_capacity(ABYSS_LEN);
    let mut section: Vec<u8> = Vec::new();
    let mut prev_name: Vec<u8> = Vec::new();
    let mut lineno: i32 = 0;
    let mut error: i32 = 0;

    loop {
        line.clear();
        if !reader.read_chunk(&mut line, max_line) {
            break;
        }
        let mut offset = strlen(&line);
        if allow_realloc {
            while max_line < config.max_line
                && offset + 1 == max_line
                && line.get(offset.wrapping_sub(1)) != Some(&b'\n')
            {
                max_line = (max_line * 2).min(config.max_line);
                if !hooks.realloc(max_line) {
                    hooks.free();
                    return -2;
                }
                line.truncate(offset);
                if !reader.read_chunk(&mut line, max_line - offset) {
                    break;
                }
                offset += strlen(&line[offset..]);
            }
        }
        // C `int` overflow is undefined; wrap instead of panicking.
        lineno = lineno.wrapping_add(1);

        // If the line exceeded max_line bytes, discard till end of line.
        if offset + 1 == max_line && line.get(offset.wrapping_sub(1)) != Some(&b'\n') {
            loop {
                abyss.clear();
                if !reader.read_chunk(&mut abyss, ABYSS_LEN) {
                    break;
                }
                if error == 0 {
                    error = lineno;
                }
                let abyss_len = strlen(&abyss);
                if abyss_len > 0 && abyss.get(abyss_len - 1) == Some(&b'\n') {
                    break;
                }
            }
        }

        let text = &line[..offset];
        let bom = if config.allow_bom && lineno == 1 && text.starts_with(BOM) {
            3
        } else {
            0
        };
        let after_bom = &text[bom..];
        let skipped = after_bom.len() - lskip(after_bom).len();
        let start = rstrip(&after_bom[skipped..]);
        let had_leading = bom + skipped > 0; // `start > line`

        let first = start.first().copied();
        // strchr(prefixes, '\0') finds the terminator, so an empty line is a "comment".
        let is_comment = first.is_none_or(|c| config.start_comment_prefixes.contains(&c));

        if is_comment {
            // Start-of-line comment (or blank line).
        } else if config.allow_multiline && !prev_name.is_empty() && had_leading {
            // Continuation of the previous name's value (as per Python configparser).
            let mut value = start;
            if config.allow_inline_comments {
                value = rstrip(&value[..find_chars_or_comment(value, b"", config)]);
            }
            let event = Event {
                section: &section,
                name: Some(&prev_name),
                value: Some(value),
                lineno,
            };
            if !handler(&event) && error == 0 {
                error = lineno;
            }
        } else if first == Some(b'[') {
            // A "[section]" line.
            let inner = &start[1..];
            let end = find_chars_or_comment(inner, b"]", config);
            if inner.get(end) == Some(&b']') {
                strncpy0(&mut section, &inner[..end], config.max_section);
                if config.allow_multiline {
                    prev_name.clear();
                }
                if config.call_handler_on_new_section {
                    let event = Event {
                        section: &section,
                        name: None,
                        value: None,
                        lineno,
                    };
                    if !handler(&event) && error == 0 {
                        error = lineno;
                    }
                }
            } else if error == 0 {
                error = lineno; // No ']' found on section line.
            }
        } else {
            // Not a comment, must be a name[=:]value pair.
            let end = find_chars_or_comment(start, b"=:", config);
            let has_value = matches!(start.get(end), Some(b'=' | b':'));
            if has_value || config.allow_no_value {
                let name = rstrip(&start[..end]);
                let value = if has_value {
                    let mut value = &start[end + 1..];
                    if config.allow_inline_comments {
                        value = &value[..find_chars_or_comment(value, b"", config)];
                    }
                    Some(rstrip(lskip(value)))
                } else {
                    None
                };
                let name: &[u8] = if config.allow_multiline {
                    strncpy0(&mut prev_name, name, config.max_name);
                    &prev_name
                } else {
                    name
                };
                let event = Event {
                    section: &section,
                    name: Some(name),
                    value,
                    lineno,
                };
                if !handler(&event) && error == 0 {
                    error = lineno;
                }
            } else if error == 0 {
                error = lineno; // No '=' or ':' found on name[=:]value line.
            }
        }

        if config.stop_on_first_error && error != 0 {
            break;
        }
    }

    if heap {
        hooks.free();
    }
    error
}

/// Parse from a [`Read`]er. Ported from: `ini_parse_file` (the caller keeps ownership).
///
/// # Errors
/// [`Error::Read`] if reading fails (takes precedence, like `ferror` in C); otherwise as
/// [`parse_stream`].
pub fn parse_file<R, H>(file: R, config: &Config, handler: H) -> Result<(), Error>
where
    R: Read,
    H: FnMut(&Event<'_>) -> bool,
{
    let mut reader = IoReader::new(file);
    let code = parse_stream_code(&mut reader, config, &mut NoHooks, handler);
    match reader.take_error() {
        Some(e) => Err(Error::Read(e)),
        None => Error::from_code(code),
    }
}

/// Parse the file at `path`. Ported from: `ini_parse`.
///
/// # Errors
/// [`Error::Open`] if the file cannot be opened; otherwise as [`parse_file`].
pub fn parse<P, H>(path: P, config: &Config, handler: H) -> Result<(), Error>
where
    P: AsRef<Path>,
    H: FnMut(&Event<'_>) -> bool,
{
    let file = File::open(path).map_err(Error::Open)?;
    parse_file(file, config, handler)
}

/// Parse a C string: input ends at the first NUL byte. Ported from: `ini_parse_string`.
///
/// # Errors
/// As [`parse_stream`].
pub fn parse_string<H>(string: &[u8], config: &Config, handler: H) -> Result<(), Error>
where
    H: FnMut(&Event<'_>) -> bool,
{
    parse_string_length(&string[..strlen(string)], config, handler)
}

/// Parse a byte buffer of known length (NUL bytes are data). Ported from:
/// `ini_parse_string_length`.
///
/// # Errors
/// As [`parse_stream`].
pub fn parse_string_length<H>(string: &[u8], config: &Config, handler: H) -> Result<(), Error>
where
    H: FnMut(&Event<'_>) -> bool,
{
    parse_stream(&mut BytesReader::new(string), config, handler)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(input: &[u8], config: &Config) -> (Vec<String>, i32) {
        let mut out = Vec::new();
        let r = parse_string_length(input, config, |e| {
            out.push(format!(
                "[{}] {:?}={:?} @{}",
                String::from_utf8_lossy(e.section),
                e.name.map(String::from_utf8_lossy),
                e.value.map(String::from_utf8_lossy),
                e.lineno
            ));
            true
        });
        (out, r.err().map_or(0, |e| e.code()))
    }

    #[test]
    fn vertical_tab_is_whitespace_like_c_isspace() {
        let (ev, code) = collect(b"a =\x0bb\x0b\n", &Config::default());
        assert_eq!(ev, vec![r#"[] Some("a")=Some("b") @1"#]);
        assert_eq!(code, 0);
    }

    #[test]
    fn nul_ends_the_line() {
        let (ev, _) = collect(b"a=b\0junk\nc=d\n", &Config::default());
        assert_eq!(ev.len(), 2);
        assert!(ev[0].contains(r#"Some("b")"#));
    }

    #[test]
    fn long_line_is_truncated_and_reported() {
        let cfg = Config {
            max_line: 10,
            ..Config::default()
        };
        let (ev, code) = collect(b"name=0123456789abcdef\nx=1\n", &cfg);
        assert_eq!(ev[0], r#"[] Some("name")=Some("0123") @1"#);
        assert_eq!(code, 1);
    }
}
