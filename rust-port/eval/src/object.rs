//! The object header and type slots, as offsets the Rust loop can read.
//!
//! `AlifObject` carries a thread id, a mutex, local and shared refcounts and a
//! gc byte before the type pointer, so mirroring it field by field would mean
//! mirroring types the port does not touch. Instead the port keeps the few byte
//! offsets it actually reads as named constants, and `layoutcheck.sh` compares
//! every one of them against the C++ compiler before a handler trusts them - the
//! same proof the frame mirror got.

use core::ffi::c_void;

extern "C" {
    /// `ALIFLONG_CHECKEXACT`: `alifLong_isCompact` may only be read on a long.
    fn alifRustC_eval_isLongExact(o: *mut c_void) -> i32;
    fn alifRustC_eval_longType() -> *mut c_void;
    fn alifRustC_eval_listType() -> *mut c_void;
}

/// `offsetof(AlifObject, type)`.
pub const TYPE_OFFSET: usize = 24;
/// `offsetof(AlifTypeObject, asNumber)`.
pub const TYPE_AS_NUMBER: usize = 104;
/// `offsetof(AlifTypeObject, asSequence)`.
pub const TYPE_AS_SEQUENCE: usize = 112;
/// `offsetof(AlifTypeObject, asMapping)`.
pub const TYPE_AS_MAPPING: usize = 120;
/// `offsetof(AlifTypeObject, getAttr)`.
pub const TYPE_GET_ATTR: usize = 80;
/// `offsetof(AlifTypeObject, setAttr)`.
pub const TYPE_SET_ATTR: usize = 88;
/// `offsetof(AlifTypeObject, call)`.
pub const TYPE_CALL: usize = 136;
/// `offsetof(AlifTypeObject, richCompare)`.
pub const TYPE_RICH_COMPARE: usize = 208;
/// `offsetof(AlifNumberMethods, bool_)`.
pub const NUMBER_BOOL: usize = 72;
/// `offsetof(AlifSequenceMethods, length)`.
pub const SEQUENCE_LENGTH: usize = 0;
/// `offsetof(AlifMappingMethods, length)`.
pub const MAPPING_LENGTH: usize = 0;
/// `offsetof(AlifMappingMethods, subscript)`.
pub const MAPPING_SUBSCRIPT: usize = 8;
/// `offsetof(AlifMappingMethods, assSubscript)`.
pub const MAPPING_ASS_SUBSCRIPT: usize = 16;
/// `offsetof(AlifSequenceMethods, item)`.
pub const SEQUENCE_ITEM: usize = 24;
/// `offsetof(AlifLongObject, longValue)`: Alif integers carry a tagged word and
/// the first digit inline, so reading one means understanding that tag, not just
/// loading a number.
pub const LONG_VALUE: usize = 32;
/// `offsetof(AlifLongValue, digit)`.
pub const LONG_DIGIT: usize = 8;
/// `ALIFLONG_NON_SIZE_BITS`: a tag below `2 << 3` means the value is compact,
/// i.e. the number itself sits in `digit[0]` and the tag carries its sign.
pub const LONG_NON_SIZE_BITS: u32 = 3;
/// `ALIFLONG_SIGN_MASK`.
pub const LONG_SIGN_MASK: usize = 3;
/// `ALIF_NSMALLNEGINTS` / `ALIF_NSMALLPOSINTS`: the cached small integers.
pub const SMALL_NEG: isize = 5;
pub const SMALL_POS: isize = 257;

/// The value of a compact integer, or None when the number is stored in digits
/// and the tag has to be decoded instead.
#[inline]
pub unsafe fn compactValue(o: *mut c_void) -> Option<isize> {
    // The tag lives inside a long; reading it off any other object would read
    // whatever bytes happen to sit at that offset and call them an integer.
    if alifRustC_eval_isLongExact(o) == 0 {
        return None;
    }
    let tag = word(o as *const c_void, LONG_VALUE);
    if tag >= (2usize << LONG_NON_SIZE_BITS) {
        return None;
    }
    let digit = *((o as *const u8).add(LONG_VALUE + LONG_DIGIT) as *const u32) as isize;
    let sign = 1 - (tag & LONG_SIGN_MASK) as isize;
    Some(sign * digit)
}

