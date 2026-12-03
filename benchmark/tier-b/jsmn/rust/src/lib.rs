//! Port of [jsmn](https://github.com/zserge/jsmn), a minimal JSON tokenizer.
//!
//! jsmn is configured at compile time with `JSMN_STRICT` and `JSMN_PARENT_LINKS`.
//! Both are const generics here, so one crate serves all four builds. The token
//! layout changes with `JSMN_PARENT_LINKS` (4 or 5 ints), so there are two
//! `#[repr(C)]` token types behind the [`Token`] trait.
//!
//! The parser keeps jsmn's observable behaviour, including the odd parts:
//! - parsing stops at the first NUL byte even when `len` is larger;
//! - bytes outside 32..=126 inside a primitive are `Inval`;
//! - a short `\u` escape at the end of input is `Part`, not `Inval`;
//! - in strict mode the token for `{`/`[` is allocated *before* the "object
//!   can't be a key" check fails, so `toknext` has moved on the error path;
//! - with no token buffer it only counts tokens (bracket matching is skipped).
//!
//! The parser state is the C struct itself, so incremental parsing (call again
//! with more input after `Part`) works across the C ABI.

/// `jsmntype_t`.
pub const UNDEFINED: i32 = 0;
pub const OBJECT: i32 = 1;
pub const ARRAY: i32 = 2;
pub const STRING: i32 = 4;
pub const PRIMITIVE: i32 = 8;

/// `enum jsmnerr`, as the negative return values of [`parse`].
pub const ERROR_NOMEM: i32 = -1;
pub const ERROR_INVAL: i32 = -2;
pub const ERROR_PART: i32 = -3;

/// `jsmn_parser`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parser {
    pub pos: u32,
    pub toknext: u32,
    pub toksuper: i32,
}

impl Default for Parser {
    fn default() -> Self {
        Parser::new()
    }
}

impl Parser {
    /// `jsmn_init`.
    pub const fn new() -> Self {
        Parser {
            pos: 0,
            toknext: 0,
            toksuper: -1,
        }
    }
}

/// `jsmntok_t` without parent links.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tok {
    pub kind: i32,
    pub start: i32,
    pub end: i32,
    pub size: i32,
}

/// `jsmntok_t` with `JSMN_PARENT_LINKS`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TokLinked {
    pub kind: i32,
    pub start: i32,
    pub end: i32,
    pub size: i32,
    pub parent: i32,
}

/// Field access shared by both token layouts.
pub trait Token {
    fn kind(&self) -> i32;
    fn start(&self) -> i32;
    fn end(&self) -> i32;
    fn size(&self) -> i32;
    fn set_kind(&mut self, v: i32);
    fn set_start(&mut self, v: i32);
    fn set_end(&mut self, v: i32);
    fn set_size(&mut self, v: i32);
    /// Only called when parent links are on.
    fn parent(&self) -> i32;
    /// Ignored by the layout without the field.
    fn set_parent(&mut self, v: i32);
}

macro_rules! common_fields {
    () => {
        fn kind(&self) -> i32 {
            self.kind
        }
        fn start(&self) -> i32 {
            self.start
        }
        fn end(&self) -> i32 {
            self.end
        }
        fn size(&self) -> i32 {
            self.size
        }
        fn set_kind(&mut self, v: i32) {
            self.kind = v;
        }
        fn set_start(&mut self, v: i32) {
            self.start = v;
        }
        fn set_end(&mut self, v: i32) {
            self.end = v;
        }
        fn set_size(&mut self, v: i32) {
            self.size = v;
        }
    };
}

impl Token for Tok {
    common_fields!();
    fn parent(&self) -> i32 {
        unreachable!("parent links are off for this token layout")
    }
    fn set_parent(&mut self, _: i32) {}
}

impl Token for TokLinked {
    common_fields!();
    fn parent(&self) -> i32 {
        self.parent
    }
    fn set_parent(&mut self, v: i32) {
        self.parent = v;
    }
}

/// The input as jsmn sees it: `len` bytes, of which only those before the
/// first NUL are ever looked at. `bytes` may be shorter than `len` as long as
/// it reaches that NUL (the C ABI layer relies on this for unterminated
/// lengths); reads past `bytes` see NUL.
struct Input<'a> {
    bytes: &'a [u8],
    len: usize,
    /// First NUL at or after the starting position, or `len`. The parser never
    /// moves past a NUL without stopping, so `i < stop` is the C loop condition.
    stop: usize,
}

