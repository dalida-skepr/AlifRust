//! `CodeObject.cpp`: `compare_constants`, the equality callback the constant hash table
//! calls while a code object is being built.
//!
//! Every branch here is a *representation* question - do two constants occupy the same
//! bits - not an equality question, so the C++ compares fields and bit patterns directly
//! and never falls back to a rich compare except for bytes and longs. The two float rules
//! (`+0.0` and `-0.0` distinct, `memcmp`) are reproduced with `to_bits`, which is the same
//! comparison without the pointer arithmetic.

use core::ffi::c_void;

use crate::layout::AlifObjectMirror;

type AlifIntT = i32;
type AlifSizeT = i64;

/// Type-pointer indices for `alifRustC_code_type`: the order the C++ switch reads them in.
const TYPE_TUPLE: AlifIntT = 0;
const TYPE_FROZENSET: AlifIntT = 1;
const TYPE_SLICE: AlifIntT = 2;
const TYPE_BYTES: AlifIntT = 3;
const TYPE_LONG: AlifIntT = 4;
const TYPE_FLOAT: AlifIntT = 5;
const TYPE_COMPLEX: AlifIntT = 6;

const ALIF_EQ: AlifIntT = 2;

extern "C" {
    fn alifRustC_code_type(which: AlifIntT) -> *mut c_void;
    fn alifRustC_code_setNextEntry(
        o: *mut c_void,
        pos: *mut AlifSizeT,
        obj: *mut *mut c_void,
        hash: *mut i64,
    ) -> AlifIntT;
    fn alifRustC_code_setSize(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_code_floatValue(o: *mut c_void) -> f64;
    fn alifRustC_code_complexValue(o: *mut c_void, out: *mut f64);
    fn alifRustC_code_tupleLen(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_code_tupleItem(o: *mut c_void, i: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_sliceField(r: *mut c_void, which: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_richCompareBool(a: *mut c_void, b: *mut c_void, op: AlifIntT) -> AlifIntT;
}

#[inline(always)]
unsafe fn typeOf(o: *mut c_void) -> *mut c_void {
    (*(o as *mut AlifObjectMirror)).tp
}

#[inline(always)]
unsafe fn isExact(o: *mut c_void, which: AlifIntT) -> bool {
    typeOf(o) == alifRustC_code_type(which)
}

/// `compare_constants`: 1 when the two keys are the same constant, 0 when they are not.
#[no_mangle]
pub unsafe extern "C" fn alifRustCode_compareConstants(
    key1: *mut c_void,
    key2: *mut c_void,
) -> AlifIntT {
    if key1 == key2 {
        return 1;
    }
    // A different type is a different constant, before any field is read.
    if typeOf(key1) != typeOf(key2) {
        return 0;
    }

    if isExact(key1, TYPE_TUPLE) {
        let size = alifRustC_code_tupleLen(key1);
        if size != alifRustC_code_tupleLen(key2) {
            return 0;
        }
        let mut i: AlifSizeT = 0;
        while i < size {
            if alifRustC_code_tupleItem(key1, i) != alifRustC_code_tupleItem(key2, i) {
                return 0;
            }
            i += 1;
        }
        return 1;
    }

    if isExact(key1, TYPE_FROZENSET) {
        if alifRustC_code_setSize(key1) != alifRustC_code_setSize(key2) {
            return 0;
        }
        let (mut pos1, mut pos2): (AlifSizeT, AlifSizeT) = (0, 0);
        loop {
            let mut obj1: *mut c_void = core::ptr::null_mut();
            let mut obj2: *mut c_void = core::ptr::null_mut();
            let mut hash1: i64 = 0;
            let mut hash2: i64 = 0;
            let more1 = alifRustC_code_setNextEntry(key1, &mut pos1, &mut obj1, &mut hash1);
            let more2 = alifRustC_code_setNextEntry(key2, &mut pos2, &mut obj2, &mut hash2);
            if more1 == 0 || more2 == 0 {
                break;
            }
            if obj1 != obj2 {
                return 0;
            }
        }
        return 1;
    }

    if isExact(key1, TYPE_SLICE) {
        return (alifRustC_objects_sliceField(key1, 0) == alifRustC_objects_sliceField(key2, 0)
            && alifRustC_objects_sliceField(key1, 1) == alifRustC_objects_sliceField(key2, 1)
            && alifRustC_objects_sliceField(key1, 2) == alifRustC_objects_sliceField(key2, 2))
            as AlifIntT;
    }

    if isExact(key1, TYPE_BYTES) || isExact(key1, TYPE_LONG) {
        return alifRustC_objects_richCompareBool(key1, key2, ALIF_EQ);
    }

    if isExact(key1, TYPE_FLOAT) {
        // `memcmp` on the two doubles: +0.0 and -0.0 stay distinct constants.
        return (alifRustC_code_floatValue(key1).to_bits()
            == alifRustC_code_floatValue(key2).to_bits()) as AlifIntT;
    }

    if isExact(key1, TYPE_COMPLEX) {
        let mut c1 = [0f64; 2];
        let mut c2 = [0f64; 2];
        alifRustC_code_complexValue(key1, c1.as_mut_ptr());
        alifRustC_code_complexValue(key2, c2.as_mut_ptr());
        return ((c1[0].to_bits() == c2[0].to_bits()) && (c1[1].to_bits() == c2[1].to_bits()))
            as AlifIntT;
    }

    // The C++ falls through to 0 here (its fatal-error call is commented out).
    0
}

// ---------------------------------------------------------------- the line table
//
// The reader that turns a byte stream into `(start, end, line)` ranges. It is pure pointer
// arithmetic over the range struct the caller owns on its stack, so it needs no bridge at
// all: the range is mirrored field for field and checked against `offsetof` at startup.
//
// `sizeof(AlifCodeUnit)` is not a guess: the startup check compares `CODE_UNIT_SIZE` with
// the C++ `sizeof`, so a change there stops every program instead of misreading the table.

use crate::layout::{AlifCodeAddressRangeMirror, AlifOpaqueMirror};

/// `AlifCodeLocationInfoKind`: the four one-line codes and the two that carry a delta.
const KIND_ONE_LINE0: i32 = 10;
const KIND_ONE_LINE1: i32 = 11;
const KIND_ONE_LINE2: i32 = 12;
const KIND_NO_COLUMNS: i32 = 13;
const KIND_LONG: i32 = 14;
const KIND_NONE: i32 = 15;

/// `sizeof(AlifCodeUnit)`: two bytes, and checked at startup.
pub const CODE_UNIT_SIZE: i32 = 2;

extern "C" {
    fn alifRustC_code_unitSize() -> AlifIntT;
}

/// `sizeof(AlifCodeUnit)` as the C++ compiler sees it, for the startup check.
pub unsafe fn unitSizeMismatch() -> AlifIntT {
    if alifRustC_code_unitSize() == CODE_UNIT_SIZE {
        0
    } else {
        1
    }
}

#[inline(always)]
unsafe fn scanVarint(ptr: *const u8) -> i32 {
    let mut p = ptr;
    let mut read = *p as u32;
    p = p.add(1);
    let mut val = read & 63;
    let mut shift = 0u32;
    while read & 64 != 0 {
        read = *p as u32;
        p = p.add(1);
        shift += 6;
        val |= (read & 63) << shift;
    }
    val as i32
}

#[inline(always)]
unsafe fn scanSignedVarint(ptr: *const u8) -> i32 {
    let uval = scanVarint(ptr) as u32;
    if uval & 1 != 0 {
        -((uval >> 1) as i32)
    } else {
        (uval >> 1) as i32
    }
}

/// `get_lineDelta`: the line change encoded in one location byte.
#[inline(always)]
unsafe fn lineDelta(ptr: *const u8) -> i32 {
    let code = ((*ptr >> 3) & 15) as i32;
    if code == KIND_NONE {
        return 0;
    }
    if code == KIND_NO_COLUMNS || code == KIND_LONG {
        return scanSignedVarint(ptr.add(1));
    }
    if code == KIND_ONE_LINE0 {
        return 0;
    }
    if code == KIND_ONE_LINE1 {
        return 1;
    }
    if code == KIND_ONE_LINE2 {
        return 2;
    }
    0
}

#[inline(always)]
unsafe fn isNoLineMarker(b: u8) -> bool {
    (b >> 3) == 0x1f
}

#[inline(always)]
unsafe fn nextCodeDelta(r: *mut AlifCodeAddressRangeMirror) -> i32 {
    (((*(*r).opaque.loNext & 7) as i32) + 1) * CODE_UNIT_SIZE
}

#[inline(always)]
unsafe fn previousCodeDelta(r: *mut AlifCodeAddressRangeMirror) -> i32 {
    if (*r).start == 0 {
        return 1;
    }
    let mut ptr = (*r).opaque.loNext.sub(1);
    while (*ptr & 128) == 0 {
        ptr = ptr.sub(1);
    }
    (((*ptr & 7) as i32) + 1) * CODE_UNIT_SIZE
}

#[inline(always)]
unsafe fn atEnd(r: *mut AlifCodeAddressRangeMirror) -> bool {
    (*r).opaque.loNext >= (*r).opaque.limit
}

unsafe fn retreat(r: *mut AlifCodeAddressRangeMirror) {
    loop {
        (*r).opaque.loNext = (*r).opaque.loNext.sub(1);
        if (*(*r).opaque.loNext & 128) != 0 {
            break;
        }
    }
    (*r).opaque.computedLine -= lineDelta((*r).opaque.loNext);
    (*r).end = (*r).start;
    (*r).start -= previousCodeDelta(r);
    if isNoLineMarker(*(*r).opaque.loNext.sub(1)) {
        (*r).line = -1;
    } else {
        (*r).line = (*r).opaque.computedLine;
    }
}

unsafe fn advance(r: *mut AlifCodeAddressRangeMirror) {
    (*r).opaque.computedLine += lineDelta((*r).opaque.loNext);
    if isNoLineMarker(*(*r).opaque.loNext) {
        (*r).line = -1;
    } else {
        (*r).line = (*r).opaque.computedLine;
    }
    (*r).start = (*r).end;
    (*r).end += nextCodeDelta(r);
    loop {
        (*r).opaque.loNext = (*r).opaque.loNext.add(1);
        if !((*r).opaque.loNext < (*r).opaque.limit && (*(*r).opaque.loNext & 128) == 0) {
            break;
        }
    }
}

/// `_alifLineTable_previousAddressRange`.
#[no_mangle]
pub unsafe extern "C" fn alifRustCode_lineTablePrevRange(range: *mut c_void) -> AlifIntT {
    let r = range as *mut AlifCodeAddressRangeMirror;
    if (*r).start <= 0 {
        return 0;
    }
    retreat(r);
    1
}

/// `_alifLineTable_nextAddressRange`.
#[no_mangle]
pub unsafe extern "C" fn alifRustCode_lineTableNextRange(range: *mut c_void) -> AlifIntT {
    let r = range as *mut AlifCodeAddressRangeMirror;
    if atEnd(r) {
        return 0;
    }
    advance(r);
    1
}

extern "C" {
    fn alifRustC_code_rangeLayout(out: *mut usize);
}

/// The range mirror against `offsetof(AlifCodeAddressRange, ...)`: 0 when equal, otherwise
/// the 1-based index of the first entry that disagrees.
pub unsafe fn rangeLayoutMismatch() -> AlifIntT {
    let mut got = [0usize; 7];
    alifRustC_code_rangeLayout(got.as_mut_ptr());
    let want = [
        core::mem::size_of::<AlifCodeAddressRangeMirror>(),
        core::mem::offset_of!(AlifCodeAddressRangeMirror, start),
        core::mem::offset_of!(AlifCodeAddressRangeMirror, end),
        core::mem::offset_of!(AlifCodeAddressRangeMirror, line),
        core::mem::offset_of!(AlifCodeAddressRangeMirror, opaque),
        // Absolute, as `offsetof(AlifCodeAddressRange, opaque.loNext)` is: the offset
        // inside the nested struct plus where that struct starts.
        core::mem::offset_of!(AlifCodeAddressRangeMirror, opaque)
            + core::mem::offset_of!(AlifOpaqueMirror, loNext),
        core::mem::offset_of!(AlifCodeAddressRangeMirror, opaque)
            + core::mem::offset_of!(AlifOpaqueMirror, limit),
    ];
    let mut i = 0;
    while i < 7 {
        if got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    0
}
