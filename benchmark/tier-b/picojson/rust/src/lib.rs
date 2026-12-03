//! Port of [picojson](https://github.com/kazuho/picojson), a header-only C++
//! JSON library: value tree, parser with pluggable contexts, serializer.
//!
//! `PICOJSON_USE_INT64` is the const generic `INT64` on [`parse`]; the value
//! type carries [`Value::Int64`] in both builds and the parser only produces it
//! when asked to.
//!
//! Kept from the C++ code, because callers can observe it:
//! - Strings are bytes. Escapes produce UTF-8; raw bytes pass through as is.
//! - Object keys are ordered bytewise (`std::map<std::string>`); a repeated key
//!   keeps its place and takes the last value.
//! - The parser stops after one value and reports where. Trailing input is not
//!   an error (`"123abc"` parses as 123 and stops at `a`).
//! - A failed parse leaves the partial tree in the output value.
//! - A number that overflows to infinity makes `value(double)` throw
//!   `std::overflow_error`; that is [`ParseError::Overflow`] here.
//! - The default context's depth limit counts arrays only: objects check it
//!   but never consume it. The null context counts both, and every object
//!   member gives one level back. Both quirks are kept.
//! - Numbers serialize with `%.f` when integral and below 2^53, else `%.17g`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

pub type Array = Vec<Value>;
pub type Object = BTreeMap<Vec<u8>, Value>;

/// `picojson::value`.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Value {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    Int64(i64),
    String(Vec<u8>),
    Array(Array),
    Object(Object),
}

/// The exception `value(double)` throws for NaN and infinities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overflow;

/// `DEFAULT_MAX_DEPTHS`.
pub const DEFAULT_MAX_DEPTHS: usize = 100;
const INDENT_WIDTH: usize = 2;

impl Value {
    /// `value(double)`: rejects NaN and infinities like the C++ constructor.
    pub fn number(n: f64) -> Result<Value, Overflow> {
        if n.is_finite() {
            Ok(Value::Number(n))
        } else {
            Err(Overflow)
        }
    }

    /// `is<double>()`: true for both number kinds, as in the INT64 build.
    pub fn is_number(&self) -> bool {
        matches!(self, Value::Number(_) | Value::Int64(_))
    }

    /// `get<double>()` (mutable overload). In the INT64 build it converts an
    /// int64 value to a double *in place*, as the C++ does.
    pub fn get_f64(&mut self) -> Option<f64> {
        match *self {
            Value::Number(n) => Some(n),
            Value::Int64(i) => {
                *self = Value::Number(i as f64);
                Some(i as f64)
            }
            _ => None,
        }
    }

    /// `get(idx)` on an array: missing items read as null.
    pub fn get_index(&self, idx: usize) -> &Value {
        static NULL: Value = Value::Null;
        match self {
            Value::Array(a) => a.get(idx).unwrap_or(&NULL),
            _ => panic!("get(idx) on a non-array"),
        }
    }

    /// `get(key)` on an object: missing keys read as null.
    pub fn get_key(&self, key: &[u8]) -> &Value {
        static NULL: Value = Value::Null;
        match self {
            Value::Object(o) => o.get(key).unwrap_or(&NULL),
            _ => panic!("get(key) on a non-object"),
        }
    }

