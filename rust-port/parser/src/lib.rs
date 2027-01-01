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
    // التوقيعان مطابقان حرفيًا لتعريفيهما في `bridges.cpp` (و++C هو الحقيقة):
    // `alifRustP_parserNew` يأخذ `void*` للرابع، و`alifRustP_parserFree` يأخذ
    // `AlifParser*`. أي اختلاف هنا يرفع `clashing_extern_declarations` ولا يوقّع شيئًا
    // على x86-64، أي عيب صامت.
    fn alifRustP_parserNew(tok: *mut c_void, startRule: i32, flags: i32,
        featureVersion: i32, errCode: *mut c_void, astMem: *mut c_void) -> *mut AlifParser;
    fn alifRustP_parserFree(p: *mut AlifParser);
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
    let p = alifRustP_parserNew(tok, 257, 0, 4, core::ptr::null_mut(), astMem);
    if p.is_null() { return core::ptr::null_mut(); }
    alifRustP_initKeywords(p);
    let res = alifRustParser_atom1(p);
    alifRustP_parserFree(p);
    res
}

// ---------------------------------------------------------------- stage 2: transpiled rules
extern "C" {
    fn alifRustParser_expression(p: *mut AlifParser) -> *mut c_void;
    fn alifRustP_stackOverflow(p: *mut AlifParser);
    fn alifRustP_errOccurred() -> AlifIntT;
}

pub const COLON: AlifIntT = 11;


