//! `codegen_decorators` and `codegen_applyDecorators`: the two halves of a decorator list.
//!
//! The decorators are visited in source order (each visit leaves one callable on the stack)
//! and applied in **reverse** order (the innermost decorator is applied first). The order is
//! the logic, and it lives here; the bridges only read an element, visit it, or emit `CALL 0`
//! at that element's own location.

use core::ffi::c_void;

use crate::AlifIntT;
use crate::AlifSizeT;

pub type AlifCompiler = c_void;
pub type ExprSeq = c_void;
pub type ExprTy = *mut c_void;

extern "C" {
    fn alifRustC_codegen_decoLen(_seq: *mut ExprSeq) -> AlifSizeT;
    fn alifRustC_codegen_decoGet(_seq: *mut ExprSeq, _i: AlifSizeT) -> ExprTy;
    fn alifRustC_codegen_decoVisit(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_decoCall(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
}

/// `codegen_decorators`: زيارة الزخارف بترتيب المصدر. ترجع 0 أو -1.
#[no_mangle]
pub unsafe extern "C" fn alifRustCodegen_decorators(
    _c: *mut AlifCompiler,
    _decos: *mut ExprSeq,
) -> AlifIntT {
    if _decos.is_null() {
        return 0;
    }
    let n = alifRustC_codegen_decoLen(_decos);
    let mut i: AlifSizeT = 0;
    while i < n {
        if alifRustC_codegen_decoVisit(_c, alifRustC_codegen_decoGet(_decos, i)) < 0 {
            return -1;
        }
        i += 1;
    }
    0
}

/// `codegen_applyDecorators`: تطبيق الزخارف بترتيب معكوس. ترجع 0 أو -1.
#[no_mangle]
pub unsafe extern "C" fn alifRustCodegen_applyDecorators(
    _c: *mut AlifCompiler,
    _decos: *mut ExprSeq,
) -> AlifIntT {
    if _decos.is_null() {
        return 0;
    }
    let mut i = alifRustC_codegen_decoLen(_decos) - 1;
    while i > -1 {
        if alifRustC_codegen_decoCall(_c, alifRustC_codegen_decoGet(_decos, i)) < 0 {
            return -1;
        }
        i -= 1;
    }
    0
}
