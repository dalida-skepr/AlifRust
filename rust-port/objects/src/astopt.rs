//! طيّ الثوابت في `ASTOpt.cpp` — الدوال الحسابية فقط.
//!
//! هذه الدوال تأخذ كائنات ألف لا عقد شجرة، فلا تحتاج مرآة AST. جسورها في
//! `source/AlifCore/Objects/ASTOpt.cpp` نفسه (الجسور تسكن في الملف الذي تخدمه)،
//! وما كان مشتركًا (`isLong`، `longZero`، `asSizeT`، `numBits`) استُعمل من
//! `rust-port/objects/bridges.cpp` و`rust-port/modules/bridges.cpp`.

use std::ffi::{c_int, c_void};

type P = *mut c_void;

const MAX_INT_SIZE: i64 = 128;
const MAX_COLLECTION_SIZE: i64 = 256;
const MAX_STR_SIZE: i64 = 4096;
const MAX_TOTAL_ITEMS: i64 = 1024;

extern "C" {
    fn alifRustC_astIsLong(v: P) -> c_int;
    fn alifRustC_astLongIsZero(v: P) -> c_int;
    fn alifRustC_astLongIsPositive(v: P) -> c_int;
    fn alifRustC_astLongNumBits(v: P) -> i64;
    fn alifRustC_astLongAsLong(v: P) -> i64;
    fn alifRustC_astLongAsSizeT(v: P) -> i64;
    fn alifRustC_astIsTuple(v: P) -> c_int;
    fn alifRustC_astTupleSize(v: P) -> i64;
    fn alifRustC_astTupleItem(v: P, i: i64) -> P;
    fn alifRustC_astIsUStr(v: P) -> c_int;
    fn alifRustC_astUStrLen(v: P) -> i64;
    fn alifRustC_astIsBytes(v: P) -> c_int;
    fn alifRustC_astBytesSize(v: P) -> i64;
    fn alifRustC_astNumberMultiply(a: P, b: P) -> P;
    fn alifRustC_astNumberPower(a: P, b: P) -> P;
    fn alifRustC_astNumberRemainder(a: P, b: P) -> P;
}

/// `check_complexity(obj, limit)` — ينقص الحدّ بعدد عناصر الـtuple المتداخلة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astCheckComplexity(obj: P, mut limit: i64) -> i64 {
    if alifRustC_astIsTuple(obj) != 0 {
        let size = alifRustC_astTupleSize(obj);
        limit -= size;
        let mut i: i64 = 0;
        while limit >= 0 && i < alifRustC_astTupleSize(obj) {
            limit = alifRustRun_astCheckComplexity(alifRustC_astTupleItem(obj, i), limit);
            i += 1;
        }
    }
    limit
}

/// `safe_multiply(v, w)` — يرفض الضرب الذي ينتج قيمة أضخم من الحدود.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astSafeMultiply(v: P, w: P) -> P {
    if alifRustC_astIsLong(v) != 0
        && alifRustC_astIsLong(w) != 0
        && alifRustC_astLongIsZero(v) == 0
        && alifRustC_astLongIsZero(w) == 0
    {
        let v_bits = alifRustC_astLongNumBits(v);
        let w_bits = alifRustC_astLongNumBits(w);
        if v_bits + w_bits > MAX_INT_SIZE {
            return std::ptr::null_mut();
        }
    } else if alifRustC_astIsLong(v) != 0 && alifRustC_astIsTuple(w) != 0 {
        let size = alifRustC_astTupleSize(w);
        if size != 0 {
            let n = alifRustC_astLongAsLong(v);
            if n < 0 || n > MAX_COLLECTION_SIZE / size {
                return std::ptr::null_mut();
            }
            if n != 0 && alifRustRun_astCheckComplexity(w, MAX_TOTAL_ITEMS / n) < 0 {
                return std::ptr::null_mut();
            }
        }
    } else if alifRustC_astIsLong(v) != 0
        && (alifRustC_astIsUStr(w) != 0 || alifRustC_astIsBytes(w) != 0)
    {
        let size = if alifRustC_astIsUStr(w) != 0 {
            alifRustC_astUStrLen(w)
        } else {
            alifRustC_astBytesSize(w)
        };
        if size != 0 {
            let n = alifRustC_astLongAsLong(v);
            if n < 0 || n > MAX_STR_SIZE / size {
                return std::ptr::null_mut();
            }
        }
    } else if alifRustC_astIsLong(w) != 0
        && (alifRustC_astIsTuple(v) != 0
            || alifRustC_astIsUStr(v) != 0
            || alifRustC_astIsBytes(v) != 0)
    {
        return alifRustRun_astSafeMultiply(w, v);
    }
    alifRustC_astNumberMultiply(v, w)
}

