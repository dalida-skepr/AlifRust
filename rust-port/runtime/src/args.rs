//! `GetArgs.cpp`: عدّ المعاملات الموضعية.
//!
//! `_alifArg_checkPositional` (`GetArgs.cpp:2087`): القرار فقط — هل العدد داخل
//! `[min, max]`. حلقة `va_arg` في `unpack_stack` تبقى في ++C لأن `va_list`
//! لا يُقرأ من رست.
//!
//! الإثبات: تخريب `alifArg_unpackTuple` بـ`return 0` في أول الجسم حرّك البصمة
//! (87e1b28a → e9d4e59c) وأسقط **كل** الشواهد في الشريحتين 3 و5 (129/129 و128/128).

/// يعيد 1 لو العدد مقبول، و0 لرفض (كما في ++C: بلا رسالة).
#[no_mangle]
pub extern "C" fn alifRustArgs_checkPositional(
    _name: *const i8,
    nargs: i64,
    min: i64,
    max: i64,
) -> i32 {
    if nargs < min {
        return 0;
    }
    if nargs == 0 {
        return 1;
    }
    if nargs > max {
        return 0;
    }
    1
}

type P = *mut core::ffi::c_void;

extern "C" {
    fn alifRustC_tupleGetSize(t: P) -> i64;
    fn alifRustC_tupleGetItem(t: P, i: i64) -> P;
    fn alifRustC_argsUStrEqual(a: P, b: P) -> i32;
}

/// `find_keyword` (`GetArgs.cpp:1515`): فهرس الكلمة المفتاحية في `kwnames` أو -1.
/// البحث بالهوية أولًا ثم بمساواة نصية — نفس ترتيب ++C. زيادة المرجع
/// (`ALIF_NEWREF`) تبقى في ++C لأنها ملكية.
///
/// الإثبات: تخريب الدالة في ++C (`return nullptr`) أسقط الشريحتين 3 و5
/// بالكامل (129/129 و128/128) والبصمة d29f16d8 → f150b267.
#[no_mangle]
pub unsafe extern "C" fn alifRustArgs_findKeyword(kwnames: P, key: P) -> i64 {
    let n = alifRustC_tupleGetSize(kwnames);
    let mut i: i64 = 0;
    while i < n {
        if alifRustC_tupleGetItem(kwnames, i) == key {
            return i;
        }
        i += 1;
    }
    i = 0;
    while i < n {
        if alifRustC_argsUStrEqual(alifRustC_tupleGetItem(kwnames, i), key) != 0 {
            return i;
        }
        i += 1;
    }
    -1
}

extern "C" {
    fn alifRustC_argsSetSystemError(msg: *const i8);
}

/// الاسم المُشوَّه لـ`scan_keywords(const char* const*, AlifIntT*, AlifIntT*)`.
/// عدّ الأسماء، وفصل الموضعية عن المسمّاة، ورسالة الخطأ — كلها هنا؛ الجسم ++C مسفوح.
#[export_name = "_Z13scan_keywordsPKPKcPiS3_"]
pub unsafe extern "C" fn alif_args_scan_keywords(
    keywords: *const *const i8,
    ptotal: *mut i32,
    pposonly: *mut i32,
) -> i32 {
    let mut i: isize = 0;
    while !(*keywords.offset(i)).is_null() && *(*keywords.offset(i)) == 0 {
        i += 1;
    }
    *pposonly = i as i32;
    while !(*keywords.offset(i)).is_null() {
        if *(*keywords.offset(i)) == 0 {
            alifRustC_argsSetSystemError("اسم كلمة مفتاحية فارغة\0".as_ptr() as *const i8);
            return -1;
        }
        i += 1;
    }
    *ptotal = i as i32;
    0
}

extern "C" {
    fn alifRustC_argsBadInternalCall();
    fn alifRustC_argsTupleCheck(o: P) -> i32;
    fn alifRustC_argsTupleSize(o: P) -> i64;
    fn alifRustC_argsTupleItem(o: P, i: i64) -> P;
    fn alifRustC_argsDictSize(o: P) -> i64;
    fn alifRustC_argsDictGetItemRef(d: P, k: P, out: *mut P) -> i32;
    fn alifRustC_argsParserInit(p: P) -> i32;
    fn alifRustC_argsParserKwTuple(p: P) -> P;
    fn alifRustC_argsParserPos(p: P) -> i32;
    fn alifRustC_argsParserFname(p: P) -> *const i8;
    fn alifRustC_argsDecRef(o: P);
    fn alifRustC_argsUnpackError(code: i32, sel: i32, fname: *const i8, keyword: P, n1: i64, n2: i64);
    fn alifRustC_argsFindKeyword(kwnames: P, kwstack: *const P, key: P) -> P;
}

