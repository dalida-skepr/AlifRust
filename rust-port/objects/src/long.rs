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
const ALIFLONG_SHIFT: u32 = 30;
/// `ALIF_ABS_LONG_MIN`, i.e. `0 - (unsigned long)LONG_MIN`.
const ABS_LONG_MIN: c_ulong = 1u64 << 63;

extern "C" {
    fn alifRustC_objects_isLong(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_numberIndex(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_longIsCompact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longCompactValue(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_longDigitCount(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_longNonCompactSign(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longDigit(o: *mut c_void, i: AlifSizeT) -> u32;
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
