// Rust port of AlifCore's pegen parser. Stage 1: state mirrors + AST bindings.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
use core::ffi::c_void;

pub type AlifIntT = i32;

#[repr(C)]
pub struct Memo {
    _p: [u8; 0],
}

#[repr(C)]
pub struct AlifPToken {
    pub type_: AlifIntT,
    pub bytes: *mut c_void,     // AlifObject*
    pub level: AlifIntT,
    pub lineNo: AlifIntT,
    pub colOffset: AlifIntT,
    pub endLineNo: AlifIntT,
    pub endColOffset: AlifIntT,
    pub memo: *mut Memo,
    pub data: *mut c_void,      // AlifObject*
}

#[repr(C)]
pub struct KeywordToken {
    pub str_: *const u8,
    pub type_: AlifIntT,
}

#[repr(C)]
pub struct AlifParser {
    pub tok: *mut c_void,       // TokenState*
    pub tokens: *mut *mut AlifPToken,
    pub mark: AlifIntT,
    pub fill: AlifIntT,
    pub size: AlifIntT,
    pub astMem: *mut c_void,    // AlifASTMem*
    pub keywords: *mut *mut KeywordToken,
    pub softKeyword: *mut *mut u8,
    pub nKeywordList: AlifIntT,
    pub startRule: AlifIntT,
    pub errorCode: *mut AlifIntT,
    pub parsingStarted: AlifIntT,
    pub normalize: *mut c_void,
    pub startingLineNo: AlifIntT,
    pub startingColOffset: AlifIntT,
    pub errorIndicator: AlifIntT,
    pub flags: AlifIntT,
    pub featureVersion: AlifIntT,
    pub knownErrToken: *mut AlifPToken,
    pub level: AlifIntT,
    pub callInvalidRules: AlifIntT,
}

#[no_mangle]
pub extern "C" fn alifRustParser_layout(out: *mut usize) {
    unsafe {
        let v = out;
        let mut i = 0usize;
        macro_rules! put { ($e:expr) => { { *v.add(i) = $e; i += 1; } } }
        put!(core::mem::size_of::<AlifPToken>());
        put!(core::mem::offset_of!(AlifPToken, type_));
        put!(core::mem::offset_of!(AlifPToken, bytes));
        put!(core::mem::offset_of!(AlifPToken, level));
        put!(core::mem::offset_of!(AlifPToken, lineNo));
        put!(core::mem::offset_of!(AlifPToken, colOffset));
        put!(core::mem::offset_of!(AlifPToken, endLineNo));
        put!(core::mem::offset_of!(AlifPToken, endColOffset));
        put!(core::mem::offset_of!(AlifPToken, memo));
        put!(core::mem::offset_of!(AlifPToken, data));
        put!(core::mem::size_of::<KeywordToken>());
        put!(core::mem::offset_of!(KeywordToken, str_));
        put!(core::mem::offset_of!(KeywordToken, type_));
        put!(core::mem::size_of::<AlifParser>());
        put!(core::mem::offset_of!(AlifParser, tok));
        put!(core::mem::offset_of!(AlifParser, tokens));
        put!(core::mem::offset_of!(AlifParser, mark));
        put!(core::mem::offset_of!(AlifParser, fill));
        put!(core::mem::offset_of!(AlifParser, size));
        put!(core::mem::offset_of!(AlifParser, astMem));
        put!(core::mem::offset_of!(AlifParser, keywords));
        put!(core::mem::offset_of!(AlifParser, softKeyword));
        put!(core::mem::offset_of!(AlifParser, nKeywordList));
        put!(core::mem::offset_of!(AlifParser, startRule));
        put!(core::mem::offset_of!(AlifParser, errorCode));
        put!(core::mem::offset_of!(AlifParser, parsingStarted));
        put!(core::mem::offset_of!(AlifParser, normalize));
        put!(core::mem::offset_of!(AlifParser, startingLineNo));
        put!(core::mem::offset_of!(AlifParser, startingColOffset));
        put!(core::mem::offset_of!(AlifParser, errorIndicator));
        put!(core::mem::offset_of!(AlifParser, flags));
        put!(core::mem::offset_of!(AlifParser, featureVersion));
        put!(core::mem::offset_of!(AlifParser, knownErrToken));
        put!(core::mem::offset_of!(AlifParser, level));
        put!(core::mem::offset_of!(AlifParser, callInvalidRules));
    }
}