/// `safe_power(v, w)` — يرفض الأسّ الذي ينتج عددًا أضخم من الحد.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astSafePower(v: P, w: P) -> P {
    if alifRustC_astIsLong(v) != 0
        && alifRustC_astIsLong(w) != 0
        && alifRustC_astLongIsZero(v) == 0
        && alifRustC_astLongIsPositive(w) != 0
    {
        let v_bits = alifRustC_astLongNumBits(v);
        let w_bits = alifRustC_astLongAsSizeT(w);
        if w_bits == -1 {
            return std::ptr::null_mut();
        }
        if v_bits as u64 > (MAX_INT_SIZE as u64) / (w_bits as u64) {
            return std::ptr::null_mut();
        }
    }
    alifRustC_astNumberPower(v, w)
}

/// `safe_mod(v, w)` — لا طيّ لـ`%` على النصوص والثمانيات.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astSafeMod(v: P, w: P) -> P {
    if alifRustC_astIsUStr(v) != 0 || alifRustC_astIsBytes(v) != 0 {
        return std::ptr::null_mut();
    }
    alifRustC_astNumberRemainder(v, w)
}


// ── طيّ العوامل الأحادية (fold_unaryOp) ──────────────────────────────────
use crate::ExprMirror;

const EXPR_UNARYOP_K: i32 = 4;
const EXPR_COMPARE_K: i32 = 17;
const EXPR_CONSTANT_K: i32 = 21;

const UNARY_INVERT: i32 = 1;
const UNARY_NOT: i32 = 2;
const UNARY_UADD: i32 = 3;
const UNARY_USUB: i32 = 4;

const CMP_IS: i32 = 7;
const CMP_ISNOT: i32 = 8;
const CMP_IN: i32 = 9;
const CMP_NOTIN: i32 = 10;

extern "C" {
    fn alifRustC_astMemListAdd(m: P, v: P) -> c_int;
    fn alifRustC_astErrClear();
    fn alifRustC_astDecRef(v: P);
    fn alifRustC_astNumInvert(v: P) -> P;
    fn alifRustC_astNumPositive(v: P) -> P;
    fn alifRustC_astNumNegative(v: P) -> P;
    fn alifRustC_astSeqLen(s: P) -> i64;
    fn alifRustC_astSeqGet(s: P, i: i64) -> i64;
    fn alifRustC_astSeqSet(s: P, i: i64, v: i64);
    fn alifRustC_astIsTrue(v: P) -> c_int;
    fn alifRustC_astBoolFromLong(v: c_int) -> P;
    fn alifRustC_astExprSize() -> i64;
}

/// `make_const(node, val, astMem)` — يحوّل العقدة إلى ثابت.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astMakeConst(node: P, val: P, ast_mem: P) -> c_int {
    if val.is_null() {
        alifRustC_astErrClear();
        return 1;
    }
    if alifRustC_astMemListAdd(ast_mem, val) < 0 {
        alifRustC_astDecRef(val);
        return 0;
    }
    let e = node as *mut ExprMirror;
    (*e).kind = EXPR_CONSTANT_K;
    (*e).v.constant.r#type = std::ptr::null_mut();
    (*e).v.constant.val = val;
    1
}

/// `unary_not(v)` — نفي منطقي ككائن.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astUnaryNot(v: P) -> P {
    let r = alifRustC_astIsTrue(v);
    if r < 0 {
        return std::ptr::null_mut();
    }
    alifRustC_astBoolFromLong(if r == 0 { 1 } else { 0 })
}

