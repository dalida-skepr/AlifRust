//! TypeObject: the first slice. Creation and allocation only - no MRO, no type
//! cache, no managed static types. Those stay in C++ until their own slice, and
//! every function here has its C++ original reachable as <name>_cpp.
//!
//! The rule that cost three attempts on the dict path applies from the first
//! line: a stack slot's bits are not always a bare pointer, and a reference that
//! comes back from C++ may be borrowed. Nothing here invents a reference.
//!
//! `layout` holds the C++ offsets this crate is allowed to read, checked against
//! the structs by layoutcheck.sh on every build. It is here for the next slice:
//! the allocation functions below it were ported, measured 1.4-4.9% slower than
//! the C++ (see NOTES), and went back to C++ until the allocator itself moves.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

mod layout;

use layout as L;

use core::ffi::c_void;

extern "C" {
    /// `type->alloc(type, nitems)`, the slot the type carries.
    fn alifRustTypes_alloc(type_: *mut c_void, nitems: isize) -> *mut c_void;
    /// `&_alifBaseObjectType_`, the root of every chain.
    fn alifRustTypes_baseObjectType() -> *mut c_void;
}

/// `alifType_genericNew`: the default tp_new, which is the type's own allocator
/// with no items. The C++ is one line and so is this.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_alifType_genericNew(
    type_: *mut c_void,
    _args: *mut c_void,
    _kwds: *mut c_void,
) -> *mut c_void {
    alifRustTypes_alloc(type_, 0)
}

/// `typeIsSubType_baseChain`: walk `base` until it runs out, then the answer is
/// whether the second type is the root object type.
#[inline]
unsafe fn baseChain(a: *mut c_void, b: *mut c_void) -> i32 {
    let mut a = a;
    loop {
        if a == b {
            return 1;
        }
        a = L::base(a);
        if a.is_null() {
            break;
        }
    }
    if b == alifRustTypes_baseObjectType() { 1 } else { 0 }
}

/// `isSubType_withMro`: the mro tuple decides when there is one, and the base
/// chain decides while a type is still being built.
#[inline]
unsafe fn isSubTypeWithMro(mro: *mut c_void, a: *mut c_void, b: *mut c_void) -> i32 {
    if !mro.is_null() {
        let n = L::tupleLen(mro);
        let mut i = 0;
        while i < n {
            if L::tupleItem(mro, i as usize) == b {
                return 1;
            }
            i += 1;
        }
        0
    } else {
        baseChain(a, b)
    }
}

/// `alifType_isSubType`: no allocation, no cache, one tuple walk.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_alifType_isSubType(
    a: *mut c_void,
    b: *mut c_void,
) -> i32 {
    isSubTypeWithMro(L::mro(a), a, b)
}
