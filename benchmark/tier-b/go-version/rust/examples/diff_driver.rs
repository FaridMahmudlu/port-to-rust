//! Differential driver: same input and output format as harness/go-driver.
use goversion as gv;
use std::io::{BufRead, BufWriter, Write};

fn arg(s: &str) -> Vec<u8> {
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
fn desc(v: &gv::Version) -> String {
    let segs: Vec<String> = v.segments.iter().map(|s| s.to_string()).collect();
    format!(
        "{} {} {} {} [{}]",
        q(v.to_bytes()),
        q(&v.original),
        q(&v.pre),
        q(&v.metadata),
        segs.join(" ")
    )
}
fn constraints_string(c: &[gv::Constraint]) -> Vec<u8> {
    c.iter()
        .map(|x| x.original.clone())
        .collect::<Vec<_>>()
        .join(&b","[..])
}

fn run(a: &[&str]) -> String {
    match a[0] {
        "NewVersion" => match gv::new_version(&arg(a[1]), &arg(a[2])) {
            Ok(v) => format!("{} core={}", desc(&v), q(v.core().to_bytes())),
            Err(e) => format!("err {}", q(&e.0)),
        },
        "NewSemver" => match gv::new_semver(&arg(a[1])) {
            Ok(v) => desc(&v),
            Err(e) => format!("err {}", q(&e.0)),
        },
        "Compare" => match (
            gv::new_version(&arg(a[1]), b""),
            gv::new_version(&arg(a[2]), b""),
        ) {
            (Ok(x), Ok(y)) => format!(
                "{} {} {} {}",
                x.compare(&y),
                y.compare(&x),
                gv::equal(Some(&x), Some(&y)),
                x.less_than(&y)
            ),
            _ => "skip".into(),
        },
        "Check" => match gv::new_constraint(&arg(a[1])) {
            Err(e) => format!("err {}", q(&e.0)),
            Ok(c) => match gv::new_version(&arg(a[2]), b"") {
                Err(_) => format!("cons {}", q(constraints_string(&c))),
                Ok(v) => {
                    let each: Vec<String> = c.iter().map(|x| x.check(&v).to_string()).collect();
                    format!(
                        "{} {} {}",
                        gv::check_all(&c, &v),
                        each.join(","),
                        q(constraints_string(&c))
                    )
                }
            },
        },
        "Equals" => match (
            gv::new_constraint(&arg(a[1])),
            gv::new_constraint(&arg(a[2])),
        ) {
            (Ok(x), Ok(y)) => format!(
                "{} {} {}",
                gv::constraints_equals(&x, &y),
                gv::constraints_equals(&x, &x),
                gv::constraints_equals(&y, &x)
            ),
            _ => "skip".into(),
        },
        _ => "unknown".into(),
    }
}

fn main() {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let a: Vec<&str> = line.split('\t').collect();
        writeln!(out, "{}", run(&a)).unwrap();
    }
}
