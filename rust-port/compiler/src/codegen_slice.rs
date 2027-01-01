//! Two slice predicates from `Codegen.cpp`.
//!
//! Both are pure shape tests on the AST and both run in the type-checking path of the
//! subscript optimiser, so a wrong `bool` here does not crash — it silently sends the
//! compiler down a different codegen route. That is why the witness has to compare
//! program output, not just "it still compiles".
//!
//! The AST stays opaque: the node's kind and the three slice fields come through the
//! bridges in `rust-port/compiler/bridges_codegen.cpp`, and `null` is a meaningful
//! value (an absent bound), not an error.

use core::ffi::c_void;

type AlifIntT = i32;

extern "C" {
    fn alifRustC_codegen_exprKind(e: *mut c_void) -> AlifIntT;
    fn alifRustC_codegen_sliceK() -> AlifIntT;
    fn alifRustC_codegen_constantK() -> AlifIntT;
    fn alifRustC_codegen_sliceLower(e: *mut c_void) -> *mut c_void;
    fn alifRustC_codegen_sliceUpper(e: *mut c_void) -> *mut c_void;
    fn alifRustC_codegen_sliceStep(e: *mut c_void) -> *mut c_void;
}

unsafe fn isConstant(e: *mut c_void) -> bool {
    e.is_null() || alifRustC_codegen_exprKind(e) == alifRustC_codegen_constantK()
}

/// A slice whose lower, upper and step are each either absent or a constant.
#[no_mangle]
pub unsafe extern "C" fn is_constantSlice(s: *mut c_void) -> bool {
    if alifRustC_codegen_exprKind(s) != alifRustC_codegen_sliceK() {
        return false;
    }
    isConstant(alifRustC_codegen_sliceLower(s))
        && isConstant(alifRustC_codegen_sliceUpper(s))
        && isConstant(alifRustC_codegen_sliceStep(s))
}

/// `x[a:b]` with no step and at least one non-constant bound: the two-element slice
/// the optimiser can turn into a pair of loads instead of a slice object.
#[no_mangle]
pub unsafe extern "C" fn shouldApplyTwoElement_sliceOptimization(s: *mut c_void) -> bool {
    !is_constantSlice(s)
        && alifRustC_codegen_exprKind(s) == alifRustC_codegen_sliceK()
        && alifRustC_codegen_sliceStep(s).is_null()
}
