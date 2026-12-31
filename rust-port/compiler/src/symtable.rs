//! نقل زائر جدول الرموز (`symtable_visitStmt` / `symtable_visitExpr`) إلى رست.
//!
//! الوضع الآن: إعلانات الجسور وأدوات قراءة الشجرة. الزائر نفسه لم يُنقل بعد، ولهذا
//! لا شيء هنا يُستدعى من ++C - والوحدة خاصة حتى يُنقل الجسم كاملًا ويُحذف من
//! `SymTable.cpp`. نقل نصف زائر لا يُربط: إما الجسم في ++C أو في رست.
//!
//! قراءة الشجرة من `ast_mirror_gen.rs` (٣٩ نوع عقدة، ١٠٦ مسار حقل، مولَّدة من
//! `AlifCore_AST.h` ومفحوصة عند الإقلاع)، وتسلسلات ASDL عبر جسرين يُبقيان شكل
//! `size`/`typedElements` في ++C حيث الماكرو.

use core::ffi::{c_char, c_void};

use crate::ast_mirror::ExprMirror;
use crate::AlifSourceLocation;


/// مقبض جدول الرموز (`AlifSymTable*`) - لا نقرأ حقوله من رست بعد.
pub type SymTable = c_void;
/// عقدة بيان (`StmtTy`) أو تعبير (`ExprTy`).
pub type AstNode = c_void;

extern "C" {
    // مساعدو SymTable (الجسور في rust-port/compiler/symtable_bridges.cpp).
    pub fn alifRustC_symtableExitBlock(st: *mut SymTable) -> i64;
    pub fn alifRustC_symtableAnalyze(st: *mut SymTable) -> i64;
    pub fn alifRustC_symtableEnterExistingBlock(st: *mut SymTable, ste: *mut c_void) -> i64;
    pub fn alifRustC_symtableLookupScope(st: *mut SymTable, name: *mut c_void) -> i64;
    pub fn alifRustC_symtableAddDef(
        st: *mut SymTable,
        name: *mut c_void,
        flag: i64,
        loc: *const c_void,
    ) -> i64;
    pub fn alifRustC_symtableCheckKeywords(st: *mut SymTable, keywords: *mut c_void) -> i64;
    pub fn alifRustC_symtableSteNew(
        st: *mut SymTable,
        name: *mut c_void,
        block: i64,
        key: *mut c_void,
        loc: *const c_void,
    ) -> *mut c_void;
    pub fn alifRustC_symtableEnterBlock(
        st: *mut SymTable,
        name: *mut c_void,
        block: i64,
        key: *mut c_void,
        loc: *const c_void,
    ) -> i64;
    pub fn alifRustC_symtableEnterTypeParamBlock(
        st: *mut SymTable,
        name: *mut c_void,
        ast: *mut c_void,
        hasDefaults: i64,
        hasKwDefaults: i64,
        kind: i64,
        loc: *const c_void,
    ) -> i64;
    pub fn alifRustC_symtableVisitAnnotations(
        st: *mut SymTable,
        s: *mut c_void,
        args: *mut c_void,
        returns: *mut c_void,
        ste: *mut c_void,
    ) -> i64;
    pub fn alifRustC_symtableCheckName(
        st: *mut SymTable,
        name: *mut c_void,
        loc: *const c_void,
        ctx: i64,
    ) -> i64;
    pub fn alifRustC_symtableCheckImportFrom(st: *mut SymTable, s: *mut c_void) -> i64;
    pub fn alifRustC_symtableRecordDirective(
        st: *mut SymTable,
        name: *mut c_void,
        loc: *const c_void,
    ) -> i64;
    pub fn alifRustC_symtableHasKwOnlyDefaults(kwonlyargs: *mut c_void, kwdefaults: *mut c_void) -> i64;
    pub fn alifRustC_symtableRaiseIfComprehensionBlock(st: *mut SymTable, e: *mut c_void) -> i64;
    pub fn alifRustC_symtableVisitGenExpr(st: *mut SymTable, e: *mut c_void) -> i64;
    pub fn alifRustC_symtableVisitListComp(st: *mut SymTable, e: *mut c_void) -> i64;
    pub fn alifRustC_symtableVisitSetComp(st: *mut SymTable, e: *mut c_void) -> i64;
    pub fn alifRustC_symtableVisitDictComp(st: *mut SymTable, e: *mut c_void) -> i64;

    // ما ينادي عليه زائر التعبير.
    pub fn alifRustC_symtableAddDefCtx(
        st: *mut SymTable,
        name: *mut c_void,
        flag: i64,
        loc: *const c_void,
        ctx: i64,
    ) -> i64;
    pub fn alifRustC_symtableVisitArguments(st: *mut SymTable, args: *mut c_void) -> i64;
    pub fn alifRustC_symtableVisitKeyword(st: *mut SymTable, kw: *mut c_void) -> i64;
    pub fn alifRustC_steSetGenerator(st: *mut SymTable, v: i64);
    pub fn alifRustC_steGetComprehension(st: *mut SymTable) -> i64;
    pub fn alifRustC_steIsFunctionLike(st: *mut SymTable) -> i64;
    pub fn alifRustC_idClass() -> *mut c_void;
    pub fn alifRustC_strLambda() -> *mut c_void;
    pub fn alifRustC_ustrEqualToUTF8(uStr: *mut c_void, s: *const c_char) -> i64;

    // الزائر يحتاج عدّاد العمق وحقلي الوسائط.
    pub fn _alifSymtable_enterRecursive(st: *mut SymTable) -> i64;
    pub fn _alifSymtable_leaveRecursive(st: *mut SymTable);
    pub fn alifRustC_argumentsDefaults(args: *mut c_void) -> *mut c_void;
    pub fn alifRustC_argumentsKwDefaults(args: *mut c_void) -> *mut c_void;

    // تسلسلات ASDL: الطول والعنصر.
    pub fn alifRustC_asdlSeqLen(seq: *const c_void) -> i64;
    pub fn alifRustC_asdlSeqGet(seq: *const c_void, i: i64) -> *mut c_void;
}