/// `fold_unaryOp(node, astMem, state)` — يطوي العامل الأحادي إن كان معامله ثابتًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldUnaryOp(node: P, ast_mem: P, _state: P) -> c_int {
    let e = node as *mut ExprMirror;
    let arg = (*e).v.unaryOp.operand;
    let a = arg as *mut ExprMirror;
    if (*a).kind != EXPR_CONSTANT_K {
        if (*e).v.unaryOp.op == UNARY_NOT && (*a).kind == EXPR_COMPARE_K {
            let ops = (*a).v.compare.ops;
            if alifRustC_astSeqLen(ops) == 1 {
                let op = alifRustC_astSeqGet(ops, 0) as i32;
                let new_op = match op {
                    CMP_IS => CMP_ISNOT,
                    CMP_ISNOT => CMP_IS,
                    CMP_IN => CMP_NOTIN,
                    CMP_NOTIN => CMP_IN,
                    _ => 0,
                };
                if new_op != 0 {
                    alifRustC_astSeqSet(ops, 0, new_op as i64);
                    core::ptr::copy_nonoverlapping(
                        arg as *const u8,
                        node as *mut u8,
                        alifRustC_astExprSize() as usize,
                    );
                    return 1;
                }
            }
        }
        return 1;
    }
    let val = (*a).v.constant.val;
    let new_val = match (*e).v.unaryOp.op {
        UNARY_INVERT => alifRustC_astNumInvert(val),
        UNARY_NOT => alifRustRun_astUnaryNot(val),
        UNARY_UADD => alifRustC_astNumPositive(val),
        UNARY_USUB => alifRustC_astNumNegative(val),
        _ => std::ptr::null_mut(),
    };
    alifRustRun_astMakeConst(node, new_val, ast_mem)
}


// ── طيّ العوامل الثنائية (fold_binOp) ────────────────────────────────────
const EXPR_BINOP_K: i32 = 3;
const EXPR_TUPLE_K: i32 = 26;

const OP_ADD: i32 = 1;
const OP_SUB: i32 = 2;
const OP_MULT: i32 = 3;
const OP_DIV: i32 = 4;
const OP_MOD: i32 = 5;
const OP_POW: i32 = 6;
const OP_RSHIFT: i32 = 8;
const OP_BITOR: i32 = 9;
const OP_BITXOR: i32 = 10;
const OP_BITAND: i32 = 11;
const OP_FLOORDIV: i32 = 12;

extern "C" {
    fn alifRustC_astNumAdd(a: P, b: P) -> P;
    fn alifRustC_astNumSub(a: P, b: P) -> P;
    fn alifRustC_astNumTrueDiv(a: P, b: P) -> P;
    fn alifRustC_astNumRShift(a: P, b: P) -> P;
    fn alifRustC_astNumOr(a: P, b: P) -> P;
    fn alifRustC_astNumXor(a: P, b: P) -> P;
    fn alifRustC_astNumAnd(a: P, b: P) -> P;
    fn alifRustC_astNumFloorDiv(a: P, b: P) -> P;
    fn alifRustC_astHasStarred(s: P) -> c_int;
    fn alifRustC_astOptimizeFormat(n: P, f: P, e: P, m: P) -> c_int;
}

/// `fold_binOp(node, astMem, state)` — يطوي عملية ثنائية معاملها الأيسر ثابت.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldBinOp(node: P, ast_mem: P, _state: P) -> c_int {
    let e = node as *mut ExprMirror;
    let lhs = (*e).v.binOp.left;
    let rhs = (*e).v.binOp.right;
    let l = lhs as *mut ExprMirror;
    if (*l).kind != EXPR_CONSTANT_K {
        return 1;
    }
    let lv = (*l).v.constant.val;
    let r = rhs as *mut ExprMirror;
    if (*e).v.binOp.op == OP_MOD
        && (*r).kind == EXPR_TUPLE_K
        && alifRustC_astIsUStr(lv) != 0
        && alifRustC_astHasStarred((*r).v.tuple.elts) == 0
    {
        return alifRustC_astOptimizeFormat(node, lv, (*r).v.tuple.elts, ast_mem);
    }
    if (*r).kind != EXPR_CONSTANT_K {
        return 1;
    }
    let rv = (*r).v.constant.val;
    let new_val = match (*e).v.binOp.op {
        OP_ADD => alifRustC_astNumAdd(lv, rv),
        OP_SUB => alifRustC_astNumSub(lv, rv),
        OP_MULT => alifRustRun_astSafeMultiply(lv, rv),
        OP_DIV => alifRustC_astNumTrueDiv(lv, rv),
        OP_MOD => alifRustRun_astSafeMod(lv, rv),
        OP_POW => alifRustRun_astSafePower(lv, rv),
        OP_RSHIFT => alifRustC_astNumRShift(lv, rv),
        OP_BITOR => alifRustC_astNumOr(lv, rv),
        OP_BITXOR => alifRustC_astNumXor(lv, rv),
        OP_BITAND => alifRustC_astNumAnd(lv, rv),
        OP_FLOORDIV => alifRustC_astNumFloorDiv(lv, rv),
        _ => std::ptr::null_mut(),
    };
    alifRustRun_astMakeConst(node, new_val, ast_mem)
}


