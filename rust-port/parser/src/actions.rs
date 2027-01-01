//! أفعال التحليل (action helpers) المنقولة إلى رست.
//!
//! كل شريحة تضيف دوالها هنا، و`lib.rs` يعلن الملف مرة واحدة (`pub mod actions;`).
//! السبب: `lib.rs` كان نقطة تصادم دائمة بين الشرائح لأن كل واحدة تضيف في ذيله؛
//! بهذا الملف يبقى التصادم سطرًا واحدًا، والمراجعة تصير «شريحة = ملف».
#![allow(non_snake_case)]

use core::ffi::c_void;

use crate::{AlifParser, AsdlExprSeq, CompExprPair, KeyValuePair};

/// مرآة `SlashWithDefault` من `AlifParserEngine.h`: قائمة الأسماء قبل `/`، وقائمة
/// الأسماء التي لها قيم افتراضية.
#[repr(C)]
pub struct SlashWithDefault {
    pub plainNames: *mut c_void,
    pub namesWithDefaults: *mut c_void,
}

/// مرآة `StarEtc` من `AlifParserEngine.h:96`: `*وسائط`، ثم الوسائط المفتاحية فقط،
/// ثم `**مفاتيح`.
#[repr(C)]
pub struct StarEtc {
    pub varArg: *mut c_void,
    pub kwOnlyArgs: *mut c_void,
    pub kwArg: *mut c_void,
}

extern "C" {
    fn alifRustP_astMemMalloc(size: i64, astMem: *mut c_void) -> *mut c_void;
    fn alifRustP_newExprSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
    fn alifRustP_newGenericSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
    fn alifRustP_alifTrue() -> *mut c_void;
    fn alifRustP_alifFalse() -> *mut c_void;
    fn alifRustP_alifNone() -> *mut c_void;
    fn alifRustP_errUnexpectedAssign(type_: i32, lineNo: i32);
    static _alifEllipsisObject_: c_void;
    fn alifRustP_dummyName(p: *mut AlifParser) -> *mut c_void;
    fn alifRustP_addTypeCommentToArg(p: *mut AlifParser, arg: *mut c_void, tc: *mut c_void) -> *mut c_void;
    fn alifRustP_newKeywordSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
    fn alifRustP_seqSetUntyped(seq: *mut c_void, i: i32, v: *mut c_void);
    fn alifRustP_ustrFromFormat2(a: *mut c_void, b: *mut c_void) -> *mut c_void;
    fn alifRustP_internImmortal(s: *mut c_void) -> *mut c_void;
    fn alifRustAST_name(a0: *mut c_void, a1: i32, a2: i32, a3: i32, a4: i32,
                        a5: i32, a6: *mut c_void) -> *mut c_void;
    fn alifRustP_internFromString(s: *const i8) -> *mut c_void;
    fn alifRustP_newArgSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
    fn alifRustAST_arguments(a0: *mut c_void, a1: *mut c_void, a2: *mut c_void, a3: *mut c_void,
                             a4: *mut c_void, a5: *mut c_void, a6: *mut c_void,
                             a7: *mut c_void) -> *mut c_void;
    fn alifRustP_makePosOnlyArgs(p: *mut AlifParser, a1: *mut c_void, a2: *mut c_void,
                                 out: *mut *mut c_void) -> i32;
    fn alifRustP_makePosArgs(p: *mut AlifParser, a1: *mut c_void, a2: *mut c_void,
                             out: *mut *mut c_void) -> i32;
    fn alifRustP_makePosDefaults(p: *mut AlifParser, a1: *mut c_void, a2: *mut c_void,
                                 out: *mut *mut c_void) -> i32;
    fn alifRustP_makeKwArgs(p: *mut AlifParser, a1: *mut c_void, out1: *mut *mut c_void,
                            out2: *mut *mut c_void) -> i32;
    fn alifRustP_newIdentifierSeq(size: i64, astMem: *mut c_void) -> *mut c_void;
    fn alifRustAST_alias(a0: *mut c_void, a1: *mut c_void, a2: i32, a3: i32, a4: i32,
                         a5: i32, a6: *mut c_void) -> *mut c_void;
    fn alifRustP_listAddAlifObj(astMem: *mut c_void, o: *mut c_void) -> i32;
    fn alifRustAST_nameOf(e: *mut c_void) -> *mut c_void;
    fn alifRustP_seqExtractStarExprs(p: *mut AlifParser, seq: *mut c_void) -> *mut c_void;
    fn alifRustP_seqDeleteStarExprs(p: *mut AlifParser, seq: *mut c_void) -> *mut c_void;
    fn alifRustAST_call(a0: *mut c_void, a1: *mut c_void, a2: *mut c_void,
                        a3: i32, a4: i32, a5: i32, a6: i32, a7: *mut c_void) -> *mut c_void;
}

