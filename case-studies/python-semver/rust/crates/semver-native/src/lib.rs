//! `semver_native`: Python extension exposing [`semver_core`] to python-semver's `Version`
//! class (strangler-fig step: the Python class shell stays, its algorithms run in Rust).
//!
//! Strings are received as `&str`. A Python `str` that is not valid UTF-8 (lone
//! surrogates such as `"\ud800"`) raises `UnicodeEncodeError` during argument
//! conversion; the Python shell catches it and runs the original Python code, so
//! behavior is unchanged for those inputs too (see `harness/version.patch`).

use pyo3::prelude::*;
use semver_core::IdentifierKind;

type PartsTuple<'a> = (
    &'a str,
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a str>,
);

/// `(major, minor, patch, prerelease, build)` as strings, or `None` if no match.
#[pyfunction]
#[pyo3(signature = (version, optional_minor_and_patch = false))]
fn parse_parts(version: &str, optional_minor_and_patch: bool) -> Option<PartsTuple<'_>> {
    semver_core::parse_parts(version, optional_minor_and_patch)
        .map(|p| (p.major, p.minor, p.patch, p.prerelease, p.build))
}

/// Whether every dot-separated prerelease identifier is valid.
#[pyfunction]
fn prerelease_identifiers_valid(value: &str) -> bool {
    semver_core::identifiers_valid(value, IdentifierKind::Prerelease)
}

/// Whether every dot-separated build identifier is valid.
#[pyfunction]
fn build_identifiers_valid(value: &str) -> bool {
    semver_core::identifiers_valid(value, IdentifierKind::Build)
}

/// `Version._nat_cmp`.
#[pyfunction]
#[pyo3(signature = (a, b))]
fn nat_cmp(a: Option<&str>, b: Option<&str>) -> i32 {
    semver_core::nat_cmp(a, b)
}

/// Prerelease part of `Version.compare`.
#[pyfunction]
#[pyo3(signature = (rc1, rc2))]
fn compare_prerelease(rc1: Option<&str>, rc2: Option<&str>) -> i32 {
    semver_core::compare_prerelease(rc1, rc2)
}

/// `Version._increment_prerelease`.
#[pyfunction]
fn increment_prerelease(string: &str) -> String {
    semver_core::increment_prerelease(string)
}

/// `Version._increment_string`.
#[pyfunction]
fn increment_string(string: &str) -> String {
    semver_core::increment_string(string)
}

/// Digits after `token` if `prerelease` fullmatches `{token}(\d+)`, else `None`.
#[pyfunction]
fn token_number<'a>(token: &str, prerelease: &'a str) -> Option<&'a str> {
    semver_core::token_number(token, prerelease)
}

/// `(operator, version)` of a `match()` expression, or `None` (the original raises).
#[pyfunction]
fn split_match_expr(expr: &str) -> Option<(&'static str, &str)> {
    use semver_core::MatchOp;
    semver_core::split_match_expr(expr).map(|(op, v)| {
        let op = match op {
            MatchOp::Gt => ">",
            MatchOp::Lt => "<",
            MatchOp::Eq => "==",
            MatchOp::Ne => "!=",
            MatchOp::Ge => ">=",
            MatchOp::Le => "<=",
        };
        (op, v)
    })
}

/// The Python module.
#[pymodule]
fn semver_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("UNIDATA_VERSION", semver_core::UNIDATA_VERSION)?;
    m.add_function(wrap_pyfunction!(parse_parts, m)?)?;
    m.add_function(wrap_pyfunction!(prerelease_identifiers_valid, m)?)?;
    m.add_function(wrap_pyfunction!(build_identifiers_valid, m)?)?;
    m.add_function(wrap_pyfunction!(nat_cmp, m)?)?;
    m.add_function(wrap_pyfunction!(compare_prerelease, m)?)?;
    m.add_function(wrap_pyfunction!(increment_prerelease, m)?)?;
    m.add_function(wrap_pyfunction!(increment_string, m)?)?;
    m.add_function(wrap_pyfunction!(token_number, m)?)?;
    m.add_function(wrap_pyfunction!(split_match_expr, m)?)?;
    Ok(())
}
