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

use core::ffi::c_void;

extern "C" {
    /// `type->alloc(type, nitems)`, the slot the type carries.
    fn alifRustTypes_alloc(type_: *mut c_void, nitems: isize) -> *mut c_void;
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
