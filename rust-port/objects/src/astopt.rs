//! طيّ الثوابت في `ASTOpt.cpp` — الدوال الحسابية فقط.
//!
//! هذه الدوال تأخذ كائنات ألف لا عقد شجرة، فلا تحتاج مرآة AST. جسورها في
//! `source/AlifCore/Objects/ASTOpt.cpp` نفسه (الجسور تسكن في الملف الذي تخدمه)،
//! وما كان مشتركًا (`isLong`، `longZero`، `asSizeT`، `numBits`) استُعمل من
//! `rust-port/objects/bridges.cpp` و`rust-port/modules/bridges.cpp`.

use std::ffi::{c_char, c_int, c_void};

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


// ── الزائر: astFold_expr وfold_tuple وfold_subScr ────────────────────────
const EXPR_BOOLOP_K: i32 = 1;
const EXPR_NAMEDEXPR_K: i32 = 2;
const EXPR_IFEXPR_K: i32 = 5;
const EXPR_LAMBDA_K: i32 = 6;
const EXPR_DICT_K: i32 = 7;
const EXPR_SET_K2: i32 = 8;
const EXPR_LIST_K2: i32 = 9;
const EXPR_DICTCOMP_K: i32 = 10;
const EXPR_SETCOMP_K: i32 = 11;
const EXPR_LISTCOMP_K: i32 = 12;
const EXPR_AWAIT_K: i32 = 14;
const EXPR_YIELD_K: i32 = 15;
const EXPR_YIELDFROM_K: i32 = 16;
const EXPR_COMPARE_K2: i32 = 17;
const EXPR_CALL_K: i32 = 18;
const EXPR_FORMATTEDVAL_K: i32 = 19;
const EXPR_JOINSTR_K: i32 = 20;
const EXPR_ATTRIBUTE_K: i32 = 22;
const EXPR_SUBSCR_K: i32 = 23;
const EXPR_STAR_K: i32 = 24;
const EXPR_NAME_K: i32 = 25;
const EXPR_TUPLE_K2: i32 = 26;
const EXPR_SLICE_K: i32 = 27;
const CTX_LOAD: i32 = 1;

extern "C" {
    fn alifRustC_astEnterRecursive(st: P) -> c_int;
    fn alifRustC_astLeaveRecursive(st: P);
    fn alifRustC_astOptimizeLevel(st: P) -> c_int;
    fn alifRustC_astUStrEqAscii(s: P, p: *const c_char) -> c_int;
    fn alifRustC_astGetItem(a: P, b: P) -> P;
    fn alifRustC_astFoldKeyword(k: P, ctx: P, st: P) -> c_int;
    fn alifRustC_astFoldArguments(a: P, ctx: P, st: P) -> c_int;
    fn alifRustC_astFoldComprehension(c: P, ctx: P, st: P) -> c_int;
}