    /// `evaluate_as_boolean()`.
    pub fn evaluate_as_boolean(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::Int64(i) => *i != 0,
            Value::String(s) => !s.is_empty(),
            Value::Array(_) | Value::Object(_) => true,
        }
    }

    /// `to_str()`.
    pub fn to_str(&self) -> Vec<u8> {
        match self {
            Value::Null => b"null".to_vec(),
            Value::Bool(b) => if *b { &b"true"[..] } else { &b"false"[..] }.to_vec(),
            Value::Int64(i) => i.to_string().into_bytes(),
            Value::Number(n) => format_number(*n).into_bytes(),
            Value::String(s) => s.clone(),
            Value::Array(_) => b"array".to_vec(),
            Value::Object(_) => b"object".to_vec(),
        }
    }

    /// `serialize(prettify)`.
    pub fn serialize(&self, prettify: bool) -> Vec<u8> {
        let mut out = Vec::new();
        self.serialize_to(&mut out, if prettify { Some(0) } else { None });
        out
    }

    fn serialize_to(&self, out: &mut Vec<u8>, indent: Option<usize>) {
        let newline = |out: &mut Vec<u8>, indent: usize| {
            out.push(b'\n');
            out.resize(out.len() + indent * INDENT_WIDTH, b' ');
        };
        match self {
            Value::String(s) => serialize_str(s, out),
            Value::Array(a) => {
                out.push(b'[');
                let inner = indent.map(|i| i + 1);
                for (k, v) in a.iter().enumerate() {
                    if k > 0 {
                        out.push(b',');
                    }
                    if let Some(i) = inner {
                        newline(out, i);
                    }
                    v.serialize_to(out, inner);
                }
                if let Some(i) = indent {
                    if !a.is_empty() {
                        newline(out, i);
                    }
                }
                out.push(b']');
            }
            Value::Object(o) => {
                out.push(b'{');
                let inner = indent.map(|i| i + 1);
                for (k, (key, v)) in o.iter().enumerate() {
                    if k > 0 {
                        out.push(b',');
                    }
                    if let Some(i) = inner {
                        newline(out, i);
                    }
                    serialize_str(key, out);
                    out.push(b':');
                    if inner.is_some() {
                        out.push(b' ');
                    }
                    v.serialize_to(out, inner);
                }
                if let Some(i) = indent {
                    if !o.is_empty() {
                        newline(out, i);
                    }
                }
                out.push(b'}');
            }
            other => out.extend_from_slice(&other.to_str()),
        }
        if indent == Some(0) {
            out.push(b'\n');
        }
    }
}

fn serialize_str(s: &[u8], out: &mut Vec<u8>) {
    out.push(b'"');
    for &c in s {
        match c {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'/' => out.extend_from_slice(b"\\/"),
            0x08 => out.extend_from_slice(b"\\b"),
            0x0c => out.extend_from_slice(b"\\f"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            c if c < 0x20 || c == 0x7f => {
                let _ = write!(Hex(out), "\\u{c:04x}");
            }
            c => out.push(c),
        }
    }
    out.push(b'"');
}

struct Hex<'a>(&'a mut Vec<u8>);
impl std::fmt::Write for Hex<'_> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.extend_from_slice(s.as_bytes());
        Ok(())
    }
}

/// `to_str()` for doubles: `%.f` if integral and |n| < 2^53, else `%.17g`.
pub fn format_number(n: f64) -> String {
    if n.abs() < (1u64 << 53) as f64 && n.fract() == 0.0 {
        return format!("{n:.0}");
    }
    format_g17(n)
}

/// C's `%.17g`.
fn format_g17(n: f64) -> String {
    const P: i32 = 17;
    // `{:.16e}` rounds to 17 significant digits exactly like printf (round
    // half to even on the exact binary value).
    let e = format!("{n:.16e}");
    let (mant, exp) = e.split_once('e').expect("exponent");
    let x: i32 = exp.parse().expect("exponent digits");
    let neg = mant.starts_with('-');
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let mut s = String::new();
    if neg {
        s.push('-');
    }
    if (-4..P).contains(&x) {
        // Fixed notation with P-1-x decimals, then %g's zero stripping.
        if x >= 0 {
            let int_len = (x + 1) as usize;
            s.push_str(&digits[..int_len]);
            let frac = digits[int_len..].trim_end_matches('0');
            if !frac.is_empty() {
                s.push('.');
                s.push_str(frac);
            }
        } else {
            s.push_str("0.");
            for _ in 0..(-x - 1) {
                s.push('0');
            }
            s.push_str(digits.trim_end_matches('0'));
        }
    } else {
        s.push_str(&digits[..1]);
        let frac = digits[1..].trim_end_matches('0');
        if !frac.is_empty() {
            s.push('.');
            s.push_str(frac);
        }
        let _ = write!(s, "e{}{:02}", if x < 0 { '-' } else { '+' }, x.abs());
    }
    s
}

/// Why a parse stopped.
#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    /// The `err` string: `"syntax error at line N near: ..."`.
    Syntax(Vec<u8>),
    /// `std::overflow_error` thrown by `value(double)` (a number that overflowed).
    Overflow,
}

