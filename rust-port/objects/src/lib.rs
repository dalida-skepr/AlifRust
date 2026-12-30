//! The object model, one type family at a time.
//!
//! Slice is the first: three functions, 201 lines of C++, and the ownership
//! asymmetry in `alifSlice_new` is the whole reason this file exists as more than
//! a translation. Read `benchmarks/eval/slice-ownership-audit.md` before changing
//! anything here - the comments marked "not redundant" are load-bearing.

use core::ffi::c_void;

type AlifIntT = i32;
type AlifSizeT = i64;

extern "C" {
    fn alifRustC_objects_none() -> *mut c_void;
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_buildSlice(
        start: *mut c_void,
        stop: *mut c_void,
        step: *mut c_void,
    ) -> *mut c_void;
    fn alifRustC_objects_sliceField(r: *mut c_void, which: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_sliceIndex(o: *mut c_void, out: *mut AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_setStepZeroError();
}

/// The C++ `ALIF_SIZET_MAX` / `ALIF_SIZET_MIN`: the widest `AlifSizeT`.
const SIZET_MAX: AlifSizeT = AlifSizeT::MAX;
const SIZET_MIN: AlifSizeT = AlifSizeT::MIN;

/// Build a slice from three borrowed-or-null arguments.
///
/// A null argument means `None`, and the substitution happens **before** the
/// reference is taken, so what gets a new reference is `None` and not null. Taking
/// the reference first and substituting afterwards would incref null.
///
/// The asymmetry between the fields is deliberate and is not a cleanup target:
/// `start` and `stop` are handed to the builder as new references and stolen by it
/// (it decrefs both if allocation fails), while `step` is passed borrowed and the
/// builder takes its own reference. Making the three uniform leaks one reference
/// per slice if you incref `step` here, and frees `start`/`stop` twice if you stop
/// incref'ing them.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_sliceNew(
    start: *mut c_void,
    stop: *mut c_void,
    step: *mut c_void,
) -> *mut c_void {
    let none = alifRustC_objects_none();
    let start = if start.is_null() { none } else { start };
    let stop = if stop.is_null() { none } else { stop };
    let step = if step.is_null() { none } else { step };
    alifRustC_objects_buildSlice(
        alifRustC_objects_newref(start),
        alifRustC_objects_newref(stop),
        step,
    )
}

/// Unpack a slice into three indices.
///
/// Returns 0 on success and -1 with an exception set on failure. This function
/// changes no reference count on any path, including the error paths.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_sliceUnpack(
    r: *mut c_void,
    start: *mut AlifSizeT,
    stop: *mut AlifSizeT,
    step: *mut AlifSizeT,
) -> AlifIntT {
    let none = alifRustC_objects_none();

    let rStep = alifRustC_objects_sliceField(r, 2);
    if rStep == none {
        *step = 1;
    } else {
        if alifRustC_objects_sliceIndex(rStep, step) == 0 {
            return -1;
        }
        if *step == 0 {
            alifRustC_objects_setStepZeroError();
            return -1;
        }
        // Not redundant: *step may be -SIZET_MAX-1 here, and a later `-step` in a
        // reversal would overflow. Clamping changes no semantics.
        if *step < -SIZET_MAX {
            *step = -SIZET_MAX;
        }
    }

    let rStart = alifRustC_objects_sliceField(r, 0);
    if rStart == none {
        // Not redundant: the default start depends on the sign of the step, so a
        // slice with no start runs backwards from the end.
        *start = if *step < 0 { SIZET_MAX } else { 0 };
    } else {
        if alifRustC_objects_sliceIndex(rStart, start) == 0 {
            return -1;
        }
    }

    let rStop = alifRustC_objects_sliceField(r, 1);
    if rStop == none {
        *stop = if *step < 0 { SIZET_MIN } else { SIZET_MAX };
    } else {
        if alifRustC_objects_sliceIndex(rStop, stop) == 0 {
            return -1;
        }
    }

    0
}

/// Clamp the indices to `0..length` and return the number of elements the slice
/// selects. Pure arithmetic: no references, no allocation, no error path.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_sliceAdjustIndices(
    length: AlifSizeT,
    start: *mut AlifSizeT,
    stop: *mut AlifSizeT,
    step: AlifSizeT,
) -> AlifSizeT {
    if *start < 0 {
        *start += length;
        if *start < 0 {
            *start = if step < 0 { -1 } else { 0 };
        }
    } else if *start >= length {
        *start = if step < 0 { length - 1 } else { length };
    }

    if *stop < 0 {
        *stop += length;
        if *stop < 0 {
            *stop = if step < 0 { -1 } else { 0 };
        }
    } else if *stop >= length {
        *stop = if step < 0 { length - 1 } else { length };
    }

    if step < 0 {
        if *stop < *start {
            return (*start - *stop - 1) / (-step) + 1;
        }
    } else if *start < *stop {
        return (*stop - *start - 1) / step + 1;
    }
    0
}

extern "C" {
    fn alifRustC_objects_dkMask(dk: *mut c_void) -> u64;
    fn alifRustC_objects_dkIndex(dk: *mut c_void, i: u64) -> AlifSizeT;
}

const DKIX_DUMMY: AlifSizeT = -2;

#[inline]
fn isUnusableSlot(ix: AlifSizeT) -> bool {
    ix >= 0 || ix == DKIX_DUMMY
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_findEmptySlot(dk: *mut c_void, hash: u64) -> u64 {
    let mask = alifRustC_objects_dkMask(dk);
    let mut i = hash & mask;
    let mut ix = alifRustC_objects_dkIndex(dk, i);
    let mut perturb = hash;
    while isUnusableSlot(ix) {
        perturb >>= 5;
        i = (i.wrapping_mul(5).wrapping_add(perturb).wrapping_add(1)) & mask;
        ix = alifRustC_objects_dkIndex(dk, i);
    }
    i
}