/// `alifParserEngine_slashWithDefault` (`ActionHelpers.cpp:264`): تجميع قائمتي
/// التوقيع حول علامة `/`. الباب من اللغة: `دالة f(أ, /, ب=1)`.
///
/// الإثبات (prs-03): تخريب `plainNames` إلى `null` أسقط شواهد التوقيعات بالاسم.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_slashWithDefault(
    p: *mut AlifParser,
    plainNames: *mut c_void,
    namesWithDefaults: *mut c_void,
) -> *mut c_void {
    let mem = alifRustP_astMemMalloc(core::mem::size_of::<SlashWithDefault>() as i64, (*p).astMem);
    if mem.is_null() {
        return core::ptr::null_mut();
    }
    let a = mem as *mut SlashWithDefault;
    (*a).plainNames = plainNames;
    (*a).namesWithDefaults = namesWithDefaults;
    mem
}

/// `alifParserEngine_starEtc` (`ActionHelpers.cpp:293`): تجميع `*وسائط` و`**مفاتيح`
/// والوسائط المفتاحية فقط في عقدة واحدة. الباب من اللغة: `دالة f(*أ, **ك)`.
///
/// الإثبات (prs-03): تخريب `kwArg` إلى `null` حين لا `*وسائط` أسقط
/// `fn03_kwargs` بالاسم وحده.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_starEtc(
    p: *mut AlifParser,
    varArg: *mut c_void,
    kwOnlyArgs: *mut c_void,
    kwArg: *mut c_void,
) -> *mut c_void {
    let mem = alifRustP_astMemMalloc(core::mem::size_of::<StarEtc>() as i64, (*p).astMem);
    if mem.is_null() {
        return core::ptr::null_mut();
    }
    let a = mem as *mut StarEtc;
    (*a).varArg = varArg;
    (*a).kwOnlyArgs = kwOnlyArgs;
    (*a).kwArg = kwArg;
    mem
}

/// `alifParserEngine_getExprs` (`ActionHelpers.cpp:147`): معاملات نداء، تُسحب من
/// الأزواج التي جمعتها القاعدة. الباب من اللغة: `جمع(أ، ب)`.
///
/// الإثبات (prs-04): تخريب يأخذ `key` بدل `expr` أسقط شواهد النداء بالاسم.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_getExprs(p: *mut AlifParser, seq: *mut c_void) -> *mut c_void {
    let astMem = (*p).astMem;
    let len = if seq.is_null() { 0 } else { (*(seq as *const AsdlExprSeq)).size };
    let newSeq = alifRustP_newExprSeq(len, astMem);
    if newSeq.is_null() {
        return core::ptr::null_mut();
    }
    let dst = &mut (*(newSeq as *mut AsdlExprSeq)).typed as *mut [*mut c_void; 1] as *mut *mut c_void;
    let src = seq as *const AsdlExprSeq;
    for i in 0..len {
        let pair = *(*src).elements.add(i as usize) as *const CompExprPair;
        *dst.add(i as usize) = (*pair).expr;
    }
    newSeq
}

/// `alifParserEngine_collectCallSeqs` (`ActionHelpers.cpp:778`): يبني عقدة النداء من
/// المعاملات الموضعية + معاملات `*`، ويفصل المفاتيح عن `**`. الباب من اللغة: `f(أ، ب)`
/// و`f(*أ، ك=1)` - قاعدة `وسيطات` في `AlifParser.cpp:2433`.
///
/// الإثبات (prs-05): تخريب يأخذ `stars[i]` بدل `args[i]` في المعاملات الموضعية أسقط
/// شواهد النداء بالاسم.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_collectCallSeqs(
    p: *mut AlifParser,
    a: *mut c_void,
    b: *mut c_void,
    lineNo: i32,
    colOffset: i32,
    endLineNo: i32,
    endColOffset: i32,
    astMem: *mut c_void,
) -> *mut c_void {
    let argsLen = if a.is_null() { 0 } else { (*(a as *const AsdlExprSeq)).size };
    let mut totalLen = argsLen;

    if b.is_null() {
        return alifRustAST_call(alifRustP_dummyName(p), a, core::ptr::null_mut(),
                                lineNo, colOffset, endLineNo, endColOffset, astMem);
    }

    let stars = alifRustP_seqExtractStarExprs(p, b);
    let keywords = alifRustP_seqDeleteStarExprs(p, b);

    if !stars.is_null() {
        totalLen += (*(stars as *const AsdlExprSeq)).size;
    }

    let args = alifRustP_newExprSeq(totalLen, astMem);
    if args.is_null() {
        return core::ptr::null_mut();
    }

    let dst = &mut (*(args as *mut AsdlExprSeq)).typed as *mut [*mut c_void; 1] as *mut *mut c_void;
    let srcA = a as *const AsdlExprSeq;
    let srcS = stars as *const AsdlExprSeq;
    let mut i = 0i64;
    while i < argsLen {
        *dst.add(i as usize) = *(*srcA).elements.add(i as usize);
        i += 1;
    }
    while i < totalLen {
        *dst.add(i as usize) = *(*srcS).elements.add((i - argsLen) as usize);
        i += 1;
    }

    alifRustAST_call(alifRustP_dummyName(p), args, keywords,
                     lineNo, colOffset, endLineNo, endColOffset, astMem)
}