pub mod actions;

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
    fn alifRustC_astNewAugAssign(op: i32, target: *mut c_void, val: *mut c_void,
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

/// `alifAST_augAssign`: القرارات في رست، والتخطيط في ++C.
///
/// الإثبات: تخريب عامل واحد (`*=` يصير `+=`) أسقط ٥ برامج قبل النقل،
/// بتوزيع ٠/٢/٢/١ وصفر انهيار (كلها صنف أ).
#[no_mangle]
pub unsafe extern "C" fn alifRustAST_augAssign(target: *mut c_void, op: i32, val: *mut c_void,
                                               line: i32, col: i32, endline: i32, endcol: i32,
                                               mem: *mut c_void) -> *mut c_void {
    if target.is_null() || val.is_null() || op == 0 {
        return core::ptr::null_mut();
    }
    alifRustC_astNewAugAssign(op, target, val, line, col, endline, endcol, mem)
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

/// `format_floatShort` في `AlifStrToDouble.cpp`: قرارات التنسيق وحدها.
///
/// ++C يحسب `use_exp` و`exp` و`decpt` وحدود الأرقام `vdigits_start`/`vdigits_end`
/// ثم يكتب النص بـ`memset`/`strncpy`. القرارات هنا، والكتابة تبقى في ++C.
///
/// الإثبات: تخريب `decpt > 16` إلى `decpt > 15` (حالة `'r'`) أسقط ٥ برامج
/// صنف أ بتوزيع ٠/٢/٢/١ قبل النقل.
///
/// `out`: [use_exp, exp, decpt, vdigits_start, vdigits_end]. يعيد ٠ عند النجاح،
/// و-١ لرمز تنسيق غير معروف (يقابل `default: goto exit` في ++C).
#[no_mangle]
pub unsafe extern "C" fn alifRustOS_floatShortPlan(fmt: i32, precision: i64, add_dot0: i32,
                                                   decpt_in: i64, digits_len: i64, alt: i32,
                                                   out: *mut i64) -> i32 {
    if out.is_null() {
        return -1;
    }
    let mut use_exp: i32 = 0;
    let mut vdigits_end: i64 = digits_len;
    match fmt as u8 as char {
        'e' => {
            use_exp = 1;
            vdigits_end = precision;
        }
        'f' => {
            vdigits_end = decpt_in + precision;
        }
        'g' => {
            let limit = if add_dot0 != 0 { precision - 1 } else { precision };
            if decpt_in <= -4 || decpt_in > limit {
                use_exp = 1;
            }
            if alt != 0 {
                vdigits_end = precision;
            }
        }
        'r' => {
            if decpt_in <= -4 || decpt_in > 16 {
                use_exp = 1;
            }
        }
        _ => return -1,
    }
    let mut exp: i64 = 0;
    let mut decpt = decpt_in;
    if use_exp != 0 {
        exp = decpt_in - 1;
        decpt = 1;
    }
    let vdigits_start = if decpt <= 0 { decpt - 1 } else { 0 };
    if use_exp == 0 && add_dot0 != 0 {
        vdigits_end = if vdigits_end > decpt { vdigits_end } else { decpt + 1 };
    } else {
        vdigits_end = if vdigits_end > decpt { vdigits_end } else { decpt };
    }
    *out.add(0) = use_exp as i64;
    *out.add(1) = exp;
    *out.add(2) = decpt;
    *out.add(3) = vdigits_start;
    *out.add(4) = vdigits_end;
    0
}

/// `alifOS_doubleToString` في `AlifStrToDouble.cpp`: قرارات الصيغة قبل التنسيق.
///
/// ++C يختار جدول النصوص (كبير/صغير)، ويحوّل الرمز الكبير إلى صغير، ويضبط `mode`
/// و`_precision`، ثم ينادي `format_floatShort`. القرارات هنا، والنداء يبقى في ++C.
///
/// `out`: [formatCode, mode, precision, useUpperStrings]. يعيد ٠، و-١ لرمز غير صالح
/// (يقابل `default: return nullptr` في ++C) أو `'r'` بدقّة غير صفرية.
///
/// الإثبات: تخريب `mode = 3` إلى `mode = 2` في حالة `'f'` أسقط ١٨ برنامجًا
/// (١٦ صنف أ و٢ انهيار) بتوزيع ٤/٤/٢/٨ قبل النقل.
#[no_mangle]
pub unsafe extern "C" fn alifRustOS_doubleToStringPlan(fmt: i32, precision_in: i64,
                                                       out: *mut i64) -> i32 {
    if out.is_null() {
        return -1;
    }
    let mut fmt_out: i32 = fmt;
    let mut mode: i64;
    let mut precision: i64 = precision_in;
    let mut upper: i64 = 0;
    match fmt as u8 as char {
        'E' => {
            upper = 1;
            fmt_out = 'e' as i32;
            mode = 2;
            precision += 1;
        }
        'e' => {
            mode = 2;
            precision += 1;
        }
        'F' => {
            upper = 1;
            fmt_out = 'f' as i32;
            mode = 3;
        }
        'f' => {
            mode = 3;
        }
        'G' => {
            upper = 1;
            fmt_out = 'g' as i32;
            mode = 2;
            if precision == 0 {
                precision = 1;
            }
        }
        'g' => {
            mode = 2;
            if precision == 0 {
                precision = 1;
            }
        }
        'r' => {
            mode = 0;
            if precision != 0 {
                return -1;
            }
        }
        _ => return -1,
    }
    *out.add(0) = fmt_out as i64;
    *out.add(1) = mode;
    *out.add(2) = precision;
    *out.add(3) = upper;
    0
}

/// قراءة إشارة الأسّ في `_alif_dgStrToDouble` (DoubleToASCII.cpp).
///
/// ++C كان: `switch (c) { case '-': esign = 1; case '+': c = *++s; }` - أي أن
/// '-' تعني أسًّا سالبًا وأن '+' أو غياب الإشارة يعني موجبًا، والمؤشّر يتقدّم
/// حرفًا واحدًا عند وجود إشارة. القرار هنا، والتقدّم في ++C عبر `consumed`.
///
/// الإثبات: تخريب `esign = 1` إلى `0` لحالة '-' أسقط ٤ برامج صنف أ بتوزيع ٢/١/٠/١.
#[no_mangle]
pub unsafe extern "C" fn alifRustOS_exponentSign(p: *const u8, consumed: *mut i64) -> i32 {
    if p.is_null() || consumed.is_null() {
        return 0;
    }
    match *p {
        b'-' => {
            *consumed = 1;
            1
        }
        b'+' => {
            *consumed = 1;
            0
        }
        _ => {
            *consumed = 0;
            0
        }
    }
}

// ---------------------------------------------------------------- ActionHelpers: getKeys / getValues

/// مرآة `ASDLExprSeq` من `AlifCore_ASDL.h`: العناصر النوعية هنا مؤشرات، تبدأ عند ١٦.
#[repr(C)]
pub struct AsdlExprSeq {
    pub size: i64,
    pub elements: *mut *mut c_void,
    pub typed: [*mut c_void; 1],
}

/// مرآة `KeyValuePair` من `AlifParserEngine.h:78`: المفتاح ثم القيمة، مؤشران.
#[repr(C)]
pub struct KeyValuePair {
    pub key: *mut c_void,
    pub val: *mut c_void,
}

extern "C" {
    fn alifRustP_newExprSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
}

/// `alifParserEngine_getKeys` (`ActionHelpers.cpp:244`): مفاتيح عرض قاموس.
/// الإثبات (prs-02): تخريب على شكل واحد (قاموس بطول ٢ مفتاحه الأول null) أسقط
/// `dict_unpack_mixed` وحده من 1047.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_getKeys(p: *mut AlifParser, seq: *mut c_void) -> *mut c_void {
    let astMem = (*p).astMem;
    let len = if seq.is_null() { 0 } else { (*(seq as *const AsdlExprSeq)).size };
    let newSeq = alifRustP_newExprSeq(len, astMem);
    if newSeq.is_null() { return core::ptr::null_mut(); }
    let dst = &mut (*(newSeq as *mut AsdlExprSeq)).typed as *mut [*mut c_void; 1] as *mut *mut c_void;
    let src = seq as *const AsdlExprSeq;
    for i in 0..len {
        let pair = *(*src).elements.add(i as usize) as *const KeyValuePair;
        *dst.add(i as usize) = (*pair).key;
    }
    newSeq
}

/// `alifParserEngine_getValues` (`ActionHelpers.cpp:258`): قيم عرض قاموس.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_getValues(p: *mut AlifParser, seq: *mut c_void) -> *mut c_void {
    let astMem = (*p).astMem;
    let len = if seq.is_null() { 0 } else { (*(seq as *const AsdlExprSeq)).size };
    let newSeq = alifRustP_newExprSeq(len, astMem);
    if newSeq.is_null() { return core::ptr::null_mut(); }
    let dst = &mut (*(newSeq as *mut AsdlExprSeq)).typed as *mut [*mut c_void; 1] as *mut *mut c_void;
    let src = seq as *const AsdlExprSeq;
    for i in 0..len {
        let pair = *(*src).elements.add(i as usize) as *const KeyValuePair;
        *dst.add(i as usize) = (*pair).val;
    }
    newSeq
}