impl<'a> Input<'a> {
    fn new(bytes: &'a [u8], len: usize, from: u32) -> Self {
        let from = from as usize;
        let visible = &bytes[from.min(bytes.len())..len.min(bytes.len())];
        let stop = match memchr::memchr(0, visible) {
            Some(k) => from + k,
            None if len <= bytes.len() => len,
            None => bytes.len(), // past `bytes` everything reads as NUL
        };
        Input {
            bytes,
            len,
            stop: stop.max(from.min(len)),
        }
    }
    fn at(&self, i: u32) -> u8 {
        self.bytes.get(i as usize).copied().unwrap_or(0)
    }
    /// `parser->pos < len && js[parser->pos] != '\0'`
    fn more(&self, i: u32) -> bool {
        (i as usize) < self.stop
    }
    /// First index in `from..stop` whose byte satisfies `hit`, else `stop`.
    /// Same result as jsmn's byte-at-a-time loop, but over a slice.
    fn find(&self, from: u32, hit: impl Fn(u8) -> bool) -> u32 {
        let from = from as usize;
        let rest = self.bytes.get(from..self.stop).unwrap_or(&[]);
        match rest.iter().position(|&b| hit(b)) {
            Some(k) => (from + k) as u32,
            None => self.stop.max(from) as u32,
        }
    }
}

fn alloc_token<T: Token>(p: &mut Parser, tokens: &mut [T]) -> Option<usize> {
    if p.toknext as usize >= tokens.len() {
        return None;
    }
    let i = p.toknext as usize;
    p.toknext += 1;
    let t = &mut tokens[i];
    t.set_start(-1);
    t.set_end(-1);
    t.set_size(0);
    t.set_parent(-1);
    Some(i)
}

fn fill_token<T: Token>(t: &mut T, kind: i32, start: i32, end: i32) {
    t.set_kind(kind);
    t.set_start(start);
    t.set_end(end);
    t.set_size(0);
}

fn parse_primitive<const STRICT: bool, const LINKS: bool, T: Token>(
    p: &mut Parser,
    js: &Input,
    tokens: Option<&mut [T]>,
) -> i32 {
    let start = p.pos;
    let delim = |c: u8| {
        matches!(c, b'\t' | b'\r' | b'\n' | b' ' | b',' | b']' | b'}') || (!STRICT && c == b':')
    };
    p.pos = js.find(p.pos, |c| delim(c) || !(32..127).contains(&c));
    let found = js.more(p.pos);
    if found && !delim(js.at(p.pos)) {
        p.pos = start;
        return ERROR_INVAL;
    }
    if STRICT && !found {
        // In strict mode a primitive must be followed by a delimiter.
        p.pos = start;
        return ERROR_PART;
    }
    let Some(tokens) = tokens else {
        p.pos = p.pos.wrapping_sub(1);
        return 0;
    };
    let Some(i) = alloc_token(p, tokens) else {
        p.pos = start;
        return ERROR_NOMEM;
    };
    fill_token(&mut tokens[i], PRIMITIVE, start as i32, p.pos as i32);
    if LINKS {
        tokens[i].set_parent(p.toksuper);
    }
    p.pos = p.pos.wrapping_sub(1);
    0
}

