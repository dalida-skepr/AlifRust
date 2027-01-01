//! أفعال التحليل (action helpers) المنقولة إلى رست.
//!
//! كل شريحة تضيف دوالها هنا، و`lib.rs` يعلن الملف مرة واحدة (`pub mod actions;`).
//! السبب: `lib.rs` كان نقطة تصادم دائمة بين الشرائح لأن كل واحدة تضيف في ذيله؛
//! بهذا الملف يبقى التصادم سطرًا واحدًا، والمراجعة تصير «شريحة = ملف».
#![allow(non_snake_case)]

use core::ffi::c_void;

use crate::{AlifParser, AsdlExprSeq, CompExprPair};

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
    fn alifRustP_dummyName(p: *mut AlifParser) -> *mut c_void;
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