/// `picojson::input<Iter>`.
pub struct Input<'a> {
    s: &'a [u8],
    cur: usize,
    consumed: bool,
    line: i32,
}

impl<'a> Input<'a> {
    pub fn new(s: &'a [u8]) -> Self {
        Input {
            s,
            cur: 0,
            consumed: false,
            line: 1,
        }
    }
    fn getc(&mut self) -> i32 {
        if self.consumed {
            if self.s[self.cur] == b'\n' {
                self.line += 1;
            }
            self.cur += 1;
        }
        if self.cur == self.s.len() {
            self.consumed = false;
            return -1;
        }
        self.consumed = true;
        i32::from(self.s[self.cur])
    }
    fn ungetc(&mut self) {
        self.consumed = false;
    }
    /// `cur()`: position after the last consumed byte.
    pub fn cur(&mut self) -> usize {
        if self.consumed {
            self.consumed = false;
            self.cur += 1;
        }
        self.cur
    }
    fn skip_ws(&mut self) {
        loop {
            let ch = self.getc();
            if !(ch == i32::from(b' ')
                || ch == i32::from(b'\t')
                || ch == i32::from(b'\n')
                || ch == i32::from(b'\r'))
            {
                self.ungetc();
                break;
            }
        }
    }
    fn expect(&mut self, c: u8) -> bool {
        self.skip_ws();
        if self.getc() != i32::from(c) {
            self.ungetc();
            return false;
        }
        true
    }
    fn matches(&mut self, pattern: &[u8]) -> bool {
        for &p in pattern {
            if self.getc() != i32::from(p) {
                self.ungetc();
                return false;
            }
        }
        true
    }
}

/// Where string bytes go: the value, or nowhere (null context).
pub trait Sink {
    fn push(&mut self, b: u8);
}
impl Sink for Vec<u8> {
    fn push(&mut self, b: u8) {
        Vec::push(self, b);
    }
}
/// The null context's string sink (`dummy_str`).
pub struct Discard;
impl Sink for Discard {
    fn push(&mut self, _: u8) {}
}

fn parse_quadhex(inp: &mut Input) -> i32 {
    let mut uni = 0;
    for _ in 0..4 {
        let mut hex = inp.getc();
        if hex == -1 {
            return -1;
        }
        match u8::try_from(hex).unwrap_or(0) {
            b'0'..=b'9' => hex -= i32::from(b'0'),
            b'A'..=b'F' => hex -= i32::from(b'A') - 0xa,
            b'a'..=b'f' => hex -= i32::from(b'a') - 0xa,
            _ => {
                inp.ungetc();
                return -1;
            }
        }
        uni = uni * 16 + hex;
    }
    uni
}

fn parse_codepoint(out: &mut impl Sink, inp: &mut Input) -> bool {
    let mut uni = parse_quadhex(inp);
    if uni == -1 {
        return false;
    }
    if (0xd800..=0xdfff).contains(&uni) {
        if 0xdc00 <= uni {
            return false; // a low surrogate first
        }
        if inp.getc() != i32::from(b'\\') || inp.getc() != i32::from(b'u') {
            inp.ungetc();
            return false;
        }
        let second = parse_quadhex(inp);
        if !(0xdc00..=0xdfff).contains(&second) {
            return false;
        }
        uni = (((uni - 0xd800) << 10) | ((second - 0xdc00) & 0x3ff)) + 0x10000;
    }
    // Truncating casts, as the C++ `static_cast<char>` does.
    if uni < 0x80 {
        out.push(uni as u8);
    } else {
        if uni < 0x800 {
            out.push((0xc0 | (uni >> 6)) as u8);
        } else {
            if uni < 0x10000 {
                out.push((0xe0 | (uni >> 12)) as u8);
            } else {
                out.push((0xf0 | (uni >> 18)) as u8);
                out.push((0x80 | ((uni >> 12) & 0x3f)) as u8);
            }
            out.push((0x80 | ((uni >> 6) & 0x3f)) as u8);
        }
        out.push((0x80 | (uni & 0x3f)) as u8);
    }
    true
}