#[inline(always)]
pub fn isImmediate(bits: usize) -> bool {
    bits & 0b111 == 0b010
}

/// The same as `compactValue`, with no call into C++: the type pointer is read
/// straight out of the object and compared with the exact long type, which is
/// what `ALIFLONG_CHECKEXACT` does. Everything else about the tag and digit is
/// identical, so a value this accepts is a value `compactValue` accepts.
#[inline(always)]
pub unsafe fn compactValueFast(o: *mut c_void) -> Option<isize> {
    if o.is_null() {
        return None;
    }
    // A tagged immediate is not a pointer: read the value, never dereference it.
    if isImmediate(o as usize) {
        return Some((o as isize) >> 3);
    }
    let ty = word(o as *const c_void, TYPE_OFFSET);
    if ty != longType() {
        return None;
    }
    let tag = word(o as *const c_void, LONG_VALUE);
    if tag >= (2usize << LONG_NON_SIZE_BITS) {
        return None;
    }
    let digit = *((o as *const u8).add(LONG_VALUE + LONG_DIGIT) as *const u32) as isize;
    let sign = 1 - (tag & LONG_SIGN_MASK) as isize;
    Some(sign * digit)
}

/// The exact list type pointer, cached: a list is the only container the
/// subscript fast path handles.
#[inline(always)]
pub unsafe fn isExactList(o: *mut c_void) -> bool {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static L: AtomicUsize = AtomicUsize::new(0);
    let cached = L.load(Ordering::Relaxed);
    let ty = if cached != 0 {
        cached
    } else {
        let v = alifRustC_eval_listType() as usize;
        L.store(v, Ordering::Relaxed);
        v
    };
    !o.is_null() && word(o as *const c_void, TYPE_OFFSET) == ty
}

#[inline(always)]
unsafe fn longType() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static T: AtomicUsize = AtomicUsize::new(0);
    let cached = T.load(Ordering::Relaxed);
    if cached != 0 {
        return cached;
    }
    let v = alifRustC_eval_longType() as usize;
    T.store(v, Ordering::Relaxed);
    v
}

/// `offsetof(AlifVarObject, objSize)`: the element count of a list, tuple or
/// dict lives right after the object header.
pub const VAR_SIZE: usize = 32;
/// `offsetof(AlifListObject, item)`.
pub const LIST_ITEM: usize = 40;
/// AlifRangeIterObject: the object head, then start, step, len.
pub const RANGE_START: usize = 32;
pub const RANGE_STEP: usize = 40;
pub const RANGE_LEN: usize = 48;
/// `offsetof(AlifListObject, allocated)`.
pub const LIST_ALLOCATED: usize = 48;

/// The binary-op codes `BINARY_OP`'s oparg carries (`Opcode.h`).
pub const NB_ADD: i32 = 0;
pub const NB_MULTIPLY: i32 = 5;
pub const NB_SUBTRACT: i32 = 10;
pub const NB_REMAINDER: i32 = 6;

/// Whether a value can come from the cached small-integer table.
#[inline]
pub fn isSmallInt(v: isize) -> bool {
    v >= -SMALL_NEG && v < SMALL_POS
}

#[inline]
pub unsafe fn word(base: *const c_void, offset: usize) -> usize {
    *((base as *const u8).add(offset) as *const usize)
}

/// `ALIF_TYPE(o)`.
#[inline]
pub unsafe fn typeOf(o: *mut c_void) -> *const c_void {
    word(o as *const c_void, TYPE_OFFSET) as *const c_void
}

