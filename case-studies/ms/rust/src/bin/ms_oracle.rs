//! Differential-test oracle: same protocol as `harness/oracle.mjs`.
//! Reads one JSON request per line; prints `num <JS string>` | `str <s>` | `err <message>`.
use std::io::{self, BufRead, Write};

use ms::{Options, Output, Value, format, js_number_to_string, ms, parse, parse_strict};

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let req: serde_json::Value = serde_json::from_str(&line).map_err(io::Error::other)?;
        let func = req["fn"].as_str().unwrap_or_default();
        let opts = req
            .get("long")
            .and_then(serde_json::Value::as_bool)
            .map(|long| Options { long });
        let num = req
            .get("num")
            .and_then(serde_json::Value::as_str)
            .map(|n| n.parse::<f64>().unwrap_or(f64::NAN));
        let arg = req
            .get("arg")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let result = match (func, num) {
            ("ms", Some(n)) => ms(Value::Num(n), opts),
            ("ms", None) => ms(Value::Str(arg), opts),
            ("format", Some(n)) => format(n, opts).map(Output::Str),
            ("parseStrict", _) => parse_strict(arg).map(Output::Num),
            _ => parse(arg).map(Output::Num),
        };
        match result {
            Ok(Output::Num(n)) => writeln!(out, "num {}", js_number_to_string(n))?,
            Ok(Output::Str(s)) => writeln!(out, "str {s}")?,
            Err(e) => writeln!(out, "err {e}")?,
        }
    }
    out.flush()
}
