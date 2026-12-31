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
    pub fn alifRustC_steSetGenerator(st: *mut SymTable, v: i64);
    pub fn alifRustC_steGetComprehension(st: *mut SymTable) -> i64;
    pub fn alifRustC_steIsFunctionLike(st: *mut SymTable) -> i64;
    pub fn alifRustC_idClass() -> *mut c_void;
    pub fn alifRustC_strLambda() -> *mut c_void;
    pub fn alifRustC_ustrEqualToUTF8(uStr: *mut c_void, s: *const c_char) -> i64;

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