/// The `bool_` slot of the object's number methods, or null when the type has
/// no number methods or no truth test.
#[inline]
pub unsafe fn numberBool(o: *mut c_void) -> *const c_void {
    let number = word(typeOf(o), TYPE_AS_NUMBER) as *const c_void;
    if number.is_null() {
        return core::ptr::null();
    }
    word(number, NUMBER_BOOL) as *const c_void
}

/// The `length` slot of the object's mapping methods, or null.
#[inline]
pub unsafe fn mappingLength(o: *mut c_void) -> *const c_void {
    let mapping = word(typeOf(o), TYPE_AS_MAPPING) as *const c_void;
    if mapping.is_null() {
        return core::ptr::null();
    }
    word(mapping, MAPPING_LENGTH) as *const c_void
}

/// The `length` slot of the object's sequence methods, or null.
#[inline]
pub unsafe fn sequenceLength(o: *mut c_void) -> *const c_void {
    let sequence = word(typeOf(o), TYPE_AS_SEQUENCE) as *const c_void;
    if sequence.is_null() {
        return core::ptr::null();
    }
    word(sequence, SEQUENCE_LENGTH) as *const c_void
}

/// Layout numbers for `layoutcheck.cpp`, in the same order as the C++ side.
#[no_mangle]
pub extern "C" fn alifRustEval_objectLayout(out: *mut usize) {
    let v = [
        TYPE_OFFSET,
        TYPE_AS_NUMBER,
        TYPE_AS_SEQUENCE,
        TYPE_AS_MAPPING,
        NUMBER_BOOL,
        SEQUENCE_LENGTH,
        MAPPING_LENGTH,
        TYPE_GET_ATTR,
        TYPE_SET_ATTR,
        TYPE_CALL,
        TYPE_RICH_COMPARE,
        MAPPING_SUBSCRIPT,
        MAPPING_ASS_SUBSCRIPT,
        SEQUENCE_ITEM,
        LONG_VALUE,
        LONG_DIGIT,
        VAR_SIZE,
        LIST_ITEM,
        LIST_ALLOCATED,
        // Read directly by the refcount fast path in evalLoop.rs.
        0,  // OBJ_THREAD_ID
        12, // OBJ_REF_LOCAL
        16, // OBJ_REF_SHARED
        // Read directly by the range-iterator fast path in evalLoop.rs.
        RANGE_START,
        RANGE_STEP,
        RANGE_LEN,
    ];
    unsafe {
        for (i, x) in v.iter().enumerate() {
            *out.add(i) = *x;
        }
    }
}

type Inquiry = unsafe extern "C" fn(*mut c_void) -> i32;
type LenFunc = unsafe extern "C" fn(*mut c_void) -> isize;

/// `alifObject_isTrue`, mirrored exactly: the three singletons first, then the
/// number truth slot, then the mapping length, then the sequence length, and
/// true when a type offers none of them.
pub unsafe fn isTrue(
    o: *mut c_void,
    trueObj: usize,
    falseObj: usize,
    noneObj: usize,
) -> i32 {
    let p = o as usize;
    if p == trueObj {
        return 1;
    }
    if p == falseObj || p == noneObj {
        return 0;
    }
    let boolSlot = numberBool(o);
    if !boolSlot.is_null() {
        let f: Inquiry = core::mem::transmute(boolSlot);
        let res = f(o);
        return if res > 0 { 1 } else { res };
    }
    let mappingLen = mappingLength(o);
    if !mappingLen.is_null() {
        let f: LenFunc = core::mem::transmute(mappingLen);
        let res = f(o);
        return if res > 0 { 1 } else { res as i32 };
    }
    let sequenceLen = sequenceLength(o);
    if !sequenceLen.is_null() {
        let f: LenFunc = core::mem::transmute(sequenceLen);
        let res = f(o);
        return if res > 0 { 1 } else { res as i32 };
    }
    1
}
