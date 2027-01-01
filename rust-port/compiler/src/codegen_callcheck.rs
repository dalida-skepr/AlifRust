//! `check_caller`: a call whose callee cannot be callable is a compile error.
//!
//! The C++ is a switch over eleven `ExprK_` values that returns -1 (the warning is commented
//! out, so the error return is the whole effect). The set is asked from C++ as a table, so the
//! enum is not mirrored here and cannot drift when the C++ side reorders. The decision - which
//! types are rejected - is the loop below.

use core::ffi::c_void;

use crate::AlifIntT;

pub type AlifCompiler = c_void;
pub type ExprTy = *mut c_void;

const REJECTED: usize = 11;

extern "C" {
    fn alifRustC_codegen_callcheckTable(_out: *mut AlifIntT);
    fn alifRustC_codegen_callcheckType(_e: ExprTy) -> AlifIntT;
}

/// `check_caller`. ترجع -1 لو المستدعى لا يمكن نداؤه، و0 خلاف ذلك.
#[no_mangle]
pub unsafe extern "C" fn alifRustCodegen_checkCaller(
    _c: *mut AlifCompiler,
    _e: ExprTy,
) -> AlifIntT {
    let mut t = [0 as AlifIntT; REJECTED];
    alifRustC_codegen_callcheckTable(t.as_mut_ptr());
    let ty = alifRustC_codegen_callcheckType(_e);
    let mut i = 0;
    while i < REJECTED {
        if ty == t[i] {
            return -1;
        }
        i += 1;
    }
    0
}
