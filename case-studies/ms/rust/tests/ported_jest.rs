//! Ported mechanically from vercel/ms Jest tests by harness/port_jest_tests.py. Do not edit.
// Arithmetic is kept exactly as written in the JS source (e.g. `-1 * 60000`).
#![allow(clippy::unreadable_literal, clippy::float_cmp, clippy::neg_multiply)]
use ms::{Options, Output, Value, format, ms, parse, parse_strict};

#[test]
fn format_format_number_long_true_should_not_throw_an_error() {
    assert!(
        format(500_f64, Some(Options { long: true })).is_ok(),
        "{}",
        "expect(() => { format(500, { long: true }); }).not.toThrow()"
    );
}

#[test]
fn format_format_number_long_true_should_support_milliseconds() {
    assert_eq!(
        format(500_f64, Some(Options { long: true })),
        Ok("500 ms".to_owned()),
        "{}",
        "expect(format(500, { long: true })).toBe('500 ms')"
    );
    assert_eq!(
        format(-500_f64, Some(Options { long: true })),
        Ok("-500 ms".to_owned()),
        "{}",
        "expect(format(-500, { long: true })).toBe('-500 ms')"
    );
}

#[test]
fn format_format_number_long_true_should_support_seconds() {
    assert_eq!(
        format(1000_f64, Some(Options { long: true })),
        Ok("1 second".to_owned()),
        "{}",
        "expect(format(1000, { long: true })).toBe('1 second')"
    );
    assert_eq!(
        format(1200_f64, Some(Options { long: true })),
        Ok("1 second".to_owned()),
        "{}",
        "expect(format(1200, { long: true })).toBe('1 second')"
    );
    assert_eq!(
        format(10000_f64, Some(Options { long: true })),
        Ok("10 seconds".to_owned()),
        "{}",
        "expect(format(10000, { long: true })).toBe('10 seconds')"
    );
    assert_eq!(
        format(-1000_f64, Some(Options { long: true })),
        Ok("-1 second".to_owned()),
        "{}",
        "expect(format(-1000, { long: true })).toBe('-1 second')"
    );
    assert_eq!(
        format(-1200_f64, Some(Options { long: true })),
        Ok("-1 second".to_owned()),
        "{}",
        "expect(format(-1200, { long: true })).toBe('-1 second')"
    );
    assert_eq!(
        format(-10000_f64, Some(Options { long: true })),
        Ok("-10 seconds".to_owned()),
        "{}",
        "expect(format(-10000, { long: true })).toBe('-10 seconds')"
    );
}

#[test]
fn format_format_number_long_true_should_support_minutes() {
    assert_eq!(
        format(60_f64 * 1000_f64, Some(Options { long: true })),
        Ok("1 minute".to_owned()),
        "{}",
        "expect(format(60 * 1000, { long: true })).toBe('1 minute')"
    );
    assert_eq!(
        format(60_f64 * 1200_f64, Some(Options { long: true })),
        Ok("1 minute".to_owned()),
        "{}",
        "expect(format(60 * 1200, { long: true })).toBe('1 minute')"
    );
    assert_eq!(
        format(60_f64 * 10000_f64, Some(Options { long: true })),
        Ok("10 minutes".to_owned()),
        "{}",
        "expect(format(60 * 10000, { long: true })).toBe('10 minutes')"
    );
    assert_eq!(
        format(-1_f64 * 60_f64 * 1000_f64, Some(Options { long: true })),
        Ok("-1 minute".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 1000, { long: true })).toBe('-1 minute')"
    );
    assert_eq!(
        format(-1_f64 * 60_f64 * 1200_f64, Some(Options { long: true })),
        Ok("-1 minute".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 1200, { long: true })).toBe('-1 minute')"
    );
    assert_eq!(
        format(-1_f64 * 60_f64 * 10000_f64, Some(Options { long: true })),
        Ok("-10 minutes".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 10000, { long: true })).toBe('-10 minutes')"
    );
}

#[test]
fn format_format_number_long_true_should_support_hours() {
    assert_eq!(
        format(60_f64 * 60_f64 * 1000_f64, Some(Options { long: true })),
        Ok("1 hour".to_owned()),
        "{}",
        "expect(format(60 * 60 * 1000, { long: true })).toBe('1 hour')"
    );
    assert_eq!(
        format(60_f64 * 60_f64 * 1200_f64, Some(Options { long: true })),
        Ok("1 hour".to_owned()),
        "{}",
        "expect(format(60 * 60 * 1200, { long: true })).toBe('1 hour')"
    );
    assert_eq!(
        format(60_f64 * 60_f64 * 10000_f64, Some(Options { long: true })),
        Ok("10 hours".to_owned()),
        "{}",
        "expect(format(60 * 60 * 10000, { long: true })).toBe('10 hours')"
    );
    assert_eq!(
        format(
            -1_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("-1 hour".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 60 * 1000, { long: true })).toBe('-1 hour')"
    );
    assert_eq!(
        format(
            -1_f64 * 60_f64 * 60_f64 * 1200_f64,
            Some(Options { long: true })
        ),
        Ok("-1 hour".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 60 * 1200, { long: true })).toBe('-1 hour')"
    );
    assert_eq!(
        format(
            -1_f64 * 60_f64 * 60_f64 * 10000_f64,
            Some(Options { long: true })
        ),
        Ok("-10 hours".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 60 * 10000, { long: true })).toBe('-10 hours')"
    );
}

