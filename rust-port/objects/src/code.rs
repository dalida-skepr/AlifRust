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

use crate::layout::{
    AlifCodeAddressRangeMirror, AlifCodeConstructorMirror, AlifCodeObjectMirror, AlifOpaqueMirror,
};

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

/// `_alifCode_checkLineNumber`: walk the ranges until `lasti` falls inside one, and answer
/// -1 when the table runs out in either direction. The two walks are the C++ loops, kept
/// as loops so a table that never contains `lasti` still terminates the same way.
#[no_mangle]
pub unsafe extern "C" fn alifRustCode_checkLineNumber(
    lasti: AlifIntT,
    bounds: *mut c_void,
) -> AlifIntT {
    let r = bounds as *mut AlifCodeAddressRangeMirror;
    while (*r).end <= lasti {
        if alifRustCode_lineTableNextRange(bounds) == 0 {
            return -1;
        }
    }
    while (*r).start > lasti {
        if alifRustCode_lineTablePrevRange(bounds) == 0 {
            return -1;
        }
    }
    (*r).line
}

extern "C" {
    fn alifRustC_code_objectLayout(out: *mut usize);
}

/// The code-object mirror against `offsetof(AlifCodeObject, ...)`: 0 when equal, otherwise
/// the 1-based index of the first entry that disagrees.
pub unsafe fn objectLayoutMismatch() -> AlifIntT {
    let mut got = [0usize; 34];
    alifRustC_code_objectLayout(got.as_mut_ptr());
    let want = [
        core::mem::size_of::<AlifCodeObjectMirror>(),
        core::mem::offset_of!(AlifCodeObjectMirror, objSize),
        core::mem::offset_of!(AlifCodeObjectMirror, consts),
        core::mem::offset_of!(AlifCodeObjectMirror, names),
        core::mem::offset_of!(AlifCodeObjectMirror, exceptiontable),
        core::mem::offset_of!(AlifCodeObjectMirror, flags),
        core::mem::offset_of!(AlifCodeObjectMirror, argCount),
        core::mem::offset_of!(AlifCodeObjectMirror, posOnlyArgCount),
        core::mem::offset_of!(AlifCodeObjectMirror, kwOnlyArgCount),
        core::mem::offset_of!(AlifCodeObjectMirror, stackSize),
        core::mem::offset_of!(AlifCodeObjectMirror, firstLineno),
        core::mem::offset_of!(AlifCodeObjectMirror, nLocalsPlus),
        core::mem::offset_of!(AlifCodeObjectMirror, frameSize),
        core::mem::offset_of!(AlifCodeObjectMirror, nLocals),
        core::mem::offset_of!(AlifCodeObjectMirror, nCellVars),
        core::mem::offset_of!(AlifCodeObjectMirror, nFreeVars),
        core::mem::offset_of!(AlifCodeObjectMirror, version),
        core::mem::offset_of!(AlifCodeObjectMirror, localsPlusNames),
        core::mem::offset_of!(AlifCodeObjectMirror, localsPlusKinds),
        core::mem::offset_of!(AlifCodeObjectMirror, filename),
        core::mem::offset_of!(AlifCodeObjectMirror, name),
        core::mem::offset_of!(AlifCodeObjectMirror, qualname),
        core::mem::offset_of!(AlifCodeObjectMirror, lineTable),
        core::mem::offset_of!(AlifCodeObjectMirror, weakRefList),
        core::mem::offset_of!(AlifCodeObjectMirror, executors),
        core::mem::offset_of!(AlifCodeObjectMirror, cached),
        core::mem::offset_of!(AlifCodeObjectMirror, instrumentationVersion),
        core::mem::offset_of!(AlifCodeObjectMirror, monitoring),
        core::mem::offset_of!(AlifCodeObjectMirror, uniqueID),
        core::mem::offset_of!(AlifCodeObjectMirror, firstTraceable),
        core::mem::offset_of!(AlifCodeObjectMirror, extra),
        core::mem::offset_of!(AlifCodeObjectMirror, coTlbc),
        core::mem::offset_of!(AlifCodeObjectMirror, codeAdaptive),
    ];
    let mut i = 0;
    while i < 33 {
        if got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    // Entry 33 is not a mirror offset: it is `FRAME_SPECIALS_SIZE`, the frame header the
    // code object's `frameSize` counts on top of locals and stack. Kept here so `init_code`
    // does not need a bridge for a compile-time constant.
    FRAME_SPECIALS = got[33] as AlifIntT;
    0
}

extern "C" {
    fn alifRustC_code_ctorLayout(out: *mut usize);
}

/// The constructor mirror against `offsetof(AlifCodeConstructor, ...)`.
pub unsafe fn ctorLayoutMismatch() -> AlifIntT {
    let mut got = [0usize; 17];
    alifRustC_code_ctorLayout(got.as_mut_ptr());
    let want = [
        core::mem::size_of::<AlifCodeConstructorMirror>(),
        core::mem::offset_of!(AlifCodeConstructorMirror, filename),
        core::mem::offset_of!(AlifCodeConstructorMirror, name),
        core::mem::offset_of!(AlifCodeConstructorMirror, qualname),
        core::mem::offset_of!(AlifCodeConstructorMirror, flags),
        core::mem::offset_of!(AlifCodeConstructorMirror, code),
        core::mem::offset_of!(AlifCodeConstructorMirror, firstLineno),
        core::mem::offset_of!(AlifCodeConstructorMirror, lineTable),
        core::mem::offset_of!(AlifCodeConstructorMirror, consts),
        core::mem::offset_of!(AlifCodeConstructorMirror, names),
        core::mem::offset_of!(AlifCodeConstructorMirror, localsPlusNames),
        core::mem::offset_of!(AlifCodeConstructorMirror, localsPlusKinds),
        core::mem::offset_of!(AlifCodeConstructorMirror, argCount),
        core::mem::offset_of!(AlifCodeConstructorMirror, posOnlyArgCount),
        core::mem::offset_of!(AlifCodeConstructorMirror, kwOnlyArgCount),
        core::mem::offset_of!(AlifCodeConstructorMirror, stackSize),
        core::mem::offset_of!(AlifCodeConstructorMirror, exceptionTable),
    ];
    let mut i = 0;
    while i < 17 {
        if got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    0
}

// ---------------------------------------------------------------- init_code
//
// Filling a fresh code object from its constructor. Nine crossings for seventy-four lines:
// the two that look like they could be mirrors (`_con->stackSize = 1` and the null fields)
// are already mirror writes, and `FRAME_SPECIALS_SIZE` comes from the startup probe.

/// `FRAME_SPECIALS_SIZE`, set once by the startup probe. Zero until then, which is why the
/// probe runs before any program.
static mut FRAME_SPECIALS: AlifIntT = 0;

extern "C" {
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_code_internNames(co: *mut c_void);
    fn alifRustC_code_localsPlusCounts(
        names: *mut c_void,
        kinds: *mut c_void,
        nlocals: *mut AlifIntT,
        ncell: *mut AlifIntT,
        nfree: *mut AlifIntT,
    );
    fn alifRustC_code_nextVersion() -> u32;
    fn alifRustC_code_copyBytecode(co: *mut c_void, bytes: *mut c_void) -> AlifIntT;
    fn alifRustC_code_setTlbc(co: *mut c_void) -> AlifIntT;
    fn alifRustC_code_size(co: *mut c_void) -> AlifSizeT;
    fn alifRustC_code_opAt(co: *mut c_void, i: AlifSizeT) -> AlifIntT;
    fn alifRustC_code_quicken(co: *mut c_void);
    fn alifRustC_code_notifyCreate(co: *mut c_void);
}

/// `RESUME`: the opcode the traceback machinery starts trusting at.
const RESUME: AlifIntT = 149;

/// `init_code`: every field of a fresh code object, in the C++ order.
#[no_mangle]
pub unsafe extern "C" fn alifRustCode_initCode(co: *mut c_void, con: *mut c_void) -> AlifIntT {
    let c = co as *mut AlifCodeObjectMirror;
    let k = con as *mut AlifCodeConstructorMirror;

    let nlocalsplus = alifRustC_code_tupleLen((*k).localsPlusNames) as AlifIntT;
    let (mut nlocals, mut ncellvars, mut nfreevars): (AlifIntT, AlifIntT, AlifIntT) = (0, 0, 0);
    alifRustC_code_localsPlusCounts(
        (*k).localsPlusNames,
        (*k).localsPlusKinds,
        &mut nlocals,
        &mut ncellvars,
        &mut nfreevars,
    );
    // A frame always needs at least one stack slot, and the C++ fixes the *constructor*
    // before copying, so the fixed value is what lands in the object.
    if (*k).stackSize == 0 {
        (*k).stackSize = 1;
    }
    let stackSize = (*k).stackSize;

    (*c).filename = alifRustC_objects_newref((*k).filename);
    (*c).name = alifRustC_objects_newref((*k).name);
    (*c).qualname = alifRustC_objects_newref((*k).qualname);
    alifRustC_code_internNames(co);
    (*c).flags = (*k).flags;

    (*c).firstLineno = (*k).firstLineno;
    (*c).lineTable = alifRustC_objects_newref((*k).lineTable);

    (*c).consts = alifRustC_objects_newref((*k).consts);
    (*c).names = alifRustC_objects_newref((*k).names);

    (*c).localsPlusNames = alifRustC_objects_newref((*k).localsPlusNames);
    (*c).localsPlusKinds = alifRustC_objects_newref((*k).localsPlusKinds);

    (*c).argCount = (*k).argCount;
    (*c).posOnlyArgCount = (*k).posOnlyArgCount;
    (*c).kwOnlyArgCount = (*k).kwOnlyArgCount;

    (*c).stackSize = stackSize;

    (*c).exceptiontable = alifRustC_objects_newref((*k).exceptionTable);

    (*c).nLocalsPlus = nlocalsplus;
    (*c).nLocals = nlocals;
    (*c).frameSize = nlocalsplus + stackSize + FRAME_SPECIALS;
    (*c).nCellVars = ncellvars;
    (*c).nFreeVars = nfreevars;
    (*c).version = alifRustC_code_nextVersion();

    (*c).weakRefList = core::ptr::null_mut();
    (*c).extra = core::ptr::null_mut();
    (*c).cached = core::ptr::null_mut();
    (*c).executors = core::ptr::null_mut();

    if alifRustC_code_copyBytecode(co, (*k).code) != 0 {
        return -1;
    }
    if alifRustC_code_setTlbc(co) != 0 {
        return -1;
    }

    // The first instruction the traceback machinery may trust is the first RESUME.
    let size = alifRustC_code_size(co);
    let mut entryPoint: AlifSizeT = 0;
    while entryPoint < size && alifRustC_code_opAt(co, entryPoint) != RESUME {
        entryPoint += 1;
    }
    (*c).firstTraceable = entryPoint as AlifIntT;

    alifRustC_code_quicken(co);
    alifRustC_code_notifyCreate(co);
    0
}

// ---------------------------------------------------------------- _alifCode_validate
//
// The gate every code object passes through before it is built: argument counts, the types
// of the six constructor objects, the code bytes' size and alignment, and that the locals
// table can hold the arguments. Every branch rejects; the answer on a good constructor is 0.

const INT_MAX_I64: i64 = 2147483647;
const CO_VARARGS: i32 = 0x0004;
const CO_VARKEYWORDS: i32 = 0x0008;

/// Type indices for `alifRustC_code_checkType`, in the order the C++ switch reads them.
const CHECK_BYTES: AlifIntT = 0;
const CHECK_TUPLE: AlifIntT = 1;
const CHECK_USTR: AlifIntT = 2;

extern "C" {
    fn alifRustC_code_checkType(o: *mut c_void, which: AlifIntT) -> AlifIntT;
    fn alifRustC_code_bytesSize(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_code_bytesData(o: *mut c_void) -> *const u8;
    fn alifRustC_code_overflowError();
}

/// `_alifCode_validate`: 0 when the constructor is well formed, -1 when it is not.
#[no_mangle]
pub unsafe extern "C" fn alifRustCode_validate(con: *mut c_void) -> AlifIntT {
    let k = con as *mut AlifCodeConstructorMirror;

    // The C++ reads every field of the condition before it decides, and `or` short-circuits
    // in the same order, so the first failing test is the one that answers.
    let bad = (*k).argCount < (*k).posOnlyArgCount
        || (*k).posOnlyArgCount < 0
        || (*k).kwOnlyArgCount < 0
        || (*k).stackSize < 0
        || (*k).flags < 0
        || (*k).code.is_null()
        || alifRustC_code_checkType((*k).code, CHECK_BYTES) == 0
        || (*k).consts.is_null()
        || alifRustC_code_checkType((*k).consts, CHECK_TUPLE) == 0
        || (*k).names.is_null()
        || alifRustC_code_checkType((*k).names, CHECK_TUPLE) == 0
        || (*k).localsPlusNames.is_null()
        || alifRustC_code_checkType((*k).localsPlusNames, CHECK_TUPLE) == 0
        || (*k).localsPlusKinds.is_null()
        || alifRustC_code_checkType((*k).localsPlusKinds, CHECK_BYTES) == 0
        || alifRustC_code_tupleLen((*k).localsPlusNames) != alifRustC_code_bytesSize((*k).localsPlusKinds)
        || (*k).name.is_null()
        || alifRustC_code_checkType((*k).name, CHECK_USTR) == 0
        || (*k).qualname.is_null()
        || alifRustC_code_checkType((*k).qualname, CHECK_USTR) == 0
        || (*k).filename.is_null()
        || alifRustC_code_checkType((*k).filename, CHECK_USTR) == 0
        || (*k).lineTable.is_null()
        || alifRustC_code_checkType((*k).lineTable, CHECK_BYTES) == 0
        || (*k).exceptionTable.is_null()
        || alifRustC_code_checkType((*k).exceptionTable, CHECK_BYTES) == 0;
    if bad {
        // The C++ raises no exception here: the bad-internal-call is commented out.
        return -1;
    }

    if alifRustC_code_bytesSize((*k).code) > INT_MAX_I64 {
        alifRustC_code_overflowError();
        return -1;
    }
    let codeSize = alifRustC_code_bytesSize((*k).code);
    if codeSize % (CODE_UNIT_SIZE as i64) != 0
        || (alifRustC_code_bytesData((*k).code) as usize) % (CODE_UNIT_SIZE as usize) != 0
    {
        // The C++ raises no exception here either.
        return -1;
    }

    let (mut nlocals, mut unusedCell, mut unusedFree): (AlifIntT, AlifIntT, AlifIntT) = (0, 0, 0);
    alifRustC_code_localsPlusCounts(
        (*k).localsPlusNames,
        (*k).localsPlusKinds,
        &mut nlocals,
        &mut unusedCell,
        &mut unusedFree,
    );
    let nplainlocals = nlocals
        - (*k).argCount
        - (*k).kwOnlyArgCount
        - ((*k).flags & CO_VARARGS != 0) as AlifIntT
        - ((*k).flags & CO_VARKEYWORDS != 0) as AlifIntT;
    if nplainlocals < 0 {
        return -1;
    }
    0
}

// ---------------------------------------------------------------------------
// `_alifCode_constantKey` and `intern_constants`.
//
// Both walk a constant graph and rebuild parts of it, so the refcount handovers
// are the substance of the port, not an afterthought. Three C++ facts decide the
// shape here:
//
//   * `ALIFTUPLE_SET_ITEM` is a **plain store** (`alifTuple_setItem` does not
//     decref what it overwrites). Every handover is therefore an explicit
//     decref in the code, which is why the C++ writes `ALIF_DECREF(w)` and
//     `ALIF_DECREF(slice)` right after replacing an item.
//   * `ALIF_SETREF(v, interned)` is decref-then-assign, not incref-then-assign.
//   * `ALIF_XNEWREF` tolerates null; the slice exit path relies on that.
//
// The bridge for the store is deliberately a store only: a decref inside it
// would turn the C++'s explicit handover into a double free.

const TYPE_USTR: AlifIntT = 7;
const TYPE_CODE: AlifIntT = 8;
const TYPE_BOOL: AlifIntT = 9;

const SINGLETON_NONE: AlifIntT = 0;
const SINGLETON_ELLIPSIS: AlifIntT = 1;
const SINGLETON_TRUE: AlifIntT = 2;
const SINGLETON_FALSE: AlifIntT = 3;

extern "C" {
    fn alifRustC_code_typeOf(o: *mut c_void) -> *mut c_void;
    fn alifRustC_code_singleton(which: AlifIntT) -> *mut c_void;
    fn alifRustC_code_tupleNew(size: AlifSizeT) -> *mut c_void;
    fn alifRustC_code_tuplePack2(a: *mut c_void, b: *mut c_void) -> *mut c_void;
    fn alifRustC_code_tuplePack3(a: *mut c_void, b: *mut c_void, c: *mut c_void) -> *mut c_void;
    fn alifRustC_code_tupleSetItem(t: *mut c_void, i: AlifSizeT, v: *mut c_void);
    fn alifRustC_code_incref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_code_decref(o: *mut c_void);
    fn alifRustC_code_frozenSetNew(t: *mut c_void) -> *mut c_void;
    fn alifRustC_code_sliceNew(a: *mut c_void, b: *mut c_void, c: *mut c_void) -> *mut c_void;
    fn alifRustC_code_longFromVoidPtr(o: *mut c_void) -> *mut c_void;
    fn alifRustC_code_sequenceToTuple(o: *mut c_void) -> *mut c_void;
    fn alifRustC_code_ustrInternMortal(slot: *mut *mut c_void);
    fn alifRustC_code_internOneConstant(o: *mut c_void) -> *mut c_void;
    fn alifRustC_code_isImmortal(o: *mut c_void) -> AlifIntT;
    fn alifRustC_code_suppressConstImmortalization() -> AlifIntT;
}

#[inline(always)]
unsafe fn isExactType(o: *mut c_void, which: AlifIntT) -> bool {
    alifRustC_code_typeOf(o) == alifRustC_code_type(which)
}

/// `_alifCode_constantKey`: the key that tells two constants apart while a code
/// object is being built. Every branch returns a new reference, or null with the
/// exception already set.
#[no_mangle]
pub unsafe extern "C" fn alifRustCode_constantKey(op: *mut c_void) -> *mut c_void {
    if op == alifRustC_code_singleton(SINGLETON_NONE)
        || op == alifRustC_code_singleton(SINGLETON_ELLIPSIS)
        || isExactType(op, TYPE_LONG)
        || isExactType(op, TYPE_USTR)
        || isExactType(op, TYPE_CODE)
    {
        return alifRustC_code_incref(op);
    }

    if isExactType(op, TYPE_BOOL) || isExactType(op, TYPE_BYTES) {
        return alifRustC_code_tuplePack2(alifRustC_code_typeOf(op), op);
    }

    if isExactType(op, TYPE_FLOAT) {
        let d = alifRustC_code_floatValue(op);
        // `copysign(1.0, d) < 0.0` is `is_sign_negative`, and it is the whole
        // reason -0.0 and 0.0 get different keys.
        if d == 0.0 && d.is_sign_negative() {
            return alifRustC_code_tuplePack3(
                alifRustC_code_typeOf(op),
                op,
                alifRustC_code_singleton(SINGLETON_NONE),
            );
        }
        return alifRustC_code_tuplePack2(alifRustC_code_typeOf(op), op);
    }

    if isExactType(op, TYPE_COMPLEX) {
        let mut parts = [0.0f64; 2];
        alifRustC_code_complexValue(op, parts.as_mut_ptr());
        let realNegZero = parts[0] == 0.0 && parts[0].is_sign_negative();
        let imagNegZero = parts[1] == 0.0 && parts[1].is_sign_negative();
        if realNegZero && imagNegZero {
            return alifRustC_code_tuplePack3(
                alifRustC_code_typeOf(op),
                op,
                alifRustC_code_singleton(SINGLETON_TRUE),
            );
        }
        if imagNegZero {
            return alifRustC_code_tuplePack3(
                alifRustC_code_typeOf(op),
                op,
                alifRustC_code_singleton(SINGLETON_FALSE),
            );
        }
        if realNegZero {
            return alifRustC_code_tuplePack3(
                alifRustC_code_typeOf(op),
                op,
                alifRustC_code_singleton(SINGLETON_NONE),
            );
        }
        return alifRustC_code_tuplePack2(alifRustC_code_typeOf(op), op);
    }

    if isExactType(op, TYPE_TUPLE) {
        let len = alifRustC_code_tupleLen(op);
        let keys = alifRustC_code_tupleNew(len);
        if keys.is_null() {
            return core::ptr::null_mut();
        }
        let mut i: AlifSizeT = 0;
        while i < len {
            let itemKey = alifRustCode_constantKey(alifRustC_code_tupleItem(op, i));
            if itemKey.is_null() {
                alifRustC_code_decref(keys);
                return core::ptr::null_mut();
            }
            alifRustC_code_tupleSetItem(keys, i, itemKey);
            i += 1;
        }
        let key = alifRustC_code_tuplePack2(keys, op);
        alifRustC_code_decref(keys);
        return key;
    }

    if isExactType(op, TYPE_FROZENSET) {
        let len = alifRustC_code_setSize(op);
        let keys = alifRustC_code_tupleNew(len);
        if keys.is_null() {
            return core::ptr::null_mut();
        }
        let mut pos: AlifSizeT = 0;
        let mut i: AlifSizeT = 0;
        loop {
            let mut item: *mut c_void = core::ptr::null_mut();
            let mut hash: i64 = 0;
            if alifRustC_code_setNextEntry(op, &mut pos, &mut item, &mut hash) == 0 {
                break;
            }
            let itemKey = alifRustCode_constantKey(item);
            if itemKey.is_null() {
                alifRustC_code_decref(keys);
                return core::ptr::null_mut();
            }
            alifRustC_code_tupleSetItem(keys, i, itemKey);
            i += 1;
        }
        let set_ = alifRustC_code_frozenSetNew(keys);
        alifRustC_code_decref(keys);
        if set_.is_null() {
            return core::ptr::null_mut();
        }
        let key = alifRustC_code_tuplePack2(set_, op);
        alifRustC_code_decref(set_);
        return key;
    }

    if isExactType(op, TYPE_SLICE) {
        let mut key: *mut c_void = core::ptr::null_mut();
        let startKey = alifRustCode_constantKey(alifRustC_objects_sliceField(op, 0));
        if startKey.is_null() {
            return key;
        }
        let stopKey = alifRustCode_constantKey(alifRustC_objects_sliceField(op, 1));
        if stopKey.is_null() {
            alifRustC_code_decref(startKey);
            return key;
        }
        let stepKey = alifRustCode_constantKey(alifRustC_objects_sliceField(op, 2));
        if stepKey.is_null() {
            alifRustC_code_decref(startKey);
            alifRustC_code_decref(stopKey);
            return key;
        }
        let sliceKey = alifRustC_code_sliceNew(startKey, stopKey, stepKey);
        if !sliceKey.is_null() {
            key = alifRustC_code_tuplePack2(sliceKey, op);
            alifRustC_code_decref(sliceKey);
        }
        alifRustC_code_decref(startKey);
        alifRustC_code_decref(stopKey);
        alifRustC_code_decref(stepKey);
        return key;
    }

    let objID = alifRustC_code_longFromVoidPtr(op);
    if objID.is_null() {
        return core::ptr::null_mut();
    }
    let key = alifRustC_code_tuplePack2(objID, op);
    alifRustC_code_decref(objID);
    key
}

/// `intern_constants`: intern every string constant in a constant tuple, in
/// place, and intern the non-string constants in the interpreter's table.
/// `modified` reports whether an item was replaced. Returns -1 with the
/// exception set.
#[no_mangle]
pub unsafe extern "C" fn alifRustCode_internConstants(
    tuple: *mut c_void,
    modified: *mut AlifIntT,
) -> AlifIntT {
    let mut i = alifRustC_code_tupleLen(tuple);
    loop {
        i -= 1;
        if i < 0 {
            break;
        }
        let mut v = alifRustC_code_tupleItem(tuple, i);

        if isExactType(v, TYPE_USTR) {
            let w = v;
            let mut slot = v;
            alifRustC_code_ustrInternMortal(&mut slot);
            v = slot;
            if w != v {
                alifRustC_code_tupleSetItem(tuple, i, v);
                if !modified.is_null() {
                    *modified = 1;
                }
            }
        } else if isExactType(v, TYPE_TUPLE) {
            if alifRustCode_internConstants(v, core::ptr::null_mut()) < 0 {
                return -1;
            }
        } else if isExactType(v, TYPE_FROZENSET) {
            let w = v;
            let tmp = alifRustC_code_sequenceToTuple(v);
            if tmp.is_null() {
                return -1;
            }
            let mut tmpModified: AlifIntT = 0;
            if alifRustCode_internConstants(tmp, &mut tmpModified) < 0 {
                alifRustC_code_decref(tmp);
                return -1;
            }
            if tmpModified != 0 {
                v = alifRustC_code_frozenSetNew(tmp);
                if v.is_null() {
                    alifRustC_code_decref(tmp);
                    return -1;
                }
                alifRustC_code_tupleSetItem(tuple, i, v);
                // The tuple no longer holds `w`; the store above did not release it.
                alifRustC_code_decref(w);
                if !modified.is_null() {
                    *modified = 1;
                }
            }
            alifRustC_code_decref(tmp);
        } else if isExactType(v, TYPE_SLICE) {
            let tmp = alifRustC_code_tupleNew(3);
            if tmp.is_null() {
                return -1;
            }
            alifRustC_code_tupleSetItem(
                tmp,
                0,
                alifRustC_code_incref(alifRustC_objects_sliceField(v, 0)),
            );
            alifRustC_code_tupleSetItem(
                tmp,
                1,
                alifRustC_code_incref(alifRustC_objects_sliceField(v, 1)),
            );
            alifRustC_code_tupleSetItem(
                tmp,
                2,
                alifRustC_code_incref(alifRustC_objects_sliceField(v, 2)),
            );
            let mut tmpModified: AlifIntT = 0;
            if alifRustCode_internConstants(tmp, &mut tmpModified) < 0 {
                alifRustC_code_decref(tmp);
                return -1;
            }
            if tmpModified != 0 {
                let slice = v;
                v = alifRustC_code_sliceNew(
                    alifRustC_code_tupleItem(tmp, 0),
                    alifRustC_code_tupleItem(tmp, 1),
                    alifRustC_code_tupleItem(tmp, 2),
                );
                if v.is_null() {
                    alifRustC_code_decref(tmp);
                    return -1;
                }
                alifRustC_code_tupleSetItem(tuple, i, v);
                alifRustC_code_decref(slice);
                if !modified.is_null() {
                    *modified = 1;
                }
            }
            alifRustC_code_decref(tmp);
        }

        // Non-string constants: an immortal, code or exact-string value stays
        // as it is, and a thread may switch the table off for itself.
        if alifRustC_code_isImmortal(v) == 0
            && !isExactType(v, TYPE_CODE)
            && !isExactType(v, TYPE_USTR)
            && alifRustC_code_suppressConstImmortalization() == 0
        {
            let interned = alifRustC_code_internOneConstant(v);
            if interned.is_null() {
                return -1;
            }
            if interned != v {
                alifRustC_code_tupleSetItem(tuple, i, interned);
                // `ALIF_SETREF(v, interned)`: release the value the tuple held.
                alifRustC_code_decref(v);
                if !modified.is_null() {
                    *modified = 1;
                }
            }
        }
    }
    0
}
