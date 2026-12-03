//! Port of `de.siegmar.fastcsv.reader.StrictCsvParser#consume` (and the
//! `materialize`/`cleanDelimiters` it calls): scan one record out of the
//! parser's `char[]` buffer.
//!
//! The Java version calls the callback handler for every field. Calling back
//! into Java from native code is slow, so the port writes *events* to an
//! `int[]` instead and the Java side replays them in order: `addField`,
//! `setComment`, `setEmpty`, and the "unexpected character" error. Escaped
//! quotes are unescaped in the buffer in place, as `cleanDelimiters` does.

const CR: u16 = b'\r' as u16;
const LF: u16 = b'\n' as u16;

pub const STATUS_ESCAPED_QUOTE: i32 = 64;
pub const STATUS_LAST_CHAR_WAS_CR: i32 = 32;
pub const STATUS_COMMENTED_RECORD: i32 = 16;
pub const STATUS_NEW_FIELD: i32 = 8;
pub const STATUS_QUOTED_MODE: i32 = 4;
pub const STATUS_QUOTED_FIELD: i32 = 2;
pub const STATUS_DATA_FIELD: i32 = 1;
pub const STATUS_RESET: i32 = 0;

/// Event codes written to the event array.
pub const EV_FIELD: i32 = 1; // begin, len, quoted
pub const EV_COMMENT: i32 = 2; // begin, len
pub const EV_EMPTY: i32 = 3;
pub const EV_UNEXPECTED_CHAR: i32 = 4; // char

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub fsep: u16,
    pub q_char: u16,
    pub c_char: u16,
    pub comments_enabled: bool,
    pub allow_extra_chars_after_closing_quote: bool,
}

/// The parser fields `consume` reads and writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    /// `csvBuffer.pos`
    pub pos: usize,
    /// `csvBuffer.begin`
    pub begin: usize,
    /// `status`
    pub status: i32,
    pub first_field: bool,
    pub lines: i32,
}

struct Events<'a> {
    out: &'a mut [i32],
    n: usize,
}

impl Events<'_> {
    fn push(&mut self, v: &[i32]) {
        self.out[self.n..self.n + v.len()].copy_from_slice(v);
        self.n += v.len();
    }
    fn room(&self) -> bool {
        self.out.len() - self.n >= 4
    }
}

/// What `consume` returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// `consume` returned `moreDataNeeded`; `state` holds the new fields.
    Done { more_data_needed: bool },
    /// The event array filled up: the state is saved as at a buffer end and
    /// the caller calls again (no data is fetched, `pos < len`).
    Yield,
    /// `CsvParseException` after the events written so far. Only `lines`
    /// and `first_field` of `state` are updated (the Java fields that
    /// `consume` assigns directly); pos, begin and status are not.
    Error,
}

/// `cleanDelimiters`: each escape pair becomes one quote; returns the length.
fn clean_delimiters(buf: &mut [u16], begin: usize, end: usize, q: u16) -> usize {
    let mut i = begin;
    while i < end && buf[i] != q {
        i += 1;
    }
    let mut new_pos = i;
    let mut escape = false;
    while i < end {
        let c = buf[i];
        i += 1;
        if c == q {
            escape = !escape;
            if escape {
                continue;
            }
        }
        buf[new_pos] = c;
        new_pos += 1;
    }
    new_pos - begin
}

fn materialize(buf: &mut [u16], begin: usize, end: usize, status: i32, q: u16, ev: &mut Events) {
    if status & STATUS_QUOTED_FIELD != 0 {
        let after_quote = begin + 1;
        let closing = buf[end - 1] == q && status & STATUS_QUOTED_MODE == 0;
        let end_after_field = end - usize::from(closing);
        let len = if status & STATUS_ESCAPED_QUOTE != 0 {
            clean_delimiters(buf, after_quote, end_after_field, q)
        } else {
            end_after_field - after_quote
        };
        ev.push(&[EV_FIELD, after_quote as i32, len as i32, 1]);
    } else if status & STATUS_COMMENTED_RECORD != 0 {
        ev.push(&[EV_COMMENT, begin as i32, (end - begin) as i32]);
    } else {
        ev.push(&[EV_FIELD, begin as i32, (end - begin) as i32, 0]);
    }
}