/// طول تسلسل ASDL. المتكرر في الزائر ٤٣ مرة (٣٠ `VISIT_SEQ` + ١٣ غيرها)، فله دالة.
pub unsafe fn seqLen(seq: *const c_void) -> i64 {
    alifRustC_asdlSeqLen(seq)
}

/// العنصر رقم `i` من تسلسل ASDL.
pub unsafe fn seqGet(seq: *const c_void, i: i64) -> *mut c_void {
    alifRustC_asdlSeqGet(seq, i)
}

// أنواع العقد: القيم من `enum ExprK_` في AlifCore_AST.h (BoolOpK = 1 ... SliceK = 27).
const BOOL_OP_K: i32 = 1;
const BIN_OP_K: i32 = 3;
const UNARY_OP_K: i32 = 4;
const IF_EXPR_K: i32 = 5;
const LAMBDA_K: i32 = 6;
const DICT_K: i32 = 7;
const SET_K: i32 = 8;
const LIST_K: i32 = 9;
const DICT_COMP_K: i32 = 10;
const SET_COMP_K: i32 = 11;
const LIST_COMP_K: i32 = 12;
const GENERATOR_EXPR_K: i32 = 13;
const YIELD_K: i32 = 15;
const COMPARE_K: i32 = 17;
const CALL_K: i32 = 18;
const FORMATTED_VAL_K: i32 = 19;
const JOIN_STR_K: i32 = 20;
const CONSTANT_K: i32 = 21;
const ATTRIBUTE_K: i32 = 22;
const SUB_SCRIPT_K: i32 = 23;
const STAR_K: i32 = 24;
const NAME_K: i32 = 25;
const TUPLE_K: i32 = 26;
const SLICE_K: i32 = 27;

const CTX_LOAD: i32 = 1;
const DEF_LOCAL: i64 = 2;      // AlifCore_SymTable.h
const USE: i64 = 16;           // AlifCore_SymTable.h: (2<<3)
const FUNCTION_BLOCK: i64 = 0; // BlockType_::Function_Block

/// `اصل` كسلسلة بايتات منتهية بالصفر، لمقارنة الاسم المدموج.
const ROOT_NAME: &[u8] = "اصل\0".as_bytes();

unsafe fn visitExpr(st: *mut SymTable, e: *mut c_void) -> i64 {
    alifRustC_symtableVisitExpr(st, e)
}

