//! وحدة الرياضيات: نقل MathModule.cpp إلى رست.
//!
//! كل دالة عامة هنا تُنادى من جدول الدوال في math_def.cpp،
//! والمنطق كله (التحقق من الوسائط، الحساب، الأخطاء، العدّ المرجعي) في رست.

use crate::rt::*;
use std::ffi::{CStr, CString};
use std::ptr::null_mut;

const PI: f64 = std::f64::consts::PI;
const E: f64 = std::f64::consts::E;
const TAU: f64 = std::f64::consts::TAU;

const MSG_RANGE: &CStr = c"خطأ في النطاق الرياضي";
const MSG_OVERFLOW: &CStr = c"خطأ في المدى الرياضي";
const MSG_DIM: &CStr = c"كلا النقطتين يجب أن تمتلك نفس عدد الأبعاد";
const MSG_FACTORIAL_NEGATIVE: &CStr = c"الدالة factorial() ليست معرفة للقيم السالبة";
const NAME_CEIL: &CStr = c"__حد_اعلى__";
const NAME_FLOOR: &CStr = c"__حد_ادنى__";
const NAME_LOG: &CStr = c"لوغ";
const NAME_DIST: &CStr = c"مسافة";

const SIZEOF_LONG: u64 = 8;

#[inline]
unsafe fn set_err(exc: P, message: &CStr) {
    alifRustC_errSetString(exc, message.as_ptr());
}

unsafe fn set_err_str(exc: P, message: &str) {
    if let Ok(c) = CString::new(message) {
        alifRustC_errSetString(exc, c.as_ptr());
    }
}

#[inline]
fn fabs(x: f64) -> f64 {
    x.abs()
}

unsafe fn is_error(x: f64) -> i32 {
    let e = alifRustC_errno();
    if e == alifRustC_edom() {
        set_err(alifRustC_excValueError(), MSG_RANGE);
        1
    } else if e == alifRustC_erange() {
        if fabs(x) < 1.5 {
            0
        } else {
            set_err(alifRustC_excOverflowError(), MSG_OVERFLOW);
            1
        }
    } else {
        1
    }
}

type MathFn = unsafe extern "C" fn(f64) -> f64;

unsafe fn math_1(arg: P, func: MathFn, can_overflow: bool) -> P {
    let x = alifRustC_floatAsDouble(arg);
    if x == -1.0 && !alifRustC_errOccurred().is_null() {
        return null_mut();
    }
    alifRustC_setErrno(0);
    let r = func(x);
    if r.is_nan() && !x.is_nan() {
        set_err(alifRustC_excValueError(), MSG_RANGE);
        return null_mut();
    }
    if r.is_infinite() && x.is_finite() {
        if can_overflow {
            set_err(alifRustC_excOverflowError(), MSG_OVERFLOW);
        } else {
            set_err(alifRustC_excValueError(), MSG_RANGE);
        }
        return null_mut();
    }
    if r.is_finite() && alifRustC_errno() != 0 && is_error(r) != 0 {
        return null_mut();
    }
    alifRustC_floatFromDouble(r)
}

macro_rules! unary_math {
    ($rust_name:ident, $c_func:ident, $can_overflow:expr) => {
        #[no_mangle]
        pub unsafe extern "C" fn $rust_name(_module: P, arg: P) -> P {
            math_1(arg, $c_func, $can_overflow)
        }
    };
}

