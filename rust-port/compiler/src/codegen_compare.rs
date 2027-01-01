//! `codegen_addCompare`: which opcode a comparison operator compiles to.
//!
//! The switch is the logic, and it lives here. Everything numeric - the `CmpOp_`
//! values, the opcodes, the comparison codes and the mask table - is asked from C++
//! through three one-line bridges, so no enum or table is mirrored in Rust and none
//! can drift when the C++ side reorders. `Location` never crosses: the pointer Rust
//! receives is forwarded back untouched to the emit bridge.

use core::ffi::c_void;

use crate::AlifIntT;
use crate::AlifSizeT;

pub type AlifCompiler = c_void;

extern "C" {
    fn alifRustC_codegen_cmpTable(_out: *mut AlifIntT);
    fn alifRustC_codegen_compareMask(_cmp: AlifIntT) -> AlifIntT;
    fn alifRustC_codegen_addOpI(
        _c: *mut AlifCompiler,
        _op: AlifIntT,
        _arg: AlifSizeT,
        _loc: *mut c_void,
    ) -> AlifIntT;
}

// مواضع الجدول اللي بتملأه `alifRustC_codegen_cmpTable`.
const CMP_EQUAL: usize = 0;
const CMP_NOT_EQ: usize = 1;
const CMP_LT: usize = 2;
const CMP_LT_EQ: usize = 3;
const CMP_GT: usize = 4;
const CMP_GT_EQ: usize = 5;
const CMP_IS: usize = 6;
const CMP_IS_NOT: usize = 7;
const CMP_IN: usize = 8;
const CMP_NOT_IN: usize = 9;
const OP_IS_OP: usize = 10;
const OP_CONTAINS_OP: usize = 11;
const OP_COMPARE_OP: usize = 12;
const CODE_LT: usize = 13;
const CODE_LE: usize = 14;
const CODE_EQ: usize = 15;
const CODE_NE: usize = 16;
const CODE_GT: usize = 17;
const CODE_GE: usize = 18;
const TABLE_LEN: usize = 19;

/// `codegen_addCompare`. Returns 0 or -1, like the C original.
#[no_mangle]
pub unsafe extern "C" fn alifRustCodegen_addCompare(
    _c: *mut AlifCompiler,
    _loc: *mut c_void,
    _op: AlifIntT,
) -> AlifIntT {
    let mut t = [0 as AlifIntT; TABLE_LEN];
    alifRustC_codegen_cmpTable(t.as_mut_ptr());

    let cmp: AlifIntT;
    if _op == t[CMP_IS] {
        return alifRustC_codegen_addOpI(_c, t[OP_IS_OP], 0, _loc);
    } else if _op == t[CMP_IS_NOT] {
        return alifRustC_codegen_addOpI(_c, t[OP_IS_OP], 1, _loc);
    } else if _op == t[CMP_IN] {
        return alifRustC_codegen_addOpI(_c, t[OP_CONTAINS_OP], 0, _loc);
    } else if _op == t[CMP_NOT_IN] {
        return alifRustC_codegen_addOpI(_c, t[OP_CONTAINS_OP], 1, _loc);
    } else if _op == t[CMP_EQUAL] {
        cmp = t[CODE_EQ];
    } else if _op == t[CMP_NOT_EQ] {
        cmp = t[CODE_NE];
    } else if _op == t[CMP_LT] {
        cmp = t[CODE_LT];
    } else if _op == t[CMP_LT_EQ] {
        cmp = t[CODE_LE];
    } else if _op == t[CMP_GT] {
        cmp = t[CODE_GT];
    } else if _op == t[CMP_GT_EQ] {
        cmp = t[CODE_GE];
    } else {
        // `ALIF_UNREACHABLE` في الأصل: لا وصول هنا من الشجرة.
        return -1;
    }
    let mask = alifRustC_codegen_compareMask(cmp);
    alifRustC_codegen_addOpI(_c, t[OP_COMPARE_OP], ((cmp << 5) | mask) as AlifSizeT, _loc)
}
