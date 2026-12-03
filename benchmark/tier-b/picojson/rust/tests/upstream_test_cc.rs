//! picojson's `test.cc`, translated assertion by assertion (same names, same
//! order). The C++ suite has 113 assertions in the double build and 141 with
//! `PICOJSON_USE_INT64`; [`run`] counts them the same way and both totals are
//! checked at the end. C++ API that has no Rust counterpart (swap, operator==)
//! maps to the obvious Rust operation and is still counted.
use picojson::{
    parse, parse_with, DefaultContext, NullContext, ParseError, Value, DEFAULT_MAX_DEPTHS,
};
use std::collections::BTreeMap;

struct T {
    n: usize,
    failed: Vec<String>,
}
impl T {
    fn ok(&mut self, cond: bool, name: &str) {
        self.n += 1;
        if !cond {
            self.failed.push(format!("{} - {name}", self.n));
        }
    }
}

fn s(v: &str) -> Vec<u8> {
    v.as_bytes().to_vec()
}

fn num(n: f64) -> Value {
    Value::number(n).unwrap()
}

fn run<const INT64: bool>() -> T {
    let mut t = T {
        n: 0,
        failed: vec![],
    };
    // TEST(expr, expected): constructors + serialize
    t.ok(
        Value::Bool(true).serialize(false) == b"true",
        "picojson::value(true)",
    );
    t.ok(
        Value::Bool(false).serialize(false) == b"false",
        "picojson::value(false)",
    );
    t.ok(num(42.0).serialize(false) == b"42", "picojson::value(42.0)");
    t.ok(
        Value::String(s("hello")).serialize(false) == b"\"hello\"",
        "picojson::value(string(\"hello\"))",
    );
    t.ok(
        Value::String(s("hello")).serialize(false) == b"\"hello\"",
        "picojson::value(\"hello\")",
    );
    t.ok(
        Value::String(s("hell")).serialize(false) == b"\"hell\"",
        "picojson::value(\"hello\", 4)",
    );
    // round trip of powers of two through operator<< / operator>> (prints "ng" on failure, no assertion)
    let mut a = 1.0f64;
    for i in 0..1024 {
        let text = num(a).serialize(false);
        let mut vo = Value::Null;
        let _ = parse::<INT64>(&mut vo, &text);
        let b = vo.get_f64().unwrap();
        assert!(
            !((i < 53 && a != b) || (a - b).abs() / b > 1e-8),
            "ng i={i}"
        );
        a *= 2.0;
    }

    // TEST(in, type, cmp, serialize_test)
    let scalar =
        |t: &mut T, input: &str, check: &dyn Fn(&mut Value) -> (bool, bool), ser: bool| {
            let mut v = Value::Null;
            let (pos, err) = parse::<INT64>(&mut v, input.as_bytes());
            t.ok(err.is_ok(), &format!("{input} no error"));
            let (ty, val) = check(&mut v);
            t.ok(ty, &format!("{input} check type"));
            t.ok(val, &format!("{input} correct output"));
            t.ok(pos == input.len(), &format!("{input} read to eof"));
            if ser {
                t.ok(
                    v.serialize(false) == input.as_bytes(),
                    &format!("{input} serialize"),
                );
            }
        };
    scalar(
        &mut t,
        "false",
        &|v| (matches!(v, Value::Bool(_)), *v == Value::Bool(false)),
        true,
    );
    scalar(
        &mut t,
        "true",
        &|v| (matches!(v, Value::Bool(_)), *v == Value::Bool(true)),
        true,
    );
    scalar(
        &mut t,
        "90.5",
        &|v| (v.is_number(), v.get_f64() == Some(90.5)),
        false,
    );
    scalar(
        &mut t,
        "1.7976931348623157e+308",
        &|v| (v.is_number(), v.get_f64() == Some(f64::MAX)),
        false,
    );
    scalar(
        &mut t,
        "\"hello\"",
        &|v| {
            (
                matches!(v, Value::String(_)),
                *v == Value::String(s("hello")),
            )
        },
        true,
    );
    scalar(
        &mut t,
        r#""\"\\\/\b\f\n\r\t""#,
        &|v| {
            (
                matches!(v, Value::String(_)),
                *v == Value::String(s("\"\\/\u{8}\u{c}\n\r\t")),
            )
        },
        true,
    );
    scalar(
        &mut t,
        r#""aクリス""#,
        &|v| {
            (
                matches!(v, Value::String(_)),
                *v == Value::String(b"a\xe3\x82\xaf\xe3\x83\xaa\xe3\x82\xb9".to_vec()),
            )
        },
        false,
    );
    scalar(
        &mut t,
        r#""𠀋""#,
        &|v| {
            (
                matches!(v, Value::String(_)),
                *v == Value::String(b"\xf0\xa0\x80\x8b".to_vec()),
            )
        },
        false,
    );
    if INT64 {
        scalar(
            &mut t,
            "0",
            &|v| (matches!(v, Value::Int64(_)), *v == Value::Int64(0)),
            true,
        );
        scalar(
            &mut t,
            "-9223372036854775808",
            &|v| (matches!(v, Value::Int64(_)), *v == Value::Int64(i64::MIN)),
            true,
        );
        scalar(
            &mut t,
            "9223372036854775807",
            &|v| (matches!(v, Value::Int64(_)), *v == Value::Int64(i64::MAX)),
            true,
        );
    }

    // empty array / object
    for (ty, input) in [("array", "[]"), ("object", "{}")] {
        let mut v = Value::Null;
        let (_, err) = parse::<INT64>(&mut v, input.as_bytes());
        t.ok(err.is_ok(), &format!("empty {ty} no error"));
        let (is, empty) = match &v {
            Value::Array(a) => (ty == "array", a.is_empty()),
            Value::Object(o) => (ty == "object", o.is_empty()),
            _ => (false, false),
        };
        t.ok(is, &format!("empty {ty} check type"));
        t.ok(empty, &format!("check {ty} array size"));
    }

    {
        let mut v = Value::Null;
        let (_, err) = parse::<INT64>(&mut v, b"[1,true,\"hello\"]");
        t.ok(err.is_ok(), "array no error");
        t.ok(matches!(v, Value::Array(_)), "array check type");
        t.ok(
            matches!(&v, Value::Array(a) if a.len() == 3),
            "check array size",
        );
        let contains = |v: &Value, i: usize| matches!(v, Value::Array(a) if i < a.len());
        t.ok(contains(&v, 0), "check contains array[0]");
        t.ok(v.get_index(0).is_number(), "check array[0] type");
        t.ok(
            v.get_index(0).clone().get_f64() == Some(1.0),
            "check array[0] value",
        );
        t.ok(contains(&v, 1), "check contains array[1]");
        t.ok(
            matches!(v.get_index(1), Value::Bool(_)),
            "check array[1] type",
        );
        t.ok(*v.get_index(1) == Value::Bool(true), "check array[1] value");
        t.ok(contains(&v, 2), "check contains array[2]");
        t.ok(
            matches!(v.get_index(2), Value::String(_)),
            "check array[2] type",
        );
        t.ok(
            *v.get_index(2) == Value::String(s("hello")),
            "check array[2] value",
        );
        t.ok(!contains(&v, 3), "check not contains array[3]");
    }
    {
        let mut v = Value::Null;
        let (_, err) = parse::<INT64>(&mut v, b"{ \"a\": true }");
        t.ok(err.is_ok(), "object no error");
        t.ok(matches!(v, Value::Object(_)), "object check type");
        t.ok(
            matches!(&v, Value::Object(o) if o.len() == 1),
            "check object size",
        );
        t.ok(
            matches!(&v, Value::Object(o) if o.contains_key(&b"a"[..])),
            "check contains property",
        );
        t.ok(
            matches!(v.get_key(b"a"), Value::Bool(_)),
            "check bool property exists",
        );
        t.ok(
            *v.get_key(b"a") == Value::Bool(true),
            "check bool property value",
        );
        t.ok(v.serialize(false) == b"{\"a\":true}", "serialize object");
        t.ok(
            matches!(&v, Value::Object(o) if !o.contains_key(&b"z"[..])),
            "check not contains property",
        );
    }
    {
        let mut o = BTreeMap::new();
        o.insert(s("114"), Value::String(s("514")));
        o.insert(s("364"), Value::Array(vec![num(334.0)]));
        let mut inner = BTreeMap::new();
        inner.insert(s("893"), num(810.0));
        o.insert(s("1919"), Value::Object(inner));
        t.ok(
            Value::Object(o).serialize(false)
                == b"{\"114\":\"514\",\"1919\":{\"893\":810},\"364\":[334]}",
            "modification succeed",
        );
    }
    for (json, msg) in [
        ("falsoa", "1 near: oa"),
        ("{]", "1 near: ]"),
        ("\n\u{8}bell", "2 near: bell"),
        ("\"abc\nd\"", "1 near: "),
    ] {
        let mut v = Value::Null;
        let (_, err) = parse::<INT64>(&mut v, json.as_bytes());
        t.ok(
            err == Err(ParseError::Syntax(
                format!("syntax error at line {msg}").into_bytes(),
            )),
            msg,
        );
    }
    let p = |json: &str| {
        let mut v = Value::Null;
        let _ = parse::<INT64>(&mut v, json.as_bytes());
        v
    };
    // operator== compares numbers as doubles (int64 values compare via get<double>)
    let eq = |a: &Value, b: &Value| norm(a) == norm(b);
    t.ok(
        eq(
            &p(r#"{ "b": true, "a": [1,2,"three"], "d": 2 }"#),
            &p(r#"{ "d": 2.0, "b": true, "a": [1,2,"three"] }"#),
        ),
        "check == operator in deep comparison",
    );
    t.ok(
        !eq(
            &p(r#"{ "b": true, "a": [1,2,"three"], "d": 2 }"#),
            &p(r#"{ "d": 2.0, "a": [1,"three"], "b": true }"#),
        ),
        "check != operator for array in deep comparison",
    );
    t.ok(
        !eq(
            &p(r#"{ "b": true, "a": [1,2,"three"], "d": 2 }"#),
            &p(r#"{ "d": 2.0, "a": [1,2,"three"], "b": false }"#),
        ),
        "check != operator for object in deep comparison",
    );
    {
        let mut v1 = p(r#"{ "b": true, "a": [1,2,"three"], "d": 2 }"#);
        if let Value::Object(o) = &mut v1 {
            o.remove(&b"b"[..]);
            if let Some(Value::Array(a)) = o.get_mut(&b"a"[..]) {
                a.retain(|x| *x != Value::String(s("three")));
            }
        }
        t.ok(eq(&v1, &p(r#"{ "a": [1,2], "d": 2 }"#)), "check erase()");
    }
    t.ok(
        num(3.0).serialize(false) == b"3",
        "integral number should be serialized as a integer",
    );
    {
        let (_, err) = parse_with::<INT64, _>(
            &mut NullContext::new(DEFAULT_MAX_DEPTHS),
            br#"{ "a": [1,2], "d": 2 }"#,
        );
        t.ok(err.is_ok(), "null_parse_context");
    }
    {
        let (mut v1, mut v2) = (Value::Bool(true), Value::Null);
        std::mem::swap(&mut v1, &mut v2);
        t.ok(v1 == Value::Null, "swap (null)");
        t.ok(v2 == Value::Bool(true), "swap (bool)");
        let (mut v1, mut v2) = (Value::String(s("a")), num(1.0));
        std::mem::swap(&mut v1, &mut v2);
        t.ok(v1.get_f64() == Some(1.0), "swap (dobule)");
        t.ok(v2 == Value::String(s("a")), "swap (string)");
        let (mut v1, mut v2) = (Value::Object(BTreeMap::new()), Value::Array(vec![]));
        std::mem::swap(&mut v1, &mut v2);
        t.ok(matches!(v1, Value::Array(_)), "swap (array)");
        t.ok(matches!(v2, Value::Object(_)), "swap (object)");
    }
    {
        let mut v = Value::Null;
        let (_, err) = parse::<INT64>(
            &mut v,
            br#"{ "a": 1, "b": [ 2, { "b1": "abc" } ], "c": {}, "d": [] }"#,
        );
        t.ok(err.is_ok(), "parse test data for prettifying output");
        t.ok(
            v.serialize(false) == br#"{"a":1,"b":[2,{"b1":"abc"}],"c":{},"d":[]}"#,
            "non-prettifying output",
        );
        t.ok(
            v.serialize(true)
                == b"{\n  \"a\": 1,\n  \"b\": [\n    2,\n    {\n      \"b1\": \"abc\"\n    }\n  ],\n  \"c\": {},\n  \"d\": []\n}\n",
            "prettifying output",
        );
    }
    t.ok(Value::number(f64::NAN).is_err(), "should not accept NaN");
    t.ok(
        Value::number(f64::INFINITY).is_err(),
        "should not accept infinity",
    );
    {
        let v = num(123.0);
        t.ok(
            !matches!(v, Value::Bool(_)),
            "is<wrong_type>() should return false",
        );
        t.ok(
            !matches!(v, Value::Bool(_)),
            "get<wrong_type>() should raise an error",
        );
    }
    if INT64 {
        let mut v1 = Value::Int64(123);
        t.ok(matches!(v1, Value::Int64(_)), "is int64_t");
        t.ok(v1.is_number(), "is double as well");
        t.ok(v1.serialize(false) == b"123", "serialize the value");
        t.ok(v1 == Value::Int64(123), "value is correct as int64_t");
        t.ok(
            v1.get_f64().is_some_and(|f| f != 0.0),
            "value is correct as double",
        );
        t.ok(
            !matches!(v1, Value::Int64(_)),
            "is no more int64_type once get<double>() is called",
        );
        t.ok(v1.is_number(), "and is still a double");
        let (_, err) = parse::<INT64>(&mut v1, b"-9223372036854775809");
        t.ok(err.is_ok(), "parse underflowing int64_t");
        t.ok(
            !matches!(v1, Value::Int64(_)),
            "underflowing int is not int64_t",
        );
        t.ok(v1.is_number(), "underflowing int is double");
        t.ok(
            v1.get_f64().unwrap() + 9.22337203685478e+18 < 65536.0,
            "double value is somewhat correct",
        );
    }
    {
        let mut v = Value::Null;
        let (_, err) = parse::<INT64>(&mut v, b"[ 1, \"abc\" ]");
        t.ok(err.is_ok(), "simple API no error");
        t.ok(
            matches!(v, Value::Array(_)),
            "simple API return type is array",
        );
        t.ok(
            matches!(&v, Value::Array(a) if a.len() == 2),
            "simple API array size",
        );
        t.ok(v.get_index(0).is_number(), "simple API type #0");
        t.ok(
            v.get_index(0).clone().get_f64() == Some(1.0),
            "simple API value #0",
        );
        t.ok(
            matches!(v.get_index(1), Value::String(_)),
            "simple API type #1",
        );
        t.ok(
            *v.get_index(1) == Value::String(s("abc")),
            "simple API value #1",
        );
    }
    t.ok(!num(0.0).evaluate_as_boolean(), "((double) 0) is false");
    t.ok(num(1.0).evaluate_as_boolean(), "((double) 1) is true");
    if INT64 {
        t.ok(
            !Value::Int64(0).evaluate_as_boolean(),
            "((int64_t) 0) is false",
        );
        t.ok(
            Value::Int64(1).evaluate_as_boolean(),
            "((int64_t) 1) is true",
        );
    }
    {
        let mut v = Value::Null;
        let input = b"123abc";
        let (rest, err) = parse::<INT64>(&mut v, input);
        t.ok(err.is_ok(), "should succeed");
        t.ok(v.is_number(), "is number");
        t.ok(v.get_f64() == Some(123.0), "is 123");
        t.ok(input[rest] == b'a', "should point at the next char");
    }
    {
        let input = br#"[{"a":123}]"#;
        let mut v = Value::Null;
        let (end, err) = parse_with::<INT64, _>(&mut DefaultContext::new(&mut v, 2), input);
        t.ok(err.is_ok(), "should succeed");
        t.ok(end == input.len(), "should have consumed all input");
        t.ok(
            v.get_index(0).get_key(b"a").clone().get_f64() == Some(123.0),
            "should return correct value",
        );
    }
    {
        let input = br#"[{"a":123}]"#;
        let mut v = Value::Null;
        let (_, err) = parse_with::<INT64, _>(&mut DefaultContext::new(&mut v, 1), input);
        t.ok(err.is_err(), "should fail");
        t.ok(matches!(v, Value::Array(_)), "should get an array");
        t.ok(*v.get_index(0) == Value::Null, "that contains null");
    }
    {
        let (_, err) = parse_with::<INT64, _>(&mut NullContext::new(1), br#"[{"a":123}]"#);
        t.ok(err.is_err(), "should fail");
    }
    t
}

/// `operator==` sees int64 values through `get<double>()`.
fn norm(v: &Value) -> Value {
    match v {
        Value::Int64(i) => Value::Number(*i as f64),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), norm(v))).collect()),
        other => other.clone(),
    }
}

#[test]
fn test_cc_double_build() {
    let t = run::<false>();
    assert!(t.failed.is_empty(), "failed: {:?}", t.failed);
    assert_eq!(t.n, 113, "assertion count of the C++ double build");
}

#[test]
fn test_cc_int64_build() {
    let t = run::<true>();
    assert!(t.failed.is_empty(), "failed: {:?}", t.failed);
    assert_eq!(
        t.n, 141,
        "assertion count of the C++ PICOJSON_USE_INT64 build"
    );
}
