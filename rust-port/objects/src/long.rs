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
const ABS_SIZET_MIN: u64 = 1u64 << 63;
const SIZET_MAX: AlifSizeT = AlifSizeT::MAX;
/// `ALIF_ABS_LONG_MIN`, i.e. `0 - (unsigned long)LONG_MIN`. `long` is 64 bits on LP64 and
/// 32 on MSVC, so the constant is built from `c_ulong::BITS`; `1u64 << 63` is a `u64` and
/// does not compile where `c_ulong` is 32 bits.
const ABS_LONG_MIN: c_ulong = 1 << (c_ulong::BITS - 1);

extern "C" {
    fn alifRustC_objects_longBothAreCompact(a: *mut c_void, b: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longSignedDigitCount(o: *mut c_void) -> AlifSizeT;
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
        && alifRustC_objects_bufferViewSize() <= BUF_VIEW_SLOT as u64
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
    let mut x: u64 = 0;
    let mut over = false;
    while {
        i -= 1;
        i >= 0
    } {
        let prev = x;
        x = (x << ALIFLONG_SHIFT) | alifRustC_objects_longDigit(vv, i) as u64;
        if (x >> ALIFLONG_SHIFT) != prev {
            over = true;
            break;
        }
    }
    if !over {
        if x <= SIZET_MAX as u64 {
            return (x as AlifSizeT) * (sign as AlifSizeT);
        // `x` is `c_ulong`: 32 bits on MSVC, 64 on LP64. `ABS_SIZET_MIN` is `u64`
        // everywhere (`ALIF_SIZET_MIN` is `i64` on both), so the comparison widens the
        // accumulator instead of the constant - a bare `c_ulong`/`u64` comparison does
        // not compile on MSVC at all.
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

/// `alifLong_asLong`: the `long` conversion, with the overflow turned into the error the
/// C++ raises. The message is the C++ one, byte for byte: the traceback prints it.
const AS_LONG_OVERFLOW: &[u8] = "نوع العدد الصحيح الخاص بلغة ألف كبير جداً ولا يمكن تحويله لـ cpp long\0".as_bytes();
const AS_INT_OVERFLOW: &[u8] = "نوع العدد الصحيح الخاص بلغة ألف كبير جداً ولا يمكن تحويله لـ cpp int\0".as_bytes();

#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asLong(obj: *mut c_void) -> c_long {
    let mut overflow: AlifIntT = 0;
    let result = alifRustLong_asLongAndOverflow(obj, &mut overflow);
    if overflow != 0 {
        alifRustC_objects_errSetString(
            alifRustC_objects_overflowError(),
            AS_LONG_OVERFLOW.as_ptr() as *const core::ffi::c_char,
        );
    }
    result
}

/// `alifLong_asInt`: the same conversion, narrowed to `AlifIntT`; a value outside `int`
/// raises too, and then the answer is -1.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_asInt(obj: *mut c_void) -> AlifIntT {
    let mut overflow: AlifIntT = 0;
    let result = alifRustLong_asLongAndOverflow(obj, &mut overflow);
    if overflow != 0 || result > i32::MAX as c_long || result < i32::MIN as c_long {
        alifRustC_objects_errSetString(
            alifRustC_objects_overflowError(),
            AS_INT_OVERFLOW.as_ptr() as *const core::ffi::c_char,
        );
        return -1;
    }
    result as AlifIntT
}

/// `_alifLong_sign`: -1, 0 or +1. Zero is its own sign, and the one caller that
/// depends on that is `float_richcompare`: it compares `vsign` with the integer's sign
/// and, when they differ, substitutes the signs for the values. A zero reported as +1
/// therefore compared every float against 1.0 instead of 0.0 - `0.0 == 0` was False and
/// `0.0 < 0` was True, in both directions and through `في` and set hashing.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_sign(vv: *mut c_void) -> AlifIntT {
    if alifRustC_objects_longIsCompact(vv) != 0 {
        if alifRustC_objects_longCompactValue(vv) == 0 {
            return 0;
        }
        return if alifRustC_objects_longIsNegative(vv) != 0 { -1 } else { 1 };
    }
    alifRustC_objects_longNonCompactSign(vv)
}

/// `alifLong_asLong`: the `long` conversion, with the overflow turned into the error the
/// C++ raises. The message is the C++ one, byte for byte: the traceback prints it.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_countArabicDigits(
    a: *mut c_void,
    size_a: AlifSizeT,
    ndigits: AlifSizeT,
) -> AlifSizeT {
    let shift = alifRustC_objects_longShift();
    let mut count: AlifSizeT = 0;
    let mut internal_index: AlifSizeT = 0;
    let mut offset: AlifIntT = 0;
    let mut i: AlifSizeT = 0;
    while i < ndigits {
        let digit_val: u32;
        if offset <= shift - 4 {
            digit_val = (alifRustC_objects_longDigit(a, internal_index) >> offset) & 0xF;
        } else {
            let low = alifRustC_objects_longDigit(a, internal_index) >> offset;
            let high = if internal_index + 1 < size_a {
                alifRustC_objects_longDigit(a, internal_index + 1)
            } else {
                0
            };
            digit_val = (low | (high << (shift - offset))) & 0xF;
        }
        if digit_val >= 10 {
            count += 1;
        }
        offset += 4;
        if offset >= shift {
            offset -= shift;
            internal_index += 1;
        }
        i += 1;
    }
    count
}

