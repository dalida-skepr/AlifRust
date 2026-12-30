//! `RangeObject.cpp`: the length arithmetic, the half of the file that allocates nothing.
//!
//! `مدى(...)` builds a range object and the length it computes decides how many times the
//! loop body runs, so this is the one part of the file every `لكل` loop crosses. Both
//! functions here are integer arithmetic plus one bridge to the C++ long conversion, which
//! is why they move before the rest of the family: no allocation, no allocator slice.
//!
//! What stays in C++ and why: `make_rangeObject`, `range_fromArray`, `range_iter`,
//! `range_reverse`, `fast_rangeIter`, `rangeIter_next`, `longRangeIter_next`,
//! `validate_step` and `compute_rangeLength` all build objects (`alifObject_new`,
//! `alifLong_fromLong`, `alifNumber_*`), and the type objects are data, not functions.

use core::ffi::{c_long, c_ulong, c_void};

type AlifIntT = i32;

extern "C" {
    fn alifRustC_objects_longAsLongAndOverflow(o: *mut c_void, overflow: *mut AlifIntT) -> c_long;
    fn alifRustC_objects_errOccurred() -> AlifIntT;
}

/// `get_lenOfRange`. The C++ is unsigned throughout and the unsigned wrap is the
/// behaviour, not an accident: `_hi - 1UL - _lo` on signed values would overflow.
#[no_mangle]
pub extern "C" fn alifRustRange_lenOfRange(lo: c_long, hi: c_long, step: c_long) -> c_ulong {
    if step > 0 && lo < hi {
        1u64.wrapping_add(
            (hi as u64).wrapping_sub(1).wrapping_sub(lo as u64) / (step as u64),
        ) as c_ulong
    } else if step < 0 && lo > hi {
        1u64.wrapping_add(
            (lo as u64).wrapping_sub(1).wrapping_sub(hi as u64) / 0u64.wrapping_sub(step as u64),
        ) as c_ulong
    } else {
        0
    }
}

/// `compute_rangeLengthLong`. Three sentinels, and they are not interchangeable:
/// `-1` means an error is already set and the caller must propagate it, `-2` means the
/// values do not fit in a long and the caller must fall back to the object path.
#[no_mangle]
pub unsafe extern "C" fn alifRustRange_computeLengthLong(
    start: *mut c_void,
    stop: *mut c_void,
    step: *mut c_void,
) -> c_long {
    let mut overflow: AlifIntT = 0;

    let long_start = alifRustC_objects_longAsLongAndOverflow(start, &mut overflow);
    if overflow != 0 {
        return -2;
    }
    if long_start == -1 && alifRustC_objects_errOccurred() != 0 {
        return -1;
    }

    let long_stop = alifRustC_objects_longAsLongAndOverflow(stop, &mut overflow);
    if overflow != 0 {
        return -2;
    }
    if long_stop == -1 && alifRustC_objects_errOccurred() != 0 {
        return -1;
    }

    let long_step = alifRustC_objects_longAsLongAndOverflow(step, &mut overflow);
    if overflow != 0 {
        return -2;
    }
    if long_step == -1 && alifRustC_objects_errOccurred() != 0 {
        return -1;
    }

    let ulen = alifRustRange_lenOfRange(long_start, long_stop, long_step);
    if ulen > c_long::MAX as c_ulong {
        -2
    } else {
        ulen as c_long
    }
}
