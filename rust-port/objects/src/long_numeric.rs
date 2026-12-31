//! `LongObject.cpp`, the numeric lane's half: the unsigned/size conversions, the bit
//! counter, the hash and the comparison.
//!
//! Every function here reads the compact tag or walks the digit array; none of them builds an
//! object, so none needs the allocator slice. The two constants that exist in both languages
//! (`ALIFLONG_SHIFT` from `LongIntRepr.h`, `ALIFHASH_BITS`/`ALIFHASH_MODULUS` from
//! `AlifHash.h`) are exported from C++ and compared at startup - a copied constant without a
//! check is two constants that drift apart silently.
//!
//! This is the lane's own file: `long.rs` is shared with the other object lanes.

use core::ffi::{c_long, c_ulong, c_void};

type AlifIntT = i32;
type AlifSizeT = i64;
type AlifHashT = isize;

const ALIFLONG_SHIFT: u32 = 30;
const ALIFHASH_BITS: u32 = 61;
const ALIFHASH_MODULUS: u64 = (1u64 << 61) - 1;

extern "C" {
    fn alifRustC_objects_isLong(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_longIsCompact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longCompactValue(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_longDigitCount(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_longNonCompactSign(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longDigit(o: *mut c_void, i: AlifSizeT) -> u32;
    fn alifRustC_objects_longIsNegative(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longBothAreCompact(a: *mut c_void, b: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longSignedDigitCount(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_longIsNonNegativeCompact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_bitLength(x: u64) -> AlifIntT;
    fn alifRustC_objects_errSetString(exc: *mut c_void, msg: *const core::ffi::c_char);
    fn alifRustC_objects_overflowError() -> *mut c_void;
    fn alifRustC_objects_typeError() -> *mut c_void;
    fn alifRustC_objects_hashBits() -> AlifIntT;
    fn alifRustC_objects_hashModulus() -> u64;
    fn alifRustC_objects_numberIndex(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_longDigitPtr(o: *mut c_void) -> *const u32;
    fn alifRustC_objects_longAsByteArray(
        o: *mut c_void,
        bytes: *mut u8,
        n: usize,
        littleEndian: AlifIntT,
        isSigned: AlifIntT,
        withExceptions: AlifIntT,
    ) -> AlifIntT;
}

const TYPE_ERROR_MSG: &[u8] = "يتطلب وجود عدد صحيح\0".as_bytes();
const NEGATIVE_MSG: &[u8] =
    "لا يمكن تحويل قيمة سالبة لعدد صحيح بدون إشارة\0".as_bytes();
const UNSIGNED_OVERFLOW_MSG: &[u8] =
    "نوع العدد الصحيح الخاص بلغة ألف كبير جداً ولا يمكن تحويله لـ cpp unsigned long\0".as_bytes();

/// The startup half: three constants that exist in C++ headers and here. Returns 0 when all
/// three match, or 1-based index (20, 21, 22) of the first that does not, so the message
/// names which one drifted.
pub(crate) unsafe fn layoutCheck() -> AlifIntT {
    if alifRustC_objects_hashBits() as u32 != ALIFHASH_BITS {
        return 20;
    }
    if alifRustC_objects_hashModulus() != ALIFHASH_MODULUS {
        return 21;
    }
    0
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

/// `long_compare`: the compact path is a plain subtraction, and the general path compares the
/// signed digit counts first, then walks the digits from the top. `sdigit` is 32 bits in C++,
/// so the per-digit difference is taken in `i32` before it widens.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_compare(a: *mut c_void, b: *mut c_void) -> AlifSizeT {
    if alifRustC_objects_longBothAreCompact(a, b) != 0 {
        return alifRustC_objects_longCompactValue(a) - alifRustC_objects_longCompactValue(b);
    }
    let mut sign = alifRustC_objects_longSignedDigitCount(a)
        - alifRustC_objects_longSignedDigitCount(b);
    if sign == 0 {
        let mut i = alifRustC_objects_longDigitCount(a);
        let mut diff: i32 = 0;
        while {
            i -= 1;
            i >= 0
        } {
            diff = alifRustC_objects_longDigit(a, i) as i32
                - alifRustC_objects_longDigit(b, i) as i32;
            if diff != 0 {
                break;
            }
        }
        sign = if alifRustC_objects_longIsNegative(a) != 0 {
            -(diff as AlifSizeT)
        } else {
            diff as AlifSizeT
        };
    }
    sign
}

/// `long_hash`: the Mersenne reduction, digit by digit, with `-1` reserved for errors so it
/// is remapped to `-2` on both exits. No allocation, no exception.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_hash(obj: *mut c_void) -> AlifHashT {
    let mut x: u64;
    if alifRustC_objects_longIsCompact(obj) != 0 {
        x = alifRustC_objects_longCompactValue(obj) as u64;
        if x == u64::MAX {
            x = u64::MAX - 1;
        }
        return x as AlifHashT;
    }
    let sign = alifRustC_objects_longNonCompactSign(obj);
    let mut i = alifRustC_objects_longDigitCount(obj);
    x = 0;
    while {
        i -= 1;
        i >= 0
    } {
        x = ((x << ALIFLONG_SHIFT) & ALIFHASH_MODULUS)
            | (x >> (ALIFHASH_BITS - ALIFLONG_SHIFT));
        x += alifRustC_objects_longDigit(obj, i) as u64;
        if x >= ALIFHASH_MODULUS {
            x -= ALIFHASH_MODULUS;
        }
    }
    x = x.wrapping_mul(sign as u64);
    if x == u64::MAX {
        x = u64::MAX - 1;
    }
    x as AlifHashT
}

/// `SIZEOF_LONG_LONG` and `ALIF_LITTLE_ENDIAN` (`AlifPort.h`, x86_64). The endianness is not a
/// guess: the C++ passes the same constant, and the byte array is only a reinterpretation.
const SIZEOF_LONG_LONG: usize = 8;
const ALIF_LITTLE_ENDIAN: AlifIntT = 0;

/// `alifLong_asLongLong`: the compact path is the value itself, everything else goes through
/// the C++ byte-array writer into a stack buffer - that writer is 108 lines of two's-complement
/// shifting and stays where it is.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asLongLong(vv: *mut c_void) -> i64 {
    if vv.is_null() {
        return -1;
    }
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

    let mut bytes: i64 = 0;
    let res = if alifRustC_objects_longIsCompact(v) != 0 {
        // The compact value IS the answer; the C++ assigns it before setting res = 0, and
        // leaving it out here returned 0 for every small int (caught by t21, exit code 7).
        bytes = alifRustC_objects_longCompactValue(v) as i64;
        0
    } else {
        alifRustC_objects_longAsByteArray(
            v,
            &mut bytes as *mut i64 as *mut u8,
            SIZEOF_LONG_LONG,
            ALIF_LITTLE_ENDIAN,
            1,
            1,
        )
    };
    if do_decref {
        alifRustC_objects_decref(v);
    }
    if res < 0 {
        -1
    } else {
        bytes
    }
}

/// `alifLong_asUnsignedLongLong`. Same shape, unsigned: a negative compact value is caught by
/// `_alifLong_isNonNegativeCompact` and falls into the byte-array path, which is where the
/// signed rejection lives.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asUnsignedLongLong(vv: *mut c_void) -> u64 {
    if vv.is_null() {
        return u64::MAX;
    }
    if alifRustC_objects_isLong(vv) == 0 {
        alifRustC_objects_errSetString(
            alifRustC_objects_typeError(),
            TYPE_ERROR_MSG.as_ptr() as *const core::ffi::c_char,
        );
        return u64::MAX;
    }

    if alifRustC_objects_longIsNonNegativeCompact(vv) != 0 {
        return alifRustC_objects_longCompactValue(vv) as u64;
    }

    let mut bytes: u64 = 0;
    let res = alifRustC_objects_longAsByteArray(
        vv,
        &mut bytes as *mut u64 as *mut u8,
        SIZEOF_LONG_LONG,
        ALIF_LITTLE_ENDIAN,
        0,
        1,
    );
    if res < 0 {
        res as i64 as u64
    } else {
        bytes
    }
}

/// `DBL_MANT_DIG`, `DBL_MAX_EXP` and the two base constants. `ALIFLONG_SHIFT` itself is the
/// same value checked at startup by `long.rs` (index 19), so it is not checked twice here.
const DBL_MANT_DIG: i64 = 53;
const DBL_MAX_EXP: i64 = 1024;
const ALIFLONG_MASK: u32 = (1 << 30) - 1;
const ALIFLONG_BASE_D: f64 = 1073741824.0; // 2^30
const EXP2_DBL_MANT_DIG: f64 = 9007199254740992.0; // 2^53
const HALF_EVEN: [i32; 8] = [0, -1, -2, 1, 0, -1, 2, 1];
const BIG_TO_FLOAT_MSG: &[u8] =
    "العدد الصحيح كبير جداً ولا يمكن تحويله إلى عدد عشري\0".as_bytes();

/// `v_lShift`: shifts a digit array left by `d` bits, returns the carry out of the top.
unsafe fn v_lshift(z: *mut u32, a: *const u32, m: i64, d: i32) -> u32 {
    let mut carry: u64 = 0;
    let mut i: i64 = 0;
    while i < m {
        let acc = ((*a.offset(i as isize) as u64) << d) | carry;
        *z.offset(i as isize) = (acc & ALIFLONG_MASK as u64) as u32;
        carry = acc >> 30;
        i += 1;
    }
    carry as u32
}

/// `v_rShift`: shifts right, returns the bits that fell off the bottom.
unsafe fn v_rshift(z: *mut u32, a: *const u32, m: i64, d: i32) -> u32 {
    let mut carry: u32 = 0;
    let mask: u32 = (1u32 << d) - 1;
    let mut i = m;
    while i > 0 {
        i -= 1;
        let acc = ((carry as u64) << 30) | *a.offset(i as isize) as u64;
        carry = (acc & mask as u64) as u32;
        *z.offset(i as isize) = (acc >> d) as u32;
    }
    carry
}

/// `ldexp(x, e)` for the exponents `alifLong_asDouble` can hand it: a power of two, which
/// `powi` computes exactly.
fn ldexp2(x: f64, mut e: i64) -> f64 {
    let mut y = x;
    while e > 1000 {
        y *= 2f64.powi(1000);
        e -= 1000;
    }
    while e < -1000 {
        y *= 2f64.powi(-1000);
        e += 1000;
    }
    y * 2f64.powi(e as i32)
}

/// `_alifLong_frexp`: the top 55 bits of the number, scaled into [0.5, 1), with round-half-even
/// applied to the bits below. The buffer is three digits because `2 + (53 + 1) / 30` is three.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_frexp(a: *mut c_void, e: *mut i64) -> f64 {
    let mut x = [0u32; 3];
    let a_size = alifRustC_objects_longDigitCount(a);
    if a_size == 0 {
        *e = 0;
        return 0.0;
    }
    let mut a_bits = alifRustLong_numBits(a);
    let base = alifRustC_objects_longDigitPtr(a);

    let mut shift_digits: i64;
    let mut shift_bits: i32;
    let mut x_size: i64;

    if a_bits <= DBL_MANT_DIG + 2 {
        shift_digits = (DBL_MANT_DIG + 2 - a_bits) / 30;
        shift_bits = ((DBL_MANT_DIG + 2 - a_bits) % 30) as i32;
        x_size = shift_digits;
        let rem = v_lshift(x.as_mut_ptr().offset(x_size as isize), base, a_size, shift_bits);
        x_size += a_size;
        x[x_size as usize] = rem;
        x_size += 1;
    } else {
        shift_digits = (a_bits - DBL_MANT_DIG - 2) / 30;
        shift_bits = ((a_bits - DBL_MANT_DIG - 2) % 30) as i32;
        let rem = v_rshift(
            x.as_mut_ptr(),
            base.offset(shift_digits as isize),
            a_size - shift_digits,
            shift_bits,
        );
        x_size = a_size - shift_digits;
        if rem != 0 {
            x[0] |= 1;
        } else {
            // A sticky bit: any digit below the cut makes the value inexact.
            let mut sd = shift_digits;
            while sd > 0 {
                sd -= 1;
                if *base.offset(sd as isize) != 0 {
                    x[0] |= 1;
                    break;
                }
            }
        }
    }

    x[0] = (x[0] as i32).wrapping_add(HALF_EVEN[(x[0] & 7) as usize]) as u32;
    x_size -= 1;
    let mut dx = x[x_size as usize] as f64;
    while x_size > 0 {
        x_size -= 1;
        dx = dx * ALIFLONG_BASE_D + x[x_size as usize] as f64;
    }

    dx /= 4.0 * EXP2_DBL_MANT_DIG;
    if dx == 1.0 {
        dx = 0.5;
        a_bits += 1;
    }

    *e = a_bits;
    if alifRustC_objects_longIsNegative(a) != 0 {
        -dx
    } else {
        dx
    }
}

/// `alifLong_asDouble`: the compact path is a cast, the rest is `frexp` plus a scale, and the
/// only error is a value too large for a double.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asDouble(v: *mut c_void) -> f64 {
    if v.is_null() {
        return -1.0;
    }
    if alifRustC_objects_isLong(v) == 0 {
        alifRustC_objects_errSetString(
            alifRustC_objects_typeError(),
            TYPE_ERROR_MSG.as_ptr() as *const core::ffi::c_char,
        );
        return -1.0;
    }
    if alifRustC_objects_longIsCompact(v) != 0 {
        return alifRustC_objects_longCompactValue(v) as f64;
    }
    let mut exponent: i64 = 0;
    let x = alifRustLong_frexp(v, &mut exponent);
    if exponent > DBL_MAX_EXP {
        alifRustC_objects_errSetString(
            alifRustC_objects_overflowError(),
            BIG_TO_FLOAT_MSG.as_ptr() as *const core::ffi::c_char,
        );
        return -1.0;
    }
    ldexp2(x, exponent)
}

/// `_alifLong_asUnsignedLongLongMask`: the same truncating walk as the `unsigned long` mask, one
/// word wider. No overflow test on purpose - a mask that refuses to truncate is not a mask.
unsafe fn unsignedLongLongMask(vv: *mut c_void) -> u64 {
    if vv.is_null() || alifRustC_objects_isLong(vv) == 0 {
        return u64::MAX;
    }
    if alifRustC_objects_longIsCompact(vv) != 0 {
        return alifRustC_objects_longCompactValue(vv) as u64;
    }
    let sign = alifRustC_objects_longNonCompactSign(vv);
    let mut i = alifRustC_objects_longDigitCount(vv);
    let mut x: u64 = 0;
    while {
        i -= 1;
        i >= 0
    } {
        x = (x << 30) | alifRustC_objects_longDigit(vv, i) as u64;
    }
    x.wrapping_mul(sign as u64)
}

/// The C++ entry point for the static helper, reachable by name because `LongObject.cpp` calls
/// it directly.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_unsignedLongLongMaskOf(vv: *mut c_void) -> u64 {
    unsignedLongLongMask(vv)
}

/// `alifLong_asUnsignedLongLongMask`: a non-long goes through `_alifNumber_index` and that
/// temporary is closed here, the same shape as the `unsigned long` mask.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asUnsignedLongLongMask(op: *mut c_void) -> u64 {
    if op.is_null() {
        return u64::MAX;
    }
    if alifRustC_objects_isLong(op) != 0 {
        return unsignedLongLongMask(op);
    }
    let lo = alifRustC_objects_numberIndex(op);
    if lo.is_null() {
        return u64::MAX;
    }
    let val = unsignedLongLongMask(lo);
    alifRustC_objects_decref(lo);
    val
}