const ALIFLONG_MASK: u32 = (1u32 << ALIFLONG_SHIFT) - 1;

/// `v_iadd`: add `n` digits of `y` into `x` in place and return the carry out.
/// Both arrays are the caller's; nothing here allocates.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_vIadd(
    x: *mut u32,
    m: AlifSizeT,
    y: *const u32,
    n: AlifSizeT,
) -> u32 {
    let mut carry: u32 = 0;
    let mut i: AlifSizeT = 0;
    while i < n {
        carry = carry.wrapping_add(*x.offset(i as isize)).wrapping_add(*y.offset(i as isize));
        *x.offset(i as isize) = carry & ALIFLONG_MASK;
        carry >>= ALIFLONG_SHIFT;
        i += 1;
    }
    while carry != 0 && i < m {
        carry = carry.wrapping_add(*x.offset(i as isize));
        *x.offset(i as isize) = carry & ALIFLONG_MASK;
        carry >>= ALIFLONG_SHIFT;
        i += 1;
    }
    carry
}

/// `v_isub`: subtract `n` digits of `y` from `x` in place and return the borrow out,
/// kept to one sign bit exactly as the C++ does.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_vIsub(
    x: *mut u32,
    m: AlifSizeT,
    y: *const u32,
    n: AlifSizeT,
) -> u32 {
    let mut borrow: u32 = 0;
    let mut i: AlifSizeT = 0;
    while i < n {
        borrow = (*x.offset(i as isize)).wrapping_sub(*y.offset(i as isize)).wrapping_sub(borrow);
        *x.offset(i as isize) = borrow & ALIFLONG_MASK;
        borrow >>= ALIFLONG_SHIFT;
        borrow &= 1;
        i += 1;
    }
    while borrow != 0 && i < m {
        borrow = (*x.offset(i as isize)).wrapping_sub(borrow);
        *x.offset(i as isize) = borrow & ALIFLONG_MASK;
        borrow >>= ALIFLONG_SHIFT;
        borrow &= 1;
        i += 1;
    }
    borrow
}

/// `AlifBuffer` على المكدس: ٨٨ بايت في هذا البناء (أحد عشر حقلًا، آخرها `internal`)،
/// والحجم الحقيقي يُقارن بهذا الرقم عند الإقلاع في `layoutCheck`، فحقل جديد يُضاف إلى
/// البنية يُفشل الإقلاع بدل أن يكتب على المكدس.
const BUF_VIEW_SLOT: usize = 128;

#[repr(C, align(8))]
struct BufView([u8; BUF_VIEW_SLOT]);

