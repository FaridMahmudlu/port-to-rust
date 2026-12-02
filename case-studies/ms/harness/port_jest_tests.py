#!/usr/bin/env python3
"""Mechanically port vercel/ms Jest tests to Rust (tests/ported_jest.rs).

Each `it(...)` block becomes one #[test]. Calls with arguments that are not
representable in typed Rust (undefined, null, [], {}, wrong primitive type)
are rejected by the compiler and are therefore listed, not ported.
Usage: port_jest_tests.py <ms/src> <out.rs>
"""
import glob
import json
import os
import re
import sys

SRC, OUT = sys.argv[1], sys.argv[2]
MSG = '"{}", '  # assert message format string (stmt contains braces)
FUNCS = {"ms", "parse", "parseStrict", "format"}


def matching(s, i):
    """Index of the bracket closing s[i]."""
    pairs = {"(": ")", "{": "}", "[": "]"}
    stack, q = [], None
    while i < len(s):
        c = s[i]
        if q:
            if c == "\\":
                i += 1
            elif c == q:
                q = None
        elif c in "'\"`":
            q = c
        elif c in pairs:
            stack.append(pairs[c])
        elif stack and c == stack[-1]:
            stack.pop()
            if not stack:
                return i
        i += 1
    raise ValueError("unbalanced")


def split_args(s):
    out, depth, cur, q = [], 0, "", None
    for c in s:
        if q:
            cur += c
            if c == q:
                q = None
            continue
        if c in "'\"":
            q = c
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        if c == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += c
    if cur.strip():
        out.append(cur.strip())
    return out


def js_str(lit):
    m = re.fullmatch(r"'((?:[^'\\]|\\.)*)'(?:\.repeat\((\d+)\))?", lit.strip())
    if not m:
        return None
    body = m.group(1).replace('"', '\\"')
    rust = f'"{body}"'
    return f"{rust}.repeat({m.group(2)})" if m.group(2) else rust


def js_num(expr):
    e = expr.strip()
    if not re.fullmatch(r"[-+*/ 0-9.()]+", e):
        return None
    return re.sub(r"(?<![\w.])(\d+(?:\.\d+)?)(?![\w.])", r"\1_f64", e)


def call(expr):
    """Translate `fn(args)` to a Rust expression yielding Result<_, Error>; None if untyped."""
    m = re.match(r"\s*(\w+)\(", expr)
    if not m or m.group(1) not in FUNCS:
        return None, None
    fn = m.group(1)
    start = expr.index("(", m.start())
    args = split_args(expr[start + 1:matching(expr, start)])
    opts = "None"
    if len(args) == 2:
        if re.fullmatch(r"\{\s*long:\s*true\s*\}", args[1]):
            opts = "Some(Options { long: true })"
        elif re.fullmatch(r"\{\s*long:\s*false\s*\}", args[1]):
            opts = "Some(Options { long: false })"
        else:
            return None, None
    a = args[0]
    s, n = js_str(a), js_num(a)
    ref = (lambda x: f"&{x}" if x.endswith(")") else x)  # borrow only owned String from .repeat()
    if fn == "ms":
        if s:
            return f"ms(Value::Str({ref(s)}), {opts})", "ms"
        if n:
            return f"ms(Value::Num({n}), {opts})", "ms"
    elif fn in ("parse", "parseStrict"):
        rust_fn = "parse_strict" if fn == "parseStrict" else "parse"
        if s:
            return f"{rust_fn}({ref(s)})", "num"
    elif fn == "format":
        if n:
            return f"format({n}, {opts})", "str"
        if a in ("NaN", "Infinity", "-Infinity"):
            v = {"NaN": "f64::NAN", "Infinity": "f64::INFINITY", "-Infinity": "f64::NEG_INFINITY"}[a]
            return f"format({v}, {opts})", "str"
    if fn == "ms" and a in ("NaN", "Infinity", "-Infinity"):
        v = {"NaN": "f64::NAN", "Infinity": "f64::INFINITY", "-Infinity": "f64::NEG_INFINITY"}[a]
        return f"ms(Value::Num({v}), {opts})", "ms"
    return None, None