/// `consume(lBuf, lLen)`. `events` must hold at least 4 ints; returns the
/// outcome and the number of event ints written.
pub fn consume(
    buf: &mut [u16],
    len: usize,
    cfg: &Config,
    st: &mut State,
    events: &mut [i32],
) -> (Outcome, usize) {
    let mut ev = Events { out: events, n: 0 };
    let (q, fsep) = (cfg.q_char, cfg.fsep);
    let mut pos = st.pos;
    let mut begin = st.begin;
    let mut ls = st.status;
    let mut more = true;

    'outer: {
        // do { ... } while (lPos < lLen), where `continue mode_check` jumps
        // to the condition
        'mode: loop {
            if ls & STATUS_QUOTED_MODE != 0 {
                while pos < len {
                    let c = buf[pos];
                    pos += 1;
                    if c == q {
                        ls &= !(STATUS_QUOTED_MODE | STATUS_LAST_CHAR_WAS_CR);
                        if pos < len {
                            continue 'mode;
                        }
                        break 'mode;
                    } else if c == CR {
                        ls |= STATUS_LAST_CHAR_WAS_CR;
                        st.lines += 1;
                    } else if c == LF {
                        if ls & STATUS_LAST_CHAR_WAS_CR == 0 {
                            st.lines += 1;
                        } else {
                            ls &= !STATUS_LAST_CHAR_WAS_CR;
                        }
                    } else {
                        ls &= !STATUS_LAST_CHAR_WAS_CR;
                        while pos < len {
                            let la = buf[pos];
                            if la <= CR || la == q {
                                break;
                            }
                            pos += 1;
                        }
                    }
                }
            } else if ls & STATUS_COMMENTED_RECORD != 0 {
                while pos < len {
                    let la = buf[pos];
                    pos += 1;
                    if la == CR || la == LF {
                        materialize(buf, begin, pos - 1, ls, q, &mut ev);
                        st.status = if la == CR {
                            STATUS_LAST_CHAR_WAS_CR
                        } else {
                            STATUS_RESET
                        };
                        begin = pos;
                        more = false;
                        break 'outer;
                    }
                }
            } else {
                while pos < len {
                    if !ev.room() {
                        st.status = ls;
                        st.pos = pos;
                        st.begin = begin;
                        return (Outcome::Yield, ev.n);
                    }
                    let c = buf[pos];
                    pos += 1;
                    if c == fsep {
                        materialize(buf, begin, pos - 1, ls, q, &mut ev);
                        ls = STATUS_NEW_FIELD;
                        begin = pos;
                        st.first_field = false;
                    } else if c == CR {
                        if st.first_field && pos - 1 == begin {
                            ev.push(&[EV_EMPTY]);
                        } else {
                            materialize(buf, begin, pos - 1, ls, q, &mut ev);
                        }
                        st.status = STATUS_LAST_CHAR_WAS_CR;
                        begin = pos;
                        more = false;
                        break 'outer;
                    } else if c == LF {
                        if ls & STATUS_LAST_CHAR_WAS_CR == 0 {
                            if st.first_field && pos - 1 == begin {
                                ev.push(&[EV_EMPTY]);
                            } else {
                                materialize(buf, begin, pos - 1, ls, q, &mut ev);
                            }
                            st.status = STATUS_RESET;
                            begin = pos;
                            more = false;
                            break 'outer;
                        }
                        ls = STATUS_RESET;
                        begin = pos;
                    } else if cfg.comments_enabled
                        && c == cfg.c_char
                        && (ls == STATUS_RESET || ls == STATUS_LAST_CHAR_WAS_CR)
                    {
                        begin = pos;
                        ls = STATUS_COMMENTED_RECORD;
                        if pos < len {
                            continue 'mode;
                        }
                        break 'mode;
                    } else if c == q && ls & STATUS_DATA_FIELD == 0 {
                        let escaped = if ls & STATUS_QUOTED_FIELD != 0 {
                            STATUS_ESCAPED_QUOTE
                        } else {
                            0
                        };
                        ls = STATUS_QUOTED_FIELD | STATUS_QUOTED_MODE | escaped;
                        if pos < len {
                            continue 'mode;
                        }
                        break 'mode;
                    } else if ls & STATUS_QUOTED_FIELD == 0 {
                        ls = STATUS_DATA_FIELD;
                        while pos < len {
                            let la = buf[pos];
                            if la <= CR || la == fsep {
                                break;
                            }
                            pos += 1;
                        }
                    } else if cfg.allow_extra_chars_after_closing_quote {
                        ls |= STATUS_ESCAPED_QUOTE;
                    } else {
                        ev.push(&[EV_UNEXPECTED_CHAR, i32::from(c)]);
                        return (Outcome::Error, ev.n);
                    }
                }
            }
            if pos >= len {
                break 'mode;
            }
        }
        st.status = ls;
    }
    st.pos = pos;
    st.begin = begin;
    (
        Outcome::Done {
            more_data_needed: more,
        },
        ev.n,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const CFG: Config = Config {
        fsep: b',' as u16,
        q_char: b'"' as u16,
        c_char: b'#' as u16,
        comments_enabled: true,
        allow_extra_chars_after_closing_quote: false,
    };

    fn run(input: &str) -> (Vec<String>, State) {
        let mut buf: Vec<u16> = input.encode_utf16().collect();
        let len = buf.len();
        let mut st = State {
            pos: 0,
            begin: 0,
            status: 0,
            first_field: true,
            lines: 1,
        };
        let mut ev = [0i32; 64];
        let (out, n) = consume(&mut buf, len, &CFG, &mut st, &mut ev);
        assert!(matches!(
            out,
            Outcome::Done {
                more_data_needed: false
            }
        ));
        let mut fields = Vec::new();
        let mut i = 0;
        while i < n {
            match ev[i] {
                EV_FIELD => {
                    let (b, l) = (ev[i + 1] as usize, ev[i + 2] as usize);
                    fields.push(String::from_utf16_lossy(&buf[b..b + l]));
                    i += 4;
                }
                EV_COMMENT => {
                    let (b, l) = (ev[i + 1] as usize, ev[i + 2] as usize);
                    fields.push(format!("#{}", String::from_utf16_lossy(&buf[b..b + l])));
                    i += 3;
                }
                _ => {
                    fields.push("<empty>".into());
                    i += 1;
                }
            }
        }
        (fields, st)
    }

    #[test]
    fn records() {
        assert_eq!(run("a,\"b \"\"c\"\"\",d\nrest").0, ["a", "b \"c\"", "d"]);
        let (f, st) = run("\"x\r\ny\",z\r\n");
        assert_eq!(f, ["x\r\ny", "z"]);
        assert_eq!(st.lines, 2);
        assert_eq!(st.status, STATUS_LAST_CHAR_WAS_CR);
        assert_eq!(run("# note\n").0, ["# note"]);
        assert_eq!(run("\n").0, ["<empty>"]);
    }
}