unary_math!(alifRustMath_sin, alifRustC_sin, false);
unary_math!(alifRustMath_cos, alifRustC_cos, false);
unary_math!(alifRustMath_tan, alifRustC_tan, false);
unary_math!(alifRustMath_exp, alifRustC_exp, true);
unary_math!(alifRustMath_sqrt, alifRustC_sqrt, false);
unary_math!(alifRustMath_fabs, alifRustC_fabs, false);

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_ceil(module: P, number: P) -> P {
    let x: f64;
    if alifRustC_floatCheckExact(number) != 0 {
        x = alifRustC_floatValue(number);
    } else {
        let state = alifRustC_moduleState(module) as *mut P;
        let name = if state.is_null() { null_mut() } else { *state };
        let method = if name.is_null() {
            null_mut()
        } else {
            alifRustC_lookupSpecial(number, name)
        };
        if !method.is_null() {
            let result = alifRustC_callNoArgs(method);
            alifRustC_decref(method);
            return result;
        }
        if !alifRustC_errOccurred().is_null() {
            return null_mut();
        }
        x = alifRustC_floatAsDouble(number);
        if x == -1.0 && !alifRustC_errOccurred().is_null() {
            return null_mut();
        }
    }
    alifRustC_longFromDouble(alifRustC_ceil(x))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_floor(module: P, number: P) -> P {
    let x: f64;
    if alifRustC_floatCheckExact(number) != 0 {
        x = alifRustC_floatValue(number);
    } else {
        let state = alifRustC_moduleState(module) as *mut P;
        let name = if state.is_null() {
            null_mut()
        } else {
            *state.add(1)
        };
        let method = if name.is_null() {
            null_mut()
        } else {
            alifRustC_lookupSpecial(number, name)
        };
        if !method.is_null() {
            let result = alifRustC_callNoArgs(method);
            alifRustC_decref(method);
            return result;
        }
        if !alifRustC_errOccurred().is_null() {
            return null_mut();
        }
        x = alifRustC_floatAsDouble(number);
        if x == -1.0 && !alifRustC_errOccurred().is_null() {
            return null_mut();
        }
    }
    alifRustC_longFromDouble(alifRustC_floor(x))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_gcd(_module: P, args: *const P, nargs: i64) -> P {
    if nargs == 2
        && alifRustC_longCheckExact(*args) != 0
        && alifRustC_longCheckExact(*args.add(1)) != 0
    {
        return alifRustC_longGcd(*args, *args.add(1));
    }

    if nargs == 0 {
        return alifRustC_longFromLong(0);
    }

    let mut res = alifRustC_numberIndex(*args);
    if res.is_null() {
        return null_mut();
    }
    if nargs == 1 {
        let abs = alifRustC_numberAbsolute(res);
        alifRustC_decref(res);
        return abs;
    }

    let one = alifRustC_longOne();
    let mut i: i64 = 1;
    while i < nargs {
        let x = alifRustC_numberIndex(*args.add(i as usize));
        if x.is_null() {
            alifRustC_decref(res);
            return null_mut();
        }
        if res == one {
            alifRustC_decref(x);
            i += 1;
            continue;
        }
        let g = alifRustC_longGcd(res, x);
        alifRustC_decref(res);
        res = g;
        alifRustC_decref(x);
        if res.is_null() {
            return null_mut();
        }
        i += 1;
    }
    res
}

unsafe fn long_lcm(a: P, b: P) -> P {
    if alifRustC_longIsZero(a) != 0 || alifRustC_longIsZero(b) != 0 {
        return alifRustC_longFromLong(0);
    }
    let g = alifRustC_longGcd(a, b);
    if g.is_null() {
        return null_mut();
    }
    let f = alifRustC_numberFloorDivide(a, g);
    alifRustC_decref(g);
    if f.is_null() {
        return null_mut();
    }
    let m = alifRustC_numberMultiply(f, b);
    alifRustC_decref(f);
    if m.is_null() {
        return null_mut();
    }
    let ab = alifRustC_numberAbsolute(m);
    alifRustC_decref(m);
    ab
}

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_lcm(_module: P, args: *const P, nargs: i64) -> P {
    if nargs == 0 {
        return alifRustC_longFromLong(1);
    }
    let mut res = alifRustC_numberIndex(*args);
    if res.is_null() {
        return null_mut();
    }
    if nargs == 1 {
        let abs = alifRustC_numberAbsolute(res);
        alifRustC_decref(res);
        return abs;
    }

    let zero = alifRustC_longZero();
    let mut i: i64 = 1;
    while i < nargs {
        let x = alifRustC_numberIndex(*args.add(i as usize));
        if x.is_null() {
            alifRustC_decref(res);
            return null_mut();
        }
        if res == zero {
            alifRustC_decref(x);
            i += 1;
            continue;
        }
        let m = long_lcm(res, x);
        alifRustC_decref(res);
        res = m;
        alifRustC_decref(x);
        if res.is_null() {
            return null_mut();
        }
        i += 1;
    }
    res
}

fn count_set_bits(mut n: u64) -> u64 {
    let mut count = 0u64;
    while n != 0 {
        count += 1;
        n &= n - 1;
    }
    count
}

unsafe fn factorial_partial_product(start: u64, stop: u64, max_bits: u32) -> P {
    let num_operands = (stop - start) / 2;
    if num_operands <= 8 * SIZEOF_LONG && (num_operands as u128) * (max_bits as u128) <= 8 * SIZEOF_LONG as u128
    {
        let mut total = start;
        let mut j = start + 2;
        while j < stop {
            total = total.wrapping_mul(j);
            j += 2;
        }
        return alifRustC_longFromUnsignedLong(total);
    }

    let midpoint = (start + num_operands) | 1;
    let left = factorial_partial_product(start, midpoint, alifRustC_bitLength(midpoint - 2) as u32);
    if left.is_null() {
        return null_mut();
    }
    let right = factorial_partial_product(midpoint, stop, max_bits);
    if right.is_null() {
        alifRustC_decref(left);
        return null_mut();
    }
    let result = alifRustC_numberMultiply(left, right);
    alifRustC_decref(left);
    alifRustC_decref(right);
    result
}

unsafe fn factorial_odd_part(n: u64) -> P {
    let mut inner = alifRustC_longFromLong(1);
    if inner.is_null() {
        return null_mut();
    }
    alifRustC_incref(inner);
    let mut outer = inner;

    let mut upper: u64 = 3;
    let mut i = alifRustC_bitLength(n) - 2;
    while i >= 0 {
        let v = n >> i;
        if v > 2 {
            let lower = upper;
            upper = (v + 1) | 1;
            let partial =
                factorial_partial_product(lower, upper, alifRustC_bitLength(upper - 2) as u32);
            if partial.is_null() {
                alifRustC_decref(outer);
                alifRustC_decref(inner);
                return null_mut();
            }
            let tmp = alifRustC_numberMultiply(inner, partial);
            alifRustC_decref(partial);
            if tmp.is_null() {
                alifRustC_decref(outer);
                alifRustC_decref(inner);
                return null_mut();
            }
            alifRustC_decref(inner);
            inner = tmp;

            let tmp = alifRustC_numberMultiply(outer, inner);
            if tmp.is_null() {
                alifRustC_decref(outer);
                alifRustC_decref(inner);
                return null_mut();
            }
            alifRustC_decref(outer);
            outer = tmp;
        }
        i -= 1;
    }
    alifRustC_decref(inner);
    outer
}

const SMALL_FACTORIALS: [u64; 21] = [
    1,
    1,
    2,
    6,
    24,
    120,
    720,
    5040,
    40320,
    362880,
    3628800,
    39916800,
    479001600,
    6227020800,
    87178291200,
    1307674368000,
    20922789888000,
    355687428096000,
    6402373705728000,
    121645100408832000,
    2432902008176640000,
];

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_factorial(_module: P, arg: P) -> P {
    let mut overflow: i32 = 0;
    let x = alifRustC_longAsLongAndOverflow(arg, &mut overflow);
    if x == -1 && !alifRustC_errOccurred().is_null() {
        return null_mut();
    } else if overflow == 1 {
        let message = format!(
            "معاملات الدالة factorial() يجب أن لا تتجاوز {}",
            i64::MAX
        );
        set_err_str(alifRustC_excOverflowError(), &message);
        return null_mut();
    } else if overflow == -1 || x < 0 {
        set_err(alifRustC_excValueError(), MSG_FACTORIAL_NEGATIVE);
        return null_mut();
    }

    if (x as usize) < SMALL_FACTORIALS.len() {
        return alifRustC_longFromUnsignedLong(SMALL_FACTORIALS[x as usize]);
    }

    let odd_part = factorial_odd_part(x as u64);
    if odd_part.is_null() {
        return null_mut();
    }
    let two_valuation = (x as u64) - count_set_bits(x as u64);
    let result = alifRustC_longLShift(odd_part, two_valuation as i64);
    alifRustC_decref(odd_part);
    result
}

unsafe extern "C" fn m_log_abi(x: f64) -> f64 {
    m_log(x)
}

unsafe fn m_log(x: f64) -> f64 {
    if x.is_finite() {
        if x > 0.0 {
            return alifRustC_log(x);
        }
        alifRustC_setErrno(alifRustC_edom());
        if x == 0.0 {
            return f64::NEG_INFINITY;
        }
        f64::NAN
    } else if x.is_nan() {
        x
    } else if x > 0.0 {
        x
    } else {
        alifRustC_setErrno(alifRustC_edom());
        f64::NAN
    }
}

unsafe fn log_helper(arg: P, func: MathFn) -> P {
    if alifRustC_longCheck(arg) != 0 {
        if alifRustC_longIsPositive(arg) == 0 {
            return null_mut();
        }
        let mut x = alifRustC_longAsDouble(arg);
        let result: f64;
        if x == -1.0 && !alifRustC_errOccurred().is_null() {
            if alifRustC_errExceptionMatches(alifRustC_excOverflowError()) == 0 {
                return null_mut();
            }
            alifRustC_errClear();
            let mut e: i64 = 0;
            x = alifRustC_longFrexp(arg, &mut e);
            result = func(x) + func(2.0) * (e as f64);
        } else {
            result = func(x);
        }
        return alifRustC_floatFromDouble(result);
    }
    math_1(arg, func, false)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_log(_module: P, args: *const P, nargs: i64) -> P {
    if alifRustC_argCheckPositional(NAME_LOG.as_ptr(), nargs, 1, 2) == 0 {
        return null_mut();
    }
    let num = log_helper(*args, m_log_abi);
    if num.is_null() || nargs == 1 {
        return num;
    }
    let den = log_helper(*args.add(1), m_log_abi);
    if den.is_null() {
        alifRustC_decref(num);
        return null_mut();
    }
    let ans = alifRustC_numberTrueDivide(num, den);
    alifRustC_decref(num);
    alifRustC_decref(den);
    ans
}

#[inline]
fn dl_fast_sum(a: f64, b: f64) -> (f64, f64) {
    let x = a + b;
    let y = (a - x) + b;
    (x, y)
}

#[inline]
unsafe fn dl_mul(x: f64, y: f64) -> (f64, f64) {
    let z = x * y;
    let zz = alifRustC_fma(x, y, -z);
    (z, zz)
}

unsafe fn vector_norm(n: usize, v: &mut [f64], max: f64, found_nan: bool) -> f64 {
    if max.is_infinite() {
        return max;
    }
    if found_nan {
        return f64::NAN;
    }
    if max == 0.0 || n <= 1 {
        return max;
    }
    let mut max_e: i32 = 0;
    alifRustC_frexp(max, &mut max_e);
    if max_e < -1023 {
        for i in 0..n {
            v[i] /= f64::MIN_POSITIVE;
        }
        return f64::MIN_POSITIVE * vector_norm(n, v, max / f64::MIN_POSITIVE, found_nan);
    }
    let scale = alifRustC_ldexp(1.0, -max_e);
    let mut csum = 1.0f64;
    let mut frac1 = 0.0f64;
    let mut frac2 = 0.0f64;
    for i in 0..n {
        let x = v[i] * scale;
        let pr = dl_mul(x, x);
        let sm = dl_fast_sum(csum, pr.0);
        csum = sm.0;
        frac1 += pr.1;
        frac2 += sm.1;
    }
    let mut h = alifRustC_sqrt(csum - 1.0 + (frac1 + frac2));
    let pr = dl_mul(-h, h);
    let sm = dl_fast_sum(csum, pr.0);
    csum = sm.0;
    frac1 += pr.1;
    frac2 += sm.1;
    let x = csum - 1.0 + (frac1 + frac2);
    h += x / (2.0 * h);
    h / scale
}

unsafe fn assign_double(item: P) -> Option<f64> {
    if alifRustC_floatCheckExact(item) != 0 {
        return Some(alifRustC_floatValue(item));
    } else if alifRustC_longCheckExact(item) != 0 {
        let v = alifRustC_longAsDouble(item);
        if v == -1.0 && !alifRustC_errOccurred().is_null() {
            return None;
        }
        return Some(v);
    }
    let v = alifRustC_floatAsDouble(item);
    if v == -1.0 && !alifRustC_errOccurred().is_null() {
        return None;
    }
    Some(v)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_dist(_module: P, args: *const P, nargs: i64) -> P {
    if alifRustC_argCheckPositional(NAME_DIST.as_ptr(), nargs, 2, 2) == 0 {
        return null_mut();
    }
    let mut p = *args;
    let mut q = *args.add(1);
    let mut p_allocated = false;
    let mut q_allocated = false;

    if alifRustC_tupleCheck(p) == 0 {
        p = alifRustC_sequenceTuple(p);
        if p.is_null() {
            return null_mut();
        }
        p_allocated = true;
    }
    if alifRustC_tupleCheck(q) == 0 {
        q = alifRustC_sequenceTuple(q);
        if q.is_null() {
            if p_allocated {
                alifRustC_decref(p);
            }
            return null_mut();
        }
        q_allocated = true;
    }

    let m = alifRustC_tupleSize(p) as usize;
    let n = alifRustC_tupleSize(q) as usize;
    let mut out: P = null_mut();

    if m != n {
        set_err(alifRustC_excValueError(), MSG_DIM);
    } else {
        let mut diffs = vec![0.0f64; n];
        let mut max = 0.0f64;
        let mut found_nan = false;
        let mut failed = false;
        for i in 0..n {
            let px = match assign_double(alifRustC_tupleItem(p, i as i64)) {
                Some(v) => v,
                None => {
                    failed = true;
                    break;
                }
            };
            let qx = match assign_double(alifRustC_tupleItem(q, i as i64)) {
                Some(v) => v,
                None => {
                    failed = true;
                    break;
                }
            };
            let x = fabs(px - qx);
            diffs[i] = x;
            found_nan |= x.is_nan();
            if x > max {
                max = x;
            }
        }
        if !failed {
            out = alifRustC_floatFromDouble(vector_norm(n, &mut diffs, max, found_nan));
        }
    }

    if p_allocated {
        alifRustC_decref(p);
    }
    if q_allocated {
        alifRustC_decref(q);
    }
    out
}

const DEG_TO_RAD: f64 = PI / 180.0;
const RAD_TO_DEG: f64 = 180.0 / PI;

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_degrees(_module: P, arg: P) -> P {
    let x = alifRustC_floatAsDouble(arg);
    if x == -1.0 && !alifRustC_errOccurred().is_null() {
        return null_mut();
    }
    alifRustC_floatFromDouble(x * RAD_TO_DEG)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_radians(_module: P, arg: P) -> P {
    let x = alifRustC_floatAsDouble(arg);
    if x == -1.0 && !alifRustC_errOccurred().is_null() {
        return null_mut();
    }
    alifRustC_floatFromDouble(x * DEG_TO_RAD)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustMath_exec(module: P) -> i32 {
    let state = alifRustC_moduleState(module) as *mut P;
    if state.is_null() {
        return -1;
    }
    let ceil = alifRustC_internFromString(NAME_CEIL.as_ptr());
    if ceil.is_null() {
        return -1;
    }
    *state = ceil;
    let floor = alifRustC_internFromString(NAME_FLOOR.as_ptr());
    if floor.is_null() {
        return -1;
    }
    *state.add(1) = floor;

    if alifRustC_moduleAdd(module, c"ط".as_ptr(), alifRustC_floatFromDouble(PI)) < 0 {
        return -1;
    }
    if alifRustC_moduleAdd(module, c"ه".as_ptr(), alifRustC_floatFromDouble(E)) < 0 {
        return -1;
    }
    if alifRustC_moduleAdd(module, c"ت".as_ptr(), alifRustC_floatFromDouble(TAU)) < 0 {
        return -1;
    }
    if alifRustC_moduleAdd(module, c"لانهائي".as_ptr(), alifRustC_floatFromDouble(f64::INFINITY)) < 0
    {
        return -1;
    }
    if alifRustC_moduleAdd(module, c"لاعدد".as_ptr(), alifRustC_floatFromDouble(f64::NAN)) < 0 {
        return -1;
    }
    0
}
