//! طيّ الثوابت في `ASTOpt.cpp` — الدوال الحسابية فقط.
//!
//! هذه الدوال تأخذ كائنات ألف لا عقد شجرة، فلا تحتاج مرآة AST. جسورها في
//! `source/AlifCore/Objects/ASTOpt.cpp` نفسه (الجسور تسكن في الملف الذي تخدمه)،
//! وما كان مشتركًا (`isLong`، `longZero`، `asSizeT`، `numBits`) استُعمل من
//! `rust-port/objects/bridges.cpp` و`rust-port/modules/bridges.cpp`.

use std::ffi::{c_int, c_void};

type P = *mut c_void;

const MAX_INT_SIZE: i64 = 128;
const MAX_COLLECTION_SIZE: i64 = 256;
const MAX_STR_SIZE: i64 = 4096;
const MAX_TOTAL_ITEMS: i64 = 1024;

extern "C" {
    fn alifRustC_astIsLong(v: P) -> c_int;
    fn alifRustC_astLongIsZero(v: P) -> c_int;
    fn alifRustC_astLongIsPositive(v: P) -> c_int;
    fn alifRustC_astLongNumBits(v: P) -> i64;
    fn alifRustC_astLongAsLong(v: P) -> i64;
    fn alifRustC_astLongAsSizeT(v: P) -> i64;
    fn alifRustC_astIsTuple(v: P) -> c_int;
    fn alifRustC_astTupleSize(v: P) -> i64;
    fn alifRustC_astTupleItem(v: P, i: i64) -> P;
    fn alifRustC_astIsUStr(v: P) -> c_int;
    fn alifRustC_astUStrLen(v: P) -> i64;
    fn alifRustC_astIsBytes(v: P) -> c_int;
    fn alifRustC_astBytesSize(v: P) -> i64;
    fn alifRustC_astNumberMultiply(a: P, b: P) -> P;
    fn alifRustC_astNumberPower(a: P, b: P) -> P;
    fn alifRustC_astNumberRemainder(a: P, b: P) -> P;
}

/// `check_complexity(obj, limit)` — ينقص الحدّ بعدد عناصر الـtuple المتداخلة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astCheckComplexity(obj: P, mut limit: i64) -> i64 {
    if alifRustC_astIsTuple(obj) != 0 {
        let size = alifRustC_astTupleSize(obj);
        limit -= size;
        let mut i: i64 = 0;
        while limit >= 0 && i < alifRustC_astTupleSize(obj) {
            limit = alifRustRun_astCheckComplexity(alifRustC_astTupleItem(obj, i), limit);
            i += 1;
        }
    }
    limit
}

/// `safe_multiply(v, w)` — يرفض الضرب الذي ينتج قيمة أضخم من الحدود.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astSafeMultiply(v: P, w: P) -> P {
    if alifRustC_astIsLong(v) != 0
        && alifRustC_astIsLong(w) != 0
        && alifRustC_astLongIsZero(v) == 0
        && alifRustC_astLongIsZero(w) == 0
    {
        let v_bits = alifRustC_astLongNumBits(v);
        let w_bits = alifRustC_astLongNumBits(w);
        if v_bits + w_bits > MAX_INT_SIZE {
            return std::ptr::null_mut();
        }
    } else if alifRustC_astIsLong(v) != 0 && alifRustC_astIsTuple(w) != 0 {
        let size = alifRustC_astTupleSize(w);
        if size != 0 {
            let n = alifRustC_astLongAsLong(v);
            if n < 0 || n > MAX_COLLECTION_SIZE / size {
                return std::ptr::null_mut();
            }
            if n != 0 && alifRustRun_astCheckComplexity(w, MAX_TOTAL_ITEMS / n) < 0 {
                return std::ptr::null_mut();
            }
        }
    } else if alifRustC_astIsLong(v) != 0
        && (alifRustC_astIsUStr(w) != 0 || alifRustC_astIsBytes(w) != 0)
    {
        let size = if alifRustC_astIsUStr(w) != 0 {
            alifRustC_astUStrLen(w)
        } else {
            alifRustC_astBytesSize(w)
        };
        if size != 0 {
            let n = alifRustC_astLongAsLong(v);
            if n < 0 || n > MAX_STR_SIZE / size {
                return std::ptr::null_mut();
            }
        }
    } else if alifRustC_astIsLong(w) != 0
        && (alifRustC_astIsTuple(v) != 0
            || alifRustC_astIsUStr(v) != 0
            || alifRustC_astIsBytes(v) != 0)
    {
        return alifRustRun_astSafeMultiply(w, v);
    }
    alifRustC_astNumberMultiply(v, w)
}

/// `safe_power(v, w)` — يرفض الأسّ الذي ينتج عددًا أضخم من الحد.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astSafePower(v: P, w: P) -> P {
    if alifRustC_astIsLong(v) != 0
        && alifRustC_astIsLong(w) != 0
        && alifRustC_astLongIsZero(v) == 0
        && alifRustC_astLongIsPositive(w) != 0
    {
        let v_bits = alifRustC_astLongNumBits(v);
        let w_bits = alifRustC_astLongAsSizeT(w);
        if w_bits == -1 {
            return std::ptr::null_mut();
        }
        if v_bits as u64 > (MAX_INT_SIZE as u64) / (w_bits as u64) {
            return std::ptr::null_mut();
        }
    }
    alifRustC_astNumberPower(v, w)
}

/// `safe_mod(v, w)` — لا طيّ لـ`%` على النصوص والثمانيات.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astSafeMod(v: P, w: P) -> P {
    if alifRustC_astIsUStr(v) != 0 || alifRustC_astIsBytes(v) != 0 {
        return std::ptr::null_mut();
    }
    alifRustC_astNumberRemainder(v, w)
}