/// `alifParserEngine_joinSequences` (`ActionHelpers.cpp:274`): لصق تسلسلين في تسلسل
/// عام واحد. الباب من اللغة: `f(*أ، ب=2)` - قاعدة `وسيط_مفتاحي_او_نجمة+ "," ...+`
/// في `AlifParser.cpp:2129`، وأيضًا تركيب قوائم الوسائط في `make_arguments`.
///
/// الإثبات (prs-06): تخريب يُسقط المجموعة الثانية أسقط شواهد النداء المفتاحي بالاسم.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_joinSequences(
    p: *mut AlifParser,
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    let firstLen = if a.is_null() { 0 } else { (*(a as *const AsdlExprSeq)).size };
    let secondLen = if b.is_null() { 0 } else { (*(b as *const AsdlExprSeq)).size };
    let newSeq = alifRustP_newGenericSeq(firstLen + secondLen, (*p).astMem);
    if newSeq.is_null() {
        return core::ptr::null_mut();
    }
    let dst = &mut (*(newSeq as *mut AsdlExprSeq)).typed as *mut [*mut c_void; 1] as *mut *mut c_void;
    let srcA = a as *const AsdlExprSeq;
    let srcB = b as *const AsdlExprSeq;
    let mut k = 0usize;
    let mut i = 0i64;
    while i < firstLen {
        *dst.add(k) = *(*srcA).elements.add(i as usize);
        k += 1;
        i += 1;
    }
    i = 0;
    while i < secondLen {
        *dst.add(k) = *(*srcB).elements.add(i as usize);
        k += 1;
        i += 1;
    }
    newSeq
}

// ---------------------------------------------------------------- getExprName

/// رأس عقدة التعبير (`class Expr` في `AlifCore_AST.h:315`): النوع، ثم حشو، ثم
/// الاتحاد (أول مؤشر فيه `V.constant.val`)، ثم الإزاحات.
#[repr(C)]
pub struct ExprHdr {
    pub type_: i32,
    pub _pad: i32,
    pub v: *mut c_void,
    pub lineNo: i32,
    pub colOffset: i32,
    pub endLineNo: i32,
    pub endColOffset: i32,
}

