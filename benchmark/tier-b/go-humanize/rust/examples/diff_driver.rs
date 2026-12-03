//! Differential driver: same input and output format as harness/go-driver.
use humanize as h;
use std::io::{BufRead, BufWriter, Write};

fn f64_arg(s: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(s, 16).unwrap())
}
fn bytes_arg(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn q(b: impl AsRef<[u8]>) -> String {
    b.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}
fn fb(f: f64) -> String {
    format!("{:016x}", f.to_bits())
}
fn e<T>(r: &Result<T, h::Error>) -> String {
    match r {
        Ok(_) => "ok".into(),
        Err(err) => q(err.to_string()),
    }
}

fn run(a: &[&str]) -> String {
    let i = |k: usize| a[k].parse::<i64>().unwrap();
    let u = |k: usize| a[k].parse::<u64>().unwrap();
    match a[0] {
        "Bytes" => q(h::bytes(u(1))),
        "BytesN" => q(h::bytes_n(u(1), i(2))),
        "IBytes" => q(h::ibytes(u(1))),
        "IBytesN" => q(h::ibytes_n(u(1), i(2))),
        "ParseBytes" => {
            let r = h::parse_bytes(&bytes_arg(a[1]));
            format!("{} {}", r.as_ref().copied().unwrap_or(0), e(&r))
        }
        "Comma" => q(h::comma(i(1))),
        "Commaf" => q(h::commaf(f64_arg(a[1]))),
        "CommafWithDigits" => q(h::commaf_with_digits(f64_arg(a[1]), i(2))),
        "ParseComma" => match h::parse_comma(&bytes_arg(a[1])) {
            Ok(v) => format!("{v} ok"),
            Err((v, err)) => format!("{v} {}", q(err.to_string())),
        },
        "ParseCommaf" => match h::parse_commaf(&bytes_arg(a[1])) {
            Ok(v) => format!("{} ok", fb(v)),
            Err((v, err)) => format!("{} {}", fb(v), q(err.to_string())),
        },
        "Ftoa" => q(h::ftoa(f64_arg(a[1]))),
        "FtoaWithDigits" => q(h::ftoa_with_digits(f64_arg(a[1]), i(2))),
        "ComputeSI" => {
            let (v, p) = h::compute_si(f64_arg(a[1]));
            format!("{} {}", fb(v), q(p))
        }
        "SI" => q(h::si(f64_arg(a[1]), &bytes_arg(a[2]))),
        "SIWithDigits" => q(h::si_with_digits(f64_arg(a[1]), i(2), &bytes_arg(a[3]))),
        "ParseSI" => match h::parse_si(&bytes_arg(a[1])) {
            Ok((v, unit)) => format!("{} {} ok", fb(v), q(unit)),
            Err((_, _, h::Error::Invalid)) => {
                format!("{} {} {}", fb(0.0), q(""), q("invalid input"))
            }
            Err((v, unit, err)) => format!("{} {} {}", fb(v), q(unit), q(err.to_string())),
        },
        "FormatFloat" => match h::format_float(&bytes_arg(a[1]), f64_arg(a[2])) {
            Ok(s) => q(s),
            Err(p) => format!("panic {}", q(p.0)),
        },
        "FormatInteger" => match h::format_integer(&bytes_arg(a[1]), i(2)) {
            Ok(s) => q(s),
            Err(p) => format!("panic {}", q(p.0)),
        },
        "Ordinal" => q(h::ordinal(i(1))),
        _ => "unknown".into(),
    }
}

fn main() {
    let stdin = std::io::stdin();
    let mut out = BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let a: Vec<&str> = line.split('\t').collect();
        writeln!(out, "{}", run(&a)).unwrap();
    }
}
