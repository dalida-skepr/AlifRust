//! `codegen_return`: whether the returned value stays on the stack or is loaded as a constant.
//!
//! The decision is `preserve_tos` - a value that is not a constant is visited and left on the
//! stack; a constant is not visited, and its load happens later, next to RETURN_VALUE.
//!
//! `Location` is created, mutated and freed through bridges: `codegen_unwindFBlockStack` takes
//! a `Location*` and **writes through it**, so the location that reaches LOAD_CONST and
//! RETURN_VALUE is not always the one the statement started with. Rust holds the handle and
//! never looks inside it, so no C++ class layout is mirrored here.
//!
//! `codegen_unwindFBlockStack` stays in C++: it owns the f-block walk. It is called with the
//! same flag, which is why the flag has to be decided here and passed down.

use core::ffi::c_void;

use crate::AlifIntT;

pub type AlifCompiler = c_void;
pub type StmtTy = *mut c_void;
pub type Loc = c_void;

extern "C" {
    fn alifRustC_codegen_retHasValue(_s: StmtTy) -> AlifIntT;
    fn alifRustC_codegen_retValIsConstant(_s: StmtTy) -> AlifIntT;
    fn alifRustC_codegen_retValLine(_s: StmtTy) -> AlifIntT;
    fn alifRustC_codegen_retStmtLine(_s: StmtTy) -> AlifIntT;
    fn alifRustC_codegen_locNew(_s: StmtTy, _useValLoc: AlifIntT) -> *mut Loc;
    fn alifRustC_codegen_locFree(_loc: *mut Loc);
    fn alifRustC_codegen_retVisitVal(_c: *mut AlifCompiler, _s: StmtTy) -> AlifIntT;
    fn alifRustC_codegen_retNop(_c: *mut AlifCompiler, _loc: *mut Loc) -> AlifIntT;
    fn alifRustC_codegen_retUnwind(
        _c: *mut AlifCompiler,
        _loc: *mut Loc,
        _preserveTos: AlifIntT,
    ) -> AlifIntT;
    fn alifRustC_codegen_retLoadNone(_c: *mut AlifCompiler, _loc: *mut Loc) -> AlifIntT;
    fn alifRustC_codegen_retLoadConst(_c: *mut AlifCompiler, _s: StmtTy, _loc: *mut Loc)
        -> AlifIntT;
    fn alifRustC_codegen_retReturnValue(_c: *mut AlifCompiler, _loc: *mut Loc) -> AlifIntT;
}

/// `codegen_return`. Returns 0 or -1, like the C original.
#[no_mangle]
pub unsafe extern "C" fn alifRustCodegen_return(_c: *mut AlifCompiler, _s: StmtTy) -> AlifIntT {
    let hasValue = alifRustC_codegen_retHasValue(_s) != 0;
    let preserveTos = hasValue && alifRustC_codegen_retValIsConstant(_s) == 0;

    // `loc` يبدأ بـ`LOC(_s)`؛ الجسر بيعمل نسخة على الكومة عشان `unwind` يكتب فيها.
    let mut loc = alifRustC_codegen_locNew(_s, 0);
    let mut ret: AlifIntT = 0;

    if preserveTos {
        if alifRustC_codegen_retVisitVal(_c, _s) < 0 {
            ret = -1;
        }
    } else if hasValue {
        // القيمة ثابت: الموقع بيتغيّر لموقعها قبل NOP، وما بتتزارش.
        alifRustC_codegen_locFree(loc);
        loc = alifRustC_codegen_locNew(_s, 1);
        if alifRustC_codegen_retNop(_c, loc) < 0 {
            ret = -1;
        }
    }

    if ret == 0
        && (!hasValue
            || alifRustC_codegen_retValLine(_s) != alifRustC_codegen_retStmtLine(_s))
    {
        alifRustC_codegen_locFree(loc);
        loc = alifRustC_codegen_locNew(_s, 0);
        if alifRustC_codegen_retNop(_c, loc) < 0 {
            ret = -1;
        }
    }

    if ret == 0
        && alifRustC_codegen_retUnwind(_c, loc, if preserveTos { 1 } else { 0 }) < 0
    {
        ret = -1;
    }

    // القيمة الثابتة بتتحمَّل، وبعدها `RETURN_VALUE` **دايمًا** - حتى في مسار
    // `preserve_tos` اللي القيمة فيه أصلًا على المكدس.
    if ret == 0 {
        if !hasValue {
            ret = alifRustC_codegen_retLoadNone(_c, loc);
        } else if !preserveTos {
            ret = alifRustC_codegen_retLoadConst(_c, _s, loc);
        }
    }
    if ret == 0 {
        ret = alifRustC_codegen_retReturnValue(_c, loc);
    }

    alifRustC_codegen_locFree(loc);
    ret
}
