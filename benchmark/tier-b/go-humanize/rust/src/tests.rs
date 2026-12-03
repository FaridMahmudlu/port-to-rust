//! Examples from the Go doc comments. The real evidence is the unmodified Go
//! test suite run against this crate (harness/run_original_suite.sh) and the
//! differential harness; these only guard the Rust-only build.
use super::*;

#[test]
fn doc_examples() {
    assert_eq!(bytes(82_854_982), "83 MB");
    assert_eq!(bytes_n(82_854_982, 3), "82.9 MB");
    assert_eq!(ibytes(82_854_982), "79 MiB");
    assert_eq!(ibytes_n(123_456_789, 6), "117.738 MiB");
    assert_eq!(parse_bytes(b"42 mib"), Ok(44_040_192));
    assert_eq!(comma(834_142), "834,142");
    assert_eq!(comma(i64::MIN), "-9,223,372,036,854,775,808");
    assert_eq!(commaf(834_142.32), "834,142.32");
    assert_eq!(commaf_with_digits(1000.0, 2), "1,000.00");
    assert_eq!(si(2.2345e-12, b"F"), "2.2345 pF".as_bytes());
    assert_eq!(si_with_digits(2.2345e-12, 2, b"F"), "2.23 pF".as_bytes());
    assert_eq!(format_float(b"#,###.##", 12345.6789).unwrap(), "12,345.68");
    assert_eq!(
        format_float("#\u{202F}###,##".as_bytes(), 12345.6789).unwrap(),
        "12\u{202F}345,68"
    );
    assert_eq!(ordinal(3), "3rd");
    assert_eq!(ordinal(-11), "-11th");
}

#[test]
fn go_specific_behavior() {
    // 'İ' lowercases to 'i' in Go (simple mapping), so this is a valid unit.
    assert_eq!(parse_bytes("1 KİB".as_bytes()), Ok(1024));
    // ParseSI: RE2 `.` stops at a newline.
    assert_eq!(parse_si(b"1 kB\nrest").unwrap().1, b"B");
    // ParseFloat range error still yields the value.
    assert!(matches!(parse_commaf(b"1e400"), Err((v, _)) if v == f64::INFINITY));
    assert_eq!(
        parse_comma(b"x").unwrap_err().1.to_string(),
        "strconv.ParseInt: parsing \"x\": invalid syntax"
    );
    assert_eq!(
        format_float(b"x##", 1.0).unwrap_err().0,
        "FormatFloat(): invalid positive sign directive"
    );
}