const BOOL_OP_K: i32 = 1;
const NAMED_EXPR_K: i32 = 2;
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
const AWAIT_K: i32 = 14;
const YIELD_K: i32 = 15;
const YIELD_FROM_K: i32 = 16;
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
/// `_alifParserEngine_getExprName` (`ActionHelpers.cpp:698`): اسم نوع التعبير كما
/// يظهر في رسالة «لا يمكن الإسناد لـ …». الباب من اللغة: `لكل 1 في [1,2]:` (هدف
/// حلقة غير صالح) عبر `RAISE_SYNTAX_ERROR_INVALID_TARGET` في `AlifParser.cpp:8832`.
///
/// الحروف مولَّدة من نص ++C نفسه بسكربت (`/tmp/gen_exprname.py`)، لا مكتوبة من
/// الذاكرة: رسالة الخطأ تُقارن حرفًا بحرف، وكلمة واحدة تكفي لسقوط شاهد.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_getExprName(e: *mut c_void) -> *const u8 {
    let ex = &*(e as *const ExprHdr);
    match ex.type_ {
        ATTRIBUTE_K => b"\xd8\xb5\xd9\x81\xd8\xa9\x00".as_ptr(),
        SUB_SCRIPT_K => b"\xd9\x86\xd8\xb5\x20\xd9\x81\xd8\xb1\xd8\xb9\xd9\x8a\x00".as_ptr(),
        STAR_K => b"\xd9\x86\xd8\xac\xd9\x85\xd9\x8a\x00".as_ptr(),
        NAME_K => b"\xd8\xa7\xd8\xb3\xd9\x85\x00".as_ptr(),
        LIST_K => b"\xd9\x85\xd8\xb5\xd9\x81\xd9\x88\xd9\x81\xd8\xa9\x00".as_ptr(),
        TUPLE_K => b"\xd9\x85\xd8\xaa\xd8\xb1\xd8\xa7\xd8\xa8\xd8\xb7\xd8\xa9\x00".as_ptr(),
        LAMBDA_K => b"\xd8\xae\xd8\xb7\xd9\x8a\xd8\xa9\x00".as_ptr(),
        CALL_K => b"\xd8\xa7\xd8\xb3\xd8\xaa\xd8\xaf\xd8\xb9\xd8\xa7\xd8\xa1\x20\xd8\xaf\xd8\xa7\xd9\x84\xd8\xa9\x00".as_ptr(),
        BOOL_OP_K | BIN_OP_K | UNARY_OP_K => b"\xd8\xaa\xd8\xb9\xd8\xa8\xd9\x8a\xd8\xb1\x00".as_ptr(),
        GENERATOR_EXPR_K => b"\xd8\xaa\xd8\xb9\xd8\xa8\xd9\x8a\xd8\xb1\x20\xd8\xaa\xd9\x88\xd9\x84\xd9\x8a\xd8\xaf\xd9\x8a\x00".as_ptr(),
        YIELD_K | YIELD_FROM_K => b"\xd8\xaa\xd8\xb9\xd8\xa8\xd9\x8a\xd8\xb1\x20\xd8\xa7\xd9\x86\xd8\xaa\xd8\xac\x00".as_ptr(),
        AWAIT_K => b"\xd8\xaa\xd8\xb9\xd8\xa8\xd9\x8a\xd8\xb1\x20\xd8\xa7\xd9\x86\xd8\xaa\xd8\xb8\xd8\xb1\x00".as_ptr(),
        LIST_COMP_K => b"\xd9\x85\xd8\xb5\xd9\x81\xd9\x88\xd9\x81\xd8\xa9\x20\xd8\xb6\xd9\x85\xd9\x86\xd9\x8a\xd8\xa9\x00".as_ptr(),
        SET_COMP_K => b"\xd9\x85\xd9\x85\xd9\x8a\xd8\xb2\xd8\xa9\x20\xd8\xb6\xd9\x85\xd9\x86\xd9\x8a\xd8\xa9\x00".as_ptr(),
        DICT_COMP_K => b"\xd9\x81\xd9\x87\xd8\xb1\xd8\xb3\x20\xd8\xb6\xd9\x85\xd9\x86\xd9\x8a\x00".as_ptr(),
        DICT_K => b"\xd9\x81\xd9\x87\xd8\xb1\xd8\xb3\x00".as_ptr(),
        SET_K => b"\xd8\xb9\xd8\xb1\xd8\xb6\x20\xd9\x85\xd9\x85\xd9\x8a\xd8\xb2\xd8\xa9\x00".as_ptr(),
        JOIN_STR_K | FORMATTED_VAL_K => b"\xd8\xaa\xd8\xb9\xd8\xa8\xd9\x8a\xd8\xb1\x20\xd9\x86\xd8\xb5\x20\xd9\x85\xd9\x86\xd8\xb3\xd9\x82\x00".as_ptr(),
        COMPARE_K => b"\xd9\x85\xd9\x82\xd8\xa7\xd8\xb1\xd9\x86\xd8\xa9\x00".as_ptr(),
        IF_EXPR_K => b"\xd8\xaa\xd8\xb9\xd8\xa8\xd9\x8a\xd8\xb1\x20\xd8\xb4\xd8\xb1\xd8\xb7\xd9\x8a\x00".as_ptr(),
        NAMED_EXPR_K => b"\xd8\xaa\xd8\xb9\xd8\xa8\xd9\x8a\xd8\xb1\x20\xd8\xa7\xd8\xb3\xd9\x85\xd9\x8a\x00".as_ptr(),
        CONSTANT_K => {
            let v = ex.v;
            if v == alifRustP_alifNone() { return b"\xd8\xb9\xd8\xaf\xd9\x85\x00".as_ptr(); }
            if v == alifRustP_alifFalse() { return b"\xd8\xae\xd8\xb7\xd8\xa3\x00".as_ptr(); }
            if v == alifRustP_alifTrue() { return b"\xd8\xb5\xd8\xad\x00".as_ptr(); }
            if v == &_alifEllipsisObject_ as *const c_void as *mut c_void { return b"\x65\x6c\x6c\x69\x70\x73\x69\x73\x00".as_ptr(); }
            b"\xd8\xad\xd8\xb1\xd9\x81\x00".as_ptr()
        }
        _ => {
            alifRustP_errUnexpectedAssign(ex.type_, ex.lineNo);
            core::ptr::null()
        }
    }
}

