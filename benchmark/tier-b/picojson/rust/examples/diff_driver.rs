//! Rust side of harness/diff_test.sh: same input file, same output format as
//! harness/diff_driver.cc. Usage: diff_driver CASES [int64]
use picojson::{parse_with, DefaultContext, NullContext, ParseError, Value};
use std::io::{BufWriter, Read, Write};

fn hex(out: &mut impl Write, s: &[u8]) {
    const D: &[u8; 16] = b"0123456789abcdef";
    let v: Vec<u8> = s
        .iter()
        .flat_map(|&c| [D[(c >> 4) as usize], D[(c & 15) as usize]])
        .collect();
    out.write_all(&v).unwrap();
}

fn run<const INT64: bool>(data: &[u8]) {
    const DEPTHS: [usize; 9] = [100, 100, 100, 100, 0, 1, 2, 3, 5];
    let mut out = BufWriter::new(std::io::stdout().lock());
    let mut rest = data;
    let mut i = 0;
    while rest.len() >= 4 {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        let case = &rest[4..4 + n];
        rest = &rest[4 + n..];
        let depth = DEPTHS[i % 9];
        i += 1;

        let mut v = Value::Null;
        let (stop, res) = parse_with::<INT64, _>(&mut DefaultContext::new(&mut v, depth), case);
        let (status, err): (&str, &[u8]) = match &res {
            Ok(()) => ("ok", b""),
            Err(ParseError::Syntax(e)) => ("err", e),
            Err(ParseError::Overflow) => ("overflow", b""),
        };
        // An exception leaves the C++ `stop` at the start.
        let stop = if matches!(res, Err(ParseError::Overflow)) {
            0
        } else {
            stop
        };
        write!(out, "{status} {stop} ").unwrap();
        hex(&mut out, err);
        out.write_all(b" ").unwrap();
        hex(&mut out, &v.serialize(false));
        out.write_all(b" ").unwrap();
        hex(&mut out, &v.serialize(true));
        out.write_all(b"\n").unwrap();

        let (stop, res) = parse_with::<INT64, _>(&mut NullContext::new(depth), case);
        let err: &[u8] = match &res {
            Err(ParseError::Syntax(e)) => e,
            _ => b"",
        };
        write!(out, "{} {stop} ", if res.is_ok() { "ok" } else { "err" }).unwrap();
        hex(&mut out, err);
        out.write_all(b"\n").unwrap();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut data = Vec::new();
    std::fs::File::open(&args[1])
        .unwrap()
        .read_to_end(&mut data)
        .unwrap();
    if args.get(2).map(String::as_str) == Some("int64") {
        run::<true>(&data);
    } else {
        run::<false>(&data);
    }
}