unsafe fn fold_seq(elts: P, ctx: P, st: P) -> c_int {
    let n = alifRustC_astSeqLen(elts);
    let mut i: i64 = 0;
    while i < n {
        let elt = alifRustC_astSeqGet(elts, i) as P;
        if !elt.is_null() && alifRustRun_astFoldExpr(elt, ctx, st) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

unsafe fn fold_opt(node: P, ctx: P, st: P) -> c_int {
    if node.is_null() {
        return 1;
    }
    alifRustRun_astFoldExpr(node, ctx, st)
}

/// `fold_tuple(node, astMem, state)`
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldTuple(node: P, ast_mem: P, _st: P) -> c_int {
    let e = node as *mut ExprMirror;
    if (*e).v.tuple.ctx != CTX_LOAD {
        return 1;
    }
    let new_val = alifRustRun_astMakeConstTuple((*e).v.tuple.elts);
    alifRustRun_astMakeConst(node, new_val, ast_mem)
}

/// `fold_subScr(node, astMem, state)`
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldSubScr(node: P, ast_mem: P, _st: P) -> c_int {
    let e = node as *mut ExprMirror;
    let arg = (*e).v.subScript.val;
    let idx = (*e).v.subScript.slice;
    let a = arg as *mut ExprMirror;
    let i = idx as *mut ExprMirror;
    if (*e).v.subScript.ctx != CTX_LOAD
        || (*a).kind != EXPR_CONSTANT_K
        || (*i).kind != EXPR_CONSTANT_K
    {
        return 1;
    }
    let new_val = alifRustC_astGetItem((*a).v.constant.val, (*i).v.constant.val);
    alifRustRun_astMakeConst(node, new_val, ast_mem)
}

/// `astFold_expr(node, ctx, state)` — الزائر.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldExpr(node: P, ctx: P, st: P) -> c_int {
    if alifRustC_astEnterRecursive(st) == 0 {
        return 0;
    }
    let e = node as *mut ExprMirror;
    let ok = match (*e).kind {
        EXPR_BOOLOP_K => fold_seq((*e).v.boolOp.vals, ctx, st),
        EXPR_BINOP_K => {
            let a = alifRustRun_astFoldExpr((*e).v.binOp.left, ctx, st);
            if a == 0 { return 0; }
            let b = alifRustRun_astFoldExpr((*e).v.binOp.right, ctx, st);
            if b == 0 { return 0; }
            alifRustRun_astFoldBinOp(node, ctx, st)
        }
        EXPR_UNARYOP_K => {
            if alifRustRun_astFoldExpr((*e).v.unaryOp.operand, ctx, st) == 0 { return 0; }
            alifRustRun_astFoldUnaryOp(node, ctx, st)
        }
        EXPR_LAMBDA_K => {
            if alifRustC_astFoldArguments((*e).v.lambda.args, ctx, st) == 0 { return 0; }
            if alifRustRun_astFoldExpr((*e).v.lambda.body, ctx, st) == 0 { return 0; }
            1
        }
        EXPR_IFEXPR_K => {
            if alifRustRun_astFoldExpr((*e).v.ifExpr.condition, ctx, st) == 0 { return 0; }
            if alifRustRun_astFoldExpr((*e).v.ifExpr.body, ctx, st) == 0 { return 0; }
            if alifRustRun_astFoldExpr((*e).v.ifExpr.else_, ctx, st) == 0 { return 0; }
            1
        }
        EXPR_DICT_K => {
            if fold_seq((*e).v.dict.keys, ctx, st) == 0 { return 0; }
            fold_seq((*e).v.dict.vals, ctx, st)
        }
        EXPR_SET_K2 => fold_seq((*e).v.set.elts, ctx, st),
        EXPR_LISTCOMP_K => {
            if alifRustRun_astFoldExpr((*e).v.listComp.elt, ctx, st) == 0 { return 0; }
            fold_comp((*e).v.listComp.generators, ctx, st)
        }
        EXPR_SETCOMP_K => {
            if alifRustRun_astFoldExpr((*e).v.setComp.elts, ctx, st) == 0 { return 0; }
            fold_comp((*e).v.setComp.generators, ctx, st)
        }
        EXPR_DICTCOMP_K => {
            if alifRustRun_astFoldExpr((*e).v.dictComp.key, ctx, st) == 0 { return 0; }
            if alifRustRun_astFoldExpr((*e).v.dictComp.val, ctx, st) == 0 { return 0; }
            fold_comp((*e).v.dictComp.generators, ctx, st)
        }
        EXPR_AWAIT_K => alifRustRun_astFoldExpr((*e).v.r#await.val, ctx, st),
        EXPR_YIELD_K => fold_opt((*e).v.r#yield.val, ctx, st),
        EXPR_YIELDFROM_K => alifRustRun_astFoldExpr((*e).v.yieldFrom.val, ctx, st),
        EXPR_COMPARE_K2 => {
            if alifRustRun_astFoldExpr((*e).v.compare.left, ctx, st) == 0 { return 0; }
            if fold_seq((*e).v.compare.comparators, ctx, st) == 0 { return 0; }
            alifRustRun_astFoldCompare(node, ctx, st)
        }
        EXPR_CALL_K => {
            if alifRustRun_astFoldExpr((*e).v.call.func, ctx, st) == 0 { return 0; }
            if fold_seq((*e).v.call.args, ctx, st) == 0 { return 0; }
            let kw = (*e).v.call.keywords;
            let n = alifRustC_astSeqLen(kw);
            let mut i: i64 = 0;
            while i < n {
                let k = alifRustC_astSeqGet(kw, i) as P;
                if !k.is_null() && alifRustC_astFoldKeyword(k, ctx, st) == 0 { return 0; }
                i += 1;
            }
            1
        }
        EXPR_FORMATTEDVAL_K => {
            if alifRustRun_astFoldExpr((*e).v.formattedValue.val, ctx, st) == 0 { return 0; }
            fold_opt((*e).v.formattedValue.formatSpec, ctx, st)
        }
        EXPR_JOINSTR_K => fold_seq((*e).v.joinStr.vals, ctx, st),
        EXPR_ATTRIBUTE_K => alifRustRun_astFoldExpr((*e).v.attribute.val, ctx, st),
        EXPR_SUBSCR_K => {
            if alifRustRun_astFoldExpr((*e).v.subScript.val, ctx, st) == 0 { return 0; }
            if alifRustRun_astFoldExpr((*e).v.subScript.slice, ctx, st) == 0 { return 0; }
            alifRustRun_astFoldSubScr(node, ctx, st)
        }
        EXPR_STAR_K => alifRustRun_astFoldExpr((*e).v.star.val, ctx, st),
        EXPR_SLICE_K => {
            if fold_opt((*e).v.slice.lower, ctx, st) == 0 { return 0; }
            if fold_opt((*e).v.slice.upper, ctx, st) == 0 { return 0; }
            fold_opt((*e).v.slice.step, ctx, st)
        }
        EXPR_LIST_K2 => fold_seq((*e).v.list.elts, ctx, st),
        EXPR_TUPLE_K2 => {
            if fold_seq((*e).v.tuple.elts, ctx, st) == 0 { return 0; }
            alifRustRun_astFoldTuple(node, ctx, st)
        }
        EXPR_NAME_K => {
            if (*e).v.name.ctx == CTX_LOAD
                && alifRustC_astUStrEqAscii((*e).v.name.name, c"__debug__".as_ptr()) != 0
            {
                alifRustC_astLeaveRecursive(st);
                let opt = alifRustC_astOptimizeLevel(st);
                let b = alifRustC_astBoolFromLong(if opt != 0 { 0 } else { 1 });
                return alifRustRun_astMakeConst(node, b, ctx);
            }
            1
        }
        EXPR_NAMEDEXPR_K => alifRustRun_astFoldExpr((*e).v.namedExpr.val, ctx, st),
        EXPR_CONSTANT_K => 1,
        _ => 1,
    };
    alifRustC_astLeaveRecursive(st);
    ok
}

unsafe fn fold_comp(gens: P, ctx: P, st: P) -> c_int {
    let n = alifRustC_astSeqLen(gens);
    let mut i: i64 = 0;
    while i < n {
        let g = alifRustC_astSeqGet(gens, i) as P;
        if !g.is_null() && alifRustC_astFoldComprehension(g, ctx, st) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}


// ── astFold_stmt (زائر الجمل) ────────────────────────────────────────────
use crate::StmtMirror;

const ST_CLASSDEF: i32 = 1;
const ST_FUNCTIONDEF: i32 = 2;
const ST_ASYNCFUNCTIONDEF: i32 = 3;
const ST_RETURN: i32 = 4;
const ST_DELETE: i32 = 5;
const ST_ASSIGN: i32 = 6;
const ST_TYPEALIAS: i32 = 7;
const ST_AUGASSIGN: i32 = 8;
const ST_FOR: i32 = 9;
const ST_ASYNCFOR: i32 = 10;
const ST_WHILE: i32 = 11;
const ST_IF: i32 = 12;
const ST_WITH: i32 = 13;
const ST_ASYNCWITH: i32 = 14;
const ST_RAISE: i32 = 15;
const ST_TRY: i32 = 16;
const ST_TRYSTAR: i32 = 17;
const ST_EXPR: i32 = 20;
const CO_FUTURE_ANNOTATIONS: c_int = 0x1000000;

extern "C" {
    fn alifRustC_astFoldBody(seq: P, ctx: P, st: P) -> c_int;
    fn alifRustC_astFoldTypeParam(t: P, ctx: P, st: P) -> c_int;
    fn alifRustC_astFoldWithItem(w: P, ctx: P, st: P) -> c_int;
    fn alifRustC_astFoldExceptHandler(h: P, ctx: P, st: P) -> c_int;
    fn alifRustC_astFeatures(st: P) -> c_int;
}

unsafe fn fold_stmts(seq: P, ctx: P, st: P) -> c_int {
    let n = alifRustC_astSeqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        let elt = alifRustC_astSeqGet(seq, i) as P;
        if !elt.is_null() && alifRustRun_astFoldStmt(elt, ctx, st) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

unsafe fn fold_tparams(seq: P, ctx: P, st: P) -> c_int {
    let n = alifRustC_astSeqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        let elt = alifRustC_astSeqGet(seq, i) as P;
        if !elt.is_null() && alifRustC_astFoldTypeParam(elt, ctx, st) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

unsafe fn fold_withitems(seq: P, ctx: P, st: P) -> c_int {
    let n = alifRustC_astSeqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        let elt = alifRustC_astSeqGet(seq, i) as P;
        if !elt.is_null() && alifRustC_astFoldWithItem(elt, ctx, st) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

unsafe fn fold_handlers(seq: P, ctx: P, st: P) -> c_int {
    let n = alifRustC_astSeqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        let elt = alifRustC_astSeqGet(seq, i) as P;
        if !elt.is_null() && alifRustC_astFoldExceptHandler(elt, ctx, st) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

/// `astFold_stmt(node, ctx, state)` — زائر الجمل.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldStmt(node: P, ctx: P, st: P) -> c_int {
    if alifRustC_astEnterRecursive(st) == 0 {
        return 0;
    }
    let e = node as *mut StmtMirror;
    let features = alifRustC_astFeatures(st);
    let ok = match (*e).kind {
        ST_FUNCTIONDEF => {
            if fold_tparams((*e).v.functionDef.typeParams, ctx, st) == 0 { return 0; }
            if alifRustC_astFoldArguments((*e).v.functionDef.args, ctx, st) == 0 { return 0; }
            if alifRustC_astFoldBody((*e).v.functionDef.body, ctx, st) == 0 { return 0; }
            if fold_seq((*e).v.functionDef.decoratorList, ctx, st) == 0 { return 0; }
            if (features & CO_FUTURE_ANNOTATIONS) == 0 {
                if fold_opt((*e).v.functionDef.returns, ctx, st) == 0 { return 0; }
            }
            1
        }
        ST_ASYNCFUNCTIONDEF => {
            if fold_tparams((*e).v.asyncFunctionDef.typeParams, ctx, st) == 0 { return 0; }
            if alifRustC_astFoldArguments((*e).v.asyncFunctionDef.args, ctx, st) == 0 { return 0; }
            if alifRustC_astFoldBody((*e).v.asyncFunctionDef.body, ctx, st) == 0 { return 0; }
            if fold_seq((*e).v.asyncFunctionDef.decoratorList, ctx, st) == 0 { return 0; }
            if (features & CO_FUTURE_ANNOTATIONS) == 0 {
                if fold_opt((*e).v.asyncFunctionDef.returns, ctx, st) == 0 { return 0; }
            }
            1
        }
        ST_CLASSDEF => {
            if fold_tparams((*e).v.classDef.typeParams, ctx, st) == 0 { return 0; }
            if fold_seq((*e).v.classDef.bases, ctx, st) == 0 { return 0; }
            let kw = (*e).v.classDef.keywords;
            let n = alifRustC_astSeqLen(kw);
            let mut i: i64 = 0;
            while i < n {
                let k = alifRustC_astSeqGet(kw, i) as P;
                if !k.is_null() && alifRustC_astFoldKeyword(k, ctx, st) == 0 { return 0; }
                i += 1;
            }
            if alifRustC_astFoldBody((*e).v.classDef.body, ctx, st) == 0 { return 0; }
            fold_seq((*e).v.classDef.decoratorList, ctx, st)
        }
        ST_RETURN => fold_opt((*e).v.return_.val, ctx, st),
        ST_DELETE => fold_seq((*e).v.delete_.targets, ctx, st),
        ST_ASSIGN => {
            if fold_seq((*e).v.assign.targets, ctx, st) == 0 { return 0; }
            alifRustRun_astFoldExpr((*e).v.assign.val, ctx, st)
        }
        ST_AUGASSIGN => {
            if alifRustRun_astFoldExpr((*e).v.augAssign.target, ctx, st) == 0 { return 0; }
            alifRustRun_astFoldExpr((*e).v.augAssign.val, ctx, st)
        }
        ST_TYPEALIAS => {
            if alifRustRun_astFoldExpr((*e).v.typeAlias.name, ctx, st) == 0 { return 0; }
            if fold_tparams((*e).v.typeAlias.typeParams, ctx, st) == 0 { return 0; }
            alifRustRun_astFoldExpr((*e).v.typeAlias.val, ctx, st)
        }
        ST_FOR => {
            if alifRustRun_astFoldExpr((*e).v.for_.target, ctx, st) == 0 { return 0; }
            if alifRustRun_astFoldExpr((*e).v.for_.iter, ctx, st) == 0 { return 0; }
            if fold_stmts((*e).v.for_.body, ctx, st) == 0 { return 0; }
            if fold_stmts((*e).v.for_.then, ctx, st) == 0 { return 0; }
            alifRustRun_astFoldIter((*e).v.for_.iter, ctx, st)
        }
        ST_ASYNCFOR => {
            if alifRustRun_astFoldExpr((*e).v.asyncFor.target, ctx, st) == 0 { return 0; }
            if alifRustRun_astFoldExpr((*e).v.asyncFor.iter, ctx, st) == 0 { return 0; }
            if fold_stmts((*e).v.asyncFor.body, ctx, st) == 0 { return 0; }
            fold_stmts((*e).v.asyncFor.then, ctx, st)
        }
        ST_WHILE => {
            if alifRustRun_astFoldExpr((*e).v.while_.condition, ctx, st) == 0 { return 0; }
            if fold_stmts((*e).v.while_.body, ctx, st) == 0 { return 0; }
            fold_stmts((*e).v.while_.then, ctx, st)
        }
        ST_IF => {
            if alifRustRun_astFoldExpr((*e).v.if_.condition, ctx, st) == 0 { return 0; }
            if fold_stmts((*e).v.if_.body, ctx, st) == 0 { return 0; }
            fold_stmts((*e).v.if_.else_, ctx, st)
        }
        ST_WITH => {
            if fold_withitems((*e).v.with_.items, ctx, st) == 0 { return 0; }
            fold_stmts((*e).v.with_.body, ctx, st)
        }
        ST_ASYNCWITH => {
            if fold_withitems((*e).v.asyncWith.items, ctx, st) == 0 { return 0; }
            fold_stmts((*e).v.asyncWith.body, ctx, st)
        }
        ST_RAISE => {
            if fold_opt((*e).v.raise.exc, ctx, st) == 0 { return 0; }
            fold_opt((*e).v.raise.cause, ctx, st)
        }
        ST_TRY => {
            if fold_stmts((*e).v.try_.body, ctx, st) == 0 { return 0; }
            if fold_handlers((*e).v.try_.handlers, ctx, st) == 0 { return 0; }
            if fold_stmts((*e).v.try_.else_, ctx, st) == 0 { return 0; }
            fold_stmts((*e).v.try_.finalBody, ctx, st)
        }
        ST_TRYSTAR => {
            if fold_stmts((*e).v.tryStar.body, ctx, st) == 0 { return 0; }
            if fold_handlers((*e).v.tryStar.handlers, ctx, st) == 0 { return 0; }
            if fold_stmts((*e).v.tryStar.else_, ctx, st) == 0 { return 0; }
            fold_stmts((*e).v.tryStar.finalBody, ctx, st)
        }
        ST_EXPR => alifRustRun_astFoldExpr((*e).v.expression.val, ctx, st),
        _ => 1,
    };
    alifRustC_astLeaveRecursive(st);
    ok
}


// ── astfold_mod وastFold_body ────────────────────────────────────────────
use crate::ModuleMirror;

const MOD_MODULE: i32 = 1;
const MOD_INTERACTIVE: i32 = 2;
const MOD_EXPRESSION: i32 = 3;

extern "C" {
    fn alifRustC_astDocString(seq: P) -> P;
    fn alifRustC_astSeqSetSize(s: P, n: i64);
    fn alifRustC_astNewExprSeq(n: i64, ctx: P) -> P;
    fn alifRustC_astJoinedStr(v: P, l: i32, c: i32, el: i32, ec: i32, ctx: P) -> P;
    fn alifRustC_astStmtLine(s: P) -> i32;
    fn alifRustC_astStmtCol(s: P) -> i32;
    fn alifRustC_astStmtEndLine(s: P) -> i32;
    fn alifRustC_astStmtEndCol(s: P) -> i32;
    fn alifRustC_astStmtExprVal(s: P) -> P;
    fn alifRustC_astStmtSetExprVal(s: P, v: P);
}

unsafe fn stmt_seq_remove_item(stmts: P, idx: i64) -> c_int {
    let len = alifRustC_astSeqLen(stmts);
    if idx >= len {
        return 0;
    }
    let mut i = idx;
    while i < len - 1 {
        let st = alifRustC_astSeqGet(stmts, i + 1);
        alifRustC_astSeqSet(stmts, i, st);
        i += 1;
    }
    alifRustC_astSeqSetSize(stmts, len - 1);
    1
}

/// `astFold_body(stmts, ctx, state)` — يزور تسلسل جمل ويعيد بناء الـdocstring.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldBody(stmts: P, ctx: P, st: P) -> c_int {
    let mut docstring = if alifRustC_astDocString(stmts).is_null() { 0 } else { 1 };
    if docstring != 0 && alifRustC_astOptimizeLevel(st) >= 2 {
        if stmt_seq_remove_item(stmts, 0) == 0 {
            return 0;
        }
        docstring = 0;
    }
    if fold_stmts(stmts, ctx, st) == 0 {
        return 0;
    }
    if docstring == 0 && !alifRustC_astDocString(stmts).is_null() {
        let s0 = alifRustC_astSeqGet(stmts, 0) as P;
        let values = alifRustC_astNewExprSeq(1, ctx);
        if values.is_null() {
            return 0;
        }
        alifRustC_astSeqSet(values, 0, alifRustC_astStmtExprVal(s0) as i64);
        let expr = alifRustC_astJoinedStr(
            values,
            alifRustC_astStmtLine(s0),
            alifRustC_astStmtCol(s0),
            alifRustC_astStmtEndLine(s0),
            alifRustC_astStmtEndCol(s0),
            ctx,
        );
        if expr.is_null() {
            return 0;
        }
        alifRustC_astStmtSetExprVal(s0, expr);
    }
    1
}

/// `astfold_mod(node, ctx, state)` — الجذر.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldMod(node: P, ctx: P, st: P) -> c_int {
    let m = node as *mut ModuleMirror;
    match (*m).kind {
        MOD_MODULE => {
            if alifRustRun_astFoldBody((*m).v.module.body, ctx, st) == 0 {
                return 0;
            }
        }
        MOD_INTERACTIVE => {
            if fold_stmts((*m).v.interactive.body, ctx, st) == 0 {
                return 0;
            }
        }
        MOD_EXPRESSION => {
            if alifRustRun_astFoldExpr((*m).v.expression.body, ctx, st) == 0 {
                return 0;
            }
        }
        _ => {}
    }
    1
}


// ── astFold_keyword وastFold_comprehension وastFold_arguments ─────────────
extern "C" {
    fn alifRustC_astKwVal(k: P) -> P;
    fn alifRustC_astCompTarget(c: P) -> P;
    fn alifRustC_astCompIter(c: P) -> P;
    fn alifRustC_astCompIfs(c: P) -> P;
    fn alifRustC_astArgsKwDefaults(a: P) -> P;
    fn alifRustC_astArgsDefaults(a: P) -> P;
}

/// `astFold_keyword` — يزور قيمة الوسيط المسمّى.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldKeyword(k: P, ctx: P, st: P) -> c_int {
    fold_opt(alifRustC_astKwVal(k), ctx, st)
}

/// `astFold_comprehension` — الهدف والمكرَّر والشروط، ثم `fold_iter` على المكرَّر.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldComprehension(c: P, ctx: P, st: P) -> c_int {
    if fold_opt(alifRustC_astCompTarget(c), ctx, st) == 0 {
        return 0;
    }
    let iter = alifRustC_astCompIter(c);
    if fold_opt(iter, ctx, st) == 0 {
        return 0;
    }
    if fold_seq(alifRustC_astCompIfs(c), ctx, st) == 0 {
        return 0;
    }
    alifRustRun_astFoldIter(iter, ctx, st)
}

/// `astFold_arguments` — يطابق الأصل حرفًا بحرف، بما فيه أنه **لا** يزور
/// `posOnlyArgs`/`args`/`kwOnlyArgs`/`varArg`/`kwArg`: الأصل يمرّرها على
/// `astFold_arg`، وجسم `astFold_arg` في ++C تعليقٌ فقط (زيارة الـannotation
/// معلَّقة) فيرجع 1 بلا أثر. فالزيارة الفعلية هنا على `kwDefaults` و`defaults` وحدها.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astFoldArguments(a: P, ctx: P, st: P) -> c_int {
    if fold_seq(alifRustC_astArgsKwDefaults(a), ctx, st) == 0 {
        return 0;
    }
    fold_seq(alifRustC_astArgsDefaults(a), ctx, st)
}


// ── optimize_format: طيّ f-strings إلى joinedStr ────────────────────────
const MAXDIGITS: i32 = 3;
const F_LJUST: i32 = 1;
const F_SIGN: i32 = 2;
const F_BLANK: i32 = 4;
const F_ALT: i32 = 8;
const F_ZERO: i32 = 16;

extern "C" {
    fn alifRustC_astUStrCharAt(s: P, i: i64) -> u32;
    fn alifRustC_astUStrSub(s: P, a: i64, b: i64) -> P;
    fn alifRustC_astUStrReplacePct(s: P) -> P;
    fn alifRustC_astUStrFromAscii(p: *const c_char) -> P;
    fn alifRustC_astConstantStr(s: P, m: P) -> P;
    fn alifRustC_astFormattedValue(arg: P, spec: i32, fs: P, m: P) -> P;
    fn alifRustC_astErrOccurred() -> i32;
}

/// `parse_literal(fmt, &pos, astMem)` — يقرأ مقطع نص ثابت من صيغة `%`.
unsafe fn parse_literal(fmt: P, pos: &mut i64, ast_mem: P) -> P {
    let size = alifRustC_astUStrLen(fmt);
    let start = *pos;
    let mut p = start;
    let mut has_percents = 0;
    while p < size {
        if alifRustC_astUStrCharAt(fmt, p) != b'%' as u32 {
            p += 1;
        } else if p + 1 < size && alifRustC_astUStrCharAt(fmt, p + 1) == b'%' as u32 {
            has_percents = 1;
            p += 2;
        } else {
            break;
        }
    }
    *pos = p;
    if p == start {
        return std::ptr::null_mut();
    }
    let mut str_obj = alifRustC_astUStrSub(fmt, start, p);
    if !str_obj.is_null() && has_percents != 0 {
        let rep = alifRustC_astUStrReplacePct(str_obj);
        alifRustC_astDecRef(str_obj);
        str_obj = rep;
    }
    if str_obj.is_null() {
        return std::ptr::null_mut();
    }
    if alifRustC_astMemListAdd(ast_mem, str_obj) < 0 {
        alifRustC_astDecRef(str_obj);
        return std::ptr::null_mut();
    }
    alifRustC_astConstantStr(str_obj, ast_mem)
}

/// `simpleFormat_argParse` — يفكّ `[flags][width][.prec]spec`.
unsafe fn simple_format_arg_parse(fmt: P, pos: &mut i64) -> Option<(i32, i32, i32, i32)> {
    let len = alifRustC_astUStrLen(fmt);
    let mut p = *pos;
    let mut flags = 0i32;
    let mut width = -1i32;
    let mut prec = -1i32;
    macro_rules! nextc {
        () => {{
            if p >= len {
                return None;
            }
            let c = alifRustC_astUStrCharAt(fmt, p);
            p += 1;
            c
        }};
    }
    let mut ch;
    loop {
        ch = nextc!();
        match ch as u8 {
            b'-' => flags |= F_LJUST,
            b'+' => flags |= F_SIGN,
            b' ' => flags |= F_BLANK,
            b'#' => flags |= F_ALT,
            b'0' => flags |= F_ZERO,
            _ => break,
        }
    }
    if (b'0' as u32) <= ch && ch <= (b'9' as u32) {
        width = 0;
        let mut digits = 0;
        while (b'0' as u32) <= ch && ch <= (b'9' as u32) {
            width = width * 10 + (ch - b'0' as u32) as i32;
            ch = nextc!();
            digits += 1;
            if digits >= MAXDIGITS {
                return None;
            }
        }
    }
    if ch == b'.' as u32 {
        ch = nextc!();
        prec = 0;
        if (b'0' as u32) <= ch && ch <= (b'9' as u32) {
            let mut digits = 0;
            while (b'0' as u32) <= ch && ch <= (b'9' as u32) {
                prec = prec * 10 + (ch - b'0' as u32) as i32;
                ch = nextc!();
                digits += 1;
                if digits >= MAXDIGITS {
                    return None;
                }
            }
        }
    }
    *pos = p;
    Some((ch as i32, flags, width, prec))
}

/// `parse_format` — يبني `formattedValue` لوسيط واحد إن كانت الصيغة مدعومة.
unsafe fn parse_format(fmt: P, pos: &mut i64, arg: P, ast_mem: P) -> P {
    let (spec, flags, width, prec) = match simple_format_arg_parse(fmt, pos) {
        Some(v) => v,
        None => return std::ptr::null_mut(),
    };
    if spec == b's' as i32 || spec == b'r' as i32 || spec == b'a' as i32 {
        let mut buf = [0u8; 8];
        let mut n = 0usize;
        if flags & F_LJUST == 0 && width > 0 {
            buf[n] = b'>';
            n += 1;
        }
        if width >= 0 {
            for b in format!("{}", width).bytes() {
                buf[n] = b;
                n += 1;
            }
        }
        if prec >= 0 {
            for b in format!(".{}", prec).bytes() {
                buf[n] = b;
                n += 1;
            }
        }
        let mut format_spec = std::ptr::null_mut();
        if n > 0 {
            buf[n] = 0;
            let str_obj = alifRustC_astUStrFromAscii(buf.as_ptr() as *const c_char);
            if str_obj.is_null() {
                return std::ptr::null_mut();
            }
            if alifRustC_astMemListAdd(ast_mem, str_obj) < 0 {
                alifRustC_astDecRef(str_obj);
                return std::ptr::null_mut();
            }
            format_spec = alifRustC_astConstantStr(str_obj, ast_mem);
            if format_spec.is_null() {
                return std::ptr::null_mut();
            }
        }
        return alifRustC_astFormattedValue(arg, spec, format_spec, ast_mem);
    }
    std::ptr::null_mut()
}

/// `optimize_format(node, fmt, elts, astMem)` — يطوي `%`-format ثابتة إلى joinedStr.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_astOptimizeFormat(node: P, fmt: P, elts: P, ast_mem: P) -> c_int {
    let mut pos: i64 = 0;
    let mut cnt: i64 = 0;
    let elts_len = alifRustC_astSeqLen(elts);
    let seq = alifRustC_astNewExprSeq(elts_len * 2 + 1, ast_mem);
    if seq.is_null() {
        return 0;
    }
    alifRustC_astSeqSetSize(seq, 0);
    loop {
        let lit = parse_literal(fmt, &mut pos, ast_mem);
        if !lit.is_null() {
            let sz = alifRustC_astSeqLen(seq);
            alifRustC_astSeqSet(seq, sz, lit as i64);
            alifRustC_astSeqSetSize(seq, sz + 1);
        } else if alifRustC_astErrOccurred() != 0 {
            return 0;
        }
        if pos >= alifRustC_astUStrLen(fmt) {
            break;
        }
        if cnt >= elts_len {
            return 1;
        }
        pos += 1;
        let expr = parse_format(fmt, &mut pos, alifRustC_astSeqGet(elts, cnt) as P, ast_mem);
        cnt += 1;
        if expr.is_null() {
            return if alifRustC_astErrOccurred() != 0 { 0 } else { 1 };
        }
        let sz = alifRustC_astSeqLen(seq);
        alifRustC_astSeqSet(seq, sz, expr as i64);
        alifRustC_astSeqSetSize(seq, sz + 1);
    }
    if cnt < elts_len {
        return 1;
    }
    let e = node as *mut ExprMirror;
    let res = alifRustC_astJoinedStr(seq, (*e).lineNo, (*e).colOffset, (*e).endLineNo, (*e).endColOffset, ast_mem);
    if res.is_null() {
        return 0;
    }
    std::ptr::copy_nonoverlapping(res as *const u8, node as *mut u8, alifRustC_astExprSize() as usize);
    1
}
