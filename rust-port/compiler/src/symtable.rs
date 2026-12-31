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

use crate::ast_mirror::{ArgMirror, ExcepthandlerMirror, ExprMirror, KeywordMirror, StmtMirror, TypeParamMirror, WithItemMirror};
use crate::AlifSourceLocation;


/// مقبض جدول الرموز (`AlifSymTable*`) - لا نقرأ حقوله من رست بعد.
pub type SymTable = c_void;
/// عقدة بيان (`StmtTy`) أو تعبير (`ExprTy`).
pub type AstNode = c_void;

extern "C" {
    // مساعدو SymTable (الجسور في rust-port/compiler/symtable_bridges.cpp).
    pub fn alifRustC_symtableExitBlock(st: *mut SymTable) -> i64;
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
    pub fn alifRustC_argumentsKwOnlyArgs(args: *mut c_void) -> *mut c_void;

    // زيارة البيانات: أنواعها الخاصة بها.
    pub fn alifRustC_symtableVisitTypeParam(st: *mut SymTable, tp: *mut c_void) -> i64;
    pub fn alifRustC_symtableGetDocString(seq: *mut c_void) -> i64;
    pub fn alifRustC_symtableGetPrivate(st: *mut SymTable) -> *mut c_void;
    pub fn alifRustC_symtableSetPrivate(st: *mut SymTable, v: *mut c_void);
    pub fn alifRustC_symtableNewMangledNames(st: *mut SymTable) -> i64;
    pub fn alifRustC_steSetHasDocstring(st: *mut SymTable, v: i64);
    pub fn alifRustC_steSetReturnsValue(st: *mut SymTable, v: i64);
    pub fn alifRustC_steSetCanSeeClassScope(st: *mut SymTable, v: i64);
    pub fn alifRustC_steCurType(st: *mut SymTable) -> i64;
    pub fn alifRustC_idTypeParams() -> *mut c_void;
    pub fn alifRustC_strTypeParams() -> *mut c_void;
    pub fn alifRustC_idClassDict() -> *mut c_void;
    pub fn alifRustC_idAnnotate() -> *mut c_void;
    pub fn alifRustC_steCanSeeClassScope(st: *mut SymTable) -> i64;
    pub fn alifRustC_decref(o: *mut c_void);
    pub fn alifRustC_symtableScopeError(
        st: *mut SymTable,
        cur: i64,
        name: *mut c_void,
        loc: *const c_void,
        isGlobal: i64,
    ) -> i64;

    // زيارة الوسائط: حقول Arguments تأتي من جسور (ArgumentsTy غير ممثَّلة)، و`Arg` من المرآة.
    pub fn alifRustC_steSetVarArgs(st: *mut SymTable, v: i64);
    pub fn alifRustC_steSetVarKeywords(st: *mut SymTable, v: i64);
    pub fn alifRustC_argsPosOnly(a: *mut c_void) -> *mut c_void;
    pub fn alifRustC_argsArgs(a: *mut c_void) -> *mut c_void;
    pub fn alifRustC_argsKwOnly(a: *mut c_void) -> *mut c_void;
    pub fn alifRustC_argsVarArg(a: *mut c_void) -> *mut c_void;
    pub fn alifRustC_argsKwArg(a: *mut c_void) -> *mut c_void;

    // زيارة عنصر `عند`: حقلاها يأتيان من جسرين (WithItemTy غير ممثَّلة في المرآة).
    // زيارة الاستيراد (Alias): القرار هنا، واختيار الاسم وقصّه في ++C.
    pub fn alifRustC_aliasLocation(a: *mut c_void, out: *mut c_void);
    pub fn alifRustC_aliasStoreName(a: *mut c_void, out: *mut *mut c_void) -> i64;
    pub fn alifRustC_symtableImportStarError(st: *mut SymTable, loc: *const c_void) -> i64;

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
const ANNOT_BLOCK: i64 = 3; // BlockType_::Annotation_Block (AlifCore_SymTable.h:6)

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

// أنواع البيانات: `enum StmtK_` (ClassDefK = 1 ... NonlocalK = 25).
const CLASS_DEF_K: i32 = 1;
const FUNCTION_DEF_K: i32 = 2;
const RETURN_K: i32 = 4;
const DELETE_K: i32 = 5;
const ASSIGN_K: i32 = 6;
const TYPE_ALIAS_K: i32 = 7;
const AUG_ASSIGN_K: i32 = 8;
const FOR_K: i32 = 9;
const WHILE_K: i32 = 11;
const IF_K: i32 = 12;
const WITH_K: i32 = 13;
const RAISE_K: i32 = 15;
const TRY_K: i32 = 16;
const TRY_STAR_K: i32 = 17;
const IMPORT_K: i32 = 18;
const IMPORT_FROM_K: i32 = 19;
const EXPR_K: i32 = 20;
const GLOBAL_K: i32 = 24;
const NONLOCAL_K: i32 = 25;

const CLASS_BLOCK: i64 = 1;
const TYPE_ALIAS_BLOCK: i64 = 4;
const DEF_GLOBAL: i64 = 1;
const DEF_NONLOCAL: i64 = 8;
const DEF_PARAM: i64 = 4;
const DEF_ANNOT: i64 = 256; // (2<<7)

unsafe fn visitStmt(st: *mut SymTable, s: *mut c_void) -> i64 {
    alifRustC_symtableVisitStmt(st, s)
}

unsafe fn visitSeqStmt(st: *mut SymTable, seq: *mut c_void) -> i64 {
    let n = seqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        if visitStmt(st, seqGet(seq, i)) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

/// زيارة متتالية بنوع عنصر مختلف عن Stmt (Excepthandler/Alias/WithItem/TypeParam).
unsafe fn visitSeqOther(
    st: *mut SymTable,
    seq: *mut c_void,
    f: unsafe fn(*mut SymTable, *mut c_void) -> i64,
) -> i64 {
    let n = seqLen(seq);
    let mut i: i64 = 0;
    while i < n {
        if f(st, seqGet(seq, i)) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

unsafe fn vTypeParam(st: *mut SymTable, x: *mut c_void) -> i64 {
    alifRustC_symtableVisitTypeParam(st, x)
}
unsafe fn vAlias(st: *mut SymTable, x: *mut c_void) -> i64 {
    alifRustC_symtableVisitAlias(st, x)
}
unsafe fn vExcepthandler(st: *mut SymTable, x: *mut c_void) -> i64 {
    alifRustC_symtableVisitExcepthandler(st, x)
}
unsafe fn vWithItem(st: *mut SymTable, x: *mut c_void) -> i64 {
    alifRustC_symtableVisitWithItem(st, x)
}

unsafe fn stmtLoc(s: *mut c_void) -> AlifSourceLocation {
    let n = &*(s as *const StmtMirror);
    AlifSourceLocation {
        lineNo: n.lineNo,
        endLineNo: n.endLineNo,
        colOffset: n.colOffset,
        endColOffset: n.endColOffset,
    }
}

/// أسماء Global/Nonlocal: الفحص ثم الإضافة ثم التوجيه، بنفس ترتيب ++C.
unsafe fn visitScopeNames(
    st: *mut SymTable,
    names: *mut c_void,
    locp: *const c_void,
    flag: i64,
    isGlobal: i64,
) -> i64 {
    let n = seqLen(names);
    let mut i: i64 = 0;
    while i < n {
        let name = seqGet(names, i);
        let cur = alifRustC_symtableLookupScope(st, name);
        if cur < 0 {
            return 0;
        }
        if cur & (DEF_PARAM | DEF_LOCAL | USE | DEF_ANNOT) != 0 {
            return alifRustC_symtableScopeError(st, cur, name, locp, isGlobal);
        }
        if alifRustC_symtableAddDef(st, name, flag, locp) == 0 {
            return 0;
        }
        if alifRustC_symtableRecordDirective(st, name, locp) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

/// `symtable_visitAnnotations` منقولة: جسم ++C كله معلَّق، والباقي فتح بلوك
/// التعليقات، وتعريف `__classDict__` إذا كنا داخل صنف، ثم الإغلاق.
#[no_mangle]
pub unsafe extern "C" fn alifRustC_symtableVisitAnnotationsImpl(
    st: *mut SymTable,
    o: *mut c_void,
    a: *mut c_void,
    _returns: *mut c_void,
    _functionSte: *mut c_void,
) -> i64 {
    let isInClass = alifRustC_steCanSeeClassScope(st);
    let currentType = alifRustC_steCurType(st);
    let loc = stmtLoc(o);
    let locp = &loc as *const AlifSourceLocation as *const c_void;
    if alifRustC_symtableEnterBlock(st, alifRustC_idAnnotate(), ANNOT_BLOCK, a, locp) == 0 {
        return 0;
    }
    if isInClass != 0 || currentType == CLASS_BLOCK {
        alifRustC_steSetCanSeeClassScope(st, 1);
        if alifRustC_symtableAddDef(st, alifRustC_idClassDict(), USE, locp) == 0 {
            return 0;
        }
    }
    alifRustC_symtableExitBlock(st)
}

/// `symtable_visitStmt` منقولة. ترتيب الزيارة وترتيب الفشل كما في ++C: الفشل يعود
/// فورًا بلا إنقاص عدّاد العمق، كما تفعل ماكرو `VISIT`.
#[no_mangle]
pub unsafe extern "C" fn alifRustC_symtableVisitStmt(st: *mut SymTable, s: *mut AstNode) -> i64 {
    if _alifSymtable_enterRecursive(st) == 0 {
        return 0;
    }
    let node = &*(s as *const StmtMirror);
    let loc = stmtLoc(s);
    let locp = &loc as *const AlifSourceLocation as *const c_void;
    let mut ok: i64 = 1;
    'blk: {
        match node.kind {
            FUNCTION_DEF_K => {
                let name = node.v.functionDef.name;
                let args = node.v.functionDef.args;
                if alifRustC_symtableAddDef(st, name, DEF_LOCAL, locp) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let defaults = alifRustC_argumentsDefaults(args);
                if !defaults.is_null() && visitSeq(st, defaults) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let kwDefaults = alifRustC_argumentsKwDefaults(args);
                if !kwDefaults.is_null() && visitSeqWithNull(st, kwDefaults) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let decos = node.v.functionDef.decoratorList;
                if !decos.is_null() && visitSeq(st, decos) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let typeParams = node.v.functionDef.typeParams;
                if seqLen(typeParams) > 0 {
                    let hasKwOnly = alifRustC_symtableHasKwOnlyDefaults(
                        alifRustC_argumentsKwOnlyArgs(args),
                        kwDefaults,
                    );
                    if alifRustC_symtableEnterTypeParamBlock(
                        st,
                        name,
                        typeParams,
                        if defaults.is_null() { 0 } else { 1 },
                        hasKwOnly,
                        node.kind as i64,
                        locp,
                    ) == 0
                    {
                        ok = 0;
                        break 'blk;
                    }
                    if visitSeqOther(st, typeParams, vTypeParam) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                }
                let newSte = alifRustC_symtableSteNew(st, name, FUNCTION_BLOCK, s, locp);
                if newSte.is_null() {
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableVisitAnnotationsImpl(
                    st,
                    s,
                    args,
                    node.v.functionDef.returns,
                    newSte,
                ) == 0
                {
                    alifRustC_decref(newSte);
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableEnterExistingBlock(st, newSte) == 0 {
                    alifRustC_decref(newSte);
                    ok = 0;
                    break 'blk;
                }
                alifRustC_decref(newSte);
                if alifRustC_symtableVisitArguments(st, args) == 0
                    || visitSeqStmt(st, node.v.functionDef.body) == 0
                {
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableExitBlock(st) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if seqLen(typeParams) > 0 && alifRustC_symtableExitBlock(st) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            CLASS_DEF_K => {
                let name = node.v.classDef.name;
                if alifRustC_symtableAddDef(st, name, DEF_LOCAL, locp) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let decos = node.v.classDef.decoratorList;
                if !decos.is_null() && visitSeq(st, decos) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let tmp = alifRustC_symtableGetPrivate(st);
                let typeParams = node.v.classDef.typeParams;
                if seqLen(typeParams) > 0 {
                    if alifRustC_symtableEnterTypeParamBlock(
                        st,
                        name,
                        typeParams,
                        0,
                        0,
                        node.kind as i64,
                        locp,
                    ) == 0
                    {
                        ok = 0;
                        break 'blk;
                    }
                    alifRustC_symtableSetPrivate(st, name);
                    if alifRustC_symtableNewMangledNames(st) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                    if visitSeqOther(st, typeParams, vTypeParam) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                }
                if visitSeq(st, node.v.classDef.bases) == 0
                    || alifRustC_symtableCheckKeywords(st, node.v.classDef.keywords) == 0
                    || visitSeqKeywordWithNull(st, node.v.classDef.keywords) == 0
                {
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableEnterBlock(st, name, CLASS_BLOCK, s, locp) == 0 {
                    ok = 0;
                    break 'blk;
                }
                alifRustC_symtableSetPrivate(st, name);
                if seqLen(typeParams) > 0 {
                    if alifRustC_symtableAddDef(st, alifRustC_idTypeParams(), DEF_LOCAL, locp) == 0
                        || alifRustC_symtableAddDef(st, alifRustC_strTypeParams(), USE, locp) == 0
                    {
                        ok = 0;
                        break 'blk;
                    }
                }
                if alifRustC_symtableGetDocString(node.v.classDef.body) != 0 {
                    alifRustC_steSetHasDocstring(st, 1);
                }
                if visitSeqStmt(st, node.v.classDef.body) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableExitBlock(st) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if seqLen(typeParams) > 0 && alifRustC_symtableExitBlock(st) == 0 {
                    ok = 0;
                    break 'blk;
                }
                alifRustC_symtableSetPrivate(st, tmp);
            }
            TYPE_ALIAS_K => {
                let nameExpr = node.v.typeAlias.name;
                if visitExpr(st, nameExpr) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let name = (&*(nameExpr as *const ExprMirror)).v.name.name;
                let isInClass = alifRustC_steCurType(st) == CLASS_BLOCK;
                let typeParams = node.v.typeAlias.typeParams;
                let isGeneric = seqLen(typeParams) > 0;
                if isGeneric {
                    if alifRustC_symtableEnterTypeParamBlock(
                        st,
                        name,
                        typeParams,
                        0,
                        0,
                        node.kind as i64,
                        locp,
                    ) == 0
                    {
                        ok = 0;
                        break 'blk;
                    }
                    if visitSeqOther(st, typeParams, vTypeParam) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                }
                if alifRustC_symtableEnterBlock(st, name, TYPE_ALIAS_BLOCK, s, locp) == 0 {
                    ok = 0;
                    break 'blk;
                }
                alifRustC_steSetCanSeeClassScope(st, if isInClass { 1 } else { 0 });
                if isInClass {
                    let valLoc = stmtLoc(node.v.typeAlias.val);
                    let valLocp = &valLoc as *const AlifSourceLocation as *const c_void;
                    if alifRustC_symtableAddDef(st, alifRustC_idClassDict(), USE, valLocp) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                }
                if visitExpr(st, node.v.typeAlias.val) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if alifRustC_symtableExitBlock(st) == 0 {
                    ok = 0;
                    break 'blk;
                }
                if isGeneric && alifRustC_symtableExitBlock(st) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            RETURN_K => {
                let val = node.v.return_.val;
                if !val.is_null() {
                    if visitExpr(st, val) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                    alifRustC_steSetReturnsValue(st, 1);
                }
            }
            DELETE_K => {
                if visitSeq(st, node.v.delete_.targets) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            ASSIGN_K => {
                if visitSeq(st, node.v.assign.targets) == 0 || visitExpr(st, node.v.assign.val) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            AUG_ASSIGN_K => {
                if visitExpr(st, node.v.augAssign.target) == 0
                    || visitExpr(st, node.v.augAssign.val) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            FOR_K => {
                if visitExpr(st, node.v.for_.target) == 0
                    || visitExpr(st, node.v.for_.iter) == 0
                    || visitSeqStmt(st, node.v.for_.body) == 0
                {
                    ok = 0;
                    break 'blk;
                }
                let then = node.v.for_.then;
                if !then.is_null() && visitSeqStmt(st, then) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            WHILE_K => {
                if visitExpr(st, node.v.while_.condition) == 0
                    || visitSeqStmt(st, node.v.while_.body) == 0
                {
                    ok = 0;
                    break 'blk;
                }
                let then = node.v.while_.then;
                if !then.is_null() && visitSeqStmt(st, then) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            IF_K => {
                if visitExpr(st, node.v.if_.condition) == 0 || visitSeqStmt(st, node.v.if_.body) == 0 {
                    ok = 0;
                    break 'blk;
                }
                let els = node.v.if_.else_;
                if !els.is_null() && visitSeqStmt(st, els) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            WITH_K => {
                if visitSeqOther(st, node.v.with_.items, vWithItem) == 0
                    || visitSeqStmt(st, node.v.with_.body) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            RAISE_K => {
                let exc = node.v.raise.exc;
                if !exc.is_null() {
                    if visitExpr(st, exc) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                    let cause = node.v.raise.cause;
                    if !cause.is_null() && visitExpr(st, cause) == 0 {
                        ok = 0;
                        break 'blk;
                    }
                }
            }
            TRY_K => {
                if visitSeqStmt(st, node.v.try_.body) == 0
                    || visitSeqOther(st, node.v.try_.handlers, vExcepthandler) == 0
                    || visitSeqStmt(st, node.v.try_.else_) == 0
                    || visitSeqStmt(st, node.v.try_.finalBody) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            TRY_STAR_K => {
                if visitSeqStmt(st, node.v.tryStar.body) == 0
                    || visitSeqOther(st, node.v.tryStar.handlers, vExcepthandler) == 0
                    || visitSeqStmt(st, node.v.tryStar.else_) == 0
                    || visitSeqStmt(st, node.v.tryStar.finalBody) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            IMPORT_K => {
                if visitSeqOther(st, node.v.import.names, vAlias) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            IMPORT_FROM_K => {
                if visitSeqOther(st, node.v.importFrom.names, vAlias) == 0
                    || alifRustC_symtableCheckImportFrom(st, s) == 0
                {
                    ok = 0;
                    break 'blk;
                }
            }
            EXPR_K => {
                if visitExpr(st, node.v.expression.val) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            GLOBAL_K => {
                if visitScopeNames(st, node.v.global.names, locp, DEF_GLOBAL, 1) == 0 {
                    ok = 0;
                    break 'blk;
                }
            }
            NONLOCAL_K => {
                if visitScopeNames(st, node.v.nonlocal.names, locp, DEF_NONLOCAL, 0) == 0 {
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

const DEF_IMPORT: i64 = 128; // (2<<6) في AlifCore_SymTable.h
const MODULE_BLOCK: i64 = 2;

/// `symtable_visitAlias` منقولة. اختيار الاسم وقصّ ما قبل النقطة وكشف `*` يبقى في
/// ++C (نداءات UStr بدلالات دقيقة)؛ القرار هنا: تسجيل الاسم أم رفض `*` خارج الوحدة.
#[no_mangle]
pub unsafe extern "C" fn alifRustC_symtableVisitAlias(st: *mut SymTable, a: *mut c_void) -> i64 {
    let mut loc = AlifSourceLocation {
        lineNo: 0,
        endLineNo: 0,
        colOffset: 0,
        endColOffset: 0,
    };
    alifRustC_aliasLocation(a, &mut loc as *mut AlifSourceLocation as *mut c_void);
    let locp = &loc as *const AlifSourceLocation as *const c_void;
    let mut storeName: *mut c_void = core::ptr::null_mut();
    let kind = alifRustC_aliasStoreName(a, &mut storeName);
    if kind < 0 {
        return 0;
    }
    if kind == 0 {
        let r = alifRustC_symtableAddDef(st, storeName, DEF_IMPORT, locp);
        alifRustC_decref(storeName);
        return r;
    }
    if alifRustC_steCurType(st) != MODULE_BLOCK {
        let r = alifRustC_symtableImportStarError(st, locp);
        alifRustC_decref(storeName);
        return r;
    }
    alifRustC_decref(storeName);
    1
}

/// `symtable_visitExcepthandler` منقولة. لا حارس عودية هنا في ++C، فلا هنا: الدالة
/// تزور نوع الاستثناء واسمه ثم جسم المعالج.
#[no_mangle]
pub unsafe extern "C" fn alifRustC_symtableVisitExcepthandler(
    st: *mut SymTable,
    eh: *mut c_void,
) -> i64 {
    let node = &*(eh as *const ExcepthandlerMirror);
    let loc = AlifSourceLocation {
        lineNo: node.lineNo,
        endLineNo: node.endLineNo,
        colOffset: node.colOffset,
        endColOffset: node.endColOffset,
    };
    let locp = &loc as *const AlifSourceLocation as *const c_void;
    let ty = node.v.exceptHandler.r#type;
    if !ty.is_null() && visitExpr(st, ty) == 0 {
        return 0;
    }
    let name = node.v.exceptHandler.name;
    if !name.is_null() && alifRustC_symtableAddDef(st, name, DEF_LOCAL, locp) == 0 {
        return 0;
    }
    visitSeqStmt(st, node.v.exceptHandler.body)
}

/// `symtable_visitWithItem` منقولة: زيارة تعبير السياق ثم المتغيّر إن وُجد.
/// الحقول من مرآة الشجرة (`WithItemMirror`)، لا من جسور.
#[no_mangle]
pub unsafe extern "C" fn alifRustC_symtableVisitWithItem(
    st: *mut SymTable,
    item: *mut c_void,
) -> i64 {
    let node = &*(item as *const WithItemMirror);
    if visitExpr(st, node.contextExpr) == 0 {
        return 0;
    }
    if !node.optionalVars.is_null() && visitExpr(st, node.optionalVars) == 0 {
        return 0;
    }
    1
}

/// `symtable_visitParams` منقولة: تسجيل كل معامل براية DEF_PARAM في موضعه.
unsafe fn visitParams(st: *mut SymTable, args: *mut c_void) -> i64 {
    let n = seqLen(args);
    let mut i: i64 = 0;
    while i < n {
        let node = &*(seqGet(args, i) as *const ArgMirror);
        let loc = AlifSourceLocation {
            lineNo: node.lineNo,
            endLineNo: node.endLineNo,
            colOffset: node.colOffset,
            endColOffset: node.endColOffset,
        };
        let locp = &loc as *const AlifSourceLocation as *const c_void;
        if alifRustC_symtableAddDef(st, node.arg, DEF_PARAM, locp) == 0 {
            return 0;
        }
        i += 1;
    }
    1
}

/// `symtable_visitArguments` منقولة: المواضع ثم العادي ثم الكلمات فقط، ثم `*` و`**`.
#[no_mangle]
pub unsafe extern "C" fn alifRustC_symtableVisitArguments(
    st: *mut SymTable,
    a: *mut c_void,
) -> i64 {
    let posOnly = alifRustC_argsPosOnly(a);
    if !posOnly.is_null() && visitParams(st, posOnly) == 0 {
        return 0;
    }
    let args = alifRustC_argsArgs(a);
    if !args.is_null() && visitParams(st, args) == 0 {
        return 0;
    }
    let kwOnly = alifRustC_argsKwOnly(a);
    if !kwOnly.is_null() && visitParams(st, kwOnly) == 0 {
        return 0;
    }
    let varArg = alifRustC_argsVarArg(a);
    if !varArg.is_null() {
        let node = &*(varArg as *const ArgMirror);
        let loc = AlifSourceLocation {
            lineNo: node.lineNo,
            endLineNo: node.endLineNo,
            colOffset: node.colOffset,
            endColOffset: node.endColOffset,
        };
        let locp = &loc as *const AlifSourceLocation as *const c_void;
        if alifRustC_symtableAddDef(st, node.arg, DEF_PARAM, locp) == 0 {
            return 0;
        }
        alifRustC_steSetVarArgs(st, 1);
    }
    let kwArg = alifRustC_argsKwArg(a);
    if !kwArg.is_null() {
        let node = &*(kwArg as *const ArgMirror);
        let loc = AlifSourceLocation {
            lineNo: node.lineNo,
            endLineNo: node.endLineNo,
            colOffset: node.colOffset,
            endColOffset: node.endColOffset,
        };
        let locp = &loc as *const AlifSourceLocation as *const c_void;
        if alifRustC_symtableAddDef(st, node.arg, DEF_PARAM, locp) == 0 {
            return 0;
        }
        alifRustC_steSetVarKeywords(st, 1);
    }
    1
}

/// `symtable_visitKeyword` منقولة: زيارة قيمة الكلمة المفتاحية فقط.
#[no_mangle]
pub unsafe extern "C" fn alifRustC_symtableVisitKeyword(
    st: *mut SymTable,
    kw: *mut c_void,
) -> i64 {
    let node = &*(kw as *const KeywordMirror);
    if visitExpr(st, node.val) == 0 {
        return 0;
    }
    1
}