/// `_alifArg_unpackKeywords` (`GetArgs.cpp:2313`): توزيع المعاملات على المخزن
/// بترتيب `kwTuple`، مع المسار السريع ورسائل الخطأ. الرسائل نفس حرفيات ++C
/// (تُبنى في الجسر) لأن الكوربس يقارن stderr بايت ببايت.
#[no_mangle]
pub unsafe extern "C" fn alifRustArgs_unpackKeywords(
    args: *const P,
    nargs0: i64,
    kwargs: P,
    kwnames: P,
    parser: P,
    minpos: i32,
    maxpos: i32,
    minkw: i32,
    varpos: i32,
    buf: *mut P,
) -> *const P {
    let mut args = args;
    let mut nargs = nargs0;
    let reqlimit: i32 = if minkw != 0 { maxpos + minkw } else { minpos };
    let mut nkwargs: i64 = 0;
    let mut kwstack: *const P = core::ptr::null();

    if parser.is_null() {
        alifRustC_argsBadInternalCall();
        return core::ptr::null();
    }
    if !kwnames.is_null() && alifRustC_argsTupleCheck(kwnames) == 0 {
        alifRustC_argsBadInternalCall();
        return core::ptr::null();
    }
    if args.is_null() && nargs == 0 {
        args = buf as *const P;
    }
    if alifRustC_argsParserInit(parser) < 0 {
        return core::ptr::null();
    }
    let kwtuple = alifRustC_argsParserKwTuple(parser);
    let posonly = alifRustC_argsParserPos(parser);
    let minposonly = if posonly < minpos { posonly } else { minpos };
    let maxargs = posonly + alifRustC_argsTupleSize(kwtuple) as i32;
    let fname = alifRustC_argsParserFname(parser);

    if !kwargs.is_null() {
        nkwargs = alifRustC_argsDictSize(kwargs);
    } else if !kwnames.is_null() {
        nkwargs = alifRustC_argsTupleSize(kwnames);
        kwstack = args.offset(nargs as isize);
    } else {
        nkwargs = 0;
    }
    if nkwargs == 0 && minkw == 0 && minpos as i64 <= nargs && (varpos != 0 || nargs <= maxpos as i64) {
        return args;
    }
    if varpos == 0 && nargs + nkwargs > maxargs as i64 {
        alifRustC_argsUnpackError(1, 0, fname, core::ptr::null_mut(), maxargs as i64, nargs + nkwargs);
        return core::ptr::null();
    }
    if varpos == 0 && nargs > maxpos as i64 {
        if maxpos == 0 {
            alifRustC_argsUnpackError(2, 0, fname, core::ptr::null_mut(), 0, 0);
        } else {
            let sel = if minpos < maxpos { 1 } else { 0 };
            alifRustC_argsUnpackError(3, sel, fname, core::ptr::null_mut(), maxpos as i64, nargs);
        }
        return core::ptr::null();
    }
    if nargs < minposonly as i64 {
        let sel = if varpos != 0 || minposonly < maxpos { 1 } else { 0 };
        alifRustC_argsUnpackError(4, sel, fname, core::ptr::null_mut(), minposonly as i64, nargs);
        return core::ptr::null();
    }
    if varpos != 0 && (maxpos as i64) < nargs {
        nargs = maxpos as i64;
    }

    let mut i: i64 = 0;
    while i < nargs {
        *buf.offset(i as isize) = *args.offset(i as isize);
        i += 1;
    }

    let mut i: i32 = if nargs > posonly as i64 { nargs as i32 } else { posonly };
    while i < maxargs {
        let mut current: P = core::ptr::null_mut();
        let mut keyword: P = core::ptr::null_mut();
        if nkwargs != 0 {
            keyword = alifRustC_argsTupleItem(kwtuple, (i - posonly) as i64);
            if !kwargs.is_null() {
                if alifRustC_argsDictGetItemRef(kwargs, keyword, &mut current) < 0 {
                    return core::ptr::null();
                }
            } else {
                current = alifRustC_argsFindKeyword(kwnames, kwstack, keyword);
            }
        } else if i >= reqlimit {
            break;
        }
        *buf.offset(i as isize) = current;
        if !current.is_null() {
            alifRustC_argsDecRef(current);
            nkwargs -= 1;
        } else if i < minpos || (maxpos <= i && i < reqlimit) {
            keyword = alifRustC_argsTupleItem(kwtuple, (i - posonly) as i64);
            alifRustC_argsUnpackError(5, 0, fname, keyword, (i + 1) as i64, 0);
            return core::ptr::null();
        }
        i += 1;
    }

    if nkwargs > 0 {
        let mut j: i32 = posonly;
        while j < nargs as i32 {
            let mut current: P = core::ptr::null_mut();
            let keyword = alifRustC_argsTupleItem(kwtuple, (j - posonly) as i64);
            if !kwargs.is_null() {
                if alifRustC_argsDictGetItemRef(kwargs, keyword, &mut current) < 0 {
                    return core::ptr::null();
                }
            } else {
                current = alifRustC_argsFindKeyword(kwnames, kwstack, keyword);
            }
            if !current.is_null() {
                alifRustC_argsDecRef(current);
                alifRustC_argsUnpackError(6, 0, fname, keyword, (j + 1) as i64, 0);
                return core::ptr::null();
            }
            j += 1;
        }
        return core::ptr::null();
    }
    buf as *const P
}

extern "C" {
    fn alifRustC_argsNewRef(o: P) -> P;
}

/// `find_keyword` (`GetArgs.cpp:2048`): البحث في رست، **والملكية تُطلب** من ++C بجسر
/// (`ALIF_NEWREF`) — مفيش نسخة ملكية في رست.
#[no_mangle]
pub unsafe extern "C" fn alifRustArgs_findKeywordOwned(
    kwnames: P,
    kwstack: *const P,
    key: P,
) -> P {
    let i = alifRustArgs_findKeyword(kwnames, key);
    if i < 0 {
        return core::ptr::null_mut();
    }
    alifRustC_argsNewRef(*kwstack.offset(i as isize))
}
