//! `getPatternParts(path)` and its `validateRepeatedParts`.

use crate::u;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    /// `*`: `'zero-or-more'`
    ZeroOrMore,
    /// `+`: `'one-or-more'`
    OneOrMore,
}

/// One `PatternPart`. `None` and `false` are properties the JavaScript never
/// set (absent, not `undefined`); the keys are always added in the order
/// segment, name, pattern, optional, repeat.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    /// Index in the path where `segment` starts: segment, name and pattern
    /// are all substrings of the path (name at `start + 1`, pattern right
    /// after the name and its `(`), so a binding can slice instead of copy.
    pub start: usize,
    pub segment: Vec<u16>,
    pub name: Option<Vec<u16>>,
    pub pattern: Option<Vec<u16>>,
    pub optional: bool,
    pub repeat: Option<Repeat>,
}

const COLON: u16 = b':' as u16;
const SLASH: u16 = b'/' as u16;

fn truthy(s: &Option<Vec<u16>>) -> bool {
    s.as_ref().is_some_and(|s| !s.is_empty())
}

fn error(message: &str, path: &[u16]) -> Vec<u16> {
    let mut m = u(message);
    m.extend_from_slice(path);
    m
}

/// `getPatternParts(path)`; `Err` carries the `Error` message.
pub fn get_pattern_parts(path: &[u16]) -> Result<Vec<Part>, Vec<u16>> {
    let is = |c: Option<u16>, x: u8| c == Some(u16::from(x));
    let mut parts: Vec<Part> = Vec::new();
    let mut current = Part::default();
    let mut is_regex = false;
    let mut is_param = false;
    let mut has_repeat = false;
    let mut is_escaped = false;
    let mut is_in_char_class = false;
    let mut regex_inner_parens = 0u32;

    let mut i = 0;
    while i <= path.len() {
        let ch = path.get(i).copied();
        let next = path.get(i + 1).copied();
        if let Some(c) = ch {
            current.segment.push(c);
        }

        if is(ch, b':') {
            if current.segment == [COLON] {
                is_param = true;
            } else if !is_regex {
                return Err(error(
                    "Encountered ':' in the middle of a segment in path: ",
                    path,
                ));
            }
        } else if is(ch, b'(') && !is_escaped && !is_in_char_class {
            if !is_param {
                return Err(error(
                    "Encountered '(' without preceding ':' in path: ",
                    path,
                ));
            }
            if is_regex {
                regex_inner_parens += 1;
            } else {
                is_regex = true;
            }
        } else if is(ch, b')') && !is_escaped && !is_in_char_class {
            if !(is_param && is_regex) {
                return Err(error(
                    "Encountered ')' without preceding '(' in path: ",
                    path,
                ));
            }
            if regex_inner_parens > 0 {
                regex_inner_parens -= 1;
            } else {
                current
                    .pattern
                    .get_or_insert_with(Vec::new)
                    .push(u16::from(b')'));
                is_regex = false;
                is_param = false;
            }
        } else if is(ch, b'?') && !is_regex {
            if !truthy(&current.name) {
                return Err(error(
                    "Encountered '?' without preceding ':' in path: ",
                    path,
                ));
            }
            is_param = false;
            current.optional = true;
        } else if truthy(&current.name)
            && !is_regex
            && (is(ch, b'*') || is(ch, b'+'))
            && (next.is_none() || b"/?*+".iter().any(|&x| is(next, x)))
        {
            if current.optional || (next.is_some() && !is(next, b'/')) {
                return Err(error("Cannot combine path param modifiers in path: ", path));
            }
            is_param = false;
            current.repeat = Some(if is(ch, b'*') {
                Repeat::ZeroOrMore
            } else {
                Repeat::OneOrMore
            });
            has_repeat = true;
        } else if ch.is_none() || (is(ch, b'/') && !is_regex) {
            is_param = false;
            // segment.replace(/\/$/, '')
            if current.segment.last() == Some(&SLASH) {
                current.segment.pop();
            }
            if current.segment.is_empty() {
                current.start = i + 1;
                i += 1;
                continue;
            }
            if let Some(name) = current.name.as_mut() {
                if name.first() == Some(&COLON) {
                    name.remove(0);
                }
                if name.is_empty() {
                    return Err(error(
                        "Encountered ':' without a param name in path: ",
                        path,
                    ));
                }
            }
            if let Some(p) = current.pattern.as_mut().filter(|p| !p.is_empty()) {
                if p.first() == Some(&u16::from(b'(')) {
                    p.remove(0);
                }
                if p.last() == Some(&u16::from(b')')) {
                    p.pop();
                }
            }
            parts.push(std::mem::take(&mut current));
            current.start = i + 1;
            if ch.is_none() {
                break;
            }
        }

        if is_regex {
            // ch is a code unit here: the end of input breaks or continues above.
            let c = ch.unwrap_or_default();
            current.pattern.get_or_insert_with(Vec::new).push(c);
            if is_escaped {
                is_escaped = false;
            } else if c == u16::from(b'\\') {
                is_escaped = true;
            } else if c == u16::from(b'[') {
                is_in_char_class = true;
            } else if c == u16::from(b']') {
                is_in_char_class = false;
            }
        }

        if is_param && !is_regex {
            current.name.get_or_insert_with(Vec::new).extend(ch);
        }
        i += 1;
    }

    if is_regex {
        return Err(error("Could not find closing ')' in path: ", path));
    }

    let params: Vec<&Vec<u16>> = parts
        .iter()
        .filter_map(|p| p.name.as_ref())
        .filter(|n| !n.is_empty())
        .collect();
    for (index, param) in params.iter().enumerate() {
        if params.iter().position(|p| p == param) != Some(index) {
            let mut m = u("Duplicate param name '");
            m.extend_from_slice(param);
            m.extend(u("' found in path: "));
            m.extend_from_slice(path);
            return Err(m);
        }
    }

    if has_repeat {
        validate_repeated_parts(&parts, path)?;
    }
    Ok(parts)
}

