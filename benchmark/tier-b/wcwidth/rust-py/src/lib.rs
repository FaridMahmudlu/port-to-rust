//! `_wcwidth_rs`: Python bindings for `wcwidth-core`.
//!
//! The shim package (`harness/make_shim.py`) rebinds `wcwidth._wcwidth.wcwidth`
//! and `wcwidth._wcswidth.wcswidth` to these functions. Calls the Rust path
//! does not model (non-`str` text, `str` subclasses, non-`int` widths or `n`,
//! ints outside i64, malformed argument lists) are handed to the original
//! Python functions, kept in the shim as `wcwidth._wcwidth_py` /
//! `wcwidth._wcswidth_py`, so error types and messages stay upstream's.
//!
//! Arguments are taken as raw `*args, **kwargs`: an explicit `None` is not the
//! same as an omitted argument (`ambiguous_width=None` raises in Python).

use pyo3::prelude::*;
use pyo3::types::string::PyStringData;
use pyo3::types::{PyDict, PyInt, PyString, PyTuple};

fn exact_int(obj: &Bound<'_, PyAny>) -> Option<i64> {
    if obj.is_exact_instance_of::<PyInt>() {
        obj.extract::<i64>().ok()
    } else {
        None
    }
}

/// Code points of an exact `str`, lone surrogates included.
fn code_points(s: &Bound<'_, PyString>) -> Option<Vec<u32>> {
    // SAFETY: `s` is an exact str kept alive by the borrow; the data is copied
    // out before the borrow ends.
    let data = unsafe { s.data() }.ok()?;
    Some(match data {
        PyStringData::Ucs1(b) => b.iter().map(|&c| u32::from(c)).collect(),
        PyStringData::Ucs2(b) => b.iter().map(|&c| u32::from(c)).collect(),
        PyStringData::Ucs4(b) => b.to_vec(),
    })
}

/// Bind `args`/`kwargs` to `names` like a Python signature whose first
/// parameter is required. `None` when the call is malformed (Python raises).
fn bind<'py, const N: usize>(
    args: &Bound<'py, PyTuple>,
    kwargs: Option<&Bound<'py, PyDict>>,
    names: [&str; N],
) -> Option<[Option<Bound<'py, PyAny>>; N]> {
    if args.len() > N {
        return None;
    }
    let mut out: [Option<Bound<'py, PyAny>>; N] = std::array::from_fn(|_| None);
    for (slot, a) in out.iter_mut().zip(args.iter()) {
        *slot = Some(a);
    }
    if let Some(kw) = kwargs {
        for (k, v) in kw.iter() {
            let k = k.cast::<PyString>().ok()?.to_str().ok()?.to_owned();
            let i = names.iter().position(|n| *n == k)?;
            if out[i].is_some() {
                return None;
            }
            out[i] = Some(v);
        }
    }
    out[0].as_ref()?;
    Some(out)
}

fn fallback<'py>(
    py: Python<'py>,
    module: &str,
    func: &str,
    args: &Bound<'py, PyTuple>,
    kwargs: Option<&Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyAny>> {
    let f = py.import(module)?.getattr(func)?;
    let f = if func == "wcwidth" {
        f.getattr("__wrapped__")?
    } else {
        f
    };
    f.call(args, kwargs)
}

fn ambiguous(a: Option<&Bound<'_, PyAny>>) -> Option<u8> {
    match a {
        None => Some(1),
        Some(a) => exact_int(a).map(wcwidth_core::clamp_ambiguous),
    }
}

/// `wcwidth(wc, unicode_version='auto', ambiguous_width=1)`
#[pyfunction]
#[pyo3(signature = (*args, **kwargs))]
fn wcwidth<'py>(
    py: Python<'py>,
    args: &Bound<'py, PyTuple>,
    kwargs: Option<&Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyAny>> {
    let slow = || fallback(py, "wcwidth._wcwidth_py", "wcwidth", args, kwargs);
    let Some([wc, _uv, amb]) = bind(args, kwargs, ["wc", "unicode_version", "ambiguous_width"])
    else {
        return slow();
    };
    let Some(wc) = wc else { return slow() };
    let Ok(s) = wc.cast_exact::<PyString>() else {
        return slow();
    };
    let Some(cps) = code_points(s) else {
        return slow();
    };
    let ucs = match cps.as_slice() {
        [] => 0,
        [c] => *c,
        _ => return slow(),
    };
    if (32..0x7f).contains(&ucs) {
        return Ok(1i32.into_pyobject(py)?.into_any());
    }
    let Some(amb) = ambiguous(amb.as_ref()) else {
        return slow();
    };
    Ok(wcwidth_core::wcwidth(ucs, amb)
        .into_pyobject(py)?
        .into_any())
}

/// `wcswidth(pwcs, n=None, unicode_version='auto', ambiguous_width=1)`
#[pyfunction]
#[pyo3(signature = (*args, **kwargs))]
fn wcswidth<'py>(
    py: Python<'py>,
    args: &Bound<'py, PyTuple>,
    kwargs: Option<&Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyAny>> {
    let slow = || fallback(py, "wcwidth._wcswidth_py", "wcswidth", args, kwargs);
    let Some([pwcs, n, _uv, amb]) = bind(
        args,
        kwargs,
        ["pwcs", "n", "unicode_version", "ambiguous_width"],
    ) else {
        return slow();
    };
    let Some(pwcs) = pwcs else { return slow() };
    let Ok(s) = pwcs.cast_exact::<PyString>() else {
        return slow();
    };
    let n = match n {
        Some(v) if !v.is_none() => match exact_int(&v) {
            Some(v) => Some(v),
            None => return slow(),
        },
        _ => None,
    };
    let Some(cps) = code_points(s) else {
        return slow();
    };
    if n.is_none() && cps.iter().all(|&c| (0x20..0x7f).contains(&c)) {
        return Ok((cps.len() as i64).into_pyobject(py)?.into_any());
    }
    let Some(amb) = ambiguous(amb.as_ref()) else {
        return slow();
    };
    Ok(wcwidth_core::wcswidth(&cps, n, amb)
        .into_pyobject(py)?
        .into_any())
}

#[pymodule]
fn _wcwidth_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(wcwidth, m)?)?;
    m.add_function(wrap_pyfunction!(wcswidth, m)?)?;
    Ok(())
}