// ---------------------------------------------------------------- seqFlatten

/// `alifParserEngine_seqFlatten` + `getFlattenedSeq_size` (`ActionHelpers.cpp:38,47`):
/// تسطيح تسلسل من التسلسلات في تسلسل واحد. الباب من اللغة: `statements_rule`
/// (`AlifParser.cpp:15148`) - أي كتلة عبارات في أي برنامج.
///
/// الإثبات (prs-08): عدّاد الـ«صفر» - 47,853 نداءً على الكوربس انتقلت من ++C إلى رست.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_seqFlatten(p: *mut AlifParser, seqs: *mut c_void) -> *mut c_void {
    let outer = seqs as *const AsdlExprSeq;
    let outerLen = if seqs.is_null() { 0 } else { (*outer).size };
    let mut total = 0i64;
    let mut i = 0i64;
    while i < outerLen {
        let inner = *(*outer).elements.add(i as usize) as *const AsdlExprSeq;
        if !inner.is_null() {
            total += (*inner).size;
        }
        i += 1;
    }
    let flat = alifRustP_newGenericSeq(total, (*p).astMem);
    if flat.is_null() {
        return core::ptr::null_mut();
    }
    let dst = &mut (*(flat as *mut AsdlExprSeq)).typed as *mut [*mut c_void; 1] as *mut *mut c_void;
    let mut k = 0usize;
    i = 0;
    while i < outerLen {
        let inner = *(*outer).elements.add(i as usize) as *const AsdlExprSeq;
        if !inner.is_null() {
            let mut j = 0i64;
            while j < (*inner).size {
                *dst.add(k) = *(*inner).elements.add(j as usize);
                k += 1;
                j += 1;
            }
        }
        i += 1;
    }
    flat
}

// ---------------------------------------------------------------- seqCountDots

/// `alifParserEngine_seqCountDots` (`ActionHelpers.cpp:62`): عدد النقاط في اسم
/// مستورد (`ا.ب` = ١، `...` = ٣). الباب: `من "وحدة" استورد ا.ب`
/// (`AlifParser.cpp:11218`).
///
/// الإثبات (prs-09): عدّاد - 2,173 نداءً على الكوربس انتقلت من ++C إلى رست.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_seqCountDots(seq: *mut c_void) -> i32 {
    let s = seq as *const AsdlExprSeq;
    let len = if seq.is_null() { 0 } else { (*s).size };
    let mut dots = 0i32;
    let mut i = 0i64;
    while i < len {
        let tok = *(*s).elements.add(i as usize);
        let t = *(tok as *const i32);
        if t == 55 {
            dots += 3;
        } else if t == 17 {
            dots += 1;
        } else {
            core::hint::unreachable_unchecked();
        }
        i += 1;
    }
    dots
}

// ------------------------------------------------- nameDefaultPair / star seqs

/// مرآة `KeywordOrStar` من `AlifParserEngine.h:109`: العنصر، ثم هل هو كلمة مفتاحية.
#[repr(C)]
pub struct KeywordOrStar {
    pub element: *mut c_void,
    pub isKeyword: i32,
}

/// مرآة `NameDefaultPair` من `AlifParserEngine.h:84`.
#[repr(C)]
pub struct NameDefaultPair {
    pub arg: *mut c_void,
    pub value: *mut c_void,
}

/// `alifParserEngine_nameDefaultPair` (`ActionHelpers.cpp:428`): زوج «اسم=قيمة» في
/// توقيع دالة. الباب: `دالة f(س=1)`.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_nameDefaultPair(
    p: *mut AlifParser,
    arg: *mut c_void,
    value: *mut c_void,
    tc: *mut c_void,
) -> *mut c_void {
    let a = alifRustP_astMemMalloc(core::mem::size_of::<NameDefaultPair>() as i64, (*p).astMem)
        as *mut NameDefaultPair;
    if a.is_null() {
        return core::ptr::null_mut();
    }
    (*a).arg = alifRustP_addTypeCommentToArg(p, arg, tc);
    (*a).value = value;
    a as *mut c_void
}

/// `seqNumber_ofStarExprs` (`ActionHelpers.cpp:441`): عدد العناصر غير المفتاحية.
unsafe fn seqNumber_ofStarExprs(kwArgs: *mut c_void) -> i64 {
    let seq = kwArgs as *const AsdlExprSeq;
    let len = if kwArgs.is_null() { 0 } else { (*seq).size };
    let mut n = 0i64;
    let mut i = 0i64;
    while i < len {
        let k = *(*seq).elements.add(i as usize) as *const KeywordOrStar;
        if (*k).isKeyword == 0 {
            n += 1;
        }
        i += 1;
    }
    n
}