// ---------------------------------------------------------------- rules (stage 1)
extern "C" {
    fn alifRustP_fillToken(p: *mut AlifParser) -> AlifIntT;
    fn alifRustP_nameToken(p: *mut AlifParser) -> *mut c_void;
    fn alifRustP_parserNew(tok: *mut c_void, startRule: AlifIntT, flags: AlifIntT,
        featureVersion: AlifIntT, errCode: *mut AlifIntT, astMem: *mut c_void) -> *mut c_void;
    fn alifRustP_parserFree(p: *mut c_void);
    fn alifRustP_numberToken(p: *mut AlifParser) -> *mut c_void;
    fn alifRustP_expectToken(p: *mut AlifParser, type_: AlifIntT) -> *mut c_void;
    fn alifRustP_lastNonWhitespace(p: *mut AlifParser) -> *mut c_void;
    fn alifRustP_constant(val: *mut c_void, type_: *mut c_void, a: AlifIntT, b: AlifIntT,
        c: AlifIntT, d: AlifIntT, astMem: *mut c_void) -> *mut c_void;
    fn alifRustP_alifTrue() -> *mut c_void;
    fn alifRustP_alifFalse() -> *mut c_void;
    fn alifRustP_alifNone() -> *mut c_void;
    fn alifRustP_initKeywords(p: *mut AlifParser);
}


/// Mirror of AlifJumpTargetLabel (id only, as in the header).
#[repr(C)]
pub struct AlifJumpTargetLabel { pub id: AlifIntT }

/// Mirror of AlifCompilerInlinedComprehensionState; the transpiler needs the
/// real type so that field accesses on a state pointer type-check.
#[repr(C)]
pub struct AlifCompilerInlinedComprehensionState {
    pub pushedLocals: *mut c_void,
    pub tempSymbols: *mut c_void,
    pub fastHidden: *mut c_void,
    pub cleanup: AlifJumpTargetLabel,
}

// Names only: the parser never builds these, but the transpiler may emit the
// type in a signature, so the name has to resolve in this crate too.
#[repr(C)]
pub struct AlifCompilerFlags { pub flags: AlifIntT, pub featureVersion: AlifIntT }
#[repr(C)]
pub struct AlifCompileFBlockInfo {
    pub block: i32, pub loc: i32, pub exit: i32,
}

pub const MAXSTACK: AlifIntT = 6000;

/// NAME alternative of atom_rule: returns the Expr node (C++ ExprTy) or null.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_atomName(p: *mut AlifParser) -> *mut c_void {
    let pp = &mut *p;
    if pp.level >= MAXSTACK { pp.errorIndicator = 1; return core::ptr::null_mut(); }
    pp.level += 1;
    if pp.errorIndicator != 0 { pp.level -= 1; return core::ptr::null_mut(); }
    if pp.mark == pp.fill && alifRustP_fillToken(p) < 0 {
        pp.errorIndicator = 1;
        pp.level -= 1;
        return core::ptr::null_mut();
    }
    let res = alifRustP_nameToken(p);
    pp.level -= 1;
    res
}

pub const TRUE_KW: AlifIntT = 524;
pub const FALSE_KW: AlifIntT = 546;
pub const NONE_KW: AlifIntT = 544;

unsafe fn keyword_constant(p: *mut AlifParser, kw: AlifIntT, val: *mut c_void) -> *mut c_void {
    let pp = &mut *p;
    let tok = alifRustP_expectToken(p, kw);
    if tok.is_null() { return core::ptr::null_mut(); }
    let last = alifRustP_lastNonWhitespace(p);
    if last.is_null() { return core::ptr::null_mut(); }
    let lt = &*(last as *const AlifPToken);
    let (sl, sc) = { let t = &*(pp.tokens.add((pp.mark - 1) as usize) as *const *mut AlifPToken); if t.is_null() { (0, 0) } else { let tt = &**t; (tt.lineNo, tt.colOffset) } };
    let res = alifRustP_constant(val, core::ptr::null_mut(), sl, sc, lt.endLineNo, lt.endColOffset, pp.astMem);
    if res.is_null() { pp.errorIndicator = 1; }
    res
}

/// atom alternatives: NAME, TRUE, FALSE, NONE, NUMBER (first slice of atom_rule).
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_atom1(p: *mut AlifParser) -> *mut c_void {
    let pp = &mut *p;
    if pp.level >= MAXSTACK { pp.errorIndicator = 1; return core::ptr::null_mut(); }
    pp.level += 1;
    if pp.errorIndicator != 0 { pp.level -= 1; return core::ptr::null_mut(); }
    if pp.mark == pp.fill && alifRustP_fillToken(p) < 0 {
        pp.errorIndicator = 1; pp.level -= 1; return core::ptr::null_mut();
    }
    let mark = pp.mark;
    let mut res = alifRustP_nameToken(p);
    if res.is_null() {
        pp.mark = mark;
        res = keyword_constant(p, TRUE_KW, alifRustP_alifTrue());
        if res.is_null() {
            pp.mark = mark;
            res = keyword_constant(p, FALSE_KW, alifRustP_alifFalse());
            if res.is_null() {
                pp.mark = mark;
                res = keyword_constant(p, NONE_KW, alifRustP_alifNone());
                if res.is_null() {
                    pp.mark = mark;
                    res = alifRustP_numberToken(p);
                }
            }
        }
    }
    pp.level -= 1;
    res
}

/// Driver used by the harness: build a parser over a string and run one rule on it.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_runAtomName(tok: *mut c_void, astMem: *mut c_void) -> *mut c_void {
    let p = alifRustP_parserNew(tok, 257, 0, 4, core::ptr::null_mut(), astMem) as *mut AlifParser;
    if p.is_null() { return core::ptr::null_mut(); }
    alifRustP_initKeywords(p);
    let res = alifRustParser_atom1(p);
    alifRustP_parserFree(p as *mut c_void);
    res
}