fn parse_string(out: &mut impl Sink, inp: &mut Input) -> bool {
    loop {
        let ch = inp.getc();
        if ch < i32::from(b' ') {
            inp.ungetc();
            return false;
        } else if ch == i32::from(b'"') {
            return true;
        } else if ch == i32::from(b'\\') {
            let ch = inp.getc();
            if ch == -1 {
                return false;
            }
            let b = match ch as u8 {
                b'"' => b'"',
                b'\\' => b'\\',
                b'/' => b'/',
                b'b' => 0x08,
                b'f' => 0x0c,
                b'n' => b'\n',
                b'r' => b'\r',
                b't' => b'\t',
                b'u' => {
                    if !parse_codepoint(out, inp) {
                        return false;
                    }
                    continue;
                }
                _ => return false,
            };
            out.push(b);
        } else {
            out.push(ch as u8);
        }
    }
}

/// `_parse_number`: the longest run of `[0-9+eE.-]`.
fn parse_number<'a>(inp: &mut Input<'a>) -> &'a [u8] {
    // Bytes are taken from the input directly: the run is contiguous.
    let start = inp.cur();
    let mut end = start;
    loop {
        let ch = inp.getc();
        if (i32::from(b'0')..=i32::from(b'9')).contains(&ch)
            || b"+-eE.".iter().any(|&c| i32::from(c) == ch)
        {
            end += 1;
        } else {
            inp.ungetc();
            break;
        }
    }
    &inp.s[start..end]
}

/// glibc `strtoimax(s, &end, 10)` consuming all of `s` without `ERANGE`.
fn strtoimax_full(s: &[u8]) -> Option<i64> {
    let (neg, digits) = match s.first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let mut v: i128 = 0;
    for &d in digits {
        v = v * 10 + i128::from(d - b'0');
        if v > 1 << 63 {
            return None; // ERANGE
        }
    }
    i64::try_from(if neg { -v } else { v }).ok()
}