/// `alifParserEngine_seqExtractStarExprs` (`ActionHelpers.cpp:502`): استخراج
/// التعبيرات النجمية (`*أ`) من تسلسل وسائط. الباب: `f(*أ، ب=2)`.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_seqExtractStarExprs(
    p: *mut AlifParser,
    kwArgs: *mut c_void,
) -> *mut c_void {
    let newLen = seqNumber_ofStarExprs(kwArgs);
    if newLen == 0 {
        return core::ptr::null_mut();
    }
    let newSeq = alifRustP_newExprSeq(newLen, (*p).astMem);
    if newSeq.is_null() {
        return core::ptr::null_mut();
    }
    let seq = kwArgs as *const AsdlExprSeq;
    let len = (*seq).size;
    let dst = (*(newSeq as *mut AsdlExprSeq)).elements;
    let mut index = 0i64;
    let mut i = 0i64;
    while i < len {
        let k = *(*seq).elements.add(i as usize) as *const KeywordOrStar;
        if (*k).isKeyword == 0 {
            *dst.add(index as usize) = (*k).element;
            index += 1;
        }
        i += 1;
    }
    newSeq
}

/// `alifParserEngine_seqDeleteStarExprs` (`ActionHelpers.cpp:520`): حذف التعبيرات
/// النجمية من التسلسل، وإبقاء الوسائط المفتاحية. الباب: `f(*أ، ب=2)`.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_seqDeleteStarExprs(
    p: *mut AlifParser,
    kwArgs: *mut c_void,
) -> *mut c_void {
    let seq = kwArgs as *const AsdlExprSeq;
    let len = if kwArgs.is_null() { 0 } else { (*seq).size };
    let newLen = len - seqNumber_ofStarExprs(kwArgs);
    if newLen == 0 {
        return core::ptr::null_mut();
    }
    let newSeq = alifRustP_newKeywordSeq(newLen, (*p).astMem);
    if newSeq.is_null() {
        return core::ptr::null_mut();
    }
    let dst = (*(newSeq as *mut AsdlExprSeq)).elements;
    let mut index = 0i64;
    let mut i = 0i64;
    while i < len {
        let k = *(*seq).elements.add(i as usize) as *const KeywordOrStar;
        if (*k).isKeyword != 0 {
            *dst.add(index as usize) = (*k).element;
            index += 1;
        }
        i += 1;
    }
    newSeq
}

// ------------------------------------------- singletonSeq / seqInsertInFront

/// `alifParserEngine_singletonSeq` (`ActionHelpers.cpp:15`): تسلسل من عنصر واحد.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_singletonSeq(
    p: *mut AlifParser,
    a: *mut c_void,
) -> *mut c_void {
    let seq = alifRustP_newGenericSeq(1, (*p).astMem);
    if seq.is_null() {
        return core::ptr::null_mut();
    }
    alifRustP_seqSetUntyped(seq, 0, a);
    seq
}

/// `alifParserEngine_seqInsertInFront` (`ActionHelpers.cpp:28`): إدخال عنصر في
/// مقدمة تسلسل، وتسلسل جديد من عنصر واحد إذا كان التسلسل غائبًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_seqInsertInFront(
    p: *mut AlifParser,
    a: *mut c_void,
    seq: *mut c_void,
) -> *mut c_void {
    if seq.is_null() {
        return alifRustParser_singletonSeq(p, a);
    }
    let len = (*(seq as *const AsdlExprSeq)).size;
    let newSeq = alifRustP_newGenericSeq(len + 1, (*p).astMem);
    if newSeq.is_null() {
        return core::ptr::null_mut();
    }
    let dst = (*(newSeq as *mut AsdlExprSeq)).elements;
    let src = (*(seq as *const AsdlExprSeq)).elements;
    *dst = a;
    let mut i = 0i64;
    while i < len {
        *dst.add(i as usize + 1) = *src.add(i as usize);
        i += 1;
    }
    newSeq
}

// ------------------------------------- compExprPair / keyValuePair / keywordOrStarred / augOperator

/// مرآة `AugOperator` من `AlifParserEngine.h:104`.
#[repr(C)]
pub struct AugOperator {
    pub type_: i32,
}