def expected(kind, lit):
    s, n = js_str(lit), js_num(lit)
    if kind == "ms":
        return f"Output::Str({s}.to_owned())" if s else f"Output::Num({n})"
    return f"{s}.to_owned()" if s else n


def port_expect(stmt, untyped):
    stmt = re.sub(r"//[^\n]*", "", stmt)  # drop line comments such as // @ts-expect-error
    stmt = " ".join(stmt.split())
    m = re.match(r"expect\(\(\) => \{ (.*?); \}\)\.(not\.)?toThrow\(\)$", stmt)
    if m:
        expr, kind = call(m.group(1))
        if not expr:
            untyped.append(m.group(1))
            return None
        return f"assert!({expr}.{'is_ok' if m.group(2) else 'is_err'}(), {MSG}{json.dumps(stmt, ensure_ascii=False)});"
    m = re.match(r"expect\(Number\.isNaN\((.*)\)\)\.toBe\(true\)$", stmt)
    if m:
        expr, kind = call(m.group(1))
        if kind == "ms":
            return f"assert!(matches!({expr}, Ok(Output::Num(x)) if x.is_nan()), {MSG}{json.dumps(stmt, ensure_ascii=False)});"
        return f"assert!({expr}.is_ok_and(f64::is_nan), {MSG}{json.dumps(stmt, ensure_ascii=False)});"
    m = re.match(r"expect\((.*)\)\.toBe\((.*?),?\s*\)$", stmt)
    if m:
        expr, kind = call(m.group(1))
        if not expr:
            untyped.append(m.group(1))
            return None
        return f"assert_eq!({expr}, Ok({expected(kind, m.group(2))}), {MSG}{json.dumps(stmt, ensure_ascii=False)});"
    raise ValueError(f"unhandled: {stmt}")


def main():
    out = ["//! Ported mechanically from vercel/ms Jest tests by harness/port_jest_tests.py. Do not edit.",
           "// Arithmetic is kept exactly as written in the JS source (e.g. `-1 * 60000`).\n#![allow(clippy::unreadable_literal, clippy::float_cmp, clippy::neg_multiply)]",
           "use ms::{format, ms, parse, parse_strict, Options, Output, Value};", ""]
    untyped, n_tests, n_asserts, names = [], 0, 0, set()
    for path in sorted(glob.glob(os.path.join(SRC, "*.test.ts"))):
        text = open(path, encoding="utf-8").read()
        prefix = os.path.basename(path).split(".")[0].replace("-", "_")
        describe = ""
        for m in re.finditer(r"(describe|it)\(\s*'([^']*)'", text):
            if m.group(1) == "describe":
                describe = re.sub(r"\W+", "_", m.group(2)).strip("_").lower()
                continue
            body_start = text.index("{", text.index("=>", m.end()))
            body = text[body_start + 1:matching(text, body_start)]
            stmts, i = [], 0
            while True:
                j = body.find("expect(", i)
                if j < 0:
                    break
                k = matching(body, j + len("expect"))
                end = body.index(";", k)
                tail_open = body.find("(", k)
                close = matching(body, tail_open)
                stmts.append(body[j:close + 1])
                i = max(end, close) + 1
            lines = [x for x in (port_expect(s, untyped) for s in stmts) if x]
            if not lines:
                continue
            name = f"{prefix}_{describe}_{re.sub(r'\W+', '_', m.group(2)).strip('_').lower()}"
            base, c = name, 2
            while name in names:
                name, c = f"{base}_{c}", c + 1
            names.add(name)
            n_tests += 1
            n_asserts += len(lines)
            out.append("#[test]")
            out.append(f"fn {name}() {{")
            out += [f"    {line}" for line in lines]
            out.append("}")
            out.append("")
    out.append(f"// Ported: {n_tests} tests, {n_asserts} assertions.")
    out.append(f"// Not ported (argument not representable in typed Rust, rejected at compile time): {len(untyped)}")
    for u in untyped:
        out.append(f"//   {u}")
    with open(OUT, "w", encoding="utf-8") as fh:
        fh.write("\n".join(out) + "\n")
    print(f"{n_tests} tests, {n_asserts} assertions, {len(untyped)} untyped calls skipped")


if __name__ == "__main__":
    main()
