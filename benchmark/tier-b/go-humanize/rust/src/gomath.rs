//! Bit-exact ports of the Go `math` functions go-humanize depends on.
//!
//! go-humanize picks units with `math.Floor(math.Log(x) / math.Log(base))` and
//! divides by `math.Pow(base, e)`. One ulp of difference flips the unit at exact
//! powers (1000, 10^6, ...), so these must match Go bit for bit, not just "be
//! accurate". The platform `ln`/`powf` do not: Go uses its own algorithms.
//!
//! Constants keep Go's source spelling (digits beyond f64 precision included)
//! so each line can be checked against the Go file it came from.
#![allow(clippy::excessive_precision, clippy::approx_constant)]

/// `math.Log` as Go runs it on amd64: `log_amd64.s`, not `log.go`.
///
/// The assembly takes the exponent straight from the bits and does not
/// normalize subnormal inputs, so for x < 2^-1022 it differs from both libm and
/// Go's portable `log.go`. Ported instruction by instruction, including that.
pub fn log(x: f64) -> f64 {
    const HSQRT2: f64 = 7.071_067_811_865_475_244_01e-01;
    const LN2_HI: f64 = 6.931_471_803_691_238_164_90e-01;
    const LN2_LO: f64 = 1.908_214_929_270_587_700_02e-10;
    const L1: f64 = 6.666_666_666_666_735_130e-01;
    const L2: f64 = 3.999_999_999_940_941_908e-01;
    const L3: f64 = 2.857_142_874_366_239_149e-01;
    const L4: f64 = 2.222_219_843_214_978_396e-01;
    const L5: f64 = 1.818_357_216_161_805_012e-01;
    const L6: f64 = 1.531_383_769_920_937_332e-01;
    const L7: f64 = 1.479_819_860_511_658_591e-01;

    let bx = x.to_bits();
    if bx & !(1u64 << 63) == 0 {
        return f64::NEG_INFINITY; // ±0
    }
    if (bx as i64) < 0 {
        return f64::from_bits(0x7FF8_0000_0000_0001); // negative: Go's NaN bits
    }
    if bx >= 0x7FF0_0000_0000_0000 {
        return x; // +Inf or NaN
    }
    let mut f1 = f64::from_bits((bx & 0x000F_FFFF_FFFF_FFFF) | 0x3FE0_0000_0000_0000);
    let mut k = (((bx >> 52) & 0x7FF) as i32 - 0x3FE) as f64;
    // CMPSD $5 (not-less-than): HSqrt2 >= f1
    let adjust = if HSQRT2 >= f1 { 1.0 } else { 0.0 };
    k -= adjust;
    f1 *= 1.0 + adjust;
    let f = f1 - 1.0;
    let s = f / (2.0 + f);
    let s2 = s * s;
    let s4 = s2 * s2;
    let t1 = s2 * (((L7 * s4 + L5) * s4 + L3) * s4 + L1);
    let t2 = s4 * ((L6 * s4 + L4) * s4 + L2);
    let r = t1 + t2;
    let hfsq = 0.5 * f * f;
    let inner = s * (hfsq + r) + k * LN2_LO;
    k * LN2_HI - ((hfsq - inner) - f)
}

fn normalize(x: f64) -> (f64, i32) {
    const SMALLEST_NORMAL: f64 = 2.225_073_858_507_201_4e-308;
    if x.abs() < SMALLEST_NORMAL {
        return (x * (1u64 << 52) as f64, -52);
    }
    (x, 0)
}

/// `math.Frexp`.
pub fn frexp(f: f64) -> (f64, i32) {
    if f == 0.0 || f.is_infinite() || f.is_nan() {
        return (f, 0);
    }
    let (f, mut exp) = normalize(f);
    let mut x = f.to_bits();
    exp += ((x >> 52) & 0x7FF) as i32 - 1023 + 1;
    x &= !(0x7FFu64 << 52);
    x |= 1022u64 << 52;
    (f64::from_bits(x), exp)
}