/// glibc `strtod` consuming all of `s` (only `[0-9+eE.-]` can occur here).
fn strtod_full(s: &[u8]) -> Option<f64> {
    let mut i = 0;
    if matches!(s.first(), Some(b'+' | b'-')) {
        i = 1;
    }
    let int_digits = s[i..].iter().take_while(|b| b.is_ascii_digit()).count();
    i += int_digits;
    let mut frac_digits = 0;
    if s.get(i) == Some(&b'.') {
        frac_digits = s[i + 1..].iter().take_while(|b| b.is_ascii_digit()).count();
        if int_digits + frac_digits > 0 {
            i += 1 + frac_digits;
        }
    }
    if int_digits + frac_digits == 0 {
        return None; // strtod consumed nothing
    }
    if matches!(s.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(s.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        let exp_digits = s[j.min(s.len())..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if exp_digits > 0 {
            i = j + exp_digits;
        }
    }
    if i != s.len() {
        return None;
    }
    // Same grammar, correctly rounded on both sides; overflow gives inf.
    std::str::from_utf8(s).ok()?.parse::<f64>().ok()
}

/// A parse context: what to do with each piece the parser finds.
pub trait Context {
    type Str: Sink;
    fn set_null(&mut self) -> bool;
    fn set_bool(&mut self, b: bool) -> bool;
    fn set_int64(&mut self, i: i64) -> bool;
    fn set_number(&mut self, f: f64) -> Result<bool, Overflow>;
    fn parse_string(&mut self, inp: &mut Input) -> bool;
    fn parse_array_start(&mut self) -> bool;
    fn parse_array_item<const INT64: bool>(&mut self, inp: &mut Input) -> Result<bool, Overflow>;
    fn parse_array_stop(&mut self) -> bool;
    fn parse_object_start(&mut self) -> bool;
    fn parse_object_item<const INT64: bool>(
        &mut self,
        inp: &mut Input,
        key: Vec<u8>,
    ) -> Result<bool, Overflow>;
    fn parse_object_stop(&mut self) -> bool;
}

/// `default_parse_context`: builds the value tree.
pub struct DefaultContext<'v> {
    out: &'v mut Value,
    depths: usize,
}

impl<'v> DefaultContext<'v> {
    pub fn new(out: &'v mut Value, depths: usize) -> Self {
        DefaultContext { out, depths }
    }
}

impl Context for DefaultContext<'_> {
    type Str = Vec<u8>;
    fn set_null(&mut self) -> bool {
        *self.out = Value::Null;
        true
    }
    fn set_bool(&mut self, b: bool) -> bool {
        *self.out = Value::Bool(b);
        true
    }
    fn set_int64(&mut self, i: i64) -> bool {
        *self.out = Value::Int64(i);
        true
    }
    fn set_number(&mut self, f: f64) -> Result<bool, Overflow> {
        *self.out = Value::number(f)?;
        Ok(true)
    }
    fn parse_string(&mut self, inp: &mut Input) -> bool {
        *self.out = Value::String(Vec::new());
        let Value::String(s) = self.out else {
            unreachable!()
        };
        parse_string(s, inp)
    }
    fn parse_array_start(&mut self) -> bool {
        if self.depths == 0 {
            return false;
        }
        self.depths -= 1;
        *self.out = Value::Array(Vec::new());
        true
    }
    fn parse_array_item<const INT64: bool>(&mut self, inp: &mut Input) -> Result<bool, Overflow> {
        let Value::Array(a) = self.out else {
            unreachable!()
        };
        a.push(Value::Null);
        let last = a.last_mut().expect("just pushed");
        // The child gets a copy of the depth budget.
        parse_value::<INT64, _>(&mut DefaultContext::new(last, self.depths), inp)
    }
    fn parse_array_stop(&mut self) -> bool {
        self.depths += 1;
        true
    }
    fn parse_object_start(&mut self) -> bool {
        if self.depths == 0 {
            return false;
        }
        // Upstream does not decrement here (objects never use up depth).
        *self.out = Value::Object(Object::new());
        true
    }
    fn parse_object_item<const INT64: bool>(
        &mut self,
        inp: &mut Input,
        key: Vec<u8>,
    ) -> Result<bool, Overflow> {
        let Value::Object(o) = self.out else {
            unreachable!()
        };
        let slot = o.entry(key).or_default(); // `o[key]`
        parse_value::<INT64, _>(&mut DefaultContext::new(slot, self.depths), inp)
    }
    fn parse_object_stop(&mut self) -> bool {
        self.depths += 1;
        true
    }
}

/// `null_parse_context`: validates without building anything.
pub struct NullContext {
    depths: usize,
}

impl NullContext {
    pub fn new(depths: usize) -> Self {
        NullContext { depths }
    }
}

impl Context for NullContext {
    type Str = Discard;
    fn set_null(&mut self) -> bool {
        true
    }
    fn set_bool(&mut self, _: bool) -> bool {
        true
    }
    fn set_int64(&mut self, _: i64) -> bool {
        true
    }
    fn set_number(&mut self, _: f64) -> Result<bool, Overflow> {
        Ok(true) // no value is built, so nothing throws
    }
    fn parse_string(&mut self, inp: &mut Input) -> bool {
        parse_string(&mut Discard, inp)
    }
    fn parse_array_start(&mut self) -> bool {
        if self.depths == 0 {
            return false;
        }
        self.depths -= 1;
        true
    }
    fn parse_array_item<const INT64: bool>(&mut self, inp: &mut Input) -> Result<bool, Overflow> {
        parse_value::<INT64, _>(self, inp)
    }
    fn parse_array_stop(&mut self) -> bool {
        self.depths += 1;
        true
    }
    fn parse_object_start(&mut self) -> bool {
        if self.depths == 0 {
            return false;
        }
        self.depths -= 1;
        true
    }
    fn parse_object_item<const INT64: bool>(
        &mut self,
        inp: &mut Input,
        _: Vec<u8>,
    ) -> Result<bool, Overflow> {
        // Upstream gives a level back per member, not per object.
        self.depths += 1;
        parse_value::<INT64, _>(self, inp)
    }
    fn parse_object_stop(&mut self) -> bool {
        true
    }
}