// ── fold_iter وfold_compare وmake_constTuple ─────────────────────────────
const EXPR_LIST_K: i32 = 9;
const EXPR_SET_K: i32 = 8;
extern "C" {
    fn alifRustC_astTupleNew(n: i64) -> P;
    fn alifRustC_astTupleSetItem(t: P, i: i64, v: P);
    fn alifRustC_astFrozenSetNew(t: P) -> P;
    fn alifRustC_astRefcntAddN(o: P, n: i64);
}

/// `make_constTuple(elts)` — tuple من ثوابت، أو null لو فيه عنصر غير ثابت.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astMakeConstTuple(elts: P) -> P {
    let n = alifRustC_astSeqLen(elts);
    let mut i: i64 = 0;
    while i < n {
        let e = alifRustC_astSeqGet(elts, i) as *mut ExprMirror;
        if (*e).kind != EXPR_CONSTANT_K {
            return std::ptr::null_mut();
        }
        i += 1;
    }
    let new_val = alifRustC_astTupleNew(n);
    if new_val.is_null() {
        return std::ptr::null_mut();
    }
    let mut k: i64 = 0;
    while k < n {
        let e = alifRustC_astSeqGet(elts, k) as *mut ExprMirror;
        let v = (*e).v.constant.val;
        alifRustC_astRefcntAddN(v, 1);
        alifRustC_astTupleSetItem(new_val, k, v);
        k += 1;
    }
    new_val
}

/// `fold_iter(arg, astMem, state)` — قائمة في `in` تصير tuple، ومجموعة تصير frozenset.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldIter(arg: P, ast_mem: P, _state: P) -> c_int {
    let a = arg as *mut ExprMirror;
    let new_val: P;
    if (*a).kind == EXPR_LIST_K {
        let elts = (*a).v.list.elts;
        if alifRustC_astHasStarred(elts) != 0 {
            return 1;
        }
        let ctx = (*a).v.list.ctx;
        (*a).kind = EXPR_TUPLE_K;
        (*a).v.tuple.elts = elts;
        (*a).v.tuple.ctx = ctx;
        new_val = alifRustRun_astMakeConstTuple(elts);
    } else if (*a).kind == EXPR_SET_K {
        let t = alifRustRun_astMakeConstTuple((*a).v.set.elts);
        new_val = if !t.is_null() {
            let f = alifRustC_astFrozenSetNew(t);
            alifRustC_astDecRef(t);
            f
        } else {
            std::ptr::null_mut()
        };
    } else {
        return 1;
    }
    alifRustRun_astMakeConst(arg, new_val, ast_mem)
}

/// `fold_compare(node, astMem, state)` — يحوّل حرفية `in`/`not in` قبل الطيّ.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldCompare(node: P, ast_mem: P, state: P) -> c_int {
    let e = node as *mut ExprMirror;
    let ops = (*e).v.compare.ops;
    let args = (*e).v.compare.comparators;
    let i = alifRustC_astSeqLen(ops) - 1;
    let op = alifRustC_astSeqGet(ops, i) as i32;
    if op == CMP_IN || op == CMP_NOTIN {
        if alifRustRun_astFoldIter(alifRustC_astSeqGet(args, i) as P, ast_mem, state) == 0 {
            return 0;
        }
    }
    1
}
