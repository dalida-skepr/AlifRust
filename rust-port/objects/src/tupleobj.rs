//! `_alifTuple_resize`: the tuple's own resize, distinct from the list's.
//!
//! A tuple is immutable, so this is not "grow in place": it is the one call the
//! struct-sequence builder makes to hand out a tuple of `n` null slots and fill them.
//! The reference's three refusals are kept exactly — a null pointer, a non-tuple, and a
//! shared non-empty tuple — because each of them leaves `*pv` null and returns -1, which
//! the caller reads as "no memory", not as "wrong type".
//!
//! The GC order matters and is the reference's: untrack before the resize, clear the
//! slots that are about to disappear, resize, re-reference, zero the new tail, track.

use core::ffi::c_void;

type AlifIntT = i32;
type AlifSizeT = i64;

extern "C" {
    fn alifRustC_objects_isExactTuple(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_tupleSize(t: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_refCnt(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_xdecref(o: *mut c_void);
    fn alifRustC_objects_tupleEmpty() -> *mut c_void;
    fn alifRustC_objects_tupleNew(n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleIsTracked(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_tupleUntrack(t: *mut c_void);
    fn alifRustC_objects_tupleTrack(t: *mut c_void);
    fn alifRustC_objects_tupleClearSlot(t: *mut c_void, i: AlifSizeT);
    fn alifRustC_objects_tupleGcResize(t: *mut c_void, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleGcDel(t: *mut c_void);
    fn alifRustC_objects_tupleNullSlots(t: *mut c_void, n: AlifSizeT);
    fn alifRustC_objects_tupleNullSlotsTail(t: *mut c_void, from: AlifSizeT, to: AlifSizeT);
    fn alifRustC_objects_newReferenceNoTotal(o: *mut c_void);
    fn alifRustC_objects_refTraceDestroy(o: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn _alifTuple_resize(
    pv: *mut *mut c_void,
    newSize: AlifSizeT,
) -> AlifIntT {
    let v = *pv;
    if v.is_null()
        || alifRustC_objects_isExactTuple(v) == 0
        || (alifRustC_objects_tupleSize(v) != 0 && alifRustC_objects_refCnt(v) != 1)
    {
        *pv = core::ptr::null_mut();
        alifRustC_objects_xdecref(v);
        return -1;
    }

    let oldSize = alifRustC_objects_tupleSize(v);
    if oldSize == newSize {
        return 0;
    }
    if newSize == 0 {
        alifRustC_objects_decref(v);
        *pv = alifRustC_objects_tupleEmpty();
        return 0;
    }
    if oldSize == 0 {
        alifRustC_objects_decref(v);
        *pv = alifRustC_objects_tupleNew(newSize);
        return if (*pv).is_null() { -1 } else { 0 };
    }

    if alifRustC_objects_tupleIsTracked(v) != 0 {
        alifRustC_objects_tupleUntrack(v);
    }
    let mut i = newSize;
    while i < oldSize {
        alifRustC_objects_tupleClearSlot(v, i);
        i += 1;
    }
    alifRustC_objects_refTraceDestroy(v);

    let sv = alifRustC_objects_tupleGcResize(v, newSize);
    if sv.is_null() {
        *pv = core::ptr::null_mut();
        alifRustC_objects_tupleGcDel(v);
        return -1;
    }
    alifRustC_objects_newReferenceNoTotal(sv);
    if newSize > oldSize {
        alifRustC_objects_tupleNullSlotsTail(sv, oldSize, newSize);
    }
    *pv = sv;
    alifRustC_objects_tupleTrack(sv);
    0
}

// ---- tuple_newImpl / tuple_subTypeNew ------------------------------------------
//
// Two constructors, one decision each. `tuple_newImpl` sends a non-exact type to the
// subclass path, an empty call to the borrowed empty singleton, and everything else to
// `alifSequence_tuple`. `tuple_subTypeNew` then builds the subclass instance by copying
// the plain tuple's slots one new reference at a time — the tuple it copies from is a
// temporary and is released, and the new object is tracked only if the allocator left
// it untracked.

extern "C" {
    fn alifRustC_objects_tupleType() -> *mut c_void;
    fn alifRustC_objects_sequenceTuple(x: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_isEmptyTupleSingleton(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_typeAlloc(tp: *mut c_void, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleSlot(t: *mut c_void, i: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleSetSlot(t: *mut c_void, i: AlifSizeT, v: *mut c_void);
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleNewImpl(
    tp: *mut c_void,
    iterable: *mut c_void,
) -> *mut c_void {
    if tp != alifRustC_objects_tupleType() {
        return alifRustObjects_tupleSubTypeNew(tp, iterable);
    }
    if iterable.is_null() {
        return alifRustC_objects_tupleEmpty();
    }
    alifRustC_objects_sequenceTuple(iterable)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleSubTypeNew(
    tp: *mut c_void,
    iterable: *mut c_void,
) -> *mut c_void {
    let tmp = alifRustObjects_tupleNewImpl(alifRustC_objects_tupleType(), iterable);
    if tmp.is_null() {
        return core::ptr::null_mut();
    }
    let n = alifRustC_objects_tupleSize(tmp);
    let newobj = alifRustC_objects_typeAlloc(tp, n);
    if newobj.is_null() {
        alifRustC_objects_decref(tmp);
        return core::ptr::null_mut();
    }
    let mut i: AlifSizeT = 0;
    while i < n {
        let item = alifRustC_objects_tupleSlot(tmp, i);
        alifRustC_objects_tupleSetSlot(newobj, i, alifRustC_objects_newref(item));
        i += 1;
    }
    alifRustC_objects_decref(tmp);

    if alifRustC_objects_tupleIsTracked(newobj) == 0 {
        alifRustC_objects_tupleTrack(newobj);
    }
    newobj
}