fn parse_array<const INT64: bool, C: Context>(
    ctx: &mut C,
    inp: &mut Input,
) -> Result<bool, Overflow> {
    if !ctx.parse_array_start() {
        return Ok(false);
    }
    if inp.expect(b']') {
        return Ok(ctx.parse_array_stop());
    }
    loop {
        if !ctx.parse_array_item::<INT64>(inp)? {
            return Ok(false);
        }
        if !inp.expect(b',') {
            break;
        }
    }
    Ok(inp.expect(b']') && ctx.parse_array_stop())
}

fn parse_object<const INT64: bool, C: Context>(
    ctx: &mut C,
    inp: &mut Input,
) -> Result<bool, Overflow> {
    if !ctx.parse_object_start() {
        return Ok(false);
    }
    if inp.expect(b'}') {
        return Ok(ctx.parse_object_stop());
    }
    loop {
        let mut key = Vec::new();
        if !inp.expect(b'"') || !parse_string(&mut key, inp) || !inp.expect(b':') {
            return Ok(false);
        }
        if !ctx.parse_object_item::<INT64>(inp, key)? {
            return Ok(false);
        }
        if !inp.expect(b',') {
            break;
        }
    }
    Ok(inp.expect(b'}') && ctx.parse_object_stop())
}

/// `_parse(ctx, in)`: one value.
pub fn parse_value<const INT64: bool, C: Context>(
    ctx: &mut C,
    inp: &mut Input,
) -> Result<bool, Overflow> {
    inp.skip_ws();
    let ch = inp.getc();
    match u8::try_from(ch) {
        Ok(b'n') => return Ok(inp.matches(b"ull") && ctx.set_null()),
        Ok(b'f') => return Ok(inp.matches(b"alse") && ctx.set_bool(false)),
        Ok(b't') => return Ok(inp.matches(b"rue") && ctx.set_bool(true)),
        Ok(b'"') => return Ok(ctx.parse_string(inp)),
        Ok(b'[') => return parse_array::<INT64, C>(ctx, inp),
        Ok(b'{') => return parse_object::<INT64, C>(ctx, inp),
        Ok(b'0'..=b'9' | b'-') => {
            inp.ungetc();
            let num = parse_number(inp);
            if num.is_empty() {
                return Ok(false);
            }
            if INT64 {
                if let Some(i) = strtoimax_full(num) {
                    return Ok(ctx.set_int64(i));
                }
            }
            return match strtod_full(num) {
                Some(f) => ctx.set_number(f),
                None => Ok(false),
            };
        }
        _ => {}
    }
    inp.ungetc();
    Ok(false)
}

/// `_parse(ctx, first, last, &err)`: returns the position where parsing
/// stopped, and the error if it failed.
pub fn parse_with<const INT64: bool, C: Context>(
    ctx: &mut C,
    s: &[u8],
) -> (usize, Result<(), ParseError>) {
    let mut inp = Input::new(s);
    match parse_value::<INT64, C>(ctx, &mut inp) {
        Ok(true) => (inp.cur(), Ok(())),
        Ok(false) => {
            let mut err = format!("syntax error at line {} near: ", inp.line).into_bytes();
            loop {
                let ch = inp.getc();
                if ch == -1 || ch == i32::from(b'\n') {
                    break;
                } else if ch >= i32::from(b' ') {
                    err.push(ch as u8);
                }
            }
            (inp.cur(), Err(ParseError::Syntax(err)))
        }
        // The exception leaves the iterator where it was; there is no `cur()`.
        Err(Overflow) => (inp.cur, Err(ParseError::Overflow)),
    }
}

/// `parse(out, first, last, &err)` with the default context.
pub fn parse<const INT64: bool>(out: &mut Value, s: &[u8]) -> (usize, Result<(), ParseError>) {
    parse_with::<INT64, _>(&mut DefaultContext::new(out, DEFAULT_MAX_DEPTHS), s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g17() {
        assert_eq!(format_number(0.1), "0.10000000000000001");
        assert_eq!(format_number(1e300), "1.0000000000000001e+300");
        assert_eq!(format_number(9007199254740992.0), "9007199254740992");
        assert_eq!(format_number(1e17), "1e+17");
        assert_eq!(format_number(-0.0), "-0");
        assert_eq!(format_number(1.5e-5), "1.5e-05");
    }
}
