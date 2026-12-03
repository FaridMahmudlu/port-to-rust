//! JNI entry point for `com.vdurmont.semver4j.SemverRs.parse0`. The string
//! is read as UTF-16 code units and the result goes back as an `int[]` of
//! numbers and offsets; the Java side slices the original `String`.
//!
//! Layout: `[status, valueStart, valueEnd]`, then for status 0:
//! `major, hasMinor, minor, hasPatch, patch, buildStart (-1: none), buildEnd,
//! suffixCount, (start, end) * suffixCount`. Status 1..=5 is the
//! `ParseError` in declaration order.

use jni_sys::{jclass, jint, jintArray, jsize, jstring, JNIEnv};
use semver4j_core::{parse, ParseError, SemverType};

/// # Safety
/// Called by the JVM with a valid `env` and a non-null `value`.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_vdurmont_semver4j_SemverRs_parse0(
    env: *mut JNIEnv,
    _class: jclass,
    value: jstring,
    type_ordinal: jint,
) -> jintArray {
    let Some(ty) = SemverType::from_ordinal(type_ordinal) else {
        return std::ptr::null_mut();
    };
    // SAFETY: env and value come from the JVM; the function table entries
    // used here exist in every JNI version.
    unsafe {
        let f = &**env;
        let len = (f.GetStringLength.expect("JNI"))(env, value);
        let mut units = vec![0u16; usize::try_from(len).unwrap_or(0)];
        (f.GetStringRegion.expect("JNI"))(env, value, 0, len, units.as_mut_ptr());

        let out = encode(&units, ty);
        let arr = (f.NewIntArray.expect("JNI"))(env, out.len() as jsize);
        if !arr.is_null() {
            (f.SetIntArrayRegion.expect("JNI"))(env, arr, 0, out.len() as jsize, out.as_ptr());
        }
        arr
    }
}

fn encode(units: &[u16], ty: SemverType) -> Vec<jint> {
    let n = |x: usize| x as jint;
    match parse(units, ty) {
        Err((e, (a, b))) => {
            let status = match e {
                ParseError::EmptyBuild => 1,
                ParseError::NoMajor => 2,
                ParseError::NoMinor => 3,
                ParseError::NoPatch => 4,
                ParseError::Invalid => 5,
            };
            vec![status, n(a), n(b)]
        }
        Ok(p) => {
            let mut out = Vec::with_capacity(11 + 2 * p.suffix.len());
            out.extend([0, n(p.value.0), n(p.value.1), p.major]);
            out.extend([jint::from(p.minor.is_some()), p.minor.unwrap_or(0)]);
            out.extend([jint::from(p.patch.is_some()), p.patch.unwrap_or(0)]);
            match p.build {
                Some((a, b)) => out.extend([n(a), n(b)]),
                None => out.extend([-1, -1]),
            }
            out.push(n(p.suffix.len()));
            for (a, b) in p.suffix {
                out.extend([n(a), n(b)]);
            }
            out
        }
    }
}