/// `alifParserEngine_compExprPair` (`ActionHelpers.cpp:193`): زوج (مقارنة، تعبير)
/// في سلسلة المقارنات. الباب: `0 < س < 5`.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_compExprPair(
    p: *mut AlifParser,
    cmpOp: i32,
    expr: *mut c_void,
) -> *mut c_void {
    let a = alifRustP_astMemMalloc(core::mem::size_of::<CompExprPair>() as i64, (*p).astMem)
        as *mut CompExprPair;
    if a.is_null() {
        return core::ptr::null_mut();
    }
    (*a).cmpOp = cmpOp;
    (*a).expr = expr;
    a as *mut c_void
}

/// `alifParserEngine_keyValuePair` (`ActionHelpers.cpp:338`): زوج (مفتاح، قيمة).
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_keyValuePair(
    p: *mut AlifParser,
    key: *mut c_void,
    val: *mut c_void,
) -> *mut c_void {
    let a = alifRustP_astMemMalloc(core::mem::size_of::<KeyValuePair>() as i64, (*p).astMem)
        as *mut KeyValuePair;
    if a.is_null() {
        return core::ptr::null_mut();
    }
    (*a).key = key;
    (*a).val = val;
    a as *mut c_void
}

/// `alifParserEngine_keywordOrStarred` (`ActionHelpers.cpp:764`): عنصر وسائط إمّا
/// مفتاحي وإمّا نجمة. الباب: `f(*أ، ب=2)`.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_keywordOrStarred(
    p: *mut AlifParser,
    element: *mut c_void,
    isKeyword: i32,
) -> *mut c_void {
    let a = alifRustP_astMemMalloc(core::mem::size_of::<KeywordOrStar>() as i64, (*p).astMem)
        as *mut KeywordOrStar;
    if a.is_null() {
        return core::ptr::null_mut();
    }
    (*a).element = element;
    (*a).isKeyword = isKeyword;
    a as *mut c_void
}

/// `alifParserEngine_augOperator` (`ActionHelpers.cpp:710`): عامل الإسناد المركّب
/// (`+=`). الباب: `س += 1`.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_augOperator(
    p: *mut AlifParser,
    type_: i32,
) -> *mut c_void {
    let a = alifRustP_astMemMalloc(core::mem::size_of::<AugOperator>() as i64, (*p).astMem)
        as *mut AugOperator;
    if a.is_null() {
        return core::ptr::null_mut();
    }
    (*a).type_ = type_;
    a as *mut c_void
}

// ---------------------------------------------------------------- aliasForStar / mapNamesToIds

/// `alifParserEngine_aliasForStar` (`ActionHelpers.cpp:160`): مستعار النجمة في
/// `من "وحدة" استورد *`.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_aliasForStar(
    p: *mut AlifParser,
    lineNo: i32,
    colOffset: i32,
    endLineNo: i32,
    endColOffset: i32,
    astMem: *mut c_void,
) -> *mut c_void {
    let s = alifRustP_internFromString(b"*\x00".as_ptr() as *const i8);
    if s.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustP_listAddAlifObj((*p).astMem, s) < 0 {
        return core::ptr::null_mut();
    }
    alifRustAST_alias(s, core::ptr::null_mut(), lineNo, colOffset, endLineNo, endColOffset, astMem)
}

/// `alifParserEngine_mapNamesToIds` (`ActionHelpers.cpp:175`): تحويل تسلسل تعبيرات
/// أسماء إلى تسلسل معرّفات (أسماء الاستيراد).
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_mapNamesToIds(
    p: *mut AlifParser,
    seq: *mut c_void,
) -> *mut c_void {
    let len = (*(seq as *const AsdlExprSeq)).size;
    let newSeq = alifRustP_newIdentifierSeq(len, (*p).astMem);
    if newSeq.is_null() {
        return core::ptr::null_mut();
    }
    let dst = (*(newSeq as *mut AsdlExprSeq)).elements;
    let src = (*(seq as *const AsdlExprSeq)).elements;
    let mut i = 0i64;
    while i < len {
        *dst.add(i as usize) = alifRustAST_nameOf(*src.add(i as usize));
        i += 1;
    }
    newSeq
}

// ---------------------------------------------------------------- emptyArguments / makeArguments