fn parse_string<const LINKS: bool, T: Token>(
    p: &mut Parser,
    js: &Input,
    tokens: Option<&mut [T]>,
) -> i32 {
    let start = p.pos;
    p.pos = p.pos.wrapping_add(1); // opening quote
    loop {
        p.pos = js.find(p.pos, |c| c == b'"' || c == b'\\');
        if !js.more(p.pos) {
            break;
        }
        let c = js.at(p.pos);
        if c == b'"' {
            let Some(tokens) = tokens else {
                return 0;
            };
            let Some(i) = alloc_token(p, tokens) else {
                p.pos = start;
                return ERROR_NOMEM;
            };
            fill_token(&mut tokens[i], STRING, start as i32 + 1, p.pos as i32);
            if LINKS {
                tokens[i].set_parent(p.toksuper);
            }
            return 0;
        }
        // `parser->pos + 1 < len` is computed in unsigned int.
        if c == b'\\' && (p.pos.wrapping_add(1) as usize) < js.len {
            p.pos += 1;
            match js.at(p.pos) {
                b'"' | b'/' | b'\\' | b'b' | b'f' | b'r' | b'n' | b't' => {}
                b'u' => {
                    p.pos += 1;
                    let mut i = 0;
                    while i < 4 && js.more(p.pos) {
                        if !js.at(p.pos).is_ascii_hexdigit() {
                            p.pos = start;
                            return ERROR_INVAL;
                        }
                        p.pos += 1;
                        i += 1;
                    }
                    p.pos -= 1;
                }
                _ => {
                    p.pos = start;
                    return ERROR_INVAL;
                }
            }
        }
        p.pos += 1;
    }
    p.pos = start;
    ERROR_PART
}

/// The non-`PARENT_LINKS` search: index of the innermost open container at or
/// below `from`, if any.
fn open_container_at_or_below<T: Token>(tokens: &[T], from: i64) -> Option<usize> {
    if from < 0 {
        return None;
    }
    tokens[..=from as usize]
        .iter()
        .rposition(|t| t.start() != -1 && t.end() == -1)
}

/// `jsmn_parse`. With `tokens == None` it counts tokens without storing them.
/// Returns the token count, or one of the negative `ERROR_*` values.
pub fn parse<const STRICT: bool, const LINKS: bool, T: Token>(
    p: &mut Parser,
    js: &[u8],
    tokens: Option<&mut [T]>,
) -> i32 {
    parse_input::<STRICT, LINKS, T>(p, &Input::new(js, js.len(), p.pos), tokens)
}

/// [`parse`] over a byte buffer whose nominal length `len` may exceed
/// `bytes.len()`. `bytes` must contain every byte up to and including the
/// first NUL within `len` (or all `len` bytes if there is none).
pub fn parse_with_len<const STRICT: bool, const LINKS: bool, T: Token>(
    p: &mut Parser,
    bytes: &[u8],
    len: usize,
    tokens: Option<&mut [T]>,
) -> i32 {
    let input = Input::new(bytes, len, p.pos);
    parse_input::<STRICT, LINKS, T>(p, &input, tokens)
}

