//! `codegen_compare`: one comparison, or a chain of them.
//!
//! A single comparison is: left, right, COMPARE_OP. A chain (`أ < ب < ج`) evaluates each
//! middle operand once, keeps it with SWAP/COPY, and short-circuits on the first false one,
//! which is the loop and the two labels ported here. The label handles and the `Location` are
//! opaque pointers made and freed through bridges, so no C++ struct is mirrored in Rust.

use core::ffi::c_void;

use crate::AlifIntT;
use crate::AlifSizeT;

pub type AlifCompiler = c_void;
pub type ExprTy = *mut c_void;
pub type Loc = c_void;
pub type Label = c_void;

extern "C" {
    fn alifRustC_codegen_cmpCheck(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_cmpLeft(_e: ExprTy) -> ExprTy;
    fn alifRustC_codegen_cmpOpsLen(_e: ExprTy) -> AlifSizeT;
    fn alifRustC_codegen_cmpOpAt(_e: ExprTy, _i: AlifSizeT) -> AlifIntT;
    fn alifRustC_codegen_cmpGet(_e: ExprTy, _i: AlifSizeT) -> ExprTy;
    fn alifRustC_codegen_chainTable(_out: *mut AlifIntT);
    fn alifRustC_codegen_chainLocOf(_e: ExprTy) -> *mut Loc;
    fn alifRustC_codegen_chainLocFree(_loc: *mut Loc);
    fn alifRustC_codegen_chainNoLocation() -> *mut Loc;
    fn alifRustC_codegen_chainVisit(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_chainAddOp(_c: *mut AlifCompiler, _op: AlifIntT, _loc: *mut Loc) -> AlifIntT;
    fn alifRustC_codegen_chainAddOpI(
        _c: *mut AlifCompiler,
        _op: AlifIntT,
        _arg: AlifSizeT,
        _loc: *mut Loc,
    ) -> AlifIntT;
    fn alifRustCodegen_addCompare(
        _c: *mut AlifCompiler,
        _loc: *mut Loc,
        _op: AlifIntT,
    ) -> AlifIntT;
    fn alifRustC_codegen_labelNew(_c: *mut AlifCompiler) -> *mut Label;
    fn alifRustC_codegen_labelFree(_l: *mut Label);
    fn alifRustC_codegen_addOpJump(
        _c: *mut AlifCompiler,
        _loc: *mut Loc,
        _op: AlifIntT,
        _l: *mut Label,
    ) -> AlifIntT;
    fn alifRustC_codegen_useLabel(_c: *mut AlifCompiler, _l: *mut Label) -> AlifIntT;
}

// مواضع الجدول اللي بتملأه `alifRustC_codegen_chainTable`.
const OP_SWAP: usize = 0;
const OP_COPY: usize = 1;
const OP_TO_BOOL: usize = 2;
const OP_POP_JUMP_IF_FALSE: usize = 3;
const OP_JUMP_NO_INTERRUPT: usize = 4;
const OP_POP_TOP: usize = 5;

/// `codegen_compare`. ترجع 0 أو -1.
#[no_mangle]
pub unsafe extern "C" fn alifRustCodegen_compare(
    _c: *mut AlifCompiler,
    _e: ExprTy,
) -> AlifIntT {
    let loc = alifRustC_codegen_chainLocOf(_e);
    let mut t = [0 as AlifIntT; 6];
    alifRustC_codegen_chainTable(t.as_mut_ptr());

    let mut ret = alifRustC_codegen_cmpCheck(_c, _e);
    if ret == 0 {
        ret = alifRustC_codegen_chainVisit(_c, alifRustC_codegen_cmpLeft(_e));
    }
    let n = alifRustC_codegen_cmpOpsLen(_e) - 1;
    if ret == 0 {
        if n == 0 {
            if alifRustC_codegen_chainVisit(_c, alifRustC_codegen_cmpGet(_e, 0)) < 0 {
                ret = -1;
            } else {
                ret = alifRustCodegen_addCompare(_c, loc, alifRustC_codegen_cmpOpAt(_e, 0));
            }
        } else {
            let cleanup = alifRustC_codegen_labelNew(_c);
            if cleanup.is_null() {
                ret = -1;
            } else {
                let mut i: AlifSizeT = 0;
                while i < n && ret == 0 {
                    if alifRustC_codegen_chainVisit(_c, alifRustC_codegen_cmpGet(_e, i)) < 0
                        || alifRustC_codegen_chainAddOpI(_c, t[OP_SWAP], 2, loc) < 0
                        || alifRustC_codegen_chainAddOpI(_c, t[OP_COPY], 2, loc) < 0
                        || alifRustCodegen_addCompare(
                            _c,
                            loc,
                            alifRustC_codegen_cmpOpAt(_e, i),
                        ) < 0
                        || alifRustC_codegen_chainAddOpI(_c, t[OP_COPY], 1, loc) < 0
                        || alifRustC_codegen_chainAddOp(_c, t[OP_TO_BOOL], loc) < 0
                        || alifRustC_codegen_addOpJump(
                            _c,
                            loc,
                            t[OP_POP_JUMP_IF_FALSE],
                            cleanup,
                        ) < 0
                        || alifRustC_codegen_chainAddOp(_c, t[OP_POP_TOP], loc) < 0
                    {
                        ret = -1;
                    }
                    i += 1;
                }
                if ret == 0 {
                    if alifRustC_codegen_chainVisit(_c, alifRustC_codegen_cmpGet(_e, n)) < 0 {
                        ret = -1;
                    } else if alifRustCodegen_addCompare(
                        _c,
                        loc,
                        alifRustC_codegen_cmpOpAt(_e, n),
                    ) < 0
                    {
                        ret = -1;
                    }
                }
                if ret == 0 {
                    let end = alifRustC_codegen_labelNew(_c);
                    if end.is_null() {
                        ret = -1;
                    } else {
                        if alifRustC_codegen_addOpJump(
                            _c,
                            alifRustC_codegen_chainNoLocation(),
                            t[OP_JUMP_NO_INTERRUPT],
                            end,
                        ) < 0
                            || alifRustC_codegen_useLabel(_c, cleanup) < 0
                            || alifRustC_codegen_chainAddOpI(_c, t[OP_SWAP], 2, loc) < 0
                            || alifRustC_codegen_chainAddOp(_c, t[OP_POP_TOP], loc) < 0
                            || alifRustC_codegen_useLabel(_c, end) < 0
                        {
                            ret = -1;
                        }
                        alifRustC_codegen_labelFree(end);
                    }
                }
                alifRustC_codegen_labelFree(cleanup);
            }
        }
    }
    alifRustC_codegen_chainLocFree(loc);
    ret
}
