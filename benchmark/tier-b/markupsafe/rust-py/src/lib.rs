//! `markupsafe._speedups` in Rust: the same seam upstream's C extension fills
//! (`_escape_inner`), plus `_striptags_collapse` for `Markup.striptags`.
//!
//! Output strings are built in the input's storage kind, like the C code, and
//! an input that needs no escaping is returned as the same object.

use markupsafe_core::{escape_delta, escape_into, strip_and_collapse, Unit};
use pyo3::exceptions::PyTypeError;
use pyo3::ffi;
use pyo3::prelude::*;
use pyo3::types::string::PyStringData;
use pyo3::types::PyString;

/// A new `str` of `len` code units of `T`'s kind, filled by `fill`.
fn new_str<'py, T: Unit>(
    py: Python<'py>,
    len: usize,
    maxchar: u32,
    fill: impl FnOnce(&mut [T]),
) -> PyResult<Bound<'py, PyString>> {
    // SAFETY: PyUnicode_New returns a fresh, uniquely owned str whose storage
    // kind is fixed by `maxchar` (1, 2 or 4 bytes, matching `T` at every call
    // site) and holds `len` units; it is filled completely before Python sees it.
    unsafe {
        let obj = ffi::PyUnicode_New(len as ffi::Py_ssize_t, maxchar as ffi::Py_UCS4);
        let obj = Bound::from_owned_ptr_or_err(py, obj)?;
        let data = ffi::PyUnicode_DATA(obj.as_ptr()).cast::<T>();
        fill(std::slice::from_raw_parts_mut(data, len));
        Ok(obj.cast_into_unchecked())
    }
}

fn data<'a>(s: &'a Bound<'_, PyString>) -> PyResult<PyStringData<'a>> {
    // SAFETY: the data borrows `s`, which outlives every use below.
    unsafe { s.data() }
}

fn is_ascii(s: &Bound<'_, PyString>) -> bool {
    // SAFETY: `s` is a valid str object.
    unsafe { ffi::PyUnicode_IS_ASCII(s.as_ptr()) != 0 }
}

#[pyfunction]
fn _escape_inner<'py>(py: Python<'py>, s: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let s = s
        .cast::<PyString>()
        .map_err(|_| PyTypeError::new_err("_escape_inner() argument must be str"))?;
    fn go<'py, T: Unit>(
        py: Python<'py>,
        s: &Bound<'py, PyString>,
        v: &[T],
        maxchar: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let delta = escape_delta(v);
        if delta == 0 {
            return Ok(s.clone().into_any());
        }
        Ok(new_str::<T>(py, v.len() + delta, maxchar, |out| escape_into(v, out))?.into_any())
    }
    match data(s)? {
        PyStringData::Ucs1(v) => go(py, s, v, if is_ascii(s) { 127 } else { 255 }),
        PyStringData::Ucs2(v) => go(py, s, v, 0xffff),
        PyStringData::Ucs4(v) => go(py, s, v, 0x10ffff),
    }
}

/// `" ".join(value.split())` after dropping tags and comments; the caller
/// unescapes. Returns an exact `str`.
#[pyfunction]
fn _striptags_collapse<'py>(
    py: Python<'py>,
    value: &Bound<'py, PyString>,
) -> PyResult<Bound<'py, PyString>> {
    fn go<'py, T: Unit>(py: Python<'py>, v: &[T]) -> PyResult<Bound<'py, PyString>> {
        let out = strip_and_collapse(v);
        let maxchar = out.iter().map(|&c| c.into()).max().unwrap_or(0);
        // Python strings are stored in the narrowest kind that fits.
        match maxchar {
            0..=0xff => new_str::<u8>(py, out.len(), maxchar, |d| {
                for (o, &c) in d.iter_mut().zip(&out) {
                    *o = c.into() as u8;
                }
            }),
            0x100..=0xffff => new_str::<u16>(py, out.len(), maxchar, |d| {
                for (o, &c) in d.iter_mut().zip(&out) {
                    *o = c.into() as u16;
                }
            }),
            _ => new_str::<u32>(py, out.len(), maxchar, |d| {
                for (o, &c) in d.iter_mut().zip(&out) {
                    *o = c.into();
                }
            }),
        }
    }
    match data(value)? {
        PyStringData::Ucs1(v) => go(py, v),
        PyStringData::Ucs2(v) => go(py, v),
        PyStringData::Ucs4(v) => go(py, v),
    }
}

#[pymodule]
fn _speedups(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(_escape_inner, m)?)?;
    m.add_function(wrap_pyfunction!(_striptags_collapse, m)?)?;
    Ok(())
}