/// `math.Ldexp`.
pub fn ldexp(frac: f64, exp: i64) -> f64 {
    if frac == 0.0 || frac.is_infinite() || frac.is_nan() {
        return frac;
    }
    let (frac, e) = normalize(frac);
    let mut exp = exp + i64::from(e);
    let mut x = frac.to_bits();
    exp += ((x >> 52) & 0x7FF) as i64 - 1023;
    if exp < -1075 {
        return 0.0f64.copysign(frac);
    }
    if exp > 1023 {
        return if frac < 0.0 {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let mut m = 1.0;
    if exp < -1022 {
        exp += 53;
        m = 1.0 / (1u64 << 53) as f64;
    }
    x &= !(0x7FFu64 << 52);
    x |= ((exp + 1023) as u64) << 52;
    m * f64::from_bits(x)
}

/// `math.Modf`.
pub fn modf(f: f64) -> (f64, f64) {
    if f < 1.0 {
        if f < 0.0 {
            let (i, fr) = modf(-f);
            return (-i, -fr);
        }
        if f == 0.0 {
            return (f, f);
        }
        return (0.0, f);
    }
    let mut x = f.to_bits();
    let e = ((x >> 52) & 0x7FF) as i64 - 1023;
    if e < 52 {
        x &= !((1u64 << (52 - e)) - 1);
    }
    let int = f64::from_bits(x);
    (int, f - int)
}

fn is_odd_int(x: f64) -> bool {
    if x.abs() >= (1u64 << 53) as f64 {
        return false;
    }
    let (xi, xf) = modf(x);
    xf == 0.0 && (xi as i64) & 1 == 1
}

/// `math.Pow` for the cases go-humanize reaches: integral exponents.
///
/// Go's loop of successive squarings rounds differently from libm's `pow`, so it
/// is ported as is. A fractional exponent would need Go's `Exp` (assembly on
/// amd64); it is never called with one, and debug builds assert that.
pub fn pow(x: f64, y: f64) -> f64 {
    if y == 0.0 || x == 1.0 {
        return 1.0;
    }
    if y == 1.0 {
        return x;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 {
        if y < 0.0 {
            return if x.is_sign_negative() && is_odd_int(y) {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            };
        }
        return if x.is_sign_negative() && is_odd_int(y) {
            x
        } else {
            0.0
        };
    }
    if y.is_infinite() {
        if x == -1.0 {
            return 1.0;
        }
        return if (x.abs() < 1.0) == (y > 0.0) {
            0.0
        } else {
            f64::INFINITY
        };
    }
    if x.is_infinite() {
        if x < 0.0 {
            return pow(1.0 / x, -y);
        }
        return if y < 0.0 { 0.0 } else { f64::INFINITY };
    }
    if y == 0.5 {
        return x.sqrt();
    }
    if y == -0.5 {
        return 1.0 / x.sqrt();
    }
    let (mut yi, yf) = modf(y.abs());
    if yf != 0.0 && x < 0.0 {
        return f64::NAN;
    }
    if yi >= 9_223_372_036_854_775_808.0 {
        if x == -1.0 {
            return 1.0;
        }
        return if (x.abs() < 1.0) == (y > 0.0) {
            0.0
        } else {
            f64::INFINITY
        };
    }
    let mut a1 = 1.0;
    let mut ae: i64 = 0;
    if yf != 0.0 {
        debug_assert!(false, "go-humanize only calls Pow with integral exponents");
        let mut yf = yf;
        if yf > 0.5 {
            yf -= 1.0;
            yi += 1.0;
        }
        a1 = (yf * log(x)).exp();
    }
    let (mut x1, xe0) = frexp(x);
    let mut xe = i64::from(xe0);
    let mut i = yi as i64;
    while i != 0 {
        if !(-(1 << 12)..=(1 << 12)).contains(&xe) {
            ae += xe;
            break;
        }
        if i & 1 == 1 {
            a1 *= x1;
            ae += xe;
        }
        x1 *= x1;
        xe <<= 1;
        if x1 < 0.5 {
            x1 += x1;
            xe -= 1;
        }
        i >>= 1;
    }
    if y < 0.0 {
        a1 = 1.0 / a1;
        ae = -ae;
    }
    ldexp(a1, ae)
}

const POW10_TAB: [f64; 32] = [
    1e00, 1e01, 1e02, 1e03, 1e04, 1e05, 1e06, 1e07, 1e08, 1e09, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15,
    1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29, 1e30, 1e31,
];
const POW10_POS_TAB32: [f64; 10] = [
    1e00, 1e32, 1e64, 1e96, 1e128, 1e160, 1e192, 1e224, 1e256, 1e288,
];
const POW10_NEG_TAB32: [f64; 11] = [
    1e-00, 1e-32, 1e-64, 1e-96, 1e-128, 1e-160, 1e-192, 1e-224, 1e-256, 1e-288, 1e-320,
];

/// `math.Pow10`: a product of two table entries, not the correctly rounded 10^n.
pub fn pow10(n: i64) -> f64 {
    if (0..=308).contains(&n) {
        let n = n as usize;
        return POW10_POS_TAB32[n / 32] * POW10_TAB[n % 32];
    }
    if (-323..=0).contains(&n) {
        let n = (-n) as usize;
        return POW10_NEG_TAB32[n / 32] / POW10_TAB[n % 32];
    }
    if n > 0 {
        f64::INFINITY
    } else {
        0.0
    }
}

/// Go's `int64(f)` on amd64 (CVTTSD2SQ): NaN and out-of-range values become
/// `math.MinInt64`. Rust's `as` saturates instead (NaN becomes 0).
pub fn f64_to_i64(f: f64) -> i64 {
    // NaN is not contained in any range, so it takes this branch too.
    if !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&f) {
        i64::MIN
    } else {
        f as i64
    }
}
