//! `LongObject.cpp`: the conversion to a C `long`, and the overflow protocol around it.
//!
//! `alifLong_asLongAndOverflow` is the one door every C-facing integer conversion goes
//! through, and it allocates nothing: it reads the compact tag or walks the digit array
//! that is already there. The digit readers are bridges rather than a mirror on purpose -
//! `AlifLongObject`'s tag packs the sign and the digit count into one word, and that
//! packing belongs to `LongIntRepr.h`; a second copy of it in Rust would be a second
//! definition of the same invariant.
//!
//! What stays in C++: everything that builds a long (`_alifLong_new`, `fromLong`,
//! `fromString`, the arithmetic), because that is the allocator slice, and the type
//! object, because it is data.

use core::ffi::{c_long, c_ulong, c_void};

type AlifIntT = i32;
type AlifSizeT = i64;

/// `ALIFLONG_SHIFT` from `LongIntRepr.h`: 30 bits per digit on the 64-bit build.
/// A constant copied across the language boundary is only safe with a check, so this one is
/// compared against `alifRustC_objects_longShift()` at startup - see `layoutCheck`.
pub(crate) const ALIFLONG_SHIFT: u32 = 30;
/// `ALIF_ABS_SIZET_MIN`, i.e. `0 - (AlifUSizeT)ALIF_SIZET_MIN`.
/// `ALIF_SIZET_MIN` is `i64` on every platform, so its unsigned counterpart is `u64`
/// everywhere - not `c_ulong`, which is 32 bits on MSVC. The comparison widens the
/// accumulator instead (see the use below): a 32-bit `c_ulong` cannot reach 2^63,
/// so on MSVC the branch is unreachable and the overflow path answers, which is the
/// truth for a 32-bit accumulator.
const ABS_SIZET_MIN: u64 = 1u64 << 63;
const SIZET_MAX: AlifSizeT = AlifSizeT::MAX;
/// `ALIF_ABS_LONG_MIN`, i.e. `0 - (unsigned long)LONG_MIN`.
/// `LONG_MIN` is 32 bits wide on MSVC and 64 on LP64, so the value itself differs by
/// platform: the top bit of `c_ulong` is the answer on both, and it matches the
/// reference on each rather than unifying them.
const ABS_LONG_MIN: c_ulong = 1 << (c_ulong::BITS - 1);