fn validate_repeated_parts(parts: &[Part], path: &[u16]) -> Result<(), Vec<u16>> {
    let star = [u16::from(b'*')];
    let mut variable: Option<&Part> = None;
    for part in parts {
        if !truthy(&part.name) && part.segment != star {
            variable = None;
            continue;
        }
        if part.repeat.is_none() && !part.optional && part.segment != star {
            continue;
        }
        if variable.is_some_and(|v| v.repeat.is_some() || part.repeat.is_some()) {
            return Err(error(
                "A repeated param must be separated from optional, repeated, or wildcard segments by a static segment: ",
                path,
            ));
        }
        variable = Some(part);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[u16]) -> String {
        String::from_utf16_lossy(v)
    }

    #[test]
    fn parts() {
        let p = get_pattern_parts(&u("/users/:id(\\d+)?/files/:rest*")).unwrap();
        assert_eq!(p.len(), 4);
        assert_eq!(s(&p[1].segment), ":id(\\d+)?");
        assert_eq!(s(p[1].name.as_ref().unwrap()), "id");
        assert_eq!(s(p[1].pattern.as_ref().unwrap()), "\\d+");
        assert!(p[1].optional);
        let path = u("/users/:id(\\d+)?/files/:rest*");
        for part in get_pattern_parts(&path).unwrap() {
            assert_eq!(
                &path[part.start..part.start + part.segment.len()],
                &part.segment[..]
            );
            if let Some(n) = &part.name {
                assert_eq!(&path[part.start + 1..part.start + 1 + n.len()], &n[..]);
                if let Some(pt) = &part.pattern {
                    let at = part.start + 2 + n.len();
                    assert_eq!(&path[at..at + pt.len()], &pt[..]);
                }
            }
        }
        assert_eq!(p[3].repeat, Some(Repeat::ZeroOrMore));
    }

    #[test]
    fn errors() {
        let e = get_pattern_parts(&u("a:b")).unwrap_err();
        assert_eq!(
            s(&e),
            "Encountered ':' in the middle of a segment in path: a:b"
        );
        let e = get_pattern_parts(&u(":a/:a")).unwrap_err();
        assert_eq!(s(&e), "Duplicate param name 'a' found in path: :a/:a");
        assert!(get_pattern_parts(&u(":a*/:b?")).is_err());
        assert!(get_pattern_parts(&u(":a(x")).is_err());
    }
}
