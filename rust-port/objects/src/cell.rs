//! `CellObject.cpp`: the cell a closure's free variable lives in.
//!
//! A cell is the object header and one reference. Every line of the C++ file is either the
//! allocator (`ALIFOBJECT_GC_NEW`), a reference count, GC tracking, or argument parsing -
//! and the allocator stays in C++ by decision (NOTES.md, "الموزِّع: مؤجَّل لا ملغى"), so the
//! crossings this slice adds are one call each and none of them is per element.
//!
//! What stays in C++ is `cell_new`: `_ALIFARG_NOKEYWORDS` and `alifArg_unpackTuple` are
//! argument parsing, the same reason `bool_vectorCall` stayed with the argument helpers.

use core::ffi::c_void;

use crate::layout::{AlifCellMirror, AlifObjectMirror};

type AlifIntT = i32;

extern "C" {
    fn alifRustC_cell_alloc() -> *mut c_void;
    fn alifRustC_cell_track(o: *mut c_void);
    fn alifRustC_cell_type() -> *mut c_void;
    fn alifRustC_cell_setTakeRef(cell: *mut c_void, value: *mut c_void);
    fn alifRustC_cell_layout(out: *mut usize);
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
}

/// `alifCell_new`: an untracked cell, its one field written, then tracked. The order is the
/// C++ order and it is load-bearing - a tracked cell whose `ref` was never written is a cell
/// a collector visits through garbage.
#[no_mangle]
pub unsafe extern "C" fn alifRustCell_new(obj: *mut c_void) -> *mut c_void {
    let op = alifRustC_cell_alloc();
    if op.is_null() {
        return core::ptr::null_mut();
    }
    // `ALIF_XNEWREF`: an empty cell is a cell whose `ref` is null, so a null argument must
    // not reach the increment (`ALIF_NEWREF` dereferences it).
    (*(op as *mut AlifCellMirror)).refValue = if obj.is_null() {
        core::ptr::null_mut()
    } else {
        alifRustC_objects_newref(obj)
    };
    alifRustC_cell_track(op);
    op
}

/// `alifCell_set`: a non-cell answers -1 with no exception raised, because the C++ has
/// `ALIFERR_BADINTERNALCALL()` commented out at that line. Kept as it is, not fixed here.
#[no_mangle]
pub unsafe extern "C" fn alifRustCell_set(op: *mut c_void, value: *mut c_void) -> AlifIntT {
    if (*(op as *mut AlifObjectMirror)).tp != alifRustC_cell_type() {
        return -1;
    }
    // `ALIF_XNEWREF` again: setting a cell to null is legal and does not increment.
    let taken = if value.is_null() {
        core::ptr::null_mut()
    } else {
        alifRustC_objects_newref(value)
    };
    alifRustC_cell_setTakeRef(op, taken);
    0
}

/// `cell_traverse`: `ALIF_VISIT(op->ref)` - visit only a set field, and a non-zero answer
/// from the visitor is returned unchanged so the caller's walk stops where the C++ stopped.
#[no_mangle]
pub unsafe extern "C" fn alifRustCell_traverse(
    op: *mut c_void,
    visit: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> AlifIntT>,
    arg: *mut c_void,
) -> AlifIntT {
    let target = (*(op as *mut AlifCellMirror)).refValue;
    if target.is_null() {
        return 0;
    }
    match visit {
        Some(f) => f(target, arg),
        None => 0,
    }
}

/// The cell mirror against `offsetof(AlifCellObject, ...)`: 0 when equal, otherwise the
/// 1-based index of the first entry that disagrees. Called from the startup check.
pub unsafe fn layoutMismatch() -> AlifIntT {
    let mut got = [0usize; 2];
    alifRustC_cell_layout(got.as_mut_ptr());
    let want = [
        core::mem::size_of::<AlifCellMirror>(),
        core::mem::offset_of!(AlifCellMirror, refValue),
    ];
    let mut i = 0;
    while i < 2 {
        if got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    0
}