unsafe fn visitSeq(st: *mut SymTable, seq: *mut c_void) -> i64 {
    let n = seqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        if visitExpr(st, seqGet(seq, i)) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

/// زيارة تسلسل كلمات مفتاحية: `KeywordTy` لا `ExprTy` - لكل نوع زائره.
unsafe fn visitSeqKeywordWithNull(st: *mut SymTable, seq: *mut c_void) -> i64 {
    let n = seqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        let elt = seqGet(seq, i);
        if !elt.is_null() && alifRustC_symtableVisitKeyword(st, elt) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

unsafe fn visitSeqWithNull(st: *mut SymTable, seq: *mut c_void) -> i64 {
    let n = seqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        let elt = seqGet(seq, i);
        if !elt.is_null() && visitExpr(st, elt) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

unsafe fn locOf(e: *mut c_void) -> AlifSourceLocation {
    let n = &*(e as *const ExprMirror);
    AlifSourceLocation {
        lineNo: n.lineNo,
        endLineNo: n.endLineNo,
        colOffset: n.colOffset,
        endColOffset: n.endColOffset,
    }
}

/// `symtable_visitExpr` منقولة. كل حالة هنا تقابل حالة في `SymTable.cpp`، وترتيب
/// الزيارة هو نفسه: الفشل يوقف الزيارة فورًا **بلا** إنقاص عدّاد العمق، كما تفعل
/// ماكرو `VISIT` في ++C (تعود من منتصف الدالة قبل `LEAVE_RECURSIVE`).
#[no_mangle]
pub unsafe extern "C" fn alifRustC_symtableVisitExpr(st: *mut SymTable, e: *mut AstNode) -> i64 {
    if _alifSymtable_enterRecursive(st) == 0 {
        return 0;
    }
    let node = &*(e as *const ExprMirror);
    let loc = locOf(e);
    let locp = &loc as *const AlifSourceLocation as *const c_void;
    let mut ok: i64 = 1;
    'blk: {
        match node.kind {
            BOOL_OP_K => {
                if visitSeq(st, node.v.boolOp.vals) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            BIN_OP_K => {
                if visitExpr(st, node.v.binOp.left) == 0 || visitExpr(st, node.v.binOp.right) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            UNARY_OP_K => {
                if visitExpr(st, node.v.unaryOp.operand) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            LAMBDA_K => {
                let args = node.v.lambda.args;
                let defaults = alifRustC_argumentsDefaults(args);
                if !defaults.is_null() && visitSeq(st, defaults) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let kw = alifRustC_argumentsKwDefaults(args);
                if !kw.is_null() && visitSeqWithNull(st, kw) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableEnterBlock(
                    st,
                    alifRustC_strLambda(),
                    FUNCTION_BLOCK,
                    e,
                    locp,
                ) == 0
                {
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableVisitArguments(st, args) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if visitExpr(st, node.v.lambda.body) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableExitBlock(st) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            IF_EXPR_K => {
                if visitExpr(st, node.v.ifExpr.condition) == 0
                    || visitExpr(st, node.v.ifExpr.body) == 0
                    || visitExpr(st, node.v.ifExpr.else_) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            DICT_K => {
                if visitSeqWithNull(st, node.v.dict.keys) == 0 || visitSeq(st, node.v.dict.vals) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            SET_K => {
                if visitSeq(st, node.v.set.elts) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            GENERATOR_EXPR_K => {
                if alifRustC_symtableVisitGenExpr(st, e) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            LIST_COMP_K => {
                if alifRustC_symtableVisitListComp(st, e) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            SET_COMP_K => {
                if alifRustC_symtableVisitSetComp(st, e) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            DICT_COMP_K => {
                if alifRustC_symtableVisitDictComp(st, e) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            YIELD_K => {
                let val = node.v.r#yield.val;
                if !val.is_null() && visitExpr(st, val) == 0 {
                    ok = 0;
                    break 'blk;
                }
                alifRustC_steSetGenerator(st, 1);
                if alifRustC_steGetComprehension(st) != 0
                    && alifRustC_symtableRaiseIfComprehensionBlock(st, e) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            COMPARE_K => {
                if visitExpr(st, node.v.compare.left) == 0
                    || visitSeq(st, node.v.compare.comparators) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            CALL_K => {
                if visitExpr(st, node.v.call.func) == 0
                    || visitSeq(st, node.v.call.args) == 0
                    || alifRustC_symtableCheckKeywords(st, node.v.call.keywords) == 0
                    || visitSeqKeywordWithNull(st, node.v.call.keywords) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            FORMATTED_VAL_K => {
                if visitExpr(st, node.v.formattedValue.val) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let fs = node.v.formattedValue.formatSpec;
                if !fs.is_null() && visitExpr(st, fs) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            JOIN_STR_K => {
                if visitSeq(st, node.v.joinStr.vals) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            CONSTANT_K => {}
            ATTRIBUTE_K => {
                if alifRustC_symtableCheckName(
                    st,
                    node.v.attribute.attr,
                    locp,
                    node.v.attribute.ctx as i64,
                ) == 0 || visitExpr(st, node.v.attribute.val) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            SUB_SCRIPT_K => {
                if visitExpr(st, node.v.subScript.val) == 0
                    || visitExpr(st, node.v.subScript.slice) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            STAR_K => {
                if visitExpr(st, node.v.star.val) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            SLICE_K => {
                let lo = node.v.slice.lower;
                let up = node.v.slice.upper;
                let stp = node.v.slice.step;
                if (!lo.is_null() && visitExpr(st, lo) == 0)
                    || (!up.is_null() && visitExpr(st, up) == 0)
                    || (!stp.is_null() && visitExpr(st, stp) == 0)
                {
                    ok = 0;
                    break 'blk;
                }
            }
            NAME_K => {
                let name = node.v.name.name;
                let ctx = node.v.name.ctx;
                let flag = if ctx == CTX_LOAD { USE } else { DEF_LOCAL };
                if alifRustC_symtableAddDefCtx(st, name, flag, locp, ctx as i64) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if ctx == CTX_LOAD
                    && alifRustC_steIsFunctionLike(st) != 0
                    && alifRustC_ustrEqualToUTF8(name, ROOT_NAME.as_ptr() as *const c_char) != 0
                {
                    if alifRustC_symtableAddDef(st, alifRustC_idClass(), USE, locp) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                }
            }
            LIST_K => {
                if visitSeq(st, node.v.list.elts) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            TUPLE_K => {
                if visitSeq(st, node.v.tuple.elts) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            _ => {}
        }
    }
    if ok != 0 {
        _alifSymtable_leaveRecursive(st);
    }
    ok
}