extern "C" {
    fn alifRustC_objects_longCheckKind(o: *mut c_void, kind: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_longCopy(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_numberHasIntSlot(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_numberIntSlot(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_numberHasIndexSlot(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_numUStrCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_numBytesCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_numByteArrayCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_numBytesData(o: *mut c_void) -> *const u8;
    fn alifRustC_objects_numBytesSize(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_numByteArrayData(o: *mut c_void) -> *const u8;
    fn alifRustC_objects_numByteArraySize(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_longFromUStr(o: *mut c_void, base: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_longFromBytesRaw(s: *const u8, n: AlifSizeT, base: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_getBufferSimple(o: *mut c_void, view: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_bufferReleaseView(view: *mut c_void);
    fn alifRustC_objects_bufferViewSize() -> u64;
    fn alifRustC_objects_bufferViewBuf(view: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_bufferViewLen(view: *mut c_void) -> AlifSizeT;
}

/// `alifNumber_long` — `صحيح(س)`. الترتيب هو الترتيب: العدد الصحيح التام يُعاد كما هو،
/// ثم سلوت `int_`، ثم سلوت `__مؤشر__`، ثم نص، ثم ثمانيات، ثم مصفوفة ثمانيات، ثم بروتوكول
/// المخزن، وإلا فارغ.
///
/// فرع `int_` ينسخ النوع الفرعي إلى عدد صحيح تام (`_alifLong_copy`) بعد التحقق من النوع،
/// وفرع `__مؤشر__` يعيد ما يعيده `alifNumber_index` بلا نسخة إضافية: الفرق بينهما في ++C
/// مقصود، و`alifNumber_index` ينسخ بنفسه حين يلزم.
///
/// هذا الباب لا يصنع رسالة خطأ: رسالة `صحيح("zz", 16)` تأتي من `alifLong_fromUStrObject`،
/// ورسالة `صحيح(عدم)` من `alifObject_getBuffer`، والباب يمرّرها كما هي. تعليقُ الرسالة في
/// مسار «نوع غلط» في ++C محفوظ كما هو: الرجوع فارغًا بلا استثناء، لا رسالة جديدة.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_numberLong(o: *mut c_void) -> *mut c_void {
    if o.is_null() {
        return core::ptr::null_mut();
    }

    if alifRustC_objects_longCheckKind(o, 1) != 0 {
        return alifRustC_objects_newref(o);
    }

    if alifRustC_objects_numberHasIntSlot(o) != 0 {
        let result = alifRustC_objects_numberIntSlot(o);
        if result.is_null() || alifRustC_objects_longCheckKind(result, 1) != 0 {
            return result;
        }
        if alifRustC_objects_longCheckKind(result, 0) == 0 {
            alifRustC_objects_decref(result);
            return core::ptr::null_mut();
        }
        let copy = alifRustC_objects_longCopy(result);
        alifRustC_objects_decref(result);
        return copy;
    }

    if alifRustC_objects_numberHasIndexSlot(o) != 0 {
        return alifRustC_objects_numberIndex(o);
    }

    if alifRustC_objects_numUStrCheck(o) != 0 {
        return alifRustC_objects_longFromUStr(o, 10);
    }

    if alifRustC_objects_numBytesCheck(o) != 0 {
        return alifRustC_objects_longFromBytesRaw(
            alifRustC_objects_numBytesData(o),
            alifRustC_objects_numBytesSize(o),
            10,
        );
    }

    if alifRustC_objects_numByteArrayCheck(o) != 0 {
        return alifRustC_objects_longFromBytesRaw(
            alifRustC_objects_numByteArrayData(o),
            alifRustC_objects_numByteArraySize(o),
            10,
        );
    }

    let mut view = BufView([0u8; BUF_VIEW_SLOT]);
    let view_ptr = view.0.as_mut_ptr() as *mut c_void;
    if alifRustC_objects_getBufferSimple(o, view_ptr) == 0 {
        let bytes = crate::alifRustObjects_bytesFromStringAndSize(
            alifRustC_objects_bufferViewBuf(view_ptr) as *const u8,
            alifRustC_objects_bufferViewLen(view_ptr),
        );
        if bytes.is_null() {
            alifRustC_objects_bufferReleaseView(view_ptr);
            return core::ptr::null_mut();
        }
        let result = alifRustC_objects_longFromBytesRaw(
            alifRustC_objects_numBytesData(bytes),
            alifRustC_objects_numBytesSize(bytes),
            10,
        );
        alifRustC_objects_decref(bytes);
        alifRustC_objects_bufferReleaseView(view_ptr);
        return result;
    }

    core::ptr::null_mut()
}

extern "C" {
    fn alifRustC_objects_longIsZero(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longFlipSign(o: *mut c_void);
    fn alifRustC_objects_longNormalize(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_maybeSmallLong(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_isSpace(ch: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_cStrLen(s: *const u8) -> u64;
    fn alifRustC_objects_uStrFromStringAndSize(s: *const u8, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_intFromStringErr(base: AlifIntT, s: *mut c_void);
}

/// بايتات البادئات العربية: `س` لستة عشر، `م` لثمانية، `ث` لاثنين.
const PREFIX_HEX: [u8; 2] = [0xD8, 0xB3];
const PREFIX_OCT: [u8; 2] = [0xD9, 0x85];
const PREFIX_BIN: [u8; 2] = [0xD8, 0xAB];

/// `alifLong_fromString` — تحليل نص إلى عدد صحيح: مسافات، ثم إشارة، ثم بادئة أساس إن
/// كان الأساس صفرًا، ثم الجسم في `alifRustLongArith_longFromStringBase`، ثم الإشارة
/// والتطبيع والتصغير.
///
/// كل قراءة هنا بايت بايت كما في ++C، بما فيها قراءات `str[1]`/`str[2]` بعد `0`: هي
/// قراءات على نفس المخزن المنتهي بصفر، والنقل يحفظها ولا «يصلحها» إلى فحص طول، لأن
/// تغييرها يغيّر أي نص يُقبل وأي نص يُرفض.
///
/// `errorIfNonZero` هو مسار «صفر بادئة قديمة»: `0` وحدها مقبولة، و`0123` مرفوضة برسالة
/// الأساس صفر. ورسالة الخطأ تُبنى بنفس صيغة ++C عبر جسر واحد.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_fromString(
    str_in: *const u8,
    pend: *mut *mut u8,
    base_in: AlifIntT,
) -> *mut c_void {
    let mut sign: AlifIntT = 1;
    let mut error_if_non_zero: AlifIntT = 0;
    let orig_str = str_in;
    let mut base = base_in;

    if (base != 0 && base < 2) || base > 36 {
        return core::ptr::null_mut();
    }

    let mut s = str_in;
    while *s != 0 && alifRustC_objects_isSpace(*s as AlifIntT) != 0 {
        s = s.add(1);
    }
    if *s == b'+' {
        s = s.add(1);
    } else if *s == b'-' {
        s = s.add(1);
        sign = -1;
    }

    if base == 0 {
        if *s != b'0' {
            base = 10;
        } else if (*s.add(1) == PREFIX_HEX[0] && *s.add(2) == PREFIX_HEX[1])
            || *s.add(1) == b'x'
            || *s.add(1) == b'X'
        {
            base = 16;
        } else if (*s.add(1) == PREFIX_OCT[0] && *s.add(2) == PREFIX_OCT[1])
            || *s.add(1) == b'o'
            || *s.add(1) == b'O'
        {
            base = 8;
        } else if (*s.add(1) == PREFIX_BIN[0] && *s.add(2) == PREFIX_BIN[1])
            || *s.add(1) == b'b'
            || *s.add(1) == b'B'
        {
            base = 2;
        } else {
            error_if_non_zero = 1;
            base = 10;
        }
    }

    if *s == b'0'
        && ((base == 16 && (*s.add(1) == b'x' || *s.add(1) == b'X'))
            || (base == 8 && (*s.add(1) == b'o' || *s.add(1) == b'O'))
            || (base == 2 && (*s.add(1) == b'b' || *s.add(1) == b'B')))
    {
        s = s.add(2);
        if *s == b'_' {
            s = s.add(1);
        }
    } else if *s == b'0'
        && ((base == 16 && *s.add(1) == PREFIX_HEX[0] && *s.add(2) == PREFIX_HEX[1])
            || (base == 8 && *s.add(1) == PREFIX_OCT[0] && *s.add(2) == PREFIX_OCT[1])
            || (base == 2 && *s.add(1) == PREFIX_BIN[0] && *s.add(2) == PREFIX_BIN[1]))
    {
        s = s.add(3);
        if *s == b'_' {
            s = s.add(1);
        }
    }

    let mut z_: *mut c_void = core::ptr::null_mut();
    let ret = crate::long_arith::alifRustLongArith_longFromStringBase(&mut s, base, &mut z_);
    if ret == -1 {
        return from_string_error(orig_str, pend, s, base, z_);
    }
    if z_.is_null() {
        return core::ptr::null_mut();
    }

    if error_if_non_zero != 0 {
        // الأساس يعود صفرًا، وإلا صارت رسالة الخطأ بلا معنى.
        base = 0;
        if alifRustC_objects_longIsZero(z_) == 0 {
            return from_string_error(orig_str, pend, s, base, z_);
        }
    }

    if sign < 0 {
        alifRustC_objects_longFlipSign(z_);
    }
    alifRustC_objects_longNormalize(z_);
    z_ = alifRustC_objects_maybeSmallLong(z_);

    if !pend.is_null() {
        *pend = s as *mut u8;
    }
    z_
}

/// مسار `onError` في ++C: نهاية النص، تحرير ما بُني، ثم رسالة الخطأ من أول ٢٠٠ بايت.
unsafe fn from_string_error(
    orig_str: *const u8,
    pend: *mut *mut u8,
    s: *const u8,
    base: AlifIntT,
    z_: *mut c_void,
) -> *mut c_void {
    if !pend.is_null() {
        *pend = s as *mut u8;
    }
    if !z_.is_null() {
        alifRustC_objects_decref(z_);
    }
    let len = alifRustC_objects_cStrLen(orig_str);
    let slen: AlifSizeT = if len < 200 { len as AlifSizeT } else { 200 };
    let str_obj = alifRustC_objects_uStrFromStringAndSize(orig_str, slen);
    if str_obj.is_null() {
        return core::ptr::null_mut();
    }
    alifRustC_objects_intFromStringErr(base, str_obj);
    alifRustC_objects_decref(str_obj);
    core::ptr::null_mut()
}

extern "C" {
    fn alifRustC_objects_longFromLong(v: c_long) -> *mut c_void;
    fn alifRustC_objects_longNew(size: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_longSetDigit(o: *mut c_void, i: AlifSizeT, v: u32);
    fn alifRustC_objects_frexp(x: f64, expo: *mut AlifIntT) -> f64;
    fn alifRustC_objects_ldexp(x: f64, e: AlifIntT) -> f64;
    fn alifRustC_objects_valueError() -> *mut c_void;
}

const FROM_DOUBLE_INF_MSG: &[u8] =
    "لا يمكن تحويل عدد عشري لا نهائي إلى عدد صحيح\0".as_bytes();
const FROM_DOUBLE_NAN_MSG: &[u8] =
    "لا يمكن تحويل عدد عشري (ليس عدد) لعدد صحيح\0".as_bytes();

/// `alifLong_fromDouble` — من عدد عشري إلى عدد صحيح: مسار سريع عبر `long` حين تقع القيمة
/// داخل مداه، ثم رفض اللانهاية و«ليس عددًا»، ثم استخراج الخانات من `frac`/`expo`.
///
/// الاستخراج هو نفسه: `frexp` يقسم القيمة إلى كسر وأُس، وعدد الخانات
/// `(expo - 1) / ALIFLONG_SHIFT + 1`، ثم حلقة تنازلية تكتب كل خانة وتنقل الفائض
/// بـ`ldexp`. لا تخصيص هنا إلا عبر `longNew`، والكتابة في الخانات عبر جسر واحد.
#[no_mangle]
pub unsafe extern "C" fn alifRustLong_fromDouble(d_val: f64) -> *mut c_void {
    let int_max = (c_long::MAX as u64 + 1) as f64;
    if -int_max < d_val && d_val < int_max {
        return alifRustC_objects_longFromLong(d_val as c_long);
    }

    let mut d = d_val;
    if d.is_infinite() {
        alifRustC_objects_errSetString(
            alifRustC_objects_overflowError(),
            FROM_DOUBLE_INF_MSG.as_ptr() as *const core::ffi::c_char,
        );
        return core::ptr::null_mut();
    }
    if d.is_nan() {
        alifRustC_objects_errSetString(
            alifRustC_objects_valueError(),
            FROM_DOUBLE_NAN_MSG.as_ptr() as *const core::ffi::c_char,
        );
        return core::ptr::null_mut();
    }

    let mut neg: AlifIntT = 0;
    if d < 0.0 {
        neg = 1;
        d = -d;
    }

    let mut expo: AlifIntT = 0;
    let mut frac = alifRustC_objects_frexp(d, &mut expo);
    let shift = ALIFLONG_SHIFT as AlifIntT;
    let ndig: AlifIntT = (expo - 1) / shift + 1;

    let v = alifRustC_objects_longNew(ndig as AlifSizeT);
    if v.is_null() {
        return core::ptr::null_mut();
    }

    frac = alifRustC_objects_ldexp(frac, (expo - 1) % shift + 1);
    let mut i = ndig;
    loop {
        i -= 1;
        if i < 0 {
            break;
        }
        let bits = frac as u32;
        alifRustC_objects_longSetDigit(v, i as AlifSizeT, bits);
        frac = frac - bits as f64;
        frac = alifRustC_objects_ldexp(frac, shift);
    }

    if neg != 0 {
        alifRustC_objects_longFlipSign(v);
    }
    v
}