// ---------------------------------------------------------------- stage 2: transpiled rules
extern "C" {
    fn alifRustParser_expression(p: *mut AlifParser) -> *mut c_void;
    fn alifRustP_stackOverflow(p: *mut AlifParser);
    fn alifRustP_errOccurred() -> AlifIntT;
}

pub const COLON: AlifIntT = 11;


#[path = "rules.rs"]
pub mod rules;

/// Entry point: run the file-level rule of the ported parser on a parser whose
/// keywords are already initialised (alifRustP_initKeywords).
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_parseFile(p: *mut AlifParser) -> *mut c_void {
    rules::alifRustParser_fileRun_rule(p)
}

extern "C" {
    fn alifRustC_astNewUnaryOp(op: i32, operand: *mut c_void, line: i32, col: i32,
                                endline: i32, endcol: i32, mem: *mut c_void) -> *mut c_void;
    fn alifRustC_astNewBinOp(op: i32, left: *mut c_void, right: *mut c_void,
                             line: i32, col: i32, endline: i32, endcol: i32, mem: *mut c_void) -> *mut c_void;
}

/// `alifAST_binOp`: قرارات الباني في رست (الحقول المطلوبة)، والتخطيط في ++C.
///
/// الإثبات: تخريب عامل واحد (`Pow` يصير `Add`) أسقط ٣٧ برنامجًا بالاسم قبل النقل،
/// بتوزيع ١٣/٩/١٥/١٢.
#[no_mangle]
pub unsafe extern "C" fn alifRustAST_binOp(left: *mut c_void, op: i32, right: *mut c_void,
                                           line: i32, col: i32, endline: i32, endcol: i32,
                                           mem: *mut c_void) -> *mut c_void {
    if left.is_null() || right.is_null() || op == 0 {
        return core::ptr::null_mut();
    }
    alifRustC_astNewBinOp(op, left, right, line, col, endline, endcol, mem)
}

/// `alifAST_unaryOp`: القرارات في رست، والتخطيط في ++C.
///
/// الإثبات: تخريب عامل واحد (`USub` يصير `UAdd`) أسقط ١٥٥ برنامجًا قبل النقل،
/// بتوزيع ٤٤/٣٠/٣٥/٤٦.
#[no_mangle]
pub unsafe extern "C" fn alifRustAST_unaryOp(op: i32, operand: *mut c_void, line: i32, col: i32,
                                             endline: i32, endcol: i32, mem: *mut c_void) -> *mut c_void {
    if operand.is_null() || op == 0 {
        return core::ptr::null_mut();
    }
    alifRustC_astNewUnaryOp(op, operand, line, col, endline, endcol, mem)
}

// ---------------------------------------------------------------- ActionHelpers: getCmpOps

/// مرآة `ASDLSeq`/`ASDLIntSeq` من `AlifCore_ASDL.h`: الحجم، ثم متجه العناصر، ثم
/// العناصر النوعية (وهي هنا `AlifIntT`، أي `i32`، فتبدأ عند الإزاحة ١٦).
#[repr(C)]
pub struct AsdlIntSeq {
    pub size: i64,
    pub elements: *mut *mut c_void,
    pub typed: [i32; 1],
}

/// مرآة `CompExprPair` من `AlifParserEngine.h:72`: العامل، ثم المعامل.
#[repr(C)]
pub struct CompExprPair {
    pub cmpOp: i32,
    pub expr: *mut c_void,
}

extern "C" {
    fn alifRustP_newIntSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
}

/// `alifParserEngine_getCmpOps` (`ActionHelpers.cpp:139`): عوامل سلسلة مقارنة،
/// تُسحب من الأزواج التي جمعتها القاعدة.
///
/// الإثبات (prs-01): تخريب `cmpOp` واحد في هذا الجسم أسقط شواهد السلسلة بالاسم،
/// وهي `cmp01_chain` و`197_chained_cmp` و`99_compare_chain` و`num04_chain`؛
/// والتخريب قبل النقل على الجسم ++C لم يحرّك شيئًا، فالجسم المنفَّذ كان ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_getCmpOps(p: *mut AlifParser, seq: *mut c_void) -> *mut c_void {
    let astMem = (*p).astMem;
    let len = if seq.is_null() { 0 } else { (*(seq as *const AsdlIntSeq)).size };
    let newSeq = alifRustP_newIntSeq(len, astMem);
    if newSeq.is_null() { return core::ptr::null_mut(); }
    let dst = &mut (*(newSeq as *mut AsdlIntSeq)).typed as *mut [i32; 1] as *mut i32;
    let src = seq as *const AsdlIntSeq;
    for i in 0..len {
        let pair = *(*src).elements.add(i as usize) as *const CompExprPair;
        *dst.add(i as usize) = (*pair).cmpOp;
    }
    newSeq
}