fn parse_input<const STRICT: bool, const LINKS: bool, T: Token>(
    p: &mut Parser,
    js: &Input,
    mut tokens: Option<&mut [T]>,
) -> i32 {
    let mut count = p.toknext as i32;
    while js.more(p.pos) {
        let c = js.at(p.pos);
        match c {
            b'{' | b'[' => {
                count = count.wrapping_add(1);
                let Some(toks) = tokens.as_deref_mut() else {
                    p.pos += 1;
                    continue;
                };
                let Some(i) = alloc_token(p, toks) else {
                    return ERROR_NOMEM;
                };
                if p.toksuper != -1 {
                    let sup = &mut toks[p.toksuper as usize];
                    if STRICT && sup.kind() == OBJECT {
                        // An object or array can't become a key.
                        return ERROR_INVAL;
                    }
                    sup.set_size(sup.size() + 1);
                    if LINKS {
                        let s = p.toksuper;
                        toks[i].set_parent(s);
                    }
                }
                let t = &mut toks[i];
                t.set_kind(if c == b'{' { OBJECT } else { ARRAY });
                t.set_start(p.pos as i32);
                p.toksuper = p.toknext as i32 - 1;
            }
            b'}' | b']' => {
                let Some(toks) = tokens.as_deref_mut() else {
                    p.pos += 1;
                    continue;
                };
                let kind = if c == b'}' { OBJECT } else { ARRAY };
                if LINKS {
                    if p.toknext < 1 {
                        return ERROR_INVAL;
                    }
                    let mut i = p.toknext as usize - 1;
                    loop {
                        let t = &mut toks[i];
                        if t.start() != -1 && t.end() == -1 {
                            if t.kind() != kind {
                                return ERROR_INVAL;
                            }
                            t.set_end(p.pos as i32 + 1);
                            p.toksuper = t.parent();
                            break;
                        }
                        if t.parent() == -1 {
                            if t.kind() != kind || p.toksuper == -1 {
                                return ERROR_INVAL;
                            }
                            break;
                        }
                        i = t.parent() as usize;
                    }
                } else {
                    let last = i64::from(p.toknext as i32) - 1;
                    let Some(i) = open_container_at_or_below(toks, last) else {
                        return ERROR_INVAL; // unmatched closing bracket
                    };
                    if toks[i].kind() != kind {
                        return ERROR_INVAL;
                    }
                    p.toksuper = -1;
                    toks[i].set_end(p.pos as i32 + 1);
                    // jsmn resumes the search at the token it just closed,
                    // which is no longer open, so this finds the enclosing one.
                    if let Some(j) = open_container_at_or_below(toks, i as i64) {
                        p.toksuper = j as i32;
                    }
                }
            }
            b'"' => {
                let r = parse_string::<LINKS, T>(p, js, tokens.as_deref_mut());
                if r < 0 {
                    return r;
                }
                count = count.wrapping_add(1);
                if let Some(toks) = tokens.as_deref_mut() {
                    if p.toksuper != -1 {
                        let sup = &mut toks[p.toksuper as usize];
                        sup.set_size(sup.size() + 1);
                    }
                }
            }
            b'\t' | b'\r' | b'\n' | b' ' => {
                // Skip the whole whitespace run; the loop step lands after it.
                let ws = |c: u8| matches!(c, b'\t' | b'\r' | b'\n' | b' ');
                p.pos = js.find(p.pos, |c| !ws(c)).wrapping_sub(1);
            }
            b':' => p.toksuper = p.toknext as i32 - 1,
            b',' => {
                if let Some(toks) = tokens.as_deref_mut() {
                    if p.toksuper != -1 {
                        let k = toks[p.toksuper as usize].kind();
                        if k != ARRAY && k != OBJECT {
                            if LINKS {
                                p.toksuper = toks[p.toksuper as usize].parent();
                            } else {
                                let last = i64::from(p.toknext as i32) - 1;
                                let open = |t: &T| {
                                    (t.kind() == ARRAY || t.kind() == OBJECT)
                                        && t.start() != -1
                                        && t.end() == -1
                                };
                                if last >= 0 {
                                    if let Some(i) = toks[..=last as usize].iter().rposition(open) {
                                        p.toksuper = i as i32;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {
                if STRICT {
                    // Strict primitives: numbers, true, false, null; never keys.
                    if !matches!(c, b'-' | b'0'..=b'9' | b't' | b'f' | b'n') {
                        return ERROR_INVAL;
                    }
                    if let Some(toks) = tokens.as_deref() {
                        if p.toksuper != -1 {
                            let t = &toks[p.toksuper as usize];
                            if t.kind() == OBJECT || (t.kind() == STRING && t.size() != 0) {
                                return ERROR_INVAL;
                            }
                        }
                    }
                }
                let r = parse_primitive::<STRICT, LINKS, T>(p, js, tokens.as_deref_mut());
                if r < 0 {
                    return r;
                }
                count = count.wrapping_add(1);
                if let Some(toks) = tokens.as_deref_mut() {
                    if p.toksuper != -1 {
                        let sup = &mut toks[p.toksuper as usize];
                        sup.set_size(sup.size() + 1);
                    }
                }
            }
        }
        p.pos = p.pos.wrapping_add(1);
    }

    if let Some(toks) = tokens.as_deref() {
        let last = i64::from(p.toknext as i32) - 1;
        if open_container_at_or_below(toks, last).is_some() {
            return ERROR_PART; // unmatched opened object or array
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object() {
        let mut p = Parser::new();
        let mut t = [Tok::default(); 3];
        let n = parse::<false, false, _>(&mut p, br#"{"a":0}"#, Some(&mut t));
        assert_eq!(n, 3);
        assert_eq!(
            (t[0].kind, t[0].start, t[0].end, t[0].size),
            (OBJECT, 0, 7, 1)
        );
        assert_eq!((t[2].kind, t[2].start, t[2].end), (PRIMITIVE, 5, 6));
    }

    #[test]
    fn count_mode() {
        let mut p = Parser::new();
        assert_eq!(
            parse::<true, true, TokLinked>(&mut p, b"[1, {\"a\": 2}]", None),
            5
        );
    }
}
