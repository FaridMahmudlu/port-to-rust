//! JNI entry point for `de.siegmar.fastcsv.reader.StrictCsvParserRs.consume0`.
//!
//! `state` (int[10]), in and out: pos, begin, status, firstField, lines,
//! result (out: 0 done/no more data needed, 1 done/more data needed,
//! 2 yield, 3 error), flags (1 comments, 2 extra chars after closing quote),
//! fieldSeparator, quoteCharacter, commentCharacter. The return value is
//! the number of ints written to `events`. All three arrays are accessed
//! with Get/ReleasePrimitiveArrayCritical (no copy on HotSpot, and the
//! unescaping in `buf` is written straight into the Java array).

use fastcsv_core::{consume, Config, Outcome, State};
use jni_sys::{jcharArray, jclass, jint, jintArray, JNIEnv, JNI_ABORT};

/// # Safety
/// Called by the JVM with a valid `env`, non-null arrays, `len <= buf.length`,
/// `state.length == 10` and `events.length >= 4`.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_de_siegmar_fastcsv_reader_StrictCsvParserRs_consume0(
    env: *mut JNIEnv,
    _class: jclass,
    buf: jcharArray,
    len: jint,
    state: jintArray,
    events: jintArray,
) -> jint {
    // SAFETY: the JVM passes a valid env and arrays; no other JNI call is
    // made while the critical regions are held.
    unsafe {
        let f = &**env;
        let get_len = f.GetArrayLength.expect("JNI");
        let get = f.GetPrimitiveArrayCritical.expect("JNI");
        let release = f.ReleasePrimitiveArrayCritical.expect("JNI");
        let (buf_len, ev_len) = (get_len(env, buf) as usize, get_len(env, events) as usize);
        let b = get(env, buf, std::ptr::null_mut()).cast::<u16>();
        let s = get(env, state, std::ptr::null_mut()).cast::<jint>();
        let e = get(env, events, std::ptr::null_mut()).cast::<jint>();
        if b.is_null() || s.is_null() || e.is_null() {
            for (arr, p) in [
                (buf, b.cast::<std::ffi::c_void>()),
                (state, s.cast()),
                (events, e.cast()),
            ] {
                if !p.is_null() {
                    release(env, arr, p, JNI_ABORT);
                }
            }
            return -1;
        }
        let bufs = std::slice::from_raw_parts_mut(b, buf_len);
        let st = std::slice::from_raw_parts_mut(s, 10);
        let evs = std::slice::from_raw_parts_mut(e, ev_len);

        let cfg = Config {
            fsep: st[7] as u16,
            q_char: st[8] as u16,
            c_char: st[9] as u16,
            comments_enabled: st[6] & 1 != 0,
            allow_extra_chars_after_closing_quote: st[6] & 2 != 0,
        };
        let mut state_in = State {
            pos: st[0] as usize,
            begin: st[1] as usize,
            status: st[2],
            first_field: st[3] != 0,
            lines: st[4],
        };
        let (outcome, n) = consume(bufs, len as usize, &cfg, &mut state_in, evs);
        st[0] = state_in.pos as jint;
        st[1] = state_in.begin as jint;
        st[2] = state_in.status;
        st[3] = jint::from(state_in.first_field);
        st[4] = state_in.lines;
        st[5] = match outcome {
            Outcome::Done {
                more_data_needed: false,
            } => 0,
            Outcome::Done {
                more_data_needed: true,
            } => 1,
            Outcome::Yield => 2,
            Outcome::Error => 3,
        };
        release(env, events, e.cast(), 0);
        release(env, state, s.cast(), 0);
        release(env, buf, b.cast(), 0);
        n as jint
    }
}