#[test]
fn format_format_number_long_true_should_support_days() {
    assert_eq!(
        format(
            1_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("1 day".to_owned()),
        "{}",
        "expect(format(1 * 24 * 60 * 60 * 1000, { long: true })).toBe('1 day')"
    );
    assert_eq!(
        format(
            1_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64,
            Some(Options { long: true })
        ),
        Ok("1 day".to_owned()),
        "{}",
        "expect(format(1 * 24 * 60 * 60 * 1200, { long: true })).toBe('1 day')"
    );
    assert_eq!(
        format(
            6_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("6 days".to_owned()),
        "{}",
        "expect(format(6 * 24 * 60 * 60 * 1000, { long: true })).toBe('6 days')"
    );
    assert_eq!(
        format(
            -1_f64 * 1_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("-1 day".to_owned()),
        "{}",
        "expect(format(-1 * 1 * 24 * 60 * 60 * 1000, { long: true })).toBe('-1 day')"
    );
    assert_eq!(
        format(
            -1_f64 * 1_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64,
            Some(Options { long: true })
        ),
        Ok("-1 day".to_owned()),
        "{}",
        "expect(format(-1 * 1 * 24 * 60 * 60 * 1200, { long: true })).toBe('-1 day')"
    );
    assert_eq!(
        format(
            -1_f64 * 6_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("-6 days".to_owned()),
        "{}",
        "expect(format(-1 * 6 * 24 * 60 * 60 * 1000, { long: true })).toBe( '-6 days', )"
    );
}

#[test]
fn format_format_number_long_true_should_support_weeks() {
    assert_eq!(
        format(
            1_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("1 week".to_owned()),
        "{}",
        "expect(format(1 * 7 * 24 * 60 * 60 * 1000, { long: true })).toBe('1 week')"
    );
    assert_eq!(
        format(
            2_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("2 weeks".to_owned()),
        "{}",
        "expect(format(2 * 7 * 24 * 60 * 60 * 1000, { long: true })).toBe('2 weeks')"
    );
    assert_eq!(
        format(
            -1_f64 * 1_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("-1 week".to_owned()),
        "{}",
        "expect(format(-1 * 1 * 7 * 24 * 60 * 60 * 1000, { long: true })).toBe( '-1 week', )"
    );
    assert_eq!(
        format(
            -1_f64 * 2_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("-2 weeks".to_owned()),
        "{}",
        "expect(format(-1 * 2 * 7 * 24 * 60 * 60 * 1000, { long: true })).toBe( '-2 weeks', )"
    );
}

#[test]
fn format_format_number_long_true_should_support_months() {
    assert_eq!(
        format(
            30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("1 month".to_owned()),
        "{}",
        "expect(format(30.4375 * 24 * 60 * 60 * 1000, { long: true })).toBe( '1 month', )"
    );
    assert_eq!(
        format(
            30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64,
            Some(Options { long: true })
        ),
        Ok("1 month".to_owned()),
        "{}",
        "expect(format(30.4375 * 24 * 60 * 60 * 1200, { long: true })).toBe( '1 month', )"
    );
    assert_eq!(
        format(
            30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64,
            Some(Options { long: true })
        ),
        Ok("10 months".to_owned()),
        "{}",
        "expect(format(30.4375 * 24 * 60 * 60 * 10000, { long: true })).toBe( '10 months', )"
    );
    assert_eq!(
        format(
            -1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            Some(Options { long: true })
        ),
        Ok("-1 month".to_owned()),
        "{}",
        "expect(format(-1 * 30.4375 * 24 * 60 * 60 * 1000, { long: true })).toBe( '-1 month', )"
    );
    assert_eq!(
        format(
            -1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64,
            Some(Options { long: true })
        ),
        Ok("-1 month".to_owned()),
        "{}",
        "expect(format(-1 * 30.4375 * 24 * 60 * 60 * 1200, { long: true })).toBe( '-1 month', )"
    );
    assert_eq!(
        format(
            -1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64,
            Some(Options { long: true })
        ),
        Ok("-10 months".to_owned()),
        "{}",
        "expect(format(-1 * 30.4375 * 24 * 60 * 60 * 10000, { long: true })).toBe( '-10 months', )"
    );
}

#[test]
fn format_format_number_long_true_should_support_years() {
    assert_eq!(
        format(
            365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64 + 1_f64,
            Some(Options { long: true })
        ),
        Ok("1 year".to_owned()),
        "{}",
        "expect(format(365.25 * 24 * 60 * 60 * 1000 + 1, { long: true })).toBe( '1 year', )"
    );
    assert_eq!(
        format(
            365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64 + 1_f64,
            Some(Options { long: true })
        ),
        Ok("1 year".to_owned()),
        "{}",
        "expect(format(365.25 * 24 * 60 * 60 * 1200 + 1, { long: true })).toBe( '1 year', )"
    );
    assert_eq!(
        format(
            365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64 + 1_f64,
            Some(Options { long: true })
        ),
        Ok("10 years".to_owned()),
        "{}",
        "expect(format(365.25 * 24 * 60 * 60 * 10000 + 1, { long: true })).toBe( '10 years', )"
    );
    assert_eq!(
        format(
            -1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64 - 1_f64,
            Some(Options { long: true })
        ),
        Ok("-1 year".to_owned()),
        "{}",
        "expect(format(-1 * 365.25 * 24 * 60 * 60 * 1000 - 1, { long: true })).toBe( '-1 year', )"
    );
    assert_eq!(
        format(
            -1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64 - 1_f64,
            Some(Options { long: true })
        ),
        Ok("-1 year".to_owned()),
        "{}",
        "expect(format(-1 * 365.25 * 24 * 60 * 60 * 1200 - 1, { long: true })).toBe( '-1 year', )"
    );
    assert_eq!(
        format(
            -1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64 - 1_f64,
            Some(Options { long: true })
        ),
        Ok("-10 years".to_owned()),
        "{}",
        "expect(format(-1 * 365.25 * 24 * 60 * 60 * 10000 - 1, { long: true })).toBe( '-10 years', )"
    );
}

#[test]
fn format_format_number_long_true_should_round() {
    assert_eq!(
        format(234234234_f64, Some(Options { long: true })),
        Ok("3 days".to_owned()),
        "{}",
        "expect(format(234234234, { long: true })).toBe('3 days')"
    );
    assert_eq!(
        format(-234234234_f64, Some(Options { long: true })),
        Ok("-3 days".to_owned()),
        "{}",
        "expect(format(-234234234, { long: true })).toBe('-3 days')"
    );
}

#[test]
fn format_format_number_should_not_throw_an_error() {
    assert!(
        format(500_f64, None).is_ok(),
        "{}",
        "expect(() => { format(500); }).not.toThrow()"
    );
}

#[test]
fn format_format_number_should_support_milliseconds() {
    assert_eq!(
        format(500_f64, None),
        Ok("500ms".to_owned()),
        "{}",
        "expect(format(500)).toBe('500ms')"
    );
    assert_eq!(
        format(-500_f64, None),
        Ok("-500ms".to_owned()),
        "{}",
        "expect(format(-500)).toBe('-500ms')"
    );
}

#[test]
fn format_format_number_should_support_seconds() {
    assert_eq!(
        format(1000_f64, None),
        Ok("1s".to_owned()),
        "{}",
        "expect(format(1000)).toBe('1s')"
    );
    assert_eq!(
        format(10000_f64, None),
        Ok("10s".to_owned()),
        "{}",
        "expect(format(10000)).toBe('10s')"
    );
    assert_eq!(
        format(-1000_f64, None),
        Ok("-1s".to_owned()),
        "{}",
        "expect(format(-1000)).toBe('-1s')"
    );
    assert_eq!(
        format(-10000_f64, None),
        Ok("-10s".to_owned()),
        "{}",
        "expect(format(-10000)).toBe('-10s')"
    );
}

#[test]
fn format_format_number_should_support_minutes() {
    assert_eq!(
        format(60_f64 * 1000_f64, None),
        Ok("1m".to_owned()),
        "{}",
        "expect(format(60 * 1000)).toBe('1m')"
    );
    assert_eq!(
        format(60_f64 * 10000_f64, None),
        Ok("10m".to_owned()),
        "{}",
        "expect(format(60 * 10000)).toBe('10m')"
    );
    assert_eq!(
        format(-1_f64 * 60_f64 * 1000_f64, None),
        Ok("-1m".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 1000)).toBe('-1m')"
    );
    assert_eq!(
        format(-1_f64 * 60_f64 * 10000_f64, None),
        Ok("-10m".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 10000)).toBe('-10m')"
    );
}

#[test]
fn format_format_number_should_support_hours() {
    assert_eq!(
        format(60_f64 * 60_f64 * 1000_f64, None),
        Ok("1h".to_owned()),
        "{}",
        "expect(format(60 * 60 * 1000)).toBe('1h')"
    );
    assert_eq!(
        format(60_f64 * 60_f64 * 10000_f64, None),
        Ok("10h".to_owned()),
        "{}",
        "expect(format(60 * 60 * 10000)).toBe('10h')"
    );
    assert_eq!(
        format(-1_f64 * 60_f64 * 60_f64 * 1000_f64, None),
        Ok("-1h".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 60 * 1000)).toBe('-1h')"
    );
    assert_eq!(
        format(-1_f64 * 60_f64 * 60_f64 * 10000_f64, None),
        Ok("-10h".to_owned()),
        "{}",
        "expect(format(-1 * 60 * 60 * 10000)).toBe('-10h')"
    );
}

#[test]
fn format_format_number_should_support_days() {
    assert_eq!(
        format(24_f64 * 60_f64 * 60_f64 * 1000_f64, None),
        Ok("1d".to_owned()),
        "{}",
        "expect(format(24 * 60 * 60 * 1000)).toBe('1d')"
    );
    assert_eq!(
        format(24_f64 * 60_f64 * 60_f64 * 6000_f64, None),
        Ok("6d".to_owned()),
        "{}",
        "expect(format(24 * 60 * 60 * 6000)).toBe('6d')"
    );
    assert_eq!(
        format(-1_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64, None),
        Ok("-1d".to_owned()),
        "{}",
        "expect(format(-1 * 24 * 60 * 60 * 1000)).toBe('-1d')"
    );
    assert_eq!(
        format(-1_f64 * 24_f64 * 60_f64 * 60_f64 * 6000_f64, None),
        Ok("-6d".to_owned()),
        "{}",
        "expect(format(-1 * 24 * 60 * 60 * 6000)).toBe('-6d')"
    );
}

#[test]
fn format_format_number_should_support_weeks() {
    assert_eq!(
        format(1_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64, None),
        Ok("1w".to_owned()),
        "{}",
        "expect(format(1 * 7 * 24 * 60 * 60 * 1000)).toBe('1w')"
    );
    assert_eq!(
        format(2_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64, None),
        Ok("2w".to_owned()),
        "{}",
        "expect(format(2 * 7 * 24 * 60 * 60 * 1000)).toBe('2w')"
    );
    assert_eq!(
        format(
            -1_f64 * 1_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            None
        ),
        Ok("-1w".to_owned()),
        "{}",
        "expect(format(-1 * 1 * 7 * 24 * 60 * 60 * 1000)).toBe('-1w')"
    );
    assert_eq!(
        format(
            -1_f64 * 2_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            None
        ),
        Ok("-2w".to_owned()),
        "{}",
        "expect(format(-1 * 2 * 7 * 24 * 60 * 60 * 1000)).toBe('-2w')"
    );
}

#[test]
fn format_format_number_should_support_months() {
    assert_eq!(
        format(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64, None),
        Ok("1mo".to_owned()),
        "{}",
        "expect(format(30.4375 * 24 * 60 * 60 * 1000)).toBe('1mo')"
    );
    assert_eq!(
        format(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64, None),
        Ok("1mo".to_owned()),
        "{}",
        "expect(format(30.4375 * 24 * 60 * 60 * 1200)).toBe('1mo')"
    );
    assert_eq!(
        format(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64, None),
        Ok("10mo".to_owned()),
        "{}",
        "expect(format(30.4375 * 24 * 60 * 60 * 10000)).toBe('10mo')"
    );
    assert_eq!(
        format(
            -1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64,
            None
        ),
        Ok("-1mo".to_owned()),
        "{}",
        "expect(format(-1 * 30.4375 * 24 * 60 * 60 * 1000)).toBe('-1mo')"
    );
    assert_eq!(
        format(
            -1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64,
            None
        ),
        Ok("-1mo".to_owned()),
        "{}",
        "expect(format(-1 * 30.4375 * 24 * 60 * 60 * 1200)).toBe('-1mo')"
    );
    assert_eq!(
        format(
            -1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64,
            None
        ),
        Ok("-10mo".to_owned()),
        "{}",
        "expect(format(-1 * 30.4375 * 24 * 60 * 60 * 10000)).toBe('-10mo')"
    );
}

#[test]
fn format_format_number_should_support_years() {
    assert_eq!(
        format(
            365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64 + 1_f64,
            None
        ),
        Ok("1y".to_owned()),
        "{}",
        "expect(format(365.25 * 24 * 60 * 60 * 1000 + 1)).toBe('1y')"
    );
    assert_eq!(
        format(
            365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64 + 1_f64,
            None
        ),
        Ok("1y".to_owned()),
        "{}",
        "expect(format(365.25 * 24 * 60 * 60 * 1200 + 1)).toBe('1y')"
    );
    assert_eq!(
        format(
            365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64 + 1_f64,
            None
        ),
        Ok("10y".to_owned()),
        "{}",
        "expect(format(365.25 * 24 * 60 * 60 * 10000 + 1)).toBe('10y')"
    );
    assert_eq!(
        format(
            -1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64 - 1_f64,
            None
        ),
        Ok("-1y".to_owned()),
        "{}",
        "expect(format(-1 * 365.25 * 24 * 60 * 60 * 1000 - 1)).toBe('-1y')"
    );
    assert_eq!(
        format(
            -1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64 - 1_f64,
            None
        ),
        Ok("-1y".to_owned()),
        "{}",
        "expect(format(-1 * 365.25 * 24 * 60 * 60 * 1200 - 1)).toBe('-1y')"
    );
    assert_eq!(
        format(
            -1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64 - 1_f64,
            None
        ),
        Ok("-10y".to_owned()),
        "{}",
        "expect(format(-1 * 365.25 * 24 * 60 * 60 * 10000 - 1)).toBe('-10y')"
    );
}

#[test]
fn format_format_number_should_round() {
    assert_eq!(
        format(234234234_f64, None),
        Ok("3d".to_owned()),
        "{}",
        "expect(format(234234234)).toBe('3d')"
    );
    assert_eq!(
        format(-234234234_f64, None),
        Ok("-3d".to_owned()),
        "{}",
        "expect(format(-234234234)).toBe('-3d')"
    );
}

#[test]
fn format_format_invalid_inputs_should_throw_an_error_when_format_nan() {
    assert!(
        format(f64::NAN, None).is_err(),
        "{}",
        "expect(() => { format(NaN); }).toThrow()"
    );
}

#[test]
fn format_format_invalid_inputs_should_throw_an_error_when_format_infinity() {
    assert!(
        format(f64::INFINITY, None).is_err(),
        "{}",
        "expect(() => { format(Infinity); }).toThrow()"
    );
}

#[test]
fn format_format_invalid_inputs_should_throw_an_error_when_format_infinity_2() {
    assert!(
        format(f64::NEG_INFINITY, None).is_err(),
        "{}",
        "expect(() => { format(-Infinity); }).toThrow()"
    );
}

#[test]
fn index_ms_string_should_not_throw_an_error() {
    assert!(
        ms(Value::Str("1m"), None).is_ok(),
        "{}",
        "expect(() => { ms('1m'); }).not.toThrow()"
    );
}

#[test]
fn index_ms_string_should_preserve_ms() {
    assert_eq!(
        ms(Value::Str("100"), None),
        Ok(Output::Num(100_f64)),
        "{}",
        "expect(ms('100')).toBe(100)"
    );
}

#[test]
fn index_ms_string_should_convert_from_m_to_ms() {
    assert_eq!(
        ms(Value::Str("1m"), None),
        Ok(Output::Num(60000_f64)),
        "{}",
        "expect(ms('1m')).toBe(60000)"
    );
}

#[test]
fn index_ms_string_should_convert_from_h_to_ms() {
    assert_eq!(
        ms(Value::Str("1h"), None),
        Ok(Output::Num(3600000_f64)),
        "{}",
        "expect(ms('1h')).toBe(3600000)"
    );
}

#[test]
fn index_ms_string_should_convert_d_to_ms() {
    assert_eq!(
        ms(Value::Str("2d"), None),
        Ok(Output::Num(172800000_f64)),
        "{}",
        "expect(ms('2d')).toBe(172800000)"
    );
}

#[test]
fn index_ms_string_should_convert_w_to_ms() {
    assert_eq!(
        ms(Value::Str("3w"), None),
        Ok(Output::Num(1814400000_f64)),
        "{}",
        "expect(ms('3w')).toBe(1814400000)"
    );
}

#[test]
fn index_ms_string_should_convert_s_to_ms() {
    assert_eq!(
        ms(Value::Str("1s"), None),
        Ok(Output::Num(1000_f64)),
        "{}",
        "expect(ms('1s')).toBe(1000)"
    );
}

#[test]
fn index_ms_string_should_convert_ms_to_ms() {
    assert_eq!(
        ms(Value::Str("100ms"), None),
        Ok(Output::Num(100_f64)),
        "{}",
        "expect(ms('100ms')).toBe(100)"
    );
}

#[test]
fn index_ms_string_should_convert_y_to_ms() {
    assert_eq!(
        ms(Value::Str("1y"), None),
        Ok(Output::Num(31557600000_f64)),
        "{}",
        "expect(ms('1y')).toBe(31557600000)"
    );
}

#[test]
fn index_ms_string_should_work_with_decimals() {
    assert_eq!(
        ms(Value::Str("1.5h"), None),
        Ok(Output::Num(5400000_f64)),
        "{}",
        "expect(ms('1.5h')).toBe(5400000)"
    );
}

#[test]
fn index_ms_string_should_work_with_multiple_spaces() {
    assert_eq!(
        ms(Value::Str("1 s"), None),
        Ok(Output::Num(1000_f64)),
        "{}",
        "expect(ms('1 s')).toBe(1000)"
    );
}

#[test]
fn index_ms_string_should_return_nan_if_invalid() {
    assert!(
        matches!(ms(Value::Str("☃"), None), Ok(Output::Num(x)) if x.is_nan()),
        "{}",
        "expect(Number.isNaN(ms('☃'))).toBe(true)"
    );
    assert!(
        matches!(ms(Value::Str("10-.5"), None), Ok(Output::Num(x)) if x.is_nan()),
        "{}",
        "expect(Number.isNaN(ms('10-.5'))).toBe(true)"
    );
    assert!(
        matches!(ms(Value::Str("ms"), None), Ok(Output::Num(x)) if x.is_nan()),
        "{}",
        "expect(Number.isNaN(ms('ms'))).toBe(true)"
    );
}

#[test]
fn index_ms_string_should_be_case_insensitive() {
    assert_eq!(
        ms(Value::Str("1.5H"), None),
        Ok(Output::Num(5400000_f64)),
        "{}",
        "expect(ms('1.5H')).toBe(5400000)"
    );
}

#[test]
fn index_ms_string_should_work_with_numbers_starting_with() {
    assert_eq!(
        ms(Value::Str(".5ms"), None),
        Ok(Output::Num(0.5_f64)),
        "{}",
        "expect(ms('.5ms')).toBe(0.5)"
    );
}

#[test]
fn index_ms_string_should_work_with_negative_integers() {
    assert_eq!(
        ms(Value::Str("-100ms"), None),
        Ok(Output::Num(-100_f64)),
        "{}",
        "expect(ms('-100ms')).toBe(-100)"
    );
}

#[test]
fn index_ms_string_should_work_with_negative_decimals() {
    assert_eq!(
        ms(Value::Str("-1.5h"), None),
        Ok(Output::Num(-5400000_f64)),
        "{}",
        "expect(ms('-1.5h')).toBe(-5400000)"
    );
    assert_eq!(
        ms(Value::Str("-10.5h"), None),
        Ok(Output::Num(-37800000_f64)),
        "{}",
        "expect(ms('-10.5h')).toBe(-37800000)"
    );
}

#[test]
fn index_ms_string_should_work_with_negative_decimals_starting_with() {
    assert_eq!(
        ms(Value::Str("-.5h"), None),
        Ok(Output::Num(-1800000_f64)),
        "{}",
        "expect(ms('-.5h')).toBe(-1800000)"
    );
}

#[test]
fn index_ms_long_string_should_not_throw_an_error() {
    assert!(
        ms(Value::Str("53 milliseconds"), None).is_ok(),
        "{}",
        "expect(() => { ms('53 milliseconds'); }).not.toThrow()"
    );
}

#[test]
fn index_ms_long_string_should_convert_milliseconds_to_ms() {
    assert_eq!(
        ms(Value::Str("53 milliseconds"), None),
        Ok(Output::Num(53_f64)),
        "{}",
        "expect(ms('53 milliseconds')).toBe(53)"
    );
}

#[test]
fn index_ms_long_string_should_convert_msecs_to_ms() {
    assert_eq!(
        ms(Value::Str("17 msecs"), None),
        Ok(Output::Num(17_f64)),
        "{}",
        "expect(ms('17 msecs')).toBe(17)"
    );
}

#[test]
fn index_ms_long_string_should_convert_sec_to_ms() {
    assert_eq!(
        ms(Value::Str("1 sec"), None),
        Ok(Output::Num(1000_f64)),
        "{}",
        "expect(ms('1 sec')).toBe(1000)"
    );
}

#[test]
fn index_ms_long_string_should_convert_from_min_to_ms() {
    assert_eq!(
        ms(Value::Str("1 min"), None),
        Ok(Output::Num(60000_f64)),
        "{}",
        "expect(ms('1 min')).toBe(60000)"
    );
}

#[test]
fn index_ms_long_string_should_convert_from_hr_to_ms() {
    assert_eq!(
        ms(Value::Str("1 hr"), None),
        Ok(Output::Num(3600000_f64)),
        "{}",
        "expect(ms('1 hr')).toBe(3600000)"
    );
}

#[test]
fn index_ms_long_string_should_convert_days_to_ms() {
    assert_eq!(
        ms(Value::Str("2 days"), None),
        Ok(Output::Num(172800000_f64)),
        "{}",
        "expect(ms('2 days')).toBe(172800000)"
    );
}

#[test]
fn index_ms_long_string_should_convert_weeks_to_ms() {
    assert_eq!(
        ms(Value::Str("1 week"), None),
        Ok(Output::Num(604800000_f64)),
        "{}",
        "expect(ms('1 week')).toBe(604800000)"
    );
}

#[test]
fn index_ms_long_string_should_convert_years_to_ms() {
    assert_eq!(
        ms(Value::Str("1 year"), None),
        Ok(Output::Num(31557600000_f64)),
        "{}",
        "expect(ms('1 year')).toBe(31557600000)"
    );
}

#[test]
fn index_ms_long_string_should_work_with_decimals() {
    assert_eq!(
        ms(Value::Str("1.5 hours"), None),
        Ok(Output::Num(5400000_f64)),
        "{}",
        "expect(ms('1.5 hours')).toBe(5400000)"
    );
}

#[test]
fn index_ms_long_string_should_work_with_negative_integers() {
    assert_eq!(
        ms(Value::Str("-100 milliseconds"), None),
        Ok(Output::Num(-100_f64)),
        "{}",
        "expect(ms('-100 milliseconds')).toBe(-100)"
    );
}

#[test]
fn index_ms_long_string_should_work_with_negative_decimals() {
    assert_eq!(
        ms(Value::Str("-1.5 hours"), None),
        Ok(Output::Num(-5400000_f64)),
        "{}",
        "expect(ms('-1.5 hours')).toBe(-5400000)"
    );
}

#[test]
fn index_ms_long_string_should_work_with_negative_decimals_starting_with() {
    assert_eq!(
        ms(Value::Str("-.5 hr"), None),
        Ok(Output::Num(-1800000_f64)),
        "{}",
        "expect(ms('-.5 hr')).toBe(-1800000)"
    );
}

#[test]
fn index_ms_number_long_true_should_not_throw_an_error() {
    assert!(
        ms(Value::Num(500_f64), Some(Options { long: true })).is_ok(),
        "{}",
        "expect(() => { ms(500, { long: true }); }).not.toThrow()"
    );
}

#[test]
fn index_ms_number_long_true_should_support_milliseconds() {
    assert_eq!(
        ms(Value::Num(500_f64), Some(Options { long: true })),
        Ok(Output::Str("500 ms".to_owned())),
        "{}",
        "expect(ms(500, { long: true })).toBe('500 ms')"
    );
    assert_eq!(
        ms(Value::Num(-500_f64), Some(Options { long: true })),
        Ok(Output::Str("-500 ms".to_owned())),
        "{}",
        "expect(ms(-500, { long: true })).toBe('-500 ms')"
    );
}

#[test]
fn index_ms_number_long_true_should_support_seconds() {
    assert_eq!(
        ms(Value::Num(1000_f64), Some(Options { long: true })),
        Ok(Output::Str("1 second".to_owned())),
        "{}",
        "expect(ms(1000, { long: true })).toBe('1 second')"
    );
    assert_eq!(
        ms(Value::Num(1200_f64), Some(Options { long: true })),
        Ok(Output::Str("1 second".to_owned())),
        "{}",
        "expect(ms(1200, { long: true })).toBe('1 second')"
    );
    assert_eq!(
        ms(Value::Num(10000_f64), Some(Options { long: true })),
        Ok(Output::Str("10 seconds".to_owned())),
        "{}",
        "expect(ms(10000, { long: true })).toBe('10 seconds')"
    );
    assert_eq!(
        ms(Value::Num(-1000_f64), Some(Options { long: true })),
        Ok(Output::Str("-1 second".to_owned())),
        "{}",
        "expect(ms(-1000, { long: true })).toBe('-1 second')"
    );
    assert_eq!(
        ms(Value::Num(-1200_f64), Some(Options { long: true })),
        Ok(Output::Str("-1 second".to_owned())),
        "{}",
        "expect(ms(-1200, { long: true })).toBe('-1 second')"
    );
    assert_eq!(
        ms(Value::Num(-10000_f64), Some(Options { long: true })),
        Ok(Output::Str("-10 seconds".to_owned())),
        "{}",
        "expect(ms(-10000, { long: true })).toBe('-10 seconds')"
    );
}

#[test]
fn index_ms_number_long_true_should_support_minutes() {
    assert_eq!(
        ms(Value::Num(60_f64 * 1000_f64), Some(Options { long: true })),
        Ok(Output::Str("1 minute".to_owned())),
        "{}",
        "expect(ms(60 * 1000, { long: true })).toBe('1 minute')"
    );
    assert_eq!(
        ms(Value::Num(60_f64 * 1200_f64), Some(Options { long: true })),
        Ok(Output::Str("1 minute".to_owned())),
        "{}",
        "expect(ms(60 * 1200, { long: true })).toBe('1 minute')"
    );
    assert_eq!(
        ms(Value::Num(60_f64 * 10000_f64), Some(Options { long: true })),
        Ok(Output::Str("10 minutes".to_owned())),
        "{}",
        "expect(ms(60 * 10000, { long: true })).toBe('10 minutes')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 minute".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 1000, { long: true })).toBe('-1 minute')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 60_f64 * 1200_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 minute".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 1200, { long: true })).toBe('-1 minute')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 60_f64 * 10000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-10 minutes".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 10000, { long: true })).toBe('-10 minutes')"
    );
}

#[test]
fn index_ms_number_long_true_should_support_hours() {
    assert_eq!(
        ms(
            Value::Num(60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 hour".to_owned())),
        "{}",
        "expect(ms(60 * 60 * 1000, { long: true })).toBe('1 hour')"
    );
    assert_eq!(
        ms(
            Value::Num(60_f64 * 60_f64 * 1200_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 hour".to_owned())),
        "{}",
        "expect(ms(60 * 60 * 1200, { long: true })).toBe('1 hour')"
    );
    assert_eq!(
        ms(
            Value::Num(60_f64 * 60_f64 * 10000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("10 hours".to_owned())),
        "{}",
        "expect(ms(60 * 60 * 10000, { long: true })).toBe('10 hours')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 hour".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 60 * 1000, { long: true })).toBe('-1 hour')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 60_f64 * 60_f64 * 1200_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 hour".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 60 * 1200, { long: true })).toBe('-1 hour')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 60_f64 * 60_f64 * 10000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-10 hours".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 60 * 10000, { long: true })).toBe('-10 hours')"
    );
}

#[test]
fn index_ms_number_long_true_should_support_days() {
    assert_eq!(
        ms(
            Value::Num(1_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 day".to_owned())),
        "{}",
        "expect(ms(1 * 24 * 60 * 60 * 1000, { long: true })).toBe('1 day')"
    );
    assert_eq!(
        ms(
            Value::Num(1_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 day".to_owned())),
        "{}",
        "expect(ms(1 * 24 * 60 * 60 * 1200, { long: true })).toBe('1 day')"
    );
    assert_eq!(
        ms(
            Value::Num(6_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("6 days".to_owned())),
        "{}",
        "expect(ms(6 * 24 * 60 * 60 * 1000, { long: true })).toBe('6 days')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 1_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 day".to_owned())),
        "{}",
        "expect(ms(-1 * 1 * 24 * 60 * 60 * 1000, { long: true })).toBe('-1 day')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 1_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 day".to_owned())),
        "{}",
        "expect(ms(-1 * 1 * 24 * 60 * 60 * 1200, { long: true })).toBe('-1 day')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 6_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-6 days".to_owned())),
        "{}",
        "expect(ms(-1 * 6 * 24 * 60 * 60 * 1000, { long: true })).toBe('-6 days')"
    );
}

#[test]
fn index_ms_number_long_true_should_support_weeks() {
    assert_eq!(
        ms(
            Value::Num(1_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 week".to_owned())),
        "{}",
        "expect(ms(1 * 7 * 24 * 60 * 60 * 1000, { long: true })).toBe('1 week')"
    );
    assert_eq!(
        ms(
            Value::Num(2_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("2 weeks".to_owned())),
        "{}",
        "expect(ms(2 * 7 * 24 * 60 * 60 * 1000, { long: true })).toBe('2 weeks')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 1_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 week".to_owned())),
        "{}",
        "expect(ms(-1 * 1 * 7 * 24 * 60 * 60 * 1000, { long: true })).toBe( '-1 week', )"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 2_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-2 weeks".to_owned())),
        "{}",
        "expect(ms(-1 * 2 * 7 * 24 * 60 * 60 * 1000, { long: true })).toBe( '-2 weeks', )"
    );
}

#[test]
fn index_ms_number_long_true_should_support_months() {
    assert_eq!(
        ms(
            Value::Num(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 month".to_owned())),
        "{}",
        "expect(ms(30.4375 * 24 * 60 * 60 * 1000, { long: true })).toBe('1 month')"
    );
    assert_eq!(
        ms(
            Value::Num(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 month".to_owned())),
        "{}",
        "expect(ms(30.4375 * 24 * 60 * 60 * 1200, { long: true })).toBe('1 month')"
    );
    assert_eq!(
        ms(
            Value::Num(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("10 months".to_owned())),
        "{}",
        "expect(ms(30.4375 * 24 * 60 * 60 * 10000, { long: true })).toBe( '10 months', )"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 month".to_owned())),
        "{}",
        "expect(ms(-1 * 30.4375 * 24 * 60 * 60 * 1000, { long: true })).toBe( '-1 month', )"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 month".to_owned())),
        "{}",
        "expect(ms(-1 * 30.4375 * 24 * 60 * 60 * 1200, { long: true })).toBe( '-1 month', )"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-10 months".to_owned())),
        "{}",
        "expect(ms(-1 * 30.4375 * 24 * 60 * 60 * 10000, { long: true })).toBe( '-10 months', )"
    );
}

#[test]
fn index_ms_number_long_true_should_support_years() {
    assert_eq!(
        ms(
            Value::Num(365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64 + 1_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 year".to_owned())),
        "{}",
        "expect(ms(365.25 * 24 * 60 * 60 * 1000 + 1, { long: true })).toBe('1 year')"
    );
    assert_eq!(
        ms(
            Value::Num(365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64 + 1_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("1 year".to_owned())),
        "{}",
        "expect(ms(365.25 * 24 * 60 * 60 * 1200 + 1, { long: true })).toBe('1 year')"
    );
    assert_eq!(
        ms(
            Value::Num(365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64 + 1_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("10 years".to_owned())),
        "{}",
        "expect(ms(365.25 * 24 * 60 * 60 * 10000 + 1, { long: true })).toBe( '10 years', )"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64 - 1_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 year".to_owned())),
        "{}",
        "expect(ms(-1 * 365.25 * 24 * 60 * 60 * 1000 - 1, { long: true })).toBe( '-1 year', )"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64 - 1_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-1 year".to_owned())),
        "{}",
        "expect(ms(-1 * 365.25 * 24 * 60 * 60 * 1200 - 1, { long: true })).toBe( '-1 year', )"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64 - 1_f64),
            Some(Options { long: true })
        ),
        Ok(Output::Str("-10 years".to_owned())),
        "{}",
        "expect(ms(-1 * 365.25 * 24 * 60 * 60 * 10000 - 1, { long: true })).toBe( '-10 years', )"
    );
}

#[test]
fn index_ms_number_long_true_should_round() {
    assert_eq!(
        ms(Value::Num(234234234_f64), Some(Options { long: true })),
        Ok(Output::Str("3 days".to_owned())),
        "{}",
        "expect(ms(234234234, { long: true })).toBe('3 days')"
    );
    assert_eq!(
        ms(Value::Num(-234234234_f64), Some(Options { long: true })),
        Ok(Output::Str("-3 days".to_owned())),
        "{}",
        "expect(ms(-234234234, { long: true })).toBe('-3 days')"
    );
}

#[test]
fn index_ms_number_should_not_throw_an_error() {
    assert!(
        ms(Value::Num(500_f64), None).is_ok(),
        "{}",
        "expect(() => { ms(500); }).not.toThrow()"
    );
}

#[test]
fn index_ms_number_should_support_milliseconds() {
    assert_eq!(
        ms(Value::Num(500_f64), None),
        Ok(Output::Str("500ms".to_owned())),
        "{}",
        "expect(ms(500)).toBe('500ms')"
    );
    assert_eq!(
        ms(Value::Num(-500_f64), None),
        Ok(Output::Str("-500ms".to_owned())),
        "{}",
        "expect(ms(-500)).toBe('-500ms')"
    );
}

#[test]
fn index_ms_number_should_support_seconds() {
    assert_eq!(
        ms(Value::Num(1000_f64), None),
        Ok(Output::Str("1s".to_owned())),
        "{}",
        "expect(ms(1000)).toBe('1s')"
    );
    assert_eq!(
        ms(Value::Num(10000_f64), None),
        Ok(Output::Str("10s".to_owned())),
        "{}",
        "expect(ms(10000)).toBe('10s')"
    );
    assert_eq!(
        ms(Value::Num(-1000_f64), None),
        Ok(Output::Str("-1s".to_owned())),
        "{}",
        "expect(ms(-1000)).toBe('-1s')"
    );
    assert_eq!(
        ms(Value::Num(-10000_f64), None),
        Ok(Output::Str("-10s".to_owned())),
        "{}",
        "expect(ms(-10000)).toBe('-10s')"
    );
}

#[test]
fn index_ms_number_should_support_minutes() {
    assert_eq!(
        ms(Value::Num(60_f64 * 1000_f64), None),
        Ok(Output::Str("1m".to_owned())),
        "{}",
        "expect(ms(60 * 1000)).toBe('1m')"
    );
    assert_eq!(
        ms(Value::Num(60_f64 * 10000_f64), None),
        Ok(Output::Str("10m".to_owned())),
        "{}",
        "expect(ms(60 * 10000)).toBe('10m')"
    );
    assert_eq!(
        ms(Value::Num(-1_f64 * 60_f64 * 1000_f64), None),
        Ok(Output::Str("-1m".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 1000)).toBe('-1m')"
    );
    assert_eq!(
        ms(Value::Num(-1_f64 * 60_f64 * 10000_f64), None),
        Ok(Output::Str("-10m".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 10000)).toBe('-10m')"
    );
}

#[test]
fn index_ms_number_should_support_hours() {
    assert_eq!(
        ms(Value::Num(60_f64 * 60_f64 * 1000_f64), None),
        Ok(Output::Str("1h".to_owned())),
        "{}",
        "expect(ms(60 * 60 * 1000)).toBe('1h')"
    );
    assert_eq!(
        ms(Value::Num(60_f64 * 60_f64 * 10000_f64), None),
        Ok(Output::Str("10h".to_owned())),
        "{}",
        "expect(ms(60 * 60 * 10000)).toBe('10h')"
    );
    assert_eq!(
        ms(Value::Num(-1_f64 * 60_f64 * 60_f64 * 1000_f64), None),
        Ok(Output::Str("-1h".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 60 * 1000)).toBe('-1h')"
    );
    assert_eq!(
        ms(Value::Num(-1_f64 * 60_f64 * 60_f64 * 10000_f64), None),
        Ok(Output::Str("-10h".to_owned())),
        "{}",
        "expect(ms(-1 * 60 * 60 * 10000)).toBe('-10h')"
    );
}

#[test]
fn index_ms_number_should_support_days() {
    assert_eq!(
        ms(Value::Num(24_f64 * 60_f64 * 60_f64 * 1000_f64), None),
        Ok(Output::Str("1d".to_owned())),
        "{}",
        "expect(ms(24 * 60 * 60 * 1000)).toBe('1d')"
    );
    assert_eq!(
        ms(Value::Num(24_f64 * 60_f64 * 60_f64 * 6000_f64), None),
        Ok(Output::Str("6d".to_owned())),
        "{}",
        "expect(ms(24 * 60 * 60 * 6000)).toBe('6d')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            None
        ),
        Ok(Output::Str("-1d".to_owned())),
        "{}",
        "expect(ms(-1 * 24 * 60 * 60 * 1000)).toBe('-1d')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 24_f64 * 60_f64 * 60_f64 * 6000_f64),
            None
        ),
        Ok(Output::Str("-6d".to_owned())),
        "{}",
        "expect(ms(-1 * 24 * 60 * 60 * 6000)).toBe('-6d')"
    );
}

#[test]
fn index_ms_number_should_support_weeks() {
    assert_eq!(
        ms(
            Value::Num(1_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            None
        ),
        Ok(Output::Str("1w".to_owned())),
        "{}",
        "expect(ms(1 * 7 * 24 * 60 * 60 * 1000)).toBe('1w')"
    );
    assert_eq!(
        ms(
            Value::Num(2_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            None
        ),
        Ok(Output::Str("2w".to_owned())),
        "{}",
        "expect(ms(2 * 7 * 24 * 60 * 60 * 1000)).toBe('2w')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 1_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            None
        ),
        Ok(Output::Str("-1w".to_owned())),
        "{}",
        "expect(ms(-1 * 1 * 7 * 24 * 60 * 60 * 1000)).toBe('-1w')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 2_f64 * 7_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            None
        ),
        Ok(Output::Str("-2w".to_owned())),
        "{}",
        "expect(ms(-1 * 2 * 7 * 24 * 60 * 60 * 1000)).toBe('-2w')"
    );
}

#[test]
fn index_ms_number_should_support_months() {
    assert_eq!(
        ms(
            Value::Num(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            None
        ),
        Ok(Output::Str("1mo".to_owned())),
        "{}",
        "expect(ms(30.4375 * 24 * 60 * 60 * 1000)).toBe('1mo')"
    );
    assert_eq!(
        ms(
            Value::Num(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64),
            None
        ),
        Ok(Output::Str("1mo".to_owned())),
        "{}",
        "expect(ms(30.4375 * 24 * 60 * 60 * 1200)).toBe('1mo')"
    );
    assert_eq!(
        ms(
            Value::Num(30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64),
            None
        ),
        Ok(Output::Str("10mo".to_owned())),
        "{}",
        "expect(ms(30.4375 * 24 * 60 * 60 * 10000)).toBe('10mo')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64),
            None
        ),
        Ok(Output::Str("-1mo".to_owned())),
        "{}",
        "expect(ms(-1 * 30.4375 * 24 * 60 * 60 * 1000)).toBe('-1mo')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64),
            None
        ),
        Ok(Output::Str("-1mo".to_owned())),
        "{}",
        "expect(ms(-1 * 30.4375 * 24 * 60 * 60 * 1200)).toBe('-1mo')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 30.4375_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64),
            None
        ),
        Ok(Output::Str("-10mo".to_owned())),
        "{}",
        "expect(ms(-1 * 30.4375 * 24 * 60 * 60 * 10000)).toBe('-10mo')"
    );
}

#[test]
fn index_ms_number_should_support_years() {
    assert_eq!(
        ms(
            Value::Num(365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64 + 1_f64),
            None
        ),
        Ok(Output::Str("1y".to_owned())),
        "{}",
        "expect(ms(365.25 * 24 * 60 * 60 * 1000 + 1)).toBe('1y')"
    );
    assert_eq!(
        ms(
            Value::Num(365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64 + 1_f64),
            None
        ),
        Ok(Output::Str("1y".to_owned())),
        "{}",
        "expect(ms(365.25 * 24 * 60 * 60 * 1200 + 1)).toBe('1y')"
    );
    assert_eq!(
        ms(
            Value::Num(365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64 + 1_f64),
            None
        ),
        Ok(Output::Str("10y".to_owned())),
        "{}",
        "expect(ms(365.25 * 24 * 60 * 60 * 10000 + 1)).toBe('10y')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1000_f64 - 1_f64),
            None
        ),
        Ok(Output::Str("-1y".to_owned())),
        "{}",
        "expect(ms(-1 * 365.25 * 24 * 60 * 60 * 1000 - 1)).toBe('-1y')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 1200_f64 - 1_f64),
            None
        ),
        Ok(Output::Str("-1y".to_owned())),
        "{}",
        "expect(ms(-1 * 365.25 * 24 * 60 * 60 * 1200 - 1)).toBe('-1y')"
    );
    assert_eq!(
        ms(
            Value::Num(-1_f64 * 365.25_f64 * 24_f64 * 60_f64 * 60_f64 * 10000_f64 - 1_f64),
            None
        ),
        Ok(Output::Str("-10y".to_owned())),
        "{}",
        "expect(ms(-1 * 365.25 * 24 * 60 * 60 * 10000 - 1)).toBe('-10y')"
    );
}

#[test]
fn index_ms_number_should_round() {
    assert_eq!(
        ms(Value::Num(234234234_f64), None),
        Ok(Output::Str("3d".to_owned())),
        "{}",
        "expect(ms(234234234)).toBe('3d')"
    );
    assert_eq!(
        ms(Value::Num(-234234234_f64), None),
        Ok(Output::Str("-3d".to_owned())),
        "{}",
        "expect(ms(-234234234)).toBe('-3d')"
    );
}

#[test]
fn index_ms_invalid_inputs_should_throw_an_error_when_ms() {
    assert!(
        ms(Value::Str(""), None).is_err(),
        "{}",
        "expect(() => { ms(''); }).toThrow()"
    );
}

#[test]
fn index_ms_invalid_inputs_should_throw_an_error_when_ms_nan() {
    assert!(
        ms(Value::Num(f64::NAN), None).is_err(),
        "{}",
        "expect(() => { ms(NaN); }).toThrow()"
    );
}

#[test]
fn index_ms_invalid_inputs_should_throw_an_error_when_ms_infinity() {
    assert!(
        ms(Value::Num(f64::INFINITY), None).is_err(),
        "{}",
        "expect(() => { ms(Infinity); }).toThrow()"
    );
}

#[test]
fn index_ms_invalid_inputs_should_throw_an_error_when_ms_infinity_2() {
    assert!(
        ms(Value::Num(f64::NEG_INFINITY), None).is_err(),
        "{}",
        "expect(() => { ms(-Infinity); }).toThrow()"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_not_throw_an_error() {
    assert!(
        parse_strict("1m").is_ok(),
        "{}",
        "expect(() => { parseStrict('1m'); }).not.toThrow()"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_preserve_ms() {
    assert_eq!(
        parse_strict("100"),
        Ok(100_f64),
        "{}",
        "expect(parseStrict('100')).toBe(100)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_convert_from_m_to_ms() {
    assert_eq!(
        parse_strict("1m"),
        Ok(60000_f64),
        "{}",
        "expect(parseStrict('1m')).toBe(60000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_convert_from_h_to_ms() {
    assert_eq!(
        parse_strict("1h"),
        Ok(3600000_f64),
        "{}",
        "expect(parseStrict('1h')).toBe(3600000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_convert_d_to_ms() {
    assert_eq!(
        parse_strict("2d"),
        Ok(172800000_f64),
        "{}",
        "expect(parseStrict('2d')).toBe(172800000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_convert_w_to_ms() {
    assert_eq!(
        parse_strict("3w"),
        Ok(1814400000_f64),
        "{}",
        "expect(parseStrict('3w')).toBe(1814400000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_convert_s_to_ms() {
    assert_eq!(
        parse_strict("1s"),
        Ok(1000_f64),
        "{}",
        "expect(parseStrict('1s')).toBe(1000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_convert_ms_to_ms() {
    assert_eq!(
        parse_strict("100ms"),
        Ok(100_f64),
        "{}",
        "expect(parseStrict('100ms')).toBe(100)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_convert_mo_to_ms() {
    assert_eq!(
        parse_strict("1mo"),
        Ok(2629800000_f64),
        "{}",
        "expect(parseStrict('1mo')).toBe(2629800000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_convert_y_to_ms() {
    assert_eq!(
        parse_strict("1y"),
        Ok(31557600000_f64),
        "{}",
        "expect(parseStrict('1y')).toBe(31557600000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_work_with_ms() {
    assert_eq!(
        parse_strict("1.5h"),
        Ok(5400000_f64),
        "{}",
        "expect(parseStrict('1.5h')).toBe(5400000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_work_with_multiple_spaces() {
    assert_eq!(
        parse_strict("1 s"),
        Ok(1000_f64),
        "{}",
        "expect(parseStrict('1 s')).toBe(1000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_return_nan_if_invalid() {
    assert!(
        parse_strict("☃").is_ok_and(f64::is_nan),
        "{}",
        "expect(Number.isNaN(parseStrict('☃'))).toBe(true)"
    );
    assert!(
        parse_strict("10-.5").is_ok_and(f64::is_nan),
        "{}",
        "expect(Number.isNaN(parseStrict('10-.5'))).toBe(true)"
    );
    assert!(
        parse_strict("foo").is_ok_and(f64::is_nan),
        "{}",
        "expect(Number.isNaN(parseStrict('foo'))).toBe(true)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_be_case_insensitive() {
    assert_eq!(
        parse_strict("53 YeArS"),
        Ok(1672552800000_f64),
        "{}",
        "expect(parseStrict('53 YeArS')).toBe(1672552800000)"
    );
    assert_eq!(
        parse_strict("53 WeEkS"),
        Ok(32054400000_f64),
        "{}",
        "expect(parseStrict('53 WeEkS')).toBe(32054400000)"
    );
    assert_eq!(
        parse_strict("53 DaYS"),
        Ok(4579200000_f64),
        "{}",
        "expect(parseStrict('53 DaYS')).toBe(4579200000)"
    );
    assert_eq!(
        parse_strict("53 HoUrs"),
        Ok(190800000_f64),
        "{}",
        "expect(parseStrict('53 HoUrs')).toBe(190800000)"
    );
    assert_eq!(
        parse_strict("53 MiLliSeCondS"),
        Ok(53_f64),
        "{}",
        "expect(parseStrict('53 MiLliSeCondS')).toBe(53)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_work_with_numbers_starting_with() {
    assert_eq!(
        parse_strict(".5ms"),
        Ok(0.5_f64),
        "{}",
        "expect(parseStrict('.5ms')).toBe(0.5)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_work_with_negative_integers() {
    assert_eq!(
        parse_strict("-100ms"),
        Ok(-100_f64),
        "{}",
        "expect(parseStrict('-100ms')).toBe(-100)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_work_with_negative_decimals() {
    assert_eq!(
        parse_strict("-1.5h"),
        Ok(-5400000_f64),
        "{}",
        "expect(parseStrict('-1.5h')).toBe(-5400000)"
    );
    assert_eq!(
        parse_strict("-10.5h"),
        Ok(-37800000_f64),
        "{}",
        "expect(parseStrict('-10.5h')).toBe(-37800000)"
    );
}

#[test]
fn parse_strict_parsestrict_string_should_work_with_negative_decimals_starting_with() {
    assert_eq!(
        parse_strict("-.5h"),
        Ok(-1800000_f64),
        "{}",
        "expect(parseStrict('-.5h')).toBe(-1800000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_not_throw_an_error() {
    assert!(
        parse_strict("53 milliseconds").is_ok(),
        "{}",
        "expect(() => { parseStrict('53 milliseconds'); }).not.toThrow()"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_milliseconds_to_ms() {
    assert_eq!(
        parse_strict("53 milliseconds"),
        Ok(53_f64),
        "{}",
        "expect(parseStrict('53 milliseconds')).toBe(53)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_msecs_to_ms() {
    assert_eq!(
        parse_strict("17 msecs"),
        Ok(17_f64),
        "{}",
        "expect(parseStrict('17 msecs')).toBe(17)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_sec_to_ms() {
    assert_eq!(
        parse_strict("1 sec"),
        Ok(1000_f64),
        "{}",
        "expect(parseStrict('1 sec')).toBe(1000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_from_min_to_ms() {
    assert_eq!(
        parse_strict("1 min"),
        Ok(60000_f64),
        "{}",
        "expect(parseStrict('1 min')).toBe(60000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_from_hr_to_ms() {
    assert_eq!(
        parse_strict("1 hr"),
        Ok(3600000_f64),
        "{}",
        "expect(parseStrict('1 hr')).toBe(3600000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_days_to_ms() {
    assert_eq!(
        parse_strict("2 days"),
        Ok(172800000_f64),
        "{}",
        "expect(parseStrict('2 days')).toBe(172800000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_weeks_to_ms() {
    assert_eq!(
        parse_strict("1 week"),
        Ok(604800000_f64),
        "{}",
        "expect(parseStrict('1 week')).toBe(604800000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_months_to_ms() {
    assert_eq!(
        parse_strict("1 month"),
        Ok(2629800000_f64),
        "{}",
        "expect(parseStrict('1 month')).toBe(2629800000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_convert_years_to_ms() {
    assert_eq!(
        parse_strict("1 year"),
        Ok(31557600000_f64),
        "{}",
        "expect(parseStrict('1 year')).toBe(31557600000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_work_with_decimals() {
    assert_eq!(
        parse_strict("1.5 hours"),
        Ok(5400000_f64),
        "{}",
        "expect(parseStrict('1.5 hours')).toBe(5400000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_work_with_negative_integers() {
    assert_eq!(
        parse_strict("-100 milliseconds"),
        Ok(-100_f64),
        "{}",
        "expect(parseStrict('-100 milliseconds')).toBe(-100)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_work_with_negative_decimals() {
    assert_eq!(
        parse_strict("-1.5 hours"),
        Ok(-5400000_f64),
        "{}",
        "expect(parseStrict('-1.5 hours')).toBe(-5400000)"
    );
}

#[test]
fn parse_strict_parsestrict_long_string_should_work_with_negative_decimals_starting_with() {
    assert_eq!(
        parse_strict("-.5 hr"),
        Ok(-1800000_f64),
        "{}",
        "expect(parseStrict('-.5 hr')).toBe(-1800000)"
    );
}

#[test]
fn parse_strict_parsestrict_invalid_inputs_should_throw_an_error_when_parsestrict() {
    assert!(
        parse_strict("").is_err(),
        "{}",
        "expect(() => { parseStrict(''); }).toThrow()"
    );
}

#[test]
fn parse_strict_parsestrict_invalid_inputs_should_throw_an_error_when_parsestrict_100_length_string()
 {
    assert!(
        parse_strict(&"▲".repeat(101)).is_err(),
        "{}",
        "expect(() => { parseStrict('▲'.repeat(101)); }).toThrow()"
    );
}

#[test]
fn parse_parse_string_should_not_throw_an_error() {
    assert!(
        parse("1m").is_ok(),
        "{}",
        "expect(() => { parse('1m'); }).not.toThrow()"
    );
}

#[test]
fn parse_parse_string_should_preserve_ms() {
    assert_eq!(
        parse("100"),
        Ok(100_f64),
        "{}",
        "expect(parse('100')).toBe(100)"
    );
}

#[test]
fn parse_parse_string_should_convert_from_m_to_ms() {
    assert_eq!(
        parse("1m"),
        Ok(60000_f64),
        "{}",
        "expect(parse('1m')).toBe(60000)"
    );
}

#[test]
fn parse_parse_string_should_convert_from_h_to_ms() {
    assert_eq!(
        parse("1h"),
        Ok(3600000_f64),
        "{}",
        "expect(parse('1h')).toBe(3600000)"
    );
}

#[test]
fn parse_parse_string_should_convert_d_to_ms() {
    assert_eq!(
        parse("2d"),
        Ok(172800000_f64),
        "{}",
        "expect(parse('2d')).toBe(172800000)"
    );
}

#[test]
fn parse_parse_string_should_convert_w_to_ms() {
    assert_eq!(
        parse("3w"),
        Ok(1814400000_f64),
        "{}",
        "expect(parse('3w')).toBe(1814400000)"
    );
}

#[test]
fn parse_parse_string_should_convert_s_to_ms() {
    assert_eq!(
        parse("1s"),
        Ok(1000_f64),
        "{}",
        "expect(parse('1s')).toBe(1000)"
    );
}

#[test]
fn parse_parse_string_should_convert_ms_to_ms() {
    assert_eq!(
        parse("100ms"),
        Ok(100_f64),
        "{}",
        "expect(parse('100ms')).toBe(100)"
    );
}

#[test]
fn parse_parse_string_should_convert_y_to_ms() {
    assert_eq!(
        parse("1y"),
        Ok(31557600000_f64),
        "{}",
        "expect(parse('1y')).toBe(31557600000)"
    );
}

#[test]
fn parse_parse_string_should_work_with_ms() {
    assert_eq!(
        parse("1.5h"),
        Ok(5400000_f64),
        "{}",
        "expect(parse('1.5h')).toBe(5400000)"
    );
}

#[test]
fn parse_parse_string_should_work_with_multiple_spaces() {
    assert_eq!(
        parse("1 s"),
        Ok(1000_f64),
        "{}",
        "expect(parse('1 s')).toBe(1000)"
    );
}

#[test]
fn parse_parse_string_should_return_nan_if_invalid() {
    assert!(
        parse("☃").is_ok_and(f64::is_nan),
        "{}",
        "expect(Number.isNaN(parse('☃'))).toBe(true)"
    );
    assert!(
        parse("10-.5").is_ok_and(f64::is_nan),
        "{}",
        "expect(Number.isNaN(parse('10-.5'))).toBe(true)"
    );
    assert!(
        parse("foo").is_ok_and(f64::is_nan),
        "{}",
        "expect(Number.isNaN(parse('foo'))).toBe(true)"
    );
}

#[test]
fn parse_parse_string_should_be_case_insensitive() {
    assert_eq!(
        parse("53 YeArS"),
        Ok(1672552800000_f64),
        "{}",
        "expect(parse('53 YeArS')).toBe(1672552800000)"
    );
    assert_eq!(
        parse("53 WeEkS"),
        Ok(32054400000_f64),
        "{}",
        "expect(parse('53 WeEkS')).toBe(32054400000)"
    );
    assert_eq!(
        parse("53 DaYS"),
        Ok(4579200000_f64),
        "{}",
        "expect(parse('53 DaYS')).toBe(4579200000)"
    );
    assert_eq!(
        parse("53 HoUrs"),
        Ok(190800000_f64),
        "{}",
        "expect(parse('53 HoUrs')).toBe(190800000)"
    );
    assert_eq!(
        parse("53 MiLliSeCondS"),
        Ok(53_f64),
        "{}",
        "expect(parse('53 MiLliSeCondS')).toBe(53)"
    );
}

#[test]
fn parse_parse_string_should_work_with_numbers_starting_with() {
    assert_eq!(
        parse(".5ms"),
        Ok(0.5_f64),
        "{}",
        "expect(parse('.5ms')).toBe(0.5)"
    );
}

#[test]
fn parse_parse_string_should_work_with_negative_integers() {
    assert_eq!(
        parse("-100ms"),
        Ok(-100_f64),
        "{}",
        "expect(parse('-100ms')).toBe(-100)"
    );
}

#[test]
fn parse_parse_string_should_work_with_negative_decimals() {
    assert_eq!(
        parse("-1.5h"),
        Ok(-5400000_f64),
        "{}",
        "expect(parse('-1.5h')).toBe(-5400000)"
    );
    assert_eq!(
        parse("-10.5h"),
        Ok(-37800000_f64),
        "{}",
        "expect(parse('-10.5h')).toBe(-37800000)"
    );
}

#[test]
fn parse_parse_string_should_work_with_negative_decimals_starting_with() {
    assert_eq!(
        parse("-.5h"),
        Ok(-1800000_f64),
        "{}",
        "expect(parse('-.5h')).toBe(-1800000)"
    );
}

#[test]
fn parse_parse_long_string_should_not_throw_an_error() {
    assert!(
        parse("53 milliseconds").is_ok(),
        "{}",
        "expect(() => { parse('53 milliseconds'); }).not.toThrow()"
    );
}

#[test]
fn parse_parse_long_string_should_convert_milliseconds_to_ms() {
    assert_eq!(
        parse("53 milliseconds"),
        Ok(53_f64),
        "{}",
        "expect(parse('53 milliseconds')).toBe(53)"
    );
}

#[test]
fn parse_parse_long_string_should_convert_msecs_to_ms() {
    assert_eq!(
        parse("17 msecs"),
        Ok(17_f64),
        "{}",
        "expect(parse('17 msecs')).toBe(17)"
    );
}

#[test]
fn parse_parse_long_string_should_convert_sec_to_ms() {
    assert_eq!(
        parse("1 sec"),
        Ok(1000_f64),
        "{}",
        "expect(parse('1 sec')).toBe(1000)"
    );
}

#[test]
fn parse_parse_long_string_should_convert_from_min_to_ms() {
    assert_eq!(
        parse("1 min"),
        Ok(60000_f64),
        "{}",
        "expect(parse('1 min')).toBe(60000)"
    );
}

#[test]
fn parse_parse_long_string_should_convert_from_hr_to_ms() {
    assert_eq!(
        parse("1 hr"),
        Ok(3600000_f64),
        "{}",
        "expect(parse('1 hr')).toBe(3600000)"
    );
}

#[test]
fn parse_parse_long_string_should_convert_days_to_ms() {
    assert_eq!(
        parse("2 days"),
        Ok(172800000_f64),
        "{}",
        "expect(parse('2 days')).toBe(172800000)"
    );
}

#[test]
fn parse_parse_long_string_should_convert_weeks_to_ms() {
    assert_eq!(
        parse("1 week"),
        Ok(604800000_f64),
        "{}",
        "expect(parse('1 week')).toBe(604800000)"
    );
}

#[test]
fn parse_parse_long_string_should_convert_months_to_ms() {
    assert_eq!(
        parse("1 month"),
        Ok(2629800000_f64),
        "{}",
        "expect(parse('1 month')).toBe(2629800000)"
    );
}

#[test]
fn parse_parse_long_string_should_convert_years_to_ms() {
    assert_eq!(
        parse("1 year"),
        Ok(31557600000_f64),
        "{}",
        "expect(parse('1 year')).toBe(31557600000)"
    );
}

#[test]
fn parse_parse_long_string_should_work_with_decimals() {
    assert_eq!(
        parse("1.5 hours"),
        Ok(5400000_f64),
        "{}",
        "expect(parse('1.5 hours')).toBe(5400000)"
    );
}

#[test]
fn parse_parse_long_string_should_work_with_negative_integers() {
    assert_eq!(
        parse("-100 milliseconds"),
        Ok(-100_f64),
        "{}",
        "expect(parse('-100 milliseconds')).toBe(-100)"
    );
}

#[test]
fn parse_parse_long_string_should_work_with_negative_decimals() {
    assert_eq!(
        parse("-1.5 hours"),
        Ok(-5400000_f64),
        "{}",
        "expect(parse('-1.5 hours')).toBe(-5400000)"
    );
}

#[test]
fn parse_parse_long_string_should_work_with_negative_decimals_starting_with() {
    assert_eq!(
        parse("-.5 hr"),
        Ok(-1800000_f64),
        "{}",
        "expect(parse('-.5 hr')).toBe(-1800000)"
    );
}

#[test]
fn parse_parse_invalid_inputs_should_throw_an_error_when_parse() {
    assert!(
        parse("").is_err(),
        "{}",
        "expect(() => { parse(''); }).toThrow()"
    );
}

#[test]
fn parse_parse_invalid_inputs_should_throw_an_error_when_parsestrict_100_length_string() {
    assert!(
        parse(&"▲".repeat(101)).is_err(),
        "{}",
        "expect(() => { parse('▲'.repeat(101)); }).toThrow()"
    );
}

// Ported: 144 tests, 285 assertions.
// Not ported (argument not representable in typed Rust, rejected at compile time): 23
//   format('')
//   format(undefined)
//   format(null)
//   format([])
//   format({})
//   ms(undefined)
//   ms(null)
//   ms([])
//   ms({})
//   parseStrict(undefined)
//   parseStrict(null)
//   parseStrict([])
//   parseStrict({})
//   parseStrict(NaN)
//   parseStrict(Infinity)
//   parseStrict(-Infinity)
//   parse(undefined)
//   parse(null)
//   parse([])
//   parse({})
//   parse(NaN)
//   parse(Infinity)
//   parse(-Infinity)
