//! The C++ struct layout this crate reads directly.
//!
//! A wrong offset here is a wrong answer, not a crash, so every number in this
//! file is checked against the C++ structs by `layoutcheck.cpp` at build time.
//! The values were printed from the C++ (`offsetof`) and are asserted equal on
//! every build; if the C++ struct moves, the check fails before anything runs.
#![allow(dead_code)]

use core::ffi::c_void;

/// `offsetof(AlifObject, type)`, and `sizeof(AlifObject)`.
pub const TYPE_OFFSET: usize = 24;
pub const OBJECT_SIZE: usize = 32;

/// `offsetof(AlifTypeObject, basicSize | itemSize | flags | alloc)`.
pub const BASIC_SIZE: usize = 48;
pub const ITEM_SIZE: usize = 56;
pub const FLAGS: usize = 176;
pub const ALLOC: usize = 312;
pub const BASE: usize = 264;
pub const MRO: usize = 352;

/// `offsetof(AlifVarObject, objSize)` and `offsetof(AlifTupleObject, item)`.
pub const VAR_SIZE: usize = 32;
pub const TUPLE_ITEM: usize = 40;

/// `AlifMemberDef`: name, type, offset, flags.
pub const MEMBER_SIZE: usize = 32;
pub const MEMBER_TYPE: usize = 8;
pub const MEMBER_OFFSET: usize = 16;
pub const MEMBER_FLAGS: usize = 24;

/// `TypeCacheEntry`: version, sequence, name, value. The attribute cache probe
/// reads these fields directly, so their offsets are checked, not assumed.
pub const CACHE_ENTRY_SIZE: usize = 24;
pub const CACHE_ENTRY_VERSION: usize = 0;
pub const CACHE_ENTRY_SEQUENCE: usize = 4;
pub const CACHE_ENTRY_NAME: usize = 8;
pub const CACHE_ENTRY_VALUE: usize = 16;

/// `MCACHE_SIZE_EXP`: the table is `1 << 12` entries.
pub const MCACHE_SIZE_EXP: usize = 12;

/// `AlifTypeObject::versionTag`.
pub const TYPE_VERSION_TAG: usize = 384;

/// Slots `inherit_special` copies from the base type.
pub const TYPE_TRAVERSE: usize = 192;
pub const TYPE_WEAK_LIST_OFFSET: usize = 216;
pub const TYPE_DICT_OFFSET: usize = 296;

/// `ALIF_T_OBJECT_EX` and `ALIF_READONLY`.
pub const T_OBJECT_EX: i32 = 16;
pub const READONLY: i32 = 1;

/// `ALIF_TPFLAGS_*` as printed by the same program.
pub const TPFLAGS_PREHEADER: u64 = 24;
pub const TPFLAGS_INLINE_VALUES: u64 = 4;
pub const TPFLAGS_HAVE_GC: u64 = 16384;
pub const TPFLAGS_MATCH_SELF: u64 = 1 << 22;
pub const TPFLAGS_ITEMS_AT_END: u64 = 1 << 23;

pub const SIZEOF_VOID_P: usize = 8;

/// `alifType_hasFeature`: an atomic relaxed load of `flags`.
#[inline(always)]
pub unsafe fn flags(type_: *mut c_void) -> u64 {
    use core::sync::atomic::{AtomicU64, Ordering};
    (&*(type_ as *const u8).add(FLAGS).cast::<AtomicU64>()).load(Ordering::Relaxed)
}

#[inline(always)]
pub unsafe fn hasFeature(type_: *mut c_void, feature: u64) -> bool {
    flags(type_) & feature != 0
}

#[inline(always)]
pub unsafe fn basicSize(type_: *mut c_void) -> usize {
    *(type_ as *const u8).add(BASIC_SIZE).cast::<usize>()
}

#[inline(always)]
pub unsafe fn itemSize(type_: *mut c_void) -> isize {
    *(type_ as *const u8).add(ITEM_SIZE).cast::<isize>()
}

/// `ALIF_SIZE_ROUND_UP(n, a)`.
#[inline(always)]
pub const fn roundUp(n: usize, a: usize) -> usize {
    (n + (a - 1)) & !(a - 1)
}

/// `alifObject_varSize`: basic size plus the items, rounded to a pointer.
#[inline(always)]
pub unsafe fn varSize(type_: *mut c_void, nitems: isize) -> usize {
    roundUp(basicSize(type_) + (nitems as usize) * (itemSize(type_) as usize), SIZEOF_VOID_P)
}

/// `ALIF_SIZE(ob)` on a var object: the member count for a heap type.
#[inline(always)]
pub unsafe fn varCount(o: *mut c_void) -> isize {
    *(o as *const u8).add(VAR_SIZE).cast::<isize>()
}

/// `alifType_preHeaderSize`: two pointers when the type asks for a pre-header.
#[inline(always)]
pub unsafe fn typeOf(o: *mut c_void) -> *mut c_void {
    *(o as *const u8).add(TYPE_OFFSET).cast::<*mut c_void>()
}

#[inline(always)]
pub unsafe fn mro(type_: *mut c_void) -> *mut c_void {
    *(type_ as *const u8).add(MRO).cast::<*mut c_void>()
}

#[inline(always)]
pub unsafe fn base(type_: *mut c_void) -> *mut c_void {
    *(type_ as *const u8).add(BASE).cast::<*mut c_void>()
}

#[inline(always)]
pub unsafe fn tupleLen(t: *mut c_void) -> isize {
    *(t as *const u8).add(VAR_SIZE).cast::<isize>()
}

#[inline(always)]
pub unsafe fn tupleItem(t: *mut c_void, i: usize) -> *mut c_void {
    *((t as *const u8).add(TUPLE_ITEM) as *const *mut c_void).add(i)
}

/// `alifType_preHeaderSize`: two pointers when the type asks for a pre-header.
#[inline(always)]
pub unsafe fn preHeaderSize(type_: *mut c_void) -> usize {
    if hasFeature(type_, TPFLAGS_PREHEADER) { 2 * SIZEOF_VOID_P } else { 0 }
}

/// The numbers `layoutcheck.cpp` compares against the C++ structs.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_layout(out: *mut usize) {
    let v = [
        OBJECT_SIZE as usize,
        TYPE_OFFSET,
        BASIC_SIZE,
        ITEM_SIZE,
        FLAGS,
        ALLOC,
        TPFLAGS_PREHEADER as usize,
        TPFLAGS_INLINE_VALUES as usize,
        TPFLAGS_HAVE_GC as usize,
        SIZEOF_VOID_P,
        BASE,
        MRO,
        VAR_SIZE,
        TUPLE_ITEM,
        MEMBER_SIZE,
        MEMBER_TYPE,
        MEMBER_OFFSET,
        MEMBER_FLAGS,
        CACHE_ENTRY_SIZE,
        CACHE_ENTRY_VERSION,
        CACHE_ENTRY_SEQUENCE,
        CACHE_ENTRY_NAME,
        CACHE_ENTRY_VALUE,
        TYPE_VERSION_TAG,
        TYPE_TRAVERSE,
        TYPE_WEAK_LIST_OFFSET,
        TYPE_DICT_OFFSET,
    ];
    for (k, n) in v.iter().enumerate() {
        *out.add(k) = *n;
    }
}