extern "C" {
    fn alifRustC_objects_isLong(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_numberIndex(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_longIsCompact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longCompactValue(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_longDigitCount(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_longNonCompactSign(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longDigit(o: *mut c_void, i: AlifSizeT) -> u32;
    fn alifRustC_objects_longShift() -> AlifIntT;
    fn alifRustC_objects_errSetString(exc: *mut c_void, msg: *const core::ffi::c_char);
    fn alifRustC_objects_overflowError() -> *mut c_void;
    fn alifRustC_objects_typeError() -> *mut c_void;
    fn alifRustC_objects_longIsNonNegativeCompact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longIsNegative(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_bitLength(x: u64) -> AlifIntT;
}

const TYPE_ERROR_MSG: &[u8] = "يتطلب وجود عدد صحيح\0".as_bytes();
const NEGATIVE_MSG: &[u8] =
    "لا يمكن تحويل قيمة سالبة لعدد صحيح بدون إشارة\0".as_bytes();
const UNSIGNED_OVERFLOW_MSG: &[u8] =
    "نوع العدد الصحيح الخاص بلغة ألف كبير جداً ولا يمكن تحويله لـ cpp unsigned long\0".as_bytes();
const SIZE_T_OVERFLOW_MSG: &[u8] =
    "نوع العدد الصحيح الخاص بلغة ألف كبير جداً ولا يمكن تحويله لـ cpp ssize_t\0".as_bytes();

/// The startup half of this module: the digit shift is the one number that exists twice, here
/// and in `LongIntRepr.h`. A wrong shift does not crash, it gives wrong numbers, so it is
/// compared once at init rather than trusted.
pub(crate) unsafe fn layoutCheck() -> bool {
    alifRustC_objects_longShift() as u32 == ALIFLONG_SHIFT
}

/// `alifLong_asLongAndOverflow`. `*overflow` is set to 0, -1 or +1: the sign of the value
/// that did not fit, which the callers turn into the overflow error. A null argument is
/// not an error path here - the C++ returns -1 with no exception, and so does this.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asLongAndOverflow(
    vv: *mut c_void,
    overflow: *mut AlifIntT,
) -> c_long {
    *overflow = 0;
    if vv.is_null() {
        return -1;
    }

    // A non-long is converted with `_alifNumber_index`, which returns a new reference; the
    // decref at the end is owed only in that case, and it is owed on every path.
    let mut do_decref = false;
    let v = if alifRustC_objects_isLong(vv) != 0 {
        vv
    } else {
        let indexed = alifRustC_objects_numberIndex(vv);
        if indexed.is_null() {
            return -1;
        }
        do_decref = true;
        indexed
    };

    let mut res: c_long = -1;
    if alifRustC_objects_longIsCompact(v) != 0 {
        // long and AlifSizeT are both 64-bit here, so the C++ takes the narrowing-free
        // branch; the `#if SIZEOF_LONG < SIZEOF_SIZE_T` branch is not reachable on this target.
        res = alifRustC_objects_longCompactValue(v) as c_long;
    } else {
        let sign = alifRustC_objects_longNonCompactSign(v);
        let mut i = alifRustC_objects_longDigitCount(v);
        let mut x: c_ulong = 0;
        let mut over: AlifIntT = 0;
        while {
            i -= 1;
            i >= 0
        } {
            let prev = x;
            x = (x << ALIFLONG_SHIFT) | alifRustC_objects_longDigit(v, i) as c_ulong;
            // The shift out of the top is the overflow test: a digit that does not fit
            // leaves something behind in `x >> ALIFLONG_SHIFT`.
            if (x >> ALIFLONG_SHIFT) != prev {
                over = sign;
                break;
            }
        }
        if over != 0 {
            *overflow = over;
        } else if x <= c_long::MAX as c_ulong {
            res = (x as c_long) * (sign as c_long);
        } else if sign < 0 && x == ABS_LONG_MIN {
            res = c_long::MIN;
        } else {
            *overflow = sign;
        }
    }

    if do_decref {
        alifRustC_objects_decref(v);
    }
    res
}

/// `alifLong_asSizeT`. Same digit walk as the `long` door, with `AlifSizeT`'s own limits and
/// its own message: a size that does not fit is an error the caller must see, not a wrap.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asSizeT(vv: *mut c_void) -> AlifSizeT {
    if vv.is_null() {
        return -1;
    }
    if alifRustC_objects_isLong(vv) == 0 {
        alifRustC_objects_errSetString(
            alifRustC_objects_typeError(),
            TYPE_ERROR_MSG.as_ptr() as *const core::ffi::c_char,
        );
        return -1;
    }
    if alifRustC_objects_longIsCompact(vv) != 0 {
        return alifRustC_objects_longCompactValue(vv);
    }

    let sign = alifRustC_objects_longNonCompactSign(vv);
    let mut i = alifRustC_objects_longDigitCount(vv);
    let mut x: c_ulong = 0;
    let mut over = false;
    while {
        i -= 1;
        i >= 0
    } {
        let prev = x;
        x = (x << ALIFLONG_SHIFT) | alifRustC_objects_longDigit(vv, i) as c_ulong;
        if (x >> ALIFLONG_SHIFT) != prev {
            over = true;
            break;
        }
    }
    if !over {
        if x <= SIZET_MAX as c_ulong {
            return (x as AlifSizeT) * (sign as AlifSizeT);
        } else if sign < 0 && x as u64 == ABS_SIZET_MIN {
            return AlifSizeT::MIN;
        }
    }
    alifRustC_objects_errSetString(
        alifRustC_objects_overflowError(),
        SIZE_T_OVERFLOW_MSG.as_ptr() as *const core::ffi::c_char,
    );
    -1
}

/// `_alifLong_asUnsignedLongMask`: no overflow test at all, the value is truncated to the
/// machine word on purpose, which is what a mask is for.
unsafe fn unsignedLongMask(vv: *mut c_void) -> c_ulong {
    if vv.is_null() || alifRustC_objects_isLong(vv) == 0 {
        return c_ulong::MAX;
    }
    if alifRustC_objects_longIsCompact(vv) != 0 {
        return alifRustC_objects_longCompactValue(vv) as c_ulong;
    }
    let sign = alifRustC_objects_longNonCompactSign(vv);
    let mut i = alifRustC_objects_longDigitCount(vv);
    let mut x: c_ulong = 0;
    while {
        i -= 1;
        i >= 0
    } {
        x = (x << ALIFLONG_SHIFT) | alifRustC_objects_longDigit(vv, i) as c_ulong;
    }
    x.wrapping_mul(sign as c_ulong)
}

/// The C++ `_alifLong_asUnsignedLongMask` entry point: the same mask, reachable by name
/// because `AlifLongObject` callers inside `LongObject.cpp` call it directly.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_unsignedLongMaskOf(vv: *mut c_void) -> c_ulong {
    unsignedLongMask(vv)
}

/// `alifLong_asUnsignedLongMask`: a non-long is converted through `_alifNumber_index` first,
/// and that temporary is closed here.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asUnsignedLongMask(op: *mut c_void) -> c_ulong {
    if op.is_null() {
        return c_ulong::MAX;
    }
    if alifRustC_objects_isLong(op) != 0 {
        return unsignedLongMask(op);
    }
    let lo = alifRustC_objects_numberIndex(op);
    if lo.is_null() {
        return c_ulong::MAX;
    }
    let val = unsignedLongMask(lo);
    alifRustC_objects_decref(lo);
    val
}

/// `_alifLong_numBits`: the digit count times the shift, plus the bit length of the top
/// digit. No allocation, and the shift is the checked constant.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_numBits(vv: *mut c_void) -> i64 {
    let ndigits = alifRustC_objects_longDigitCount(vv);
    if ndigits > 0 {
        let msd = alifRustC_objects_longDigit(vv, ndigits - 1);
        (ndigits - 1) * ALIFLONG_SHIFT as i64 + alifRustC_objects_bitLength(msd as u64) as i64
    } else {
        0
    }
}

/// `alifLong_asUnsignedLong`. Two distinct refusals, and they are not interchangeable: a
/// negative value is a type-level mistake, a value too wide for the word is an overflow.
/// Both return `-1` as an unsigned word, which is what the C++ returns.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asUnsignedLong(vv: *mut c_void) -> c_ulong {
    if vv.is_null() {
        return c_ulong::MAX;
    }
    if alifRustC_objects_isLong(vv) == 0 {
        alifRustC_objects_errSetString(
            alifRustC_objects_typeError(),
            TYPE_ERROR_MSG.as_ptr() as *const core::ffi::c_char,
        );
        return c_ulong::MAX;
    }
    if alifRustC_objects_longIsNonNegativeCompact(vv) != 0 {
        return alifRustC_objects_longCompactValue(vv) as c_ulong;
    }
    if alifRustC_objects_longIsNegative(vv) != 0 {
        alifRustC_objects_errSetString(
            alifRustC_objects_overflowError(),
            NEGATIVE_MSG.as_ptr() as *const core::ffi::c_char,
        );
        return c_ulong::MAX;
    }

    let mut i = alifRustC_objects_longDigitCount(vv);
    let mut x: c_ulong = 0;
    while {
        i -= 1;
        i >= 0
    } {
        let prev = x;
        x = (x << ALIFLONG_SHIFT) | alifRustC_objects_longDigit(vv, i) as c_ulong;
        if (x >> ALIFLONG_SHIFT) != prev {
            alifRustC_objects_errSetString(
                alifRustC_objects_overflowError(),
                UNSIGNED_OVERFLOW_MSG.as_ptr() as *const core::ffi::c_char,
            );
            return c_ulong::MAX;
        }
    }
    x
}
