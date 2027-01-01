//! `codegen_call`: the order of operations for a call expression.
//!
//! What moved here is the decision, not the emission: validate the keywords, let the
//! method-call optimizer take the node if it can, check the callee, emit it, push the
//! NULL receiver, then hand the argument lists to the call helper. The emission stays
//! in C++ behind six bridges, and none of them branches: each one pulls one field and
//! calls one function. `Location` never crosses the boundary - the two bridges that
//! need it compute it on the C++ side, so Rust never has to mirror a C++ class layout.

use core::ffi::c_void;

use crate::AlifIntT;

pub type AlifCompiler = c_void;
pub type ExprTy = *mut c_void;

extern "C" {
    fn alifRustC_codegen_validateKeywords(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_maybeOptimizeMethodCall(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_checkCaller(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_visitCallFunc(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_pushNull(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_callTail(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
}

/// `codegen_call`. Returns 0 on success or -1, like the C original.
#[no_mangle]
pub unsafe extern "C" fn alifRustCodegen_call(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT {
    if alifRustC_codegen_validateKeywords(_c, _e) < 0 {
        return -1;
    }
    let ret = alifRustC_codegen_maybeOptimizeMethodCall(_c, _e);
    if ret < 0 {
        return -1;
    }
    if ret == 1 {
        return 0;
    }
    if alifRustC_codegen_checkCaller(_c, _e) < 0 {
        return -1;
    }
    if alifRustC_codegen_visitCallFunc(_c, _e) < 0 {
        return -1;
    }
    if alifRustC_codegen_pushNull(_c, _e) < 0 {
        return -1;
    }
    alifRustC_codegen_callTail(_c, _e)
}