/// `alifParserEngine_emptyArguments` (`ActionHelpers.cpp:681`): قائمة وسائط فارغة
/// (`دالة f():`).
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_emptyArguments(p: *mut AlifParser) -> *mut c_void {
    let astMem = (*p).astMem;
    let posOnlyArgs = alifRustP_newArgSeq(0, astMem);
    if posOnlyArgs.is_null() {
        return core::ptr::null_mut();
    }
    let posArgs = alifRustP_newArgSeq(0, astMem);
    if posArgs.is_null() {
        return core::ptr::null_mut();
    }
    let posDefaults = alifRustP_newExprSeq(0, astMem);
    if posDefaults.is_null() {
        return core::ptr::null_mut();
    }
    let kwOnlyArgs = alifRustP_newArgSeq(0, astMem);
    if kwOnlyArgs.is_null() {
        return core::ptr::null_mut();
    }
    let kwDefaults = alifRustP_newExprSeq(0, astMem);
    if kwDefaults.is_null() {
        return core::ptr::null_mut();
    }
    alifRustAST_arguments(
        posOnlyArgs,
        posArgs,
        core::ptr::null_mut(),
        kwOnlyArgs,
        kwDefaults,
        core::ptr::null_mut(),
        posDefaults,
        astMem,
    )
}

/// `alifParserEngine_makeArguments` (`ActionHelpers.cpp:638`): تركيب عقدة الوسائط من
/// قوائم التوقيع. الباب: أي `دالة f(س, ص=1, *أ, **ب)`.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_makeArguments(
    p: *mut AlifParser,
    slashWithoutDefault: *mut c_void,
    slashWithDefault: *mut c_void,
    plainNames: *mut c_void,
    namesWithDefault: *mut c_void,
    starEtc: *mut c_void,
) -> *mut c_void {
    let mut posOnlyArgs: *mut c_void = core::ptr::null_mut();
    if alifRustP_makePosOnlyArgs(p, slashWithoutDefault, slashWithDefault, &mut posOnlyArgs) == -1 {
        return core::ptr::null_mut();
    }
    let mut posArgs: *mut c_void = core::ptr::null_mut();
    if alifRustP_makePosArgs(p, plainNames, namesWithDefault, &mut posArgs) == -1 {
        return core::ptr::null_mut();
    }
    let mut posDefaults: *mut c_void = core::ptr::null_mut();
    if alifRustP_makePosDefaults(p, slashWithDefault, namesWithDefault, &mut posDefaults) == -1 {
        return core::ptr::null_mut();
    }
    let mut varArg: *mut c_void = core::ptr::null_mut();
    if !starEtc.is_null() {
        let se = &*(starEtc as *const StarEtc);
        if !se.varArg.is_null() {
            varArg = se.varArg;
        }
    }
    let mut kwOnlyArgs: *mut c_void = core::ptr::null_mut();
    let mut kwDefaults: *mut c_void = core::ptr::null_mut();
    if alifRustP_makeKwArgs(p, starEtc, &mut kwOnlyArgs, &mut kwDefaults) == -1 {
        return core::ptr::null_mut();
    }
    let mut kwArg: *mut c_void = core::ptr::null_mut();
    if !starEtc.is_null() {
        let se = &*(starEtc as *const StarEtc);
        if !se.kwArg.is_null() {
            kwArg = se.kwArg;
        }
    }
    alifRustAST_arguments(
        posOnlyArgs,
        posArgs,
        varArg,
        kwOnlyArgs,
        kwDefaults,
        kwArg,
        posDefaults,
        (*p).astMem,
    )
}

// ---------------------------------------------------------------- joinNamesWithDot

/// `alifParserEngine_joinNamesWithDot` (`ActionHelpers.cpp:47`): اسم مركّب بنقطة
/// (`أ.ب`) من تعبيرَي اسم. الباب: `من "وحدة" استورد ا.ب` - `AlifParser.cpp:10462`.
///
/// أربعة جسور دقيقة، كل واحد لعملية واحدة (`%U.%U`، تدويل الاسم، تسجيله في ذاكرة
/// الـAST، وبناء عقدة الاسم): القرار في رست، والجسور نقل عمليات لا قرار.
#[no_mangle]
pub unsafe extern "C" fn alifRustParser_joinNamesWithDot(
    p: *mut AlifParser,
    firstName: *mut c_void,
    secondName: *mut c_void,
) -> *mut c_void {
    let n1 = alifRustAST_nameOf(firstName);
    let n2 = alifRustAST_nameOf(secondName);
    let s0 = alifRustP_ustrFromFormat2(n1, n2);
    if s0.is_null() {
        return core::ptr::null_mut();
    }
    let str_ = alifRustP_internImmortal(s0);
    if str_.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustP_listAddAlifObj((*p).astMem, str_) < 0 {
        return core::ptr::null_mut();
    }
    let h = &*(firstName as *const ExprHdr);
    let t = &*(secondName as *const ExprHdr);
    alifRustAST_name(str_, 1 /* Load */, h.lineNo, h.colOffset, t.endLineNo,
                     t.endColOffset, (*p).astMem)
}
