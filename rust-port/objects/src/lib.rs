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

// ---------------------------------------------------------------------------
// Tuple: construction, destruction, and the access slots.
//
// The C++ in TupleObject.cpp that used to hold this is now one line per function,
// forwarding here. Read `benchmarks/eval/tuple-ownership-audit.md` before changing
// anything below: the empty singleton comes back borrowed from four of these, and
// `tuple_alloc` hands out an untracked object with stale slots.
// ---------------------------------------------------------------------------

/// `ALIFTUPLE_MAXSAVESIZE`: the largest tuple the freelist keeps.
const TUPLE_MAXSAVESIZE: AlifSizeT = 20;

/// Opaque to Rust: only ever passed back to C++ as a pointer.
#[repr(C)]
pub struct AlifStackRef {
    _bits: usize,
}

extern "C" {
    fn alifRustC_objects_tupleAlloc(n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleEmpty() -> *mut c_void;
    fn alifRustC_objects_tupleNullSlots(t: *mut c_void, n: AlifSizeT);
    fn alifRustC_objects_tupleFillSlots(t: *mut c_void, src: *const *mut c_void, n: AlifSizeT);
    fn alifRustC_objects_tupleSlot(t: *mut c_void, i: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleSetSlot(t: *mut c_void, i: AlifSizeT, v: *mut c_void);
    fn alifRustC_objects_tupleItems(t: *mut c_void, low: AlifSizeT) -> *const *mut c_void;
    fn alifRustC_objects_tupleTrack(t: *mut c_void);
    fn alifRustC_objects_tupleUntrack(t: *mut c_void);
    fn alifRustC_objects_tupleSize(t: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_isExactTuple(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isExactTupleOrSub(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isEmptyTupleSingleton(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_tupleTrashBegin(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_tupleTrashEnd();
    fn alifRustC_objects_tupleFreeListPush(t: *mut c_void, index: AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_tupleFree(t: *mut c_void);
    fn alifRustC_objects_stackRefSteal(src: *const AlifStackRef, i: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_stackRefCloseAll(src: *const AlifStackRef, n: AlifSizeT);
    fn alifRustC_objects_xdecref(o: *mut c_void);
    fn alifRustC_objects_indexError();
}

/// The freelist pop and the GC allocation, minus the negative-size check, which
/// is this function's own. Returns an untracked tuple whose slots are whatever the
/// freelist left there: the caller must fill every slot before tracking.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleAlloc(n: AlifSizeT) -> *mut c_void {
    if n < 0 {
        return core::ptr::null_mut();
    }
    alifRustC_objects_tupleAlloc(n)
}

/// The empty singleton, **borrowed**. Never incref this on the way out; see the
/// audit's asymmetry 1.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleEmpty() -> *mut c_void {
    alifRustC_objects_tupleEmpty()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleNew(n: AlifSizeT) -> *mut c_void {
    if n == 0 {
        // Borrowed, deliberately: the C++ returned the singleton without a reference.
        return alifRustC_objects_tupleEmpty();
    }
    let t = alifRustObjects_tupleAlloc(n);
    if t.is_null() {
        return t;
    }
    alifRustC_objects_tupleNullSlots(t, n);
    // Fill, then track. Never the other way round.
    alifRustC_objects_tupleTrack(t);
    t
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tuplePack(
    n: AlifSizeT,
    items: *const *mut c_void,
) -> *mut c_void {
    if n == 0 {
        return alifRustC_objects_tupleEmpty();
    }
    let t = alifRustObjects_tupleAlloc(n);
    if t.is_null() {
        return t;
    }
    alifRustC_objects_tupleFillSlots(t, items, n);
    alifRustC_objects_tupleTrack(t);
    t
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleFromArray(
    src: *const *mut c_void,
    n: AlifSizeT,
) -> *mut c_void {
    if n == 0 {
        return alifRustC_objects_tupleEmpty();
    }
    let t = alifRustObjects_tupleAlloc(n);
    if t.is_null() {
        return t;
    }
    alifRustC_objects_tupleFillSlots(t, src, n);
    alifRustC_objects_tupleTrack(t);
    t
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleFromStackRefSteal(
    src: *const AlifStackRef,
    n: AlifSizeT,
) -> *mut c_void {
    if n == 0 {
        return alifRustC_objects_tupleEmpty();
    }
    let t = alifRustObjects_tupleAlloc(n);
    if t.is_null() {
        // Asymmetry 4: the inputs are closed on failure, not left open.
        alifRustC_objects_stackRefCloseAll(src, n);
        return t;
    }
    let mut i = 0;
    while i < n {
        let v = alifRustC_objects_stackRefSteal(src, i);
        alifRustC_objects_tupleSetSlot(t, i, v);
        i += 1;
    }
    alifRustC_objects_tupleTrack(t);
    t
}

/// The destructor slot. The trashcan frame stays in C++: it is a `do { ... } while`
/// block with a `break`, and splitting it is only sound because the bridge turns
/// that break into a return value.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleDealloc(t: *mut c_void) {
    let n = alifRustC_objects_tupleSize(t);
    if n == 0 && alifRustC_objects_isEmptyTupleSingleton(t) != 0 {
        return;
    }
    alifRustC_objects_tupleUntrack(t);
    if alifRustC_objects_tupleTrashBegin(t) == 0 {
        return;
    }
    let mut i = n;
    while i > 0 {
        i -= 1;
        alifRustC_objects_xdecref(alifRustC_objects_tupleSlot(t, i));
    }
    if alifRustObjects_tupleFreeListPush(t) == 0 {
        alifRustC_objects_tupleFree(t);
    }
    alifRustC_objects_tupleTrashEnd();
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleFreeListPush(t: *mut c_void) -> AlifIntT {
    if alifRustC_objects_isExactTuple(t) == 0 {
        return 0;
    }
    let index = alifRustC_objects_tupleSize(t) - 1;
    if index < TUPLE_MAXSAVESIZE {
        return alifRustC_objects_tupleFreeListPush(t, index);
    }
    0
}

/// The sequence `item` slot. No type check: the C++ cast and read the size, and
/// the slot is only ever reached for a tuple.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleItem(t: *mut c_void, i: AlifSizeT) -> *mut c_void {
    if i < 0 || i >= alifRustC_objects_tupleSize(t) {
        alifRustC_objects_indexError();
        return core::ptr::null_mut();
    }
    alifRustC_objects_newref(alifRustC_objects_tupleSlot(t, i))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleLength(t: *mut c_void) -> AlifSizeT {
    alifRustC_objects_tupleSize(t)
}

/// Asymmetry 5: a full slice of an exact tuple is the same object with one more
/// reference, not a copy.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleSlice(
    a: *mut c_void,
    ilow: AlifSizeT,
    ihigh: AlifSizeT,
) -> *mut c_void {
    let n = alifRustC_objects_tupleSize(a);
    let mut low = ilow;
    let mut high = ihigh;
    if low < 0 {
        low = 0;
    }
    if high > n {
        high = n;
    }
    if high < low {
        high = low;
    }
    if low == 0 && high == n && alifRustC_objects_isExactTuple(a) != 0 {
        return alifRustC_objects_newref(a);
    }
    let src = alifRustC_objects_tupleItems(a, low);
    alifRustObjects_tupleFromArray(src, high - low)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleGetSlice(
    op: *mut c_void,
    i: AlifSizeT,
    j: AlifSizeT,
) -> *mut c_void {
    if op.is_null() || alifRustC_objects_isExactTupleOrSub(op) == 0 {
        return core::ptr::null_mut();
    }
    alifRustObjects_tupleSlice(op, i, j)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleSize(op: *mut c_void) -> AlifSizeT {
    if alifRustC_objects_isExactTupleOrSub(op) == 0 {
        return -1;
    }
    alifRustC_objects_tupleSize(op)
}
