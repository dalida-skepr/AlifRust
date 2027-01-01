//! `AlifRun`: منطق التشغيل.
//!
//! البداية بـ`parse_exitCode` وحدها: قراءة رمز الخروج من كائن `SystemExit`.
//! كل عمليات الكائنات تبقى في ++C وتُنادى عبر حواشٍ؛ رست تحمل القرار فقط.

use std::ffi::{c_char, c_int, c_void};
use crate::layout::{ensure_list_layout, LIST_ITEM_OFF};
use std::ptr;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU32, Ordering};

pub type P = *mut c_void;

extern "C" {
    fn alifRustC_objIsLong(obj: P) -> c_int;
    fn alifRustC_longAsLongLong(obj: P) -> i64;
    fn alifRustC_runErrOccurred() -> c_int;
    fn alifRustC_runErrClear();
    fn alifRustC_objIsNone(obj: P) -> c_int;
}

/// `parse_exitCode`: يعيد 1 إن كان الرمز مفهومًا (ويضبط `*out`)، و0 إن لم يكن.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_parseExitCode(code: P, out: *mut c_int) -> c_int {
    if alifRustC_objIsLong(code) != 0 {
        let exitcode = alifRustC_longAsLongLong(code) as c_int;
        if exitcode == -1 && alifRustC_runErrOccurred() != 0 {
            alifRustC_runErrClear();
            *out = -1;
            return 1;
        }
        *out = exitcode;
        return 1;
    }
    if alifRustC_objIsNone(code) != 0 {
        *out = 0;
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// `_alif_handleSystemExit` و`handle_systemExit`
// ---------------------------------------------------------------------------

extern "C" {
    fn alifRustC_runCfgInspect() -> c_int;
    fn alifRustC_runExceptionMatchesSystemExit() -> c_int;
    fn alifRustC_runFflushStdout();
    fn alifRustC_runGetRaisedException() -> P;
    fn alifRustC_runExcCodeAttr(exc: P) -> P;
    fn alifRustC_runDecRef(obj: P);
    fn alifRustC_runPrintToStderr(exc: P) -> c_int;
    fn alifRustC_runExit(code: c_int) -> !;
}

/// `_alif_handleSystemExit`: يعيد 1 إن كان الخطأ المعلّق `خروج_نظام` (ويضبط الرمز)،
/// و0 إن لم يكن. نفس الترتيب والنصوص كما في ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_handleSystemExit(out: *mut c_int) -> c_int {
    if alifRustC_runCfgInspect() != 0 {
        return 0;
    }
    if alifRustC_runExceptionMatchesSystemExit() == 0 {
        return 0;
    }

    alifRustC_runFflushStdout();

    let mut exc = alifRustC_runGetRaisedException();
    let code = alifRustC_runExcCodeAttr(exc);
    if code.is_null() {
        alifRustC_runErrClear();
    } else if alifRustRun_parseExitCode(code, out) != 0 {
        alifRustC_runDecRef(code);
        alifRustC_runDecRef(exc);
        return 1;
    } else {
        // ALIF_SETREF(exc, code): تحرير القديم وتبنّي الجديد.
        alifRustC_runDecRef(exc);
        exc = code;
    }

    let _ = alifRustC_runPrintToStderr(exc);
    alifRustC_runDecRef(exc);
    *out = 1;
    1
}

/// `handle_systemExit`
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_handleSystemExitAndExit() {
    let mut exitcode: c_int = 0;
    if alifRustRun_handleSystemExit(&mut exitcode) != 0 {
        alifRustC_runExit(exitcode);
    }
}

// ---------------------------------------------------------------------------
// `alifRun_fileObject`
// ---------------------------------------------------------------------------

extern "C" {
    fn alifRustC_runUStrFromString(s: *const std::ffi::c_char) -> P;
    fn alifRustC_runSimpleFileObject(fp: P, filename: P, closeIt: c_int, flags: P) -> c_int;
}

/// `alifRun_fileObject`: اسم ملف افتراضي `???` إن لم يُعطَ، ثم التشغيل، ثم تحرير الاسم.
///
/// فرع الوضع التفاعلي معلَّق في ++C، فلم يُنقل: نقلُه كان سيعني تشغيل شيء
/// لا يعمل في المرجع.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_fileObject(
    fp: P,
    filename: P,
    closeIt: c_int,
    flags: P,
) -> c_int {
    let mut name = filename;
    let mut decRefName = 0;

    if name.is_null() {
        name = alifRustC_runUStrFromString(b"???\0".as_ptr() as *const std::ffi::c_char);
        if name.is_null() {
            return -1;
        }
        decRefName = 1;
    }

    let res = alifRustC_runSimpleFileObject(fp, name, closeIt, flags);

    if decRefName != 0 {
        alifRustC_runDecRef(name);
    }
    res
}

// ---------------------------------------------------------------------------
// `alifRun_simpleFileObject`
// ---------------------------------------------------------------------------

extern "C" {
    fn alifRustC_runAddMainModuleRef() -> P;
    fn alifRustC_runModuleDict(module: P) -> P;
    fn alifRustC_runDictContainsString(dict: P, key: *const std::ffi::c_char) -> c_int;
    fn alifRustC_runDictSetItemString(dict: P, key: *const std::ffi::c_char, value: P) -> c_int;
    fn alifRustC_runDictPopString(dict: P, key: *const std::ffi::c_char) -> c_int;
    fn alifRustC_runNone() -> P;
    fn alifRustC_runFile(fp: P, filename: P, start: c_int, globals: P, locals: P,
                         closeIt: c_int, flags: P) -> P;
    fn alifRustC_runFlushIO();
    fn alifRustC_runErrPrint();
}

const FILE_INPUT: c_int = 257; // ALIF_FILE_INPUT

/// `alifRun_simpleFileObject`: تضبط `__file__`/`__cached__` في الوحدة الرئيسية إن
/// لم يكونا مضبوطين، تشغّل الملف، ثم تعيدهما كما كانا.
///
/// الفروع المعلَّقة في ++C (ملفات `.alifc` و`set_mainLoader`) لم تُنقل.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_simpleFileObject(
    fp: P,
    filename: P,
    closeIt: c_int,
    flags: P,
) -> c_int {
    let mut ret: c_int = -1;
    let mainModule = alifRustC_runAddMainModuleRef();
    if mainModule.is_null() {
        return -1;
    }
    let dict = alifRustC_runModuleDict(mainModule);

    let mut setFileName: c_int = 0;
    let hasFile = alifRustC_runDictContainsString(dict, b"__file__\0".as_ptr() as *const std::ffi::c_char);
    if hasFile < 0 {
        alifRustC_runDecRef(mainModule);
        return ret;
    }
    if hasFile == 0 {
        if alifRustC_runDictSetItemString(dict, b"__file__\0".as_ptr() as *const std::ffi::c_char, filename) < 0 {
            alifRustC_runDecRef(mainModule);
            return ret;
        }
        if alifRustC_runDictSetItemString(dict, b"__cached__\0".as_ptr() as *const std::ffi::c_char, alifRustC_runNone()) < 0 {
            alifRustC_runDecRef(mainModule);
            return ret;
        }
        setFileName = 1;
    }

    let v = alifRustC_runFile(fp, filename, FILE_INPUT, dict, dict, closeIt, flags);
    alifRustC_runFlushIO();
    if v.is_null() {
        alifRustC_runDecRef(mainModule);
        alifRustC_runErrPrint();
    } else {
        alifRustC_runDecRef(v);
        ret = 0;
    }

    if setFileName != 0 {
        if alifRustC_runDictPopString(dict, b"__file__\0".as_ptr() as *const std::ffi::c_char) < 0 {
            alifRustC_runErrPrint();
        }
        if alifRustC_runDictPopString(dict, b"__cached__\0".as_ptr() as *const std::ffi::c_char) < 0 {
            alifRustC_runErrPrint();
        }
    }
    alifRustC_runDecRef(mainModule);
    ret
}

// ---------------------------------------------------------------------------
// `run_mod` و`alifRun_file`
// ---------------------------------------------------------------------------

extern "C" {
    fn alifRustC_runThreadGet() -> P;
    // يعيد المؤشّر (ALIF_NEWREF) كما في AlifRun.cpp. الثنائي المشحون كان ينادي
    // نسخة ++C هذه أصلًا لأنها تسبق الجسر في ترتيب الربط، والجسر void كان
    // ميتًا؛ حذفه وتصحيح التوقيع يجعلان ما يجري مطابقًا لما كان يجري.
    fn alifRustC_runIncref(obj: P) -> P;
    fn alifRustC_runASTMemNew() -> P;
    fn alifRustC_runASTMemFree(mem: P);
    fn alifRustC_runParseAstFromFile(fp: P, start: c_int, filename: P, flags: P, mem: P) -> P;
    fn alifRustC_runASTCompile(mod_: P, filename: P, flags: P, optimize: c_int, mem: P) -> P;
    fn alifRustC_runEvalCodeObj(thread: P, co: P, globals: P, locals: P) -> P;
    fn alifRustC_runFClose(fp: P);
}

/// `run_mod`: يترجم الوحدة ثم ينفّذها.
///
/// فرع `_generateNewSource` معلَّق في ++C (اسم تفاعلي مرقّم) فلم يُنقل،
/// والفرع الحيّ هو `ALIF_INCREF(interactiveFilename)`.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_runMod(
    mod_: P,
    filename: P,
    globals: P,
    locals: P,
    flags: P,
    astMem: P,
    interactiveSrc: P,
    _generateNewSource: c_int,
) -> P {
    let thread = alifRustC_runThreadGet();
    let interactiveFilename = filename;
    if !interactiveSrc.is_null() {
        alifRustC_runIncref(interactiveFilename);
        if interactiveFilename.is_null() {
            return std::ptr::null_mut();
        }
    }

    let co = alifRustC_runASTCompile(mod_, interactiveFilename, flags, -1, astMem);
    if co.is_null() {
        if !interactiveSrc.is_null() {
            alifRustC_runDecRef(interactiveFilename);
        }
        return std::ptr::null_mut();
    }

    let v = alifRustC_runEvalCodeObj(thread, co, globals, locals);
    alifRustC_runDecRef(co);
    v
}

/// `alifRun_file`: ذاكرة AST، ثم تحليل الملف، ثم الإغلاق إن طُلب، ثم `run_mod`.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_file(
    fp: P,
    filename: P,
    start: c_int,
    globals: P,
    locals: P,
    closeIt: c_int,
    flags: P,
) -> P {
    let astMem = alifRustC_runASTMemNew();
    if astMem.is_null() {
        return std::ptr::null_mut();
    }

    let mod_ = alifRustC_runParseAstFromFile(fp, start, filename, flags, astMem);

    if closeIt != 0 {
        alifRustC_runFClose(fp);
    }

    let ret = if mod_.is_null() {
        std::ptr::null_mut()
    } else {
        alifRustRun_runMod(mod_, filename, globals, locals, flags, astMem, std::ptr::null_mut(), 0)
    };
    alifRustC_runASTMemFree(astMem);

    ret
}

// --- مسار الطباعة ---------------------------------------------------------

extern "C" {
    fn alifRustC_runThreadPtr() -> P;
    fn alifRustC_runSysGetAttr(thread: P, name: P) -> P;
    fn alifRustC_runFileFlush(f: P) -> c_int;
    fn alifRustC_runErrGetRaised(thread: P) -> P;
    fn alifRustC_runErrSetRaised(thread: P, exc: P);
    fn alifRustC_runErrDisplay(file: P, value: P, tb: P);
    fn alifRustC_runErrPrintEx(thread: P, flag: c_int);
    fn alifRustC_runExcTypeRef(exc: P) -> P;
    fn alifRustC_runExcTraceback(exc: P) -> P;
    fn alifRustC_runSysSetAttr(name: P, value: P) -> c_int;
    fn alifRustC_idLastExc() -> P;
    fn alifRustC_idLastType() -> P;
    fn alifRustC_idLastValue() -> P;
    fn alifRustC_idLastTraceback() -> P;
    fn alifRustC_strExcepthook() -> P;
    fn alifRustC_runVectorCall3(f: P, a: P, b: P, c: P) -> P;
    fn alifRustC_runXDecRef(o: P);
    fn alifRustC_runCtxFile(ctx: P) -> P;
    fn alifRustC_runTbHeader() -> *const std::ffi::c_char;
    fn alifRustC_runTracebackLimit(out: *mut i64) -> c_int;
    fn alifRustC_runTbPrintInternal(tb: P, f: P, limit: i64) -> c_int;
    fn alifRustC_runExcInstanceCheck(v: P) -> c_int;
    fn alifRustC_runTracebackCheck(v: P) -> c_int;
    fn alifRustC_runExcSetTraceback(exc: P, tb: P);
    fn alifRustC_modDict(m: P) -> P;
    fn alifRustC_modGenericGetAttrWithDict(m: P, name: P, suppress: c_int) -> P;
    fn alifRustC_modErrOccurred() -> c_int;
    fn alifRustC_modErrMatchesAttr() -> c_int;
    fn alifRustC_modKey(which: c_int) -> P;
    fn alifRustC_modDictGetItemRef(dict: P, key: P, out: *mut P) -> c_int;
    fn alifRustC_modCallOneArg(f: P, arg: P) -> P;
    fn alifRustC_modSysGetObject(name: *const c_char) -> P;
    fn alifRustC_modSpecGetFileOrigin(spec: P, out: *mut P) -> c_int;
    fn alifRustC_modSpecIsInitializing(spec: P) -> c_int;
    fn alifRustC_modIsPossiblyShadowing(origin: P) -> c_int;
    fn alifRustC_modAnySetCheck(v: P) -> c_int;
    fn alifRustC_modErrFormat(fmt: *const c_char, a: P, b: P, c: P, d: P) -> c_int;
    fn alifRustC_modDecRef(o: P);
    fn alifRustC_modGetName(m: P) -> *const c_char;
    fn alifRustC_modDefSize(def: P) -> c_int;
    fn alifRustC_modEnsureState(m: P, size: c_int) -> c_int;
    fn alifRustC_modDefSlots(def: P) -> P;
    fn alifRustC_modSlotKind(slots: P, i: c_int) -> c_int;
    fn alifRustC_modSlotValue(slots: P, i: c_int) -> P;
    fn alifRustC_modCallExec(f: P, module: P) -> c_int;
    fn alifRustC_modErrFormatSystem(fmt: *const c_char, name: *const c_char, slot: c_int) -> c_int;
    fn alifRustC_runSetNew() -> P;
    fn alifRustC_runCtxNew(file: P) -> P;
    fn alifRustC_runCtxSetSeen(ctx: P, seen: P);
    fn alifRustC_runCtxFree(ctx: P);
    fn alifRustC_runCtxSeen(ctx: P) -> P;
    fn alifRustC_runCauseMessage() -> *const std::ffi::c_char;
    fn alifRustC_runContextMessage() -> *const std::ffi::c_char;
    fn alifRustC_runEnterRecursiveCall(where_: *const std::ffi::c_char) -> c_int;
    fn alifRustC_runLeaveRecursiveCall();
    fn alifRustC_runLongFromVoidPtr(v: P) -> P;
    fn alifRustC_runSetContains(set: P, key: P) -> c_int;
    fn alifRustC_runSetAdd(set: P, key: P) -> c_int;
    fn alifRustC_runExcGetCause(exc: P) -> P;
    fn alifRustC_runExcGetContext(exc: P) -> P;
    fn alifRustC_runExcSuppressContext(exc: P) -> c_int;
    fn alifRustC_runFileWriteString(f: P, s: *const std::ffi::c_char) -> c_int;
    fn alifRustC_runStrModule() -> P;
    fn alifRustC_runStrBuiltins() -> P;
    fn alifRustC_runStrMain() -> P;
    fn alifRustC_runUStrCheck(v: P) -> c_int;
    fn alifRustC_runUStrEqual(a: P, b: P) -> c_int;
    fn alifRustC_runObjGetAttr(o: P, name: P) -> P;
    fn alifRustC_runTypeQualName(t: P) -> P;
    fn alifRustC_runObjStr(o: P) -> P;
    fn alifRustC_runUStrLength(o: P) -> i64;
    fn alifRustC_runFileWriteRaw(o: P, f: P) -> c_int;
    fn alifRustC_runObjGetOptionalAttr(o: P, name: P, out: *mut *mut std::ffi::c_void) -> c_int;
    fn alifRustC_runObjType(o: P) -> P;
    fn alifRustC_runIdPrintFileAndLine() -> P;
    fn alifRustC_runIdFilename() -> P;
    fn alifRustC_runStrAnonString() -> P;
    fn alifRustC_runUStrFromFormatLine(filename: P, lineno: i64) -> P;
    fn alifRustC_runPrintException(ctx: P, value: P) -> c_int;
    fn alifRustC_idStderr() -> P;
    fn alifRustC_strStdout() -> P;
    fn alifRustC_runStderrWrite(m: *const std::ffi::c_char);
    fn alifRustC_incref(o: P);
    fn alifRustC_decref(o: P);
    fn alifRustC_nonePtr() -> P;
}

/// نصوص نداء التكرار ونص السطر، كما في ++C بايتًا ببايت.
const MSG_PRINT_CHAINED: &[u8] = " في print_chained ".as_bytes();
const MSG_PRINT_RECURSIVE: &[u8] = " في دالة printException_recursive ".as_bytes();
const MSG_NEWLINE: &[u8] = "
 ".as_bytes();

const MSG_UNKNOWN_MODULE: &[u8] = "<غير معروف>.\0".as_bytes();
const MSG_UNKNOWN_NAME: &[u8] = "<غير معروف>\0".as_bytes();
const MSG_STR_FAILED: &[u8] = ": <فشل الخلل نص()>\0".as_bytes();
const MSG_COLON: &[u8] = ": \0".as_bytes();
const MSG_DOT: &[u8] = ".\0".as_bytes();

/// رسالة المسار المفقود كما في المرجع بايتًا ببايت.
const MSG_STDERR_MISSING: &[u8] = "النظام.إخراج_الخطأ مفقود\n\0".as_bytes();

/// `_alifErr_printEx(thread, setSysLastVars)` - الجسم منقول من ++C حرفًا بحرف:
/// يحفظ `النظام.اخر_استثناء` وأخواته حين يُطلب، ثم ينادي `خطاف_الخلل` إن وُجد،
/// وإلا يعرض الاستثناء مباشرة. الخطاف مرجع مستعار من قاموس النظام، فلا يُخفَّض
/// (كما في ++C الذي لا يخفّضه أيضًا).
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_errPrintExInner(thread: P, setSysLastVars: c_int) {
    let mut typ: P = std::ptr::null_mut();
    let mut tb: P = std::ptr::null_mut();
    alifRustRun_handleSystemExitAndExit();

    let exc = alifRustC_runErrGetRaised(thread);
    if exc.is_null() {
        return;
    }
    typ = alifRustC_runExcTypeRef(exc);
    tb = alifRustC_runExcTraceback(exc);
    if tb.is_null() {
        alifRustC_runIncref(alifRustC_nonePtr());
        tb = alifRustC_nonePtr();
    }

    if setSysLastVars != 0 {
        if alifRustC_runSysSetAttr(alifRustC_idLastExc(), exc) < 0 {
            alifRustC_runErrClear();
        }
        if alifRustC_runSysSetAttr(alifRustC_idLastType(), typ) < 0 {
            alifRustC_runErrClear();
        }
        if alifRustC_runSysSetAttr(alifRustC_idLastValue(), exc) < 0 {
            alifRustC_runErrClear();
        }
        if alifRustC_runSysSetAttr(alifRustC_idLastTraceback(), tb) < 0 {
            alifRustC_runErrClear();
        }
    }

    let hook = alifRustC_runSysGetAttr(thread, alifRustC_strExcepthook());
    if !hook.is_null() {
        let result = alifRustC_runVectorCall3(hook, typ, exc, tb);
        if result.is_null() {
            let exc2 = alifRustC_runErrGetRaised(thread);
            alifRustC_runFflushStdout();
            alifRustRun_errDisplayException(exc2);
            alifRustRun_errDisplayException(exc);
            alifRustC_runDecRef(exc2);
        } else {
            alifRustC_runDecRef(result);
        }
    } else {
        alifRustRun_errDisplayException(exc);
    }

    alifRustC_runXDecRef(typ);
    alifRustC_runXDecRef(exc);
    alifRustC_runXDecRef(tb);
}

/// `printException_traceback(ctx, value)` — منقولة بحرفها: التتبع من الاستثناء،
/// ويُطبع بالعنوان نفسه من ++C، ويُحرَّر التتبع في كل الأحوال.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_printExceptionTraceback(ctx: P, value: P) -> c_int {
    let f = alifRustC_runCtxFile(ctx);
    let mut err: c_int = 0;
    let tb = alifRustC_runExcTraceback(value);
    if !tb.is_null() && tb != alifRustC_nonePtr() {
        err = alifRustRun_traceBackPrint(tb, alifRustC_runTbHeader(), f);
    }
    alifRustC_runXDecRef(tb);
    err
}

/// حدّ التتبع الافتراضي، كما في `ALIFTRACEBACK_LIMIT`.
const TRACEBACK_LIMIT: i64 = 1000;

/// `_alifTraceBack_print`: رأس التتبع ثم إطاراته، محكومةً بـ`tracebacklimit`.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_traceBackPrint(v: P, header: *const c_char, f: P) -> c_int {
    if v.is_null() {
        return 0;
    }
    if alifRustC_runTracebackCheck(v) == 0 {
        return -1;
    }
    let mut limit: i64 = TRACEBACK_LIMIT;
    if alifRustC_runTracebackLimit(&mut limit) < 0 {
        return 0;
    }
    if alifRustC_runFileWriteString(f, header) < 0 {
        return -1;
    }
    if alifRustC_runTbPrintInternal(v, f, limit) < 0 {
        return -1;
    }
    0
}

/// `print_exception(ctx, value)` — تنسيق السطر كله: التتبع، ثم الملف والسطر،
/// ثم الوحدة والصنف والنص، ثم سطر جديد. منقولة بحرفها، بما فيها فحص النوع الفارغ
/// (الذي جسمه فارغ في ++C لأن دالة النوع غير الصالح معلَّقة) وfflush قبل الطباعة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_printException(ctx: P, value: P) -> c_int {
    let f = alifRustC_runCtxFile(ctx);

    if alifRustC_runExcInstanceCheck(value) == 0 {
        // جسم فارغ في ++C: printException_invalidType معلَّقة هناك، فتُترك كما هي.
    }

    alifRustC_runIncref(value);
    alifRustC_runFflushStdout();

    if alifRustRun_printExceptionTraceback(ctx, value) < 0 {
        alifRustC_runDecRef(value);
        return -1;
    }

    let type_ = alifRustC_runObjType(value);

    if alifRustRun_printExceptionFileAndLine(ctx, value) < 0 {
        alifRustC_runDecRef(value);
        return -1;
    }
    if alifRustRun_printExceptionMessage(ctx, type_, value) < 0 {
        alifRustC_runDecRef(value);
        return -1;
    }
    if alifRustC_runFileWriteString(f, MSG_NEWLINE.as_ptr() as *const _) < 0 {
        alifRustC_runDecRef(value);
        return -1;
    }
    alifRustC_runDecRef(value);
    0
}

/// `printException_fileAndLine(ctx, value)` — سطر «الملف "…"، السطر N».
/// منقولة بحرفها: تُطبع فقط إن كان للاستثناء صفة PrintFileAndLine، والاسم يأتي من
/// صفة Filename، وإن كانت `عدم` فالنص البديل `<نص>`. والتنسيق نفسه يبقى في ++C
/// (alifRustC_runUStrFromFormatLine) ليبقى للنص موطن واحد.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_printExceptionFileAndLine(ctx: P, value: P) -> c_int {
    let f = alifRustC_runCtxFile(ctx);

    let mut tmp: P = std::ptr::null_mut();
    let res = alifRustC_runObjGetOptionalAttr(
        value,
        alifRustC_runIdPrintFileAndLine(),
        &mut tmp as *mut P as *mut *mut std::ffi::c_void,
    );
    if res <= 0 {
        if res < 0 {
            alifRustC_runErrClear();
        }
        return 0;
    }
    alifRustC_runDecRef(tmp);

    let v = alifRustC_runObjGetAttr(value, alifRustC_runIdFilename());
    if v.is_null() {
        return -1;
    }
    let filename: P;
    if v == alifRustC_nonePtr() {
        alifRustC_runDecRef(v);
        alifRustC_runIncref(alifRustC_runStrAnonString());
        filename = alifRustC_runStrAnonString();
    } else {
        filename = v;
    }

    let line = alifRustC_runUStrFromFormatLine(filename, 0);
    alifRustC_runDecRef(filename);
    if line.is_null() {
        return -1;
    }
    if alifRustC_runFileWriteRaw(line, f) < 0 {
        alifRustC_runXDecRef(line);
        return -1;
    }
    alifRustC_runDecRef(line);
    0
}

/// `printException_message(ctx, type, value)` — السطر الذي يراه المستخدم:
/// «اسم الوحدة.اسم الصنف: نص الاستثناء». منقولة بحرفها، بما فيها مسح الخطأ عند
/// فشل قراءة `__module__` أو الاسم المؤهل، والنصان الاحتياطيان، وتوقف `عدم`
/// عند اسم الصنف وحده.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_printExceptionMessage(ctx: P, type_: P, value: P) -> c_int {
    let f = alifRustC_runCtxFile(ctx);

    let modulename = alifRustC_runObjGetAttr(type_, alifRustC_runStrModule());
    if modulename.is_null() || alifRustC_runUStrCheck(modulename) == 0 {
        alifRustC_runXDecRef(modulename);
        alifRustC_runErrClear();
        if alifRustC_runFileWriteString(f, MSG_UNKNOWN_MODULE.as_ptr() as *const _) < 0 {
            return -1;
        }
    } else {
        let isBuiltins = alifRustC_runUStrEqual(modulename, alifRustC_runStrBuiltins()) != 0;
        let isMain = alifRustC_runUStrEqual(modulename, alifRustC_runStrMain()) != 0;
        if !isBuiltins && !isMain {
            let res = alifRustC_runFileWriteRaw(modulename, f);
            alifRustC_runDecRef(modulename);
            if res < 0 {
                return -1;
            }
            if alifRustC_runFileWriteString(f, MSG_DOT.as_ptr() as *const _) < 0 {
                return -1;
            }
        } else {
            alifRustC_runDecRef(modulename);
        }
    }

    let qualname = alifRustC_runTypeQualName(type_);
    if qualname.is_null() || alifRustC_runUStrCheck(qualname) == 0 {
        alifRustC_runXDecRef(qualname);
        alifRustC_runErrClear();
        if alifRustC_runFileWriteString(f, MSG_UNKNOWN_NAME.as_ptr() as *const _) < 0 {
            return -1;
        }
    } else {
        let res = alifRustC_runFileWriteRaw(qualname, f);
        alifRustC_runDecRef(qualname);
        if res < 0 {
            return -1;
        }
    }

    if alifRustC_objIsNone(value) != 0 {
        return 0;
    }

    let st = alifRustC_runObjStr(value);
    if st.is_null() {
        alifRustC_runErrClear();
        if alifRustC_runFileWriteString(f, MSG_STR_FAILED.as_ptr() as *const _) < 0 {
            return -1;
        }
    } else {
        if alifRustC_runUStrCheck(st) == 0 || alifRustC_runUStrLength(st) != 0 {
            if alifRustC_runFileWriteString(f, MSG_COLON.as_ptr() as *const _) < 0 {
                alifRustC_runDecRef(st);
                return -1;
            }
        }
        let res = alifRustC_runFileWriteRaw(st, f);
        alifRustC_runDecRef(st);
        if res < 0 {
            return -1;
        }
    }
    0
}

/// `_alifErr_print(thread)`
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_errPrint(thread: P) {
    alifRustRun_errPrintExInner(thread, 1);
}

/// `alifErr_printEx(setSysLastVars)`
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_errPrintEx(flag: c_int) {
    let thread = alifRustC_runThreadPtr();
    alifRustRun_errPrintExInner(thread, flag);
}

/// `alifErr_print()`
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_errPrintNoArgs() {
    alifRustRun_errPrintEx(1);
}

/// `alifErr_display(unused, value, tb)` — منقولة بحرفها.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_errDisplay(_unused: P, value: P, tb: P) {
    let thread = alifRustC_runThreadPtr();
    let file = alifRustC_runSysGetAttr(thread, alifRustC_idStderr());
    if file.is_null() {
        alifRustC_runStderrWrite(MSG_STDERR_MISSING.as_ptr() as *const _);
        return;
    }
    if file == alifRustC_nonePtr() {
        return;
    }
    alifRustC_incref(file);
    alifRustRun_errDisplayInner(file, value, tb);
    alifRustC_decref(file);
}

/// `printException_recursive(ctx, value)` وما تحته: سلسلة الأسباب والسياق.
/// منقولة بحرفها من ++C، بما فيها إدخال نداء التكرار وتحريره، ومجموعة seen التي
/// تمنع الدوران، ونصّا السبب والسياق اللذان يبقيان في ++C ليبقى للنص موطن واحد.
unsafe fn alifRustRun_seenLookup(ctx: P, value: P) -> bool {
    let checkId = alifRustC_runLongFromVoidPtr(value);
    if checkId.is_null() {
        alifRustC_runErrClear();
        return true;
    }
    let inSeen = alifRustC_runSetContains(alifRustC_runCtxSeen(ctx), checkId);
    alifRustC_runDecRef(checkId);
    if inSeen == -1 {
        alifRustC_runErrClear();
        return true;
    }
    inSeen == 1
}

unsafe fn alifRustRun_printChained(ctx: P, value: P, message: *const std::ffi::c_char) -> c_int {
    let f = alifRustC_runCtxFile(ctx);
    if alifRustC_runEnterRecursiveCall(MSG_PRINT_CHAINED.as_ptr() as *const _) != 0 {
        return -1;
    }
    let res = alifRustRun_printExceptionRecursive(ctx, value);
    alifRustC_runLeaveRecursiveCall();
    if res < 0 {
        return -1;
    }
    if alifRustC_runFileWriteString(f, MSG_NEWLINE.as_ptr() as *const _) < 0 {
        return -1;
    }
    if alifRustC_runFileWriteString(f, message) < 0 {
        return -1;
    }
    if alifRustC_runFileWriteString(f, MSG_NEWLINE.as_ptr() as *const _) < 0 {
        return -1;
    }
    0
}

unsafe fn alifRustRun_causeAndContext(ctx: P, value: P) -> c_int {
    let valueId = alifRustC_runLongFromVoidPtr(value);
    if valueId.is_null() || alifRustC_runSetAdd(alifRustC_runCtxSeen(ctx), valueId) == -1 {
        alifRustC_runErrClear();
        alifRustC_runXDecRef(valueId);
        return 0;
    }
    alifRustC_runDecRef(valueId);

    if alifRustC_runExcInstanceCheck(value) == 0 {
        return 0;
    }

    let cause = alifRustC_runExcGetCause(value);
    if !cause.is_null() {
        let mut err: c_int = 0;
        if !alifRustRun_seenLookup(ctx, cause) {
            err = alifRustRun_printChained(ctx, cause, alifRustC_runCauseMessage());
        }
        alifRustC_runDecRef(cause);
        return err;
    }
    if alifRustC_runExcSuppressContext(value) != 0 {
        return 0;
    }
    let context = alifRustC_runExcGetContext(value);
    if !context.is_null() {
        let mut err: c_int = 0;
        if !alifRustRun_seenLookup(ctx, context) {
            err = alifRustRun_printChained(ctx, context, alifRustC_runContextMessage());
        }
        alifRustC_runDecRef(context);
        return err;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn alifRustRun_printExceptionRecursive(ctx: P, value: P) -> c_int {
    if alifRustC_runEnterRecursiveCall(MSG_PRINT_RECURSIVE.as_ptr() as *const _) != 0 {
        return -1;
    }
    if !alifRustC_runCtxSeen(ctx).is_null() {
        if alifRustRun_causeAndContext(ctx, value) < 0 {
            alifRustC_runLeaveRecursiveCall();
            return -1;
        }
    }
    if alifRustC_runPrintException(ctx, value) < 0 {
        alifRustC_runLeaveRecursiveCall();
        return -1;
    }
    alifRustC_runLeaveRecursiveCall();
    0
}

/// `_alifErr_display(file, unused, value, tb)` — منقولة بحرفها: تثبيت التتبع إن جاء
/// ولم يكن للاستثناء تتبع، ثم سياق طباعة فيه `file` ومجموعة `seen` تمنع الدوران،
/// ثم printException_recursive، ثم تفريغ الملف. والمسح والنصّان كما في ++C.
unsafe fn alifRustRun_errDisplayInner(file: P, value: P, tb: P) {
    if alifRustC_runExcInstanceCheck(value) != 0
        && !tb.is_null()
        && alifRustC_runTracebackCheck(tb) != 0
    {
        let cur = alifRustC_runExcTraceback(value);
        if cur.is_null() {
            alifRustC_runExcSetTraceback(value, tb);
        } else {
            alifRustC_runDecRef(cur);
        }
    }

    alifRustC_runErrClear();
    let ctx = alifRustC_runCtxNew(file);
    let seen = alifRustC_runSetNew();
    alifRustC_runCtxSetSeen(ctx, seen);
    if seen.is_null() {
        alifRustC_runErrClear();
    }
    if alifRustRun_printExceptionRecursive(ctx, value) < 0 {
        alifRustC_runErrClear();
        alifRustC_runStderrWrite(MSG_STDERR_MISSING.as_ptr() as *const _);
    }
    alifRustC_runXDecRef(seen);
    alifRustC_runCtxFree(ctx);

    if alifRustC_runFileFlush(file) < 0 {
        alifRustC_runErrClear();
    }
}

/// `alifErr_displayException(exc)`
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_errDisplayException(exc: P) {
    alifRustRun_errDisplay(std::ptr::null_mut(), exc, std::ptr::null_mut());
}

/// `flush_ioStream` ثم `flush_io`: تفريغ إخراج_الخطأ ثم الإخراج مع حفظ الاستثناء.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_flushIO() {
    let thread = alifRustC_runThreadPtr();
    let exc = alifRustC_runErrGetRaised(thread);
    for name in [alifRustC_idStderr(), alifRustC_strStdout()] {
        let f = alifRustC_runSysGetAttr(thread, name);
        if !f.is_null() && alifRustC_runFileFlush(f) < 0 {
            alifRustC_runErrClear();
        }
    }
    alifRustC_runErrSetRaised(thread, exc);
}

// ---------------------------------------------------------------------------
// `alifModule_getAttroImpl`: توجيه الصفات على الوحدة
// ---------------------------------------------------------------------------
//
// الجسم كله قرارات ورسائل؛ بنية الوحدة نفسها (القاموس، الحالة، الحيات) تبقى في
// ++C وتُقرأ عبر حواشٍ. الرسائل منقولة بحرفها من ModuleObject.cpp.

const MOD_MSG_NO_ATTR: &str = "الوحدة لا تملك الصفة '%U'\0";
const MOD_MSG_NO_ATTR2: &str = "الوحدة '%U' لا تملك هذه الصفة '%U'\0";
const MOD_MSG_SHADOW_STDLIB: &str = "الوحدة '%U' لا تحتوي على الصفة '%U' (يُنصح بإعادة تسمية '%U' لأنها تحمل نفس اسم الوحدة النمطية للمكتبة القياسية المسماة '%U' وتمنع استيراد تلك المكتبة القياسية)\0";
const MOD_MSG_INIT_SHADOW: &str = "الوحدة '%U' لا تحتوي على الصفة '%U' (يُنصح بإعادة تسمية '%U' إذا كانت تحمل نفس الاسم المكتبة التي تحاول استيرادها)\0";
const MOD_MSG_INIT_ORIGIN: &str = "مهيئ بشكل جزئي الوحدة '%U' من '%U' لا تملك الصفة '%U' (على الأرجح بسبب استيراد دائري)\0";
const MOD_MSG_INIT: &str = "مهيئ بشكل جزئي الوحدة '%U' لا تملك الصفة '%U' (على الأرجح بسبب استيراد دائري)\0";
const MOD_MSG_SUBMODULE_DEAD: &str = "لا يمكن الوصول إلى الوحدة الفرعية '%U' من الوحدة '%U' (على الأرجح بسبب استيراد دائري)\0";
const MOD_MSG_PLAIN: &str = "الوحدة '%U' لا تملك الصفة '%U'\0";
const MOD_SYS_STDLIB: &str = "stdlib_module_names\0";

fn modFmt(s: &str) -> *const c_char { s.as_ptr() as *const c_char }

/// `alifModule_getAttroImpl(m, name, suppress)` — الصفة من القاموس، ثم
/// `__getAttr__`، ثم رسالة الخطأ المناسبة لحالة الاستيراد.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_moduleGetAttroImpl(m: P, name: P, suppress: c_int) -> P {
    let dict = alifRustC_modDict(m);
    let attr = alifRustC_modGenericGetAttrWithDict(m, name, suppress);
    if !attr.is_null() {
        return attr;
    }
    if suppress == 1 {
        if alifRustC_modErrOccurred() != 0 {
            return ptr::null_mut();
        }
    }
    else {
        if alifRustC_modErrMatchesAttr() == 0 {
            return ptr::null_mut();
        }
        alifRustC_runErrClear();
    }

    let mut get_attr: P = null_mut();
    if alifRustC_modDictGetItemRef(dict, alifRustC_modKey(0), &mut get_attr) < 0 {
        return ptr::null_mut();
    }
    if !get_attr.is_null() {
        let result = alifRustC_modCallOneArg(get_attr, name);
        alifRustC_runXDecRef(get_attr);
        return result;
    }
    if suppress == 1 {
        return ptr::null_mut();
    }

    let mut mod_name: P = null_mut();
    if alifRustC_modDictGetItemRef(dict, alifRustC_modKey(1), &mut mod_name) < 0 {
        return ptr::null_mut();
    }
    if mod_name.is_null() || alifRustC_runUStrCheck(mod_name) == 0 {
        alifRustC_runXDecRef(mod_name);
        alifRustC_modErrFormat(modFmt(MOD_MSG_NO_ATTR), name, null_mut(), null_mut(), null_mut());
        return ptr::null_mut();
    }

    let mut spec: P = null_mut();
    if alifRustC_modDictGetItemRef(dict, alifRustC_modKey(2), &mut spec) < 0 {
        alifRustC_modDecRef(mod_name);
        return ptr::null_mut();
    }
    if spec.is_null() {
        alifRustC_modErrFormat(modFmt(MOD_MSG_NO_ATTR2), mod_name, name, null_mut(), null_mut());
        alifRustC_modDecRef(mod_name);
        return ptr::null_mut();
    }

    let mut origin: P = null_mut();
    if alifRustC_modSpecGetFileOrigin(spec, &mut origin) >= 0 {
        let mut shadow = alifRustC_modIsPossiblyShadowing(origin);
        let mut stdlib: c_int = 0;
        if shadow != 0 {
            let names = alifRustC_modSysGetObject(modFmt(MOD_SYS_STDLIB));
            if !names.is_null() && alifRustC_modAnySetCheck(names) != 0 {
                stdlib = alifRustC_runSetContains(names, mod_name);
                if stdlib < 0 {
                    shadow = -1;
                }
            }
        }
        if shadow >= 0 {
            if stdlib != 0 {
                alifRustC_modErrFormat(modFmt(MOD_MSG_SHADOW_STDLIB), mod_name, name, origin, mod_name);
            }
            else {
                let rc = alifRustC_modSpecIsInitializing(spec);
                if rc > 0 {
                    if shadow != 0 {
                        alifRustC_modErrFormat(modFmt(MOD_MSG_INIT_SHADOW), mod_name, name, origin, null_mut());
                    }
                    else if !origin.is_null() {
                        alifRustC_modErrFormat(modFmt(MOD_MSG_INIT_ORIGIN), mod_name, origin, name, null_mut());
                    }
                    else {
                        alifRustC_modErrFormat(modFmt(MOD_MSG_INIT), mod_name, name, null_mut(), null_mut());
                    }
                }
                else if rc == 0 {
                    alifRustC_modErrFormat(modFmt(MOD_MSG_PLAIN), mod_name, name, null_mut(), null_mut());
                }
            }
        }
    }
    alifRustC_runXDecRef(origin);
    alifRustC_modDecRef(spec);
    alifRustC_modDecRef(mod_name);
    null_mut()
}

/// رسالتا `execDef` منقولتان آليًا من ++C.
const MOD_MSG_EXEC_NO_ERROR: &str = "فشل تنفيذ الوحدة %s بدون ضبط خطأ\0";
const MOD_MSG_EXEC_UNKNOWN_SLOT: &str = "الوحدة %s تمت تهيئتها بخانة غير معروفة %i\0";

const ALIF_MOD_CREATE: c_int = 1;
const ALIF_MOD_EXEC: c_int = 2;
const ALIF_MOD_MULTIPLE_INTERPRETERS: c_int = 3;
const ALIF_MOD_GIL: c_int = 4;

/// `alifModule_execDef(module, def)` — حالة الوحدة ثم خانات تعريفها.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_moduleExecDef(module: P, def: P) -> c_int {
    let name = alifRustC_modGetName(module);
    if name.is_null() {
        return -1;
    }
    let size = alifRustC_modDefSize(def);
    if size >= 0 && alifRustC_modEnsureState(module, size) < 0 {
        return -1;
    }
    let slots = alifRustC_modDefSlots(def);
    if slots.is_null() {
        return 0;
    }
    let mut i: c_int = 0;
    loop {
        let kind = alifRustC_modSlotKind(slots, i);
        if kind == 0 {
            break;
        }
        if kind == ALIF_MOD_EXEC {
            let ret = alifRustC_modCallExec(alifRustC_modSlotValue(slots, i), module);
            if ret != 0 {
                if alifRustC_modErrOccurred() == 0 {
                    alifRustC_modErrFormatSystem(modFmt(MOD_MSG_EXEC_NO_ERROR), name, 0);
                }
                return -1;
            }
            if alifRustC_modErrOccurred() != 0 {
                return -1;
            }
        }
        else if kind != ALIF_MOD_CREATE && kind != ALIF_MOD_MULTIPLE_INTERPRETERS
            && kind != ALIF_MOD_GIL {
            alifRustC_modErrFormatSystem(modFmt(MOD_MSG_EXEC_UNKNOWN_SLOT), name, kind);
            return -1;
        }
        i += 1;
    }
    0
}

// ---------------------------------------------------------------------------
// `ListObject`: آلة الفرز. مرآة `MergeState` ثم `merge_init`
// ---------------------------------------------------------------------------
//
// `MergeState` كلها مؤشرات وحدود: مصفوفة مؤقتة، ومصفوفة حالات، ومؤشرات دوال
// مقارنة. لا شيء فيها لا يُقلَّد، فتُقلَّد بحرفها، ويُتحقق من كل إزاحة مقابل
// مترجم ++C عند أول استعمال (نفس نمط `Spec` في formatspec.rs).

const MERGESTATE_TEMP_SIZE: usize = 256;
const MAX_MERGE_PENDING: usize = 64;
const MIN_GALLOP: i64 = 7;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortSlice {
    pub keys: *mut P,
    pub values: *mut P,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SSlice {
    pub base: SortSlice,
    pub len_: i64,
    pub power: c_int,
}

#[repr(C)]
pub struct MergeState {
    pub min_gallop: i64,
    pub list_len: i64,
    pub base_keys: *mut P,
    pub a_: SortSlice,
    pub alloced: i64,
    pub n_: c_int,
    pub pending: [SSlice; MAX_MERGE_PENDING],
    pub temparray: [P; MERGESTATE_TEMP_SIZE],
    pub key_compare: Option<unsafe extern "C" fn(P, P, *mut MergeState) -> c_int>,
    pub key_richcompare: Option<unsafe extern "C" fn(P, P, c_int) -> P>,
    pub tuple_elem_compare: Option<unsafe extern "C" fn(P, P, *mut MergeState) -> c_int>,
}

extern "C" {
    fn alifRustC_listMergeStateLayout(out: *mut u64, n: c_int) -> c_int;
}

static MERGE_LAYOUT_OK: AtomicU32 = AtomicU32::new(0);

unsafe fn ensure_merge_layout() {
    if MERGE_LAYOUT_OK.load(Ordering::Relaxed) == 1 {
        return;
    }
    let mut c = [0u64; 14];
    if alifRustC_listMergeStateLayout(c.as_mut_ptr(), 14) != 0 {
        eprintln!("[list] فشل قراءة تخطيط MergeState من ++C");
        std::process::abort();
    }
    let mine: [u64; 14] = [
        core::mem::size_of::<MergeState>() as u64,
        core::mem::offset_of!(MergeState, min_gallop) as u64,
        core::mem::offset_of!(MergeState, list_len) as u64,
        core::mem::offset_of!(MergeState, base_keys) as u64,
        core::mem::offset_of!(MergeState, a_) as u64,
        core::mem::offset_of!(SortSlice, values) as u64,
        core::mem::offset_of!(MergeState, alloced) as u64,
        core::mem::offset_of!(MergeState, n_) as u64,
        core::mem::offset_of!(MergeState, pending) as u64,
        core::mem::offset_of!(MergeState, temparray) as u64,
        core::mem::offset_of!(MergeState, key_compare) as u64,
        core::mem::offset_of!(MergeState, key_richcompare) as u64,
        core::mem::offset_of!(MergeState, tuple_elem_compare) as u64,
        core::mem::size_of::<SortSlice>() as u64,
    ];
    for i in 0..14 {
        if c[i] != mine[i] {
            eprintln!("[list] تخطيط MergeState مختلف عند {i}: ++C {} ورست {}", c[i], mine[i]);
            std::process::abort();
        }
    }
    MERGE_LAYOUT_OK.store(1, Ordering::Relaxed);
}

extern "C" {
    fn alifRustC_lsSizeGet(op: *mut c_void) -> i64;
    fn alifRustC_lsHasFeature(t: P, f: u64) -> c_int;
    fn alifRustC_lsListSubclassFlag() -> u64;
    fn alifRustC_lsErrSetIndex();
    fn alifRustC_lsSizeSet(op: *mut c_void, n: i64);
    fn alifRustC_lsNew0() -> *mut c_void;
    fn alifRustC_lsNewPrealloc(n: i64) -> *mut c_void;
    fn alifRustC_lsRefcntAddN(o: *mut c_void, n: i64);
    fn alifRustC_lsMemRepeat(dest: *mut c_void, total: i64, unit: i64);
}

/// `listRepeat_lockHeld(a, n)` — `أ * ن` لقائمة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listRepeatLockHeld(a: *mut c_void, n: i64) -> *mut c_void {
    ensure_list_layout();
    let input_size = alifRustC_lsSizeGet(a);
    if input_size == 0 || n <= 0 {
        return alifRustC_lsNew0();
    }
    let output_size = input_size * n;
    let np = alifRustC_lsNewPrealloc(output_size);
    if np.is_null() {
        return std::ptr::null_mut();
    }
    let src = *((a as *mut u8).add(LIST_ITEM_OFF) as *mut *mut P);
    let dest = *((np as *mut u8).add(LIST_ITEM_OFF) as *mut *mut P);
    if input_size == 1 {
        let elem = *src;
        alifRustC_lsRefcntAddN(elem, n);
        let mut d = dest;
        for _ in 0..output_size {
            *d = elem;
            d = d.add(1);
        }
    } else {
        let mut sp = src;
        let mut d = dest;
        for _ in 0..input_size {
            let o = *sp;
            alifRustC_lsRefcntAddN(o, n);
            *d = o;
            sp = sp.add(1);
            d = d.add(1);
        }
        alifRustC_lsMemRepeat(
            dest as *mut c_void,
            output_size * core::mem::size_of::<P>() as i64,
            input_size * core::mem::size_of::<P>() as i64,
        );
    }
    alifRustC_lsSizeSet(np, output_size);
    np
}

extern "C" {
    fn alifRustC_lsSequenceFast(v: *mut c_void, msg: *const c_char) -> *mut c_void;
    fn alifRustC_lsFastSize(o: *mut c_void) -> i64;
    fn alifRustC_lsFastItems(o: *mut c_void) -> *mut P;
    fn alifRustC_lsListResize(a: *mut c_void, n: i64) -> c_int;
    fn alifRustC_lsListClear(a: *mut c_void);
    fn alifRustC_lsDataAlloc(n: usize) -> *mut c_void;
    fn alifRustC_lsDataFree(p: *mut c_void);
    fn alifRustC_lsDecRef(o: *mut c_void);
}

unsafe fn list_items(a: *mut c_void) -> *mut P {
    *((a as *mut u8).add(LIST_ITEM_OFF) as *mut *mut P)
}

/// `listAssSlice_lockHeld(a, iLow, iHigh, v)` — `أ[لو:عالي] = قيمة`.
/// النقل يحاكي `goto Error` بحلقة تُنفَّذ مرة واحدة: `break` هي `goto`.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listAssSliceLockHeld(
    a: *mut c_void,
    mut i_low: i64,
    mut i_high: i64,
    v: *mut c_void,
) -> c_int {
    ensure_list_layout();
    let mut recycle_on_stack: [P; 8] = [null_mut(); 8];
    let stack_ptr: *mut P = recycle_on_stack.as_mut_ptr();
    let mut recycle: *mut P = stack_ptr;
    let mut v_as_sf: *mut c_void = null_mut();
    let mut v_item: *mut P = null_mut();
    let mut n_: i64 = 0;
    let mut result: c_int = -1;

    loop {
        if v.is_null() {
            n_ = 0;
        } else {
            v_as_sf = alifRustC_lsSequenceFast(v, c"can only assign an iterable".as_ptr());
            if v_as_sf.is_null() {
                break;
            }
            n_ = alifRustC_lsFastSize(v_as_sf);
            v_item = alifRustC_lsFastItems(v_as_sf);
        }
        let size = alifRustC_lsSizeGet(a);
        if i_low < 0 {
            i_low = 0;
        } else if i_low > size {
            i_low = size;
        }
        if i_high < i_low {
            i_high = i_low;
        } else if i_high > size {
            i_high = size;
        }
        let norig = i_high - i_low;
        let d_ = n_ - norig;
        if size + d_ == 0 {
            if !v_as_sf.is_null() {
                alifRustC_lsDecRef(v_as_sf);
            }
            alifRustC_lsListClear(a);
            return 0;
        }
        let mut item = list_items(a);
        let s_ = (norig as usize) * core::mem::size_of::<P>();
        if s_ != 0 {
            if s_ > core::mem::size_of::<[P; 8]>() {
                recycle = alifRustC_lsDataAlloc(s_) as *mut P;
                if recycle.is_null() {
                    recycle = stack_ptr;
                    break;
                }
            }
            core::ptr::copy_nonoverlapping(item.add(i_low as usize), recycle, norig as usize);
        }
        if d_ < 0 {
            let tail = ((size - i_high) as usize) * core::mem::size_of::<P>();
            core::ptr::copy(
                item.add(i_high as usize),
                item.offset((i_high + d_) as isize) as *mut P,
                tail / core::mem::size_of::<P>(),
            );
            if alifRustC_lsListResize(a, size + d_) < 0 {
                core::ptr::copy(
                    item.offset((i_high + d_) as isize) as *mut P,
                    item.add(i_high as usize),
                    tail / core::mem::size_of::<P>(),
                );
                core::ptr::copy_nonoverlapping(recycle, item.add(i_low as usize), norig as usize);
                break;
            }
            item = list_items(a);
        } else if d_ > 0 {
            let k_ = size;
            if alifRustC_lsListResize(a, k_ + d_) < 0 {
                break;
            }
            item = list_items(a);
            core::ptr::copy(
                item.add(i_high as usize),
                item.offset((i_high + d_) as isize) as *mut P,
                ((k_ - i_high) as usize),
            );
        }
        let mut k_: i64 = 0;
        while k_ < n_ {
            let w_ = *v_item.add(k_ as usize);
            *item.add(i_low as usize) = w_;
            alifRustC_lsRefcntAddN(w_, 1);
            k_ += 1;
            i_low += 1;
        }
        let mut k2 = norig - 1;
        while k2 >= 0 {
            let o = *recycle.add(k2 as usize);
            if !o.is_null() {
                alifRustC_lsDecRef(o);
            }
            k2 -= 1;
        }
        result = 0;
        break;
    }
    if recycle != stack_ptr {
        alifRustC_lsDataFree(recycle as *mut c_void);
    }
    if !v_as_sf.is_null() {
        alifRustC_lsDecRef(v_as_sf);
    }
    result
}

extern "C" {
    fn alifRustC_lsPreallocateExact(a: *mut c_void, n: i64) -> c_int;
    fn alifRustC_lsAtomicStoreNewRef(slot: *mut P, o: *mut c_void);
}

/// `list_extendFast(self, iterable)` — إلحاق تسلسل سريع (قائمة أو tuple).
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listExtendFast(
    self_: *mut c_void,
    iterable: *mut c_void,
) -> c_int {
    ensure_list_layout();
    let n_ = alifRustC_lsFastSize(iterable);
    if n_ == 0 {
        return 0;
    }
    let m_ = alifRustC_lsSizeGet(self_);
    if list_items(self_).is_null() {
        if alifRustC_lsPreallocateExact(self_, n_) < 0 {
            return -1;
        }
        alifRustC_lsSizeSet(self_, n_);
    } else if alifRustC_lsListResize(self_, m_ + n_) < 0 {
        return -1;
    }
    let src = alifRustC_lsFastItems(iterable);
    let dest = list_items(self_).add(m_ as usize);
    let mut i: i64 = 0;
    while i < n_ {
        alifRustC_lsAtomicStoreNewRef(dest.add(i as usize), *src.add(i as usize));
        i += 1;
    }
    0
}

/// `ins1(self, where, v)` — إدراج عنصر واحد في موضع. صفر جسور جديدة:
/// المرآة و`lsSizeGet`/`lsListResize`/`lsRefcntAddN` من الشرائح السابقة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listIns1(
    self_: *mut c_void,
    mut where_: i64,
    v: *mut c_void,
) -> c_int {
    ensure_list_layout();
    let n = alifRustC_lsSizeGet(self_);
    if v.is_null() {
        return -1;
    }
    if alifRustC_lsListResize(self_, n + 1) < 0 {
        return -1;
    }
    if where_ < 0 {
        where_ += n;
        if where_ < 0 {
            where_ = 0;
        }
    }
    if where_ > n {
        where_ = n;
    }
    let items = list_items(self_);
    let mut i = n;
    loop {
        i -= 1;
        if i < where_ {
            break;
        }
        *items.add((i + 1) as usize) = *items.add(i as usize);
    }
    *items.add(where_ as usize) = v;
    alifRustC_lsRefcntAddN(v, 1);
    0
}

/// `listInplaceRepeat_lockHeld(self, n)` — `أ *= ن`. صفر جسور جديدة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listInplaceRepeatLockHeld(
    self_: *mut c_void,
    n: i64,
) -> c_int {
    ensure_list_layout();
    let input_size = alifRustC_lsSizeGet(self_);
    if input_size == 0 || n == 1 {
        return 0;
    }
    if n < 1 {
        alifRustC_lsListClear(self_);
        return 0;
    }
    if input_size > i64::MAX / n {
        return -1;
    }
    let output_size = input_size * n;
    if alifRustC_lsListResize(self_, output_size) < 0 {
        return -1;
    }
    let items = list_items(self_);
    let mut j: i64 = 0;
    while j < input_size {
        alifRustC_lsRefcntAddN(*items.add(j as usize), n - 1);
        j += 1;
    }
    alifRustC_lsMemRepeat(
        items as *mut c_void,
        output_size * core::mem::size_of::<P>() as i64,
        input_size * core::mem::size_of::<P>() as i64,
    );
    0
}

/// `list_sliceLockHeld(a, iLow, iHigh)` — `أ[لو:عالي]` قراءةً. صفر جسور جديدة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listSliceLockHeld(
    a: *mut c_void,
    i_low: i64,
    i_high: i64,
) -> *mut c_void {
    ensure_list_layout();
    let len_ = i_high - i_low;
    if len_ <= 0 {
        return alifRustC_lsNew0();
    }
    let np = alifRustC_lsNewPrealloc(len_);
    if np.is_null() {
        return ptr::null_mut();
    }
    let src = list_items(a).offset(i_low as isize);
    let dest = list_items(np);
    let mut i: i64 = 0;
    while i < len_ {
        let v = *src.add(i as usize);
        *dest.add(i as usize) = v;
        alifRustC_lsRefcntAddN(v, 1);
        i += 1;
    }
    alifRustC_lsSizeSet(np, len_);
    np
}

/// `listConcat_lockHeld(a, b)` — `أ + ب`. صفر جسور جديدة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listConcatLockHeld(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    ensure_list_layout();
    let sa = alifRustC_lsSizeGet(a);
    let sb = alifRustC_lsSizeGet(b);
    let size = sa + sb;
    if size == 0 {
        return alifRustC_lsNew0();
    }
    let np = alifRustC_lsNewPrealloc(size);
    if np.is_null() {
        return ptr::null_mut();
    }
    let src_a = list_items(a);
    let dest = list_items(np);
    let mut i: i64 = 0;
    while i < sa {
        let v = *src_a.add(i as usize);
        *dest.add(i as usize) = v;
        alifRustC_lsRefcntAddN(v, 1);
        i += 1;
    }
    let src_b = list_items(b);
    let dest_b = list_items(np).add(sa as usize);
    let mut j: i64 = 0;
    while j < sb {
        let v = *src_b.add(j as usize);
        *dest_b.add(j as usize) = v;
        alifRustC_lsRefcntAddN(v, 1);
        j += 1;
    }
    alifRustC_lsSizeSet(np, size);
    np
}

/// `reverse_slice(lo, hi)` — قلب مقطع في مكانه. صفر جسور.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_reverseSlice(lo: *mut P, hi: *mut P) {
    let mut lo = lo;
    let mut hi = hi.sub(1);
    while lo < hi {
        let t = *lo;
        *lo = *hi;
        *hi = t;
        lo = lo.add(1);
        hi = hi.sub(1);
    }
}

extern "C" {
    fn alifRustC_lsGetIter(o: *mut c_void) -> *mut c_void;
    fn alifRustC_lsIterNextFn(it: *mut c_void) -> *mut c_void;
    fn alifRustC_lsLengthHint(o: *mut c_void, d: i64) -> i64;
    fn alifRustC_lsAtomicStoreTakeRef(slot: *mut P, o: *mut c_void);
    fn alifRustC_lsAppendTakeRef(l: *mut c_void, o: *mut c_void) -> c_int;
    fn alifRustC_lsErrOccurred() -> c_int;
    fn alifRustC_lsErrMatchesStopIteration() -> c_int;
    fn alifRustC_lsErrClear();
}

unsafe fn list_allocated(a: *mut c_void) -> i64 {
    *((a as *mut u8).add(LIST_ITEM_OFF + core::mem::size_of::<P>()) as *mut i64)
}

/// `listExtendIter_lockHeld(self, iterable)` — مدّ القائمة من مكرّر حتى نهايته.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listExtendIterLockHeld(
    self_: *mut c_void,
    iterable: *mut c_void,
) -> c_int {
    ensure_list_layout();
    let it = alifRustC_lsGetIter(iterable);
    if it.is_null() {
        return -1;
    }
    let next_fn: unsafe extern "C" fn(*mut c_void) -> *mut c_void =
        core::mem::transmute(alifRustC_lsIterNextFn(it));

    let n = alifRustC_lsLengthHint(iterable, 8);
    if n < 0 {
        alifRustC_lsDecRef(it);
        return -1;
    }
    let m = alifRustC_lsSizeGet(self_);
    if m > i64::MAX - n {
        // m + n فاض، نتجاهل التقدير
    } else if list_items(self_).is_null() {
        if n != 0 && alifRustC_lsPreallocateExact(self_, n) < 0 {
            alifRustC_lsDecRef(it);
            return -1;
        }
    } else {
        if alifRustC_lsListResize(self_, m + n) < 0 {
            alifRustC_lsDecRef(it);
            return -1;
        }
        alifRustC_lsSizeSet(self_, m);
    }

    loop {
        let item = next_fn(it);
        if item.is_null() {
            if alifRustC_lsErrOccurred() != 0 {
                if alifRustC_lsErrMatchesStopIteration() != 0 {
                    alifRustC_lsErrClear();
                } else {
                    alifRustC_lsDecRef(it);
                    return -1;
                }
            }
            break;
        }
        let size = alifRustC_lsSizeGet(self_);
        if size < list_allocated(self_) {
            let items = list_items(self_);
            alifRustC_lsAtomicStoreTakeRef(items.add(size as usize), item);
            alifRustC_lsSizeSet(self_, size + 1);
        } else if alifRustC_lsAppendTakeRef(self_, item) < 0 {
            alifRustC_lsDecRef(it);
            return -1;
        }
    }

    let size = alifRustC_lsSizeGet(self_);
    if size < list_allocated(self_) && alifRustC_lsListResize(self_, size) < 0 {
        alifRustC_lsDecRef(it);
        return -1;
    }
    alifRustC_lsDecRef(it);
    0
}

extern "C" {
    fn alifRustC_objects_reprEnter(o: *mut c_void) -> c_int;
    fn alifRustC_objects_reprLeave(o: *mut c_void);
    fn alifRustC_objects_uStrWriterCreate(n: i64) -> *mut c_void;
    fn alifRustC_objects_uStrWriterWriteChar(w: *mut c_void, ch: u32) -> c_int;
    fn alifRustC_objects_uStrWriterWriteRepr(w: *mut c_void, o: *mut c_void) -> c_int;
    fn alifRustC_objects_uStrWriterFinish(w: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_uStrWriterDiscard(w: *mut c_void);
    fn alifRustC_objects_uStrFromString(p: *const c_char) -> *mut c_void;
}

/// `list_reprImpl(v)` — `[1, 'أ', 2.5]`. جسر خاص واحد: صفر، كل الواجهات مشتركة
/// (`rust-port/objects/bridges.cpp`).
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listReprImpl(v: *mut c_void) -> *mut c_void {
    ensure_list_layout();
    let res = alifRustC_objects_reprEnter(v);
    if res != 0 {
        return if res > 0 {
            alifRustC_objects_uStrFromString(c"[...]".as_ptr())
        } else {
            null_mut()
        };
    }
    let size = alifRustC_lsSizeGet(v);
    let prealloc = 1 + 1 + 3 * (size - 1) + 1;
    let w = alifRustC_objects_uStrWriterCreate(prealloc);
    if w.is_null() {
        alifRustC_objects_reprLeave(v);
        return ptr::null_mut();
    }
    let mut ok = alifRustC_objects_uStrWriterWriteChar(w, '[' as u32) >= 0;
    let mut i: i64 = 0;
    while ok && i < alifRustC_lsSizeGet(v) {
        if i > 0 {
            if alifRustC_objects_uStrWriterWriteChar(w, ',' as u32) < 0 {
                ok = false;
                break;
            }
            if alifRustC_objects_uStrWriterWriteChar(w, ' ' as u32) < 0 {
                ok = false;
                break;
            }
        }
        let items = list_items(v);
        if alifRustC_objects_uStrWriterWriteRepr(w, *items.add(i as usize)) < 0 {
            ok = false;
            break;
        }
        i += 1;
    }
    if ok {
        ok = alifRustC_objects_uStrWriterWriteChar(w, ']' as u32) >= 0;
    }
    if !ok {
        alifRustC_objects_uStrWriterDiscard(w);
        alifRustC_objects_reprLeave(v);
        return ptr::null_mut();
    }
    alifRustC_objects_reprLeave(v);
    alifRustC_objects_uStrWriterFinish(w)
}

extern "C" {
    fn alifRustC_lsAllocateArray(n: u64) -> *mut u8;
    fn alifRustC_lsFreeItems(items: *mut c_void, qsbr: c_int);
    fn alifRustC_lsGcIsShared(o: *mut c_void) -> c_int;
    fn alifRustC_lsAtomicStoreItem(self_: *mut c_void, p: *mut c_void);
}

/// `alifList_size(op)` — `-1` إن لم يكن الكائن من نوع فرعي من المصفوفة، وإلا الحجم.
/// `ALIFLIST_CHECK` = `ALIFTYPE_FASTSUBCLASS(type, ALIF_TPFLAGS_LIST_SUBCLASS)`
/// أي فحص subclass لا مطابقة نوع تامة، فالنظير هنا يمرّ بالجسر نفسه لا بـ`lsTypeIs`.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listSize(op: P) -> i64 {
    if alifRustC_lsHasFeature(alifRustC_lsTypeOf(op), alifRustC_lsListSubclassFlag()) == 0 {
        return -1;
    }
    alifRustC_lsSizeGet(op)
}

/// `alifList_getItem(op, i)` — قرار حقيقي: فحص subclass، ثم فحص حدّ بـ
/// `(AlifUSizeT)i < (AlifUSizeT)limit` (فالسالب يفشل بلا مقارنة إضافية)،
/// ثم `IndexError` بالنص `ListErr`، وإلا العنصر بلا incref.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listGetItem(op: P, i: i64) -> P {
    if alifRustC_lsHasFeature(alifRustC_lsTypeOf(op), alifRustC_lsListSubclassFlag()) == 0 {
        return ptr::null_mut();
    }
    if (i as u64) >= (alifRustC_lsSizeGet(op) as u64) {
        alifRustC_lsErrSetIndex();
        return ptr::null_mut();
    }
    let items = alifRustC_lsFastItems(op) as *mut P;
    *items.offset(i as isize)
}

/// `list_resize(self, newSize)` — إعادة تحجيم المخزن. ٤ جسور مقابل ٤٠ سطرًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listResize(self_: *mut c_void, new_size: i64) -> c_int {
    ensure_list_layout();
    let allocated = list_allocated(self_);
    if allocated >= new_size && new_size >= (allocated >> 1) {
        alifRustC_lsSizeSet(self_, new_size);
        return 0;
    }
    let mut new_alloc: u64 = ((new_size as u64) + ((new_size >> 3) as u64) + 6) & !(3u64);
    let cur_size = alifRustC_lsSizeGet(self_);
    if new_size - cur_size > (new_alloc as i64 - new_size) {
        new_alloc = ((new_size as u64) + 3) & !(3u64);
    }
    if new_size == 0 {
        new_alloc = 0;
    }
    let array = alifRustC_lsAllocateArray(new_alloc);
    if array.is_null() {
        return -1;
    }
    let old_items = list_items(self_);
    let array_items = array.add(core::mem::size_of::<i64>());
    let ptr_size = core::mem::size_of::<P>();
    if !old_items.is_null() {
        let target_bytes = if (new_alloc as i64) < allocated {
            new_alloc as usize * ptr_size
        } else {
            allocated as usize * ptr_size
        };
        core::ptr::copy_nonoverlapping(old_items as *const u8, array_items, target_bytes);
    }
    if (new_alloc as i64) > allocated {
        core::ptr::write_bytes(
            array_items.add(allocated as usize * ptr_size),
            0,
            (new_alloc as usize - allocated as usize) * ptr_size,
        );
    }
    alifRustC_lsAtomicStoreItem(self_, array_items as *mut c_void);
    *((self_ as *mut u8).add(LIST_ITEM_OFF + ptr_size) as *mut i64) = new_alloc as i64;
    alifRustC_lsSizeSet(self_, new_size);
    if !old_items.is_null() {
        alifRustC_lsFreeItems(old_items as *mut c_void, alifRustC_lsGcIsShared(self_));
    }
    0
}

/// `merge_init(ms, listSize, hasKeyFunc, lo)` — تهيئة حالة الفرز.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listMergeInit(
    ms: *mut MergeState,
    list_size: i64,
    has_key_func: c_int,
    lo: *const SortSlice,
) {
    ensure_merge_layout();
    if has_key_func != 0 {
        (*ms).alloced = (list_size + 1) / 2;
        if ((MERGESTATE_TEMP_SIZE / 2) as i64) < (*ms).alloced {
            (*ms).alloced = (MERGESTATE_TEMP_SIZE / 2) as i64;
        }
        (*ms).a_.values = (*ms).temparray.as_mut_ptr().add((*ms).alloced as usize);
    } else {
        (*ms).alloced = MERGESTATE_TEMP_SIZE as i64;
        (*ms).a_.values = null_mut();
    }
    (*ms).a_.keys = (*ms).temparray.as_mut_ptr();
    (*ms).n_ = 0;
    (*ms).min_gallop = MIN_GALLOP;
    (*ms).list_len = list_size;
    (*ms).base_keys = (*lo).keys;
}

/// `binarySort(ms, ss, n, ok)` — إدراج ثنائي على المقطع.
///
/// لا جسر: المقطع مقلَّد، والمقارنة مؤشر دالة في البنية. `IFLT` في ++C تعني
/// «قارن؛ إن كان الناتج سالبًا فشل، وإلا فالقيمة غير الصفرية تعني r = m».
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listBinarySort(
    ms: *mut MergeState,
    ss: *const SortSlice,
    n: i64,
    ok_in: i64,
) -> c_int {
    ensure_merge_layout();
    let a_ = (*ss).keys;
    let v_ = (*ss).values;
    let has_values = !v_.is_null();
    let mut pivot: P;
    let mut m_: i64;
    let mut ok = ok_in;
    if ok == 0 {
        ok += 1;
    }
    while ok < n {
        let mut l_: i64 = 0;
        let mut r_: i64 = ok;
        pivot = *a_.add(ok as usize);
        loop {
            m_ = (l_ + r_) >> 1;
            let k_ = match (*ms).key_compare {
                Some(f) => f(pivot, *a_.add(m_ as usize), ms),
                None => return -1,
            };
            if k_ < 0 {
                return -1;
            }
            if k_ != 0 {
                r_ = m_;
            } else {
                l_ = m_ + 1;
            }
            if l_ >= r_ {
                break;
            }
        }
        m_ = ok;
        while m_ > l_ {
            *a_.add(m_ as usize) = *a_.add((m_ - 1) as usize);
            m_ -= 1;
        }
        *a_.add(l_ as usize) = pivot;
        if has_values {
            pivot = *v_.add(ok as usize);
            m_ = ok;
            while m_ > l_ {
                *v_.add(m_ as usize) = *v_.add((m_ - 1) as usize);
                m_ -= 1;
            }
            *v_.add(l_ as usize) = pivot;
        }
        ok += 1;
    }
    0
}

/// `sortSlice_advance`: تحريك المقطع `n` عنصرًا.
unsafe fn slice_advance(s: *mut SortSlice, n: i64) {
    (*s).keys = (*s).keys.offset(n as isize);
    if !(*s).values.is_null() {
        (*s).values = (*s).values.offset(n as isize);
    }
}

/// `reverse_slice`: عكس `[lo, hi)` في المصفوفة.
unsafe fn reverse_ptr_slice(lo: *mut P, hi: *mut P) {
    let mut a = lo;
    let mut b = hi.offset(-1);
    while a < b {
        core::mem::swap(&mut *a, &mut *b);
        a = a.offset(1);
        b = b.offset(-1);
    }
}

/// `sortSlice_reverse`: عكس المقطع (المفاتيح، والقيم إن وُجدت).
unsafe fn slice_reverse(s: *mut SortSlice, n: i64) {
    reverse_ptr_slice((*s).keys, (*s).keys.offset(n as isize));
    if !(*s).values.is_null() {
        reverse_ptr_slice((*s).values, (*s).values.offset(n as isize));
    }
}

/// `count_run(ms, slo, nremaining)` — طول المقطع المرتّب، مع عكس الهابط.
///
/// ترجمة حرفية لماكروهات ++C: `IFLT(x, y)` تعني «قارن؛ سالب = فشل، وغير
/// الصفري صحيح»، و`REVERSE_LAST_NEQ` تعكس ذيل المتساويات قبل الخروج.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listCountRun(
    ms: *mut MergeState,
    slo: *mut SortSlice,
    nremaining: i64,
) -> i64 {
    ensure_merge_layout();
    let lo_ = (*slo).keys;
    let mut n_: i64 = 1;
    let mut neq_: i64;

    macro_rules! islt {
        ($a:expr, $b:expr) => {{
            let k_ = match (*ms).key_compare {
                Some(f) => f($a, $b, ms),
                None => return -1,
            };
            if k_ < 0 {
                return -1;
            }
            k_
        }};
    }

    while n_ < nremaining {
        if islt!(*lo_.offset(n_ as isize), *lo_.offset((n_ - 1) as isize)) != 0 {
            break;
        }
        n_ += 1;
    }
    if n_ == nremaining {
        return n_;
    }
    if n_ > 1 {
        if islt!(*lo_.offset(0), *lo_.offset((n_ - 1) as isize)) != 0 {
            return n_;
        }
        slice_reverse(slo, n_);
    }
    n_ += 1;

    neq_ = 0;
    while n_ < nremaining {
        if islt!(*lo_.offset(n_ as isize), *lo_.offset((n_ - 1) as isize)) != 0 {
            if neq_ != 0 {
                let mut slice = *slo;
                neq_ += 1;
                slice_advance(&mut slice, n_ - neq_);
                slice_reverse(&mut slice, neq_);
                neq_ = 0;
            }
        } else if islt!(*lo_.offset((n_ - 1) as isize), *lo_.offset(n_ as isize)) != 0 {
            break;
        } else {
            neq_ += 1;
        }
        n_ += 1;
    }
    if neq_ != 0 {
        let mut slice = *slo;
        neq_ += 1;
        slice_advance(&mut slice, n_ - neq_);
        slice_reverse(&mut slice, neq_);
    }
    slice_reverse(slo, n_);
    while n_ < nremaining {
        if islt!(*lo_.offset(n_ as isize), *lo_.offset((n_ - 1) as isize)) != 0 {
            break;
        }
        n_ += 1;
    }
    n_
}

/// مقارنة مفتاحين كما في `ISLT`: سالب = فشل، وغير الصفري = صحيح.
#[inline]
unsafe fn key_islt(ms: *mut MergeState, x: P, y: P) -> c_int {
    match (*ms).key_compare {
        Some(f) => f(x, y, ms),
        None => -1,
    }
}

/// `gallop_left(ms, key, a, n, hint)` — موضع الإدراج على يسار المتساويات.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listGallopLeft(
    ms: *mut MergeState,
    key: P,
    a_in: *mut P,
    n: i64,
    hint: i64,
) -> i64 {
    ensure_merge_layout();
    let mut a = a_in.offset(hint as isize);
    let mut last_of_s: i64 = 0;
    let mut ofs_: i64 = 1;

    let k = key_islt(ms, *a, key);
    if k < 0 {
        return -1;
    }
    if k != 0 {
        let maxofs = n - hint;
        while ofs_ < maxofs {
            let k2 = key_islt(ms, *a.offset(ofs_ as isize), key);
            if k2 < 0 {
                return -1;
            }
            if k2 != 0 {
                last_of_s = ofs_;
                ofs_ = (ofs_ << 1) + 1;
            } else {
                break;
            }
        }
        if ofs_ > maxofs {
            ofs_ = maxofs;
        }
        last_of_s += hint;
        ofs_ += hint;
    } else {
        let maxofs = hint + 1;
        while ofs_ < maxofs {
            let k2 = key_islt(ms, *a.offset(-ofs_ as isize), key);
            if k2 < 0 {
                return -1;
            }
            if k2 != 0 {
                break;
            }
            last_of_s = ofs_;
            ofs_ = (ofs_ << 1) + 1;
        }
        if ofs_ > maxofs {
            ofs_ = maxofs;
        }
        let kk = last_of_s;
        last_of_s = hint - ofs_;
        ofs_ = hint - kk;
    }
    a = a.offset(-hint as isize);
    last_of_s += 1;
    while last_of_s < ofs_ {
        let m = last_of_s + ((ofs_ - last_of_s) >> 1);
        let k2 = key_islt(ms, *a.offset(m as isize), key);
        if k2 < 0 {
            return -1;
        }
        if k2 != 0 {
            last_of_s = m + 1;
        } else {
            ofs_ = m;
        }
    }
    ofs_
}

/// `gallop_right(ms, key, a, n, hint)` — موضع الإدراج على يمين المتساويات.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listGallopRight(
    ms: *mut MergeState,
    key: P,
    a_in: *mut P,
    n: i64,
    hint: i64,
) -> i64 {
    ensure_merge_layout();
    let mut a = a_in.offset(hint as isize);
    let mut last_of_s: i64 = 0;
    let mut ofs_: i64 = 1;

    let k = key_islt(ms, key, *a);
    if k < 0 {
        return -1;
    }
    if k != 0 {
        let maxofs = hint + 1;
        while ofs_ < maxofs {
            let k2 = key_islt(ms, key, *a.offset(-ofs_ as isize));
            if k2 < 0 {
                return -1;
            }
            if k2 != 0 {
                last_of_s = ofs_;
                ofs_ = (ofs_ << 1) + 1;
            } else {
                break;
            }
        }
        if ofs_ > maxofs {
            ofs_ = maxofs;
        }
        let kk = last_of_s;
        last_of_s = hint - ofs_;
        ofs_ = hint - kk;
    } else {
        let max_of_s = n - hint;
        while ofs_ < max_of_s {
            let k2 = key_islt(ms, key, *a.offset(ofs_ as isize));
            if k2 < 0 {
                return -1;
            }
            if k2 != 0 {
                break;
            }
            last_of_s = ofs_;
            ofs_ = (ofs_ << 1) + 1;
        }
        if ofs_ > max_of_s {
            ofs_ = max_of_s;
        }
        last_of_s += hint;
        ofs_ += hint;
    }
    a = a.offset(-hint as isize);
    last_of_s += 1;
    while last_of_s < ofs_ {
        let m = last_of_s + ((ofs_ - last_of_s) >> 1);
        let k2 = key_islt(ms, key, *a.offset(m as isize));
        if k2 < 0 {
            return -1;
        }
        if k2 != 0 {
            ofs_ = m;
        } else {
            last_of_s = m + 1;
        }
    }
    ofs_
}

// --- مقاطع الدمج: نسخ وتحريك ------------------------------------------------

unsafe fn slice_copy(d1: *mut SortSlice, i1: i64, s2: *mut SortSlice, j2: i64) {
    *(*d1).keys.offset(i1 as isize) = *(*s2).keys.offset(j2 as isize);
    if !(*d1).values.is_null() {
        *(*d1).values.offset(i1 as isize) = *(*s2).values.offset(j2 as isize);
    }
}

unsafe fn slice_copy_incr(dst: *mut SortSlice, src: *mut SortSlice) {
    *(*dst).keys = *(*src).keys;
    (*dst).keys = (*dst).keys.offset(1);
    (*src).keys = (*src).keys.offset(1);
    if !(*dst).values.is_null() {
        *(*dst).values = *(*src).values;
        (*dst).values = (*dst).values.offset(1);
        (*src).values = (*src).values.offset(1);
    }
}

unsafe fn slice_memcpy(d1: *mut SortSlice, i1: i64, s2: *mut SortSlice, j2: i64, n: i64) {
    core::ptr::copy_nonoverlapping(
        (*s2).keys.offset(j2 as isize),
        (*d1).keys.offset(i1 as isize),
        n as usize,
    );
    if !(*d1).values.is_null() {
        core::ptr::copy_nonoverlapping(
            (*s2).values.offset(j2 as isize),
            (*d1).values.offset(i1 as isize),
            n as usize,
        );
    }
}

unsafe fn slice_memmove(d1: *mut SortSlice, i1: i64, s2: *mut SortSlice, j2: i64, n: i64) {
    core::ptr::copy(
        (*s2).keys.offset(j2 as isize),
        (*d1).keys.offset(i1 as isize),
        n as usize,
    );
    if !(*d1).values.is_null() {
        core::ptr::copy(
            (*s2).values.offset(j2 as isize),
            (*d1).values.offset(i1 as isize),
            n as usize,
        );
    }
}

extern "C" {
    fn alifRustC_listMergeGetMem(ms: P, need: i64) -> c_int;
}

/// `merge_lo(ms, ssa, na, ssb, nb)` — دمج مقطعين حيث `ssa` هو الأصغر.
///
/// ترجمة حرفية مع `goto` الثلاثة (Succeed/CopyB/Fail) كحالة صريحة، لأن رست
/// لا يقفز بين التسميات.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listMergeLo(
    ms: *mut MergeState,
    ssa_in: *const SortSlice,
    na_in: i64,
    ssb_in: *const SortSlice,
    nb_in: i64,
) -> i64 {
    ensure_merge_layout();
    let mut na = na_in;
    let mut nb = nb_in;
    let mut dest: SortSlice = *ssa_in;
    let mut ssb: SortSlice = *ssb_in;

    if na > (*ms).alloced && alifRustC_listMergeGetMem(ms as P, na) < 0 {
        return -1;
    }
    let mut ssa_src: SortSlice = *ssa_in;
    slice_memcpy(&mut (*ms).a_, 0, &mut ssa_src, 0, na);
    let mut ssa: SortSlice = (*ms).a_;

    slice_copy_incr(&mut dest, &mut ssb);
    nb -= 1;

    let mut result: i64 = -1;
    let mut flow: i32 = 0; // 0 جارٍ، 1 نجاح، 2 نسخ الباقي من B، -1 فشل

    'flow: {
        if nb == 0 {
            flow = 1;
            break 'flow;
        }
        if na == 1 {
            flow = 2;
            break 'flow;
        }
        let mut min_gallop = (*ms).min_gallop;
        'outer: loop {
            let mut a_count: i64 = 0;
            let mut b_count: i64 = 0;
            loop {
                let k = key_islt(ms, *ssb.keys, *ssa.keys);
                if k < 0 {
                    flow = -1;
                    break 'outer;
                }
                if k != 0 {
                    slice_copy_incr(&mut dest, &mut ssb);
                    b_count += 1;
                    a_count = 0;
                    nb -= 1;
                    if nb == 0 {
                        flow = 1;
                        break 'outer;
                    }
                    if b_count >= min_gallop {
                        break;
                    }
                } else {
                    slice_copy_incr(&mut dest, &mut ssa);
                    a_count += 1;
                    b_count = 0;
                    na -= 1;
                    if na == 1 {
                        flow = 2;
                        break 'outer;
                    }
                    if a_count >= min_gallop {
                        break;
                    }
                }
            }

            min_gallop += 1;
            loop {
                if min_gallop > 1 {
                    min_gallop -= 1;
                }
                (*ms).min_gallop = min_gallop;
                let k = alifRustRun_listGallopRight(ms, *ssb.keys, ssa.keys, na, 0);
                a_count = k;
                if k < 0 {
                    flow = -1;
                    break 'outer;
                }
                if k != 0 {
                    slice_memcpy(&mut dest, 0, &mut ssa, 0, k);
                    slice_advance(&mut dest, k);
                    slice_advance(&mut ssa, k);
                    na -= k;
                    if na == 1 {
                        flow = 2;
                        break 'outer;
                    }
                    if na == 0 {
                        flow = 1;
                        break 'outer;
                    }
                }
                slice_copy_incr(&mut dest, &mut ssb);
                nb -= 1;
                if nb == 0 {
                    flow = 1;
                    break 'outer;
                }
                let k2 = alifRustRun_listGallopLeft(ms, *ssa.keys, ssb.keys, nb, 0);
                b_count = k2;
                if k2 < 0 {
                    flow = -1;
                    break 'outer;
                }
                if k2 != 0 {
                    slice_memmove(&mut dest, 0, &mut ssb, 0, k2);
                    slice_advance(&mut dest, k2);
                    slice_advance(&mut ssb, k2);
                    nb -= k2;
                    if nb == 0 {
                        flow = 1;
                        break 'outer;
                    }
                }
                slice_copy_incr(&mut dest, &mut ssa);
                na -= 1;
                if na == 1 {
                    flow = 2;
                    break 'outer;
                }
                if a_count < MIN_GALLOP && b_count < MIN_GALLOP {
                    break;
                }
            }
            min_gallop += 1;
            (*ms).min_gallop = min_gallop;
        }
    }

    if flow == 2 {
        slice_memmove(&mut dest, 0, &mut ssb, 0, nb);
        slice_copy(&mut dest, nb, &mut ssa, 0);
        return 0;
    }
    if flow == 1 {
        result = 0;
    }
    if na != 0 {
        slice_memcpy(&mut dest, 0, &mut ssa, 0, na);
    }
    result
}

unsafe fn slice_copy_decr(dst: *mut SortSlice, src: *mut SortSlice) {
    *(*dst).keys = *(*src).keys;
    (*dst).keys = (*dst).keys.offset(-1);
    (*src).keys = (*src).keys.offset(-1);
    if !(*dst).values.is_null() {
        *(*dst).values = *(*src).values;
        (*dst).values = (*dst).values.offset(-1);
        (*src).values = (*src).values.offset(-1);
    }
}

/// `merge_hi(ms, ssa, na, ssb, nb)` — دمج مقطعين من الخلف.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listMergeHi(
    ms: *mut MergeState,
    ssa_in: *const SortSlice,
    na_in: i64,
    ssb_in: *const SortSlice,
    nb_in: i64,
) -> i64 {
    ensure_merge_layout();
    let mut na = na_in;
    let mut nb = nb_in;
    let mut ssa: SortSlice = *ssa_in;
    let mut ssb: SortSlice = *ssb_in;

    if nb > (*ms).alloced && alifRustC_listMergeGetMem(ms as P, nb) < 0 {
        return -1;
    }
    let mut dest: SortSlice = *ssb_in;
    slice_advance(&mut dest, nb - 1);
    let mut ssb_src: SortSlice = *ssb_in;
    slice_memcpy(&mut (*ms).a_, 0, &mut ssb_src, 0, nb);
    let basea: SortSlice = *ssa_in;
    let baseb: SortSlice = (*ms).a_;
    ssb.keys = (*ms).a_.keys.add((nb - 1) as usize);
    if !ssb.values.is_null() {
        ssb.values = (*ms).a_.values.add((nb - 1) as usize);
    }
    slice_advance(&mut ssa, na - 1);

    slice_copy_decr(&mut dest, &mut ssa);
    na -= 1;

    let mut result: i64 = -1;
    let mut flow: i32 = 0; // 0 جارٍ، 1 نجاح، 2 نسخ الباقي من A، -1 فشل

    'flow: {
        if na == 0 {
            flow = 1;
            break 'flow;
        }
        if nb == 1 {
            flow = 2;
            break 'flow;
        }
        let mut min_gallop = (*ms).min_gallop;
        'outer: loop {
            let mut a_count: i64 = 0;
            let mut b_count: i64 = 0;
            loop {
                let k = key_islt(ms, *ssb.keys, *ssa.keys);
                if k < 0 {
                    flow = -1;
                    break 'outer;
                }
                if k != 0 {
                    slice_copy_decr(&mut dest, &mut ssa);
                    a_count += 1;
                    b_count = 0;
                    na -= 1;
                    if na == 0 {
                        flow = 1;
                        break 'outer;
                    }
                    if a_count >= min_gallop {
                        break;
                    }
                } else {
                    slice_copy_decr(&mut dest, &mut ssb);
                    b_count += 1;
                    a_count = 0;
                    nb -= 1;
                    if nb == 1 {
                        flow = 2;
                        break 'outer;
                    }
                    if b_count >= min_gallop {
                        break;
                    }
                }
            }

            min_gallop += 1;
            loop {
                if min_gallop > 1 {
                    min_gallop -= 1;
                }
                (*ms).min_gallop = min_gallop;
                let k0 = alifRustRun_listGallopRight(ms, *ssb.keys, basea.keys, na, na - 1);
                if k0 < 0 {
                    flow = -1;
                    break 'outer;
                }
                let k = na - k0;
                a_count = k;
                if k != 0 {
                    slice_advance(&mut dest, -k);
                    slice_advance(&mut ssa, -k);
                    slice_memmove(&mut dest, 1, &mut ssa, 1, k);
                    na -= k;
                    if na == 0 {
                        flow = 1;
                        break 'outer;
                    }
                }
                slice_copy_decr(&mut dest, &mut ssb);
                nb -= 1;
                if nb == 1 {
                    flow = 2;
                    break 'outer;
                }

                let k0b = alifRustRun_listGallopLeft(ms, *ssa.keys, baseb.keys, nb, nb - 1);
                if k0b < 0 {
                    flow = -1;
                    break 'outer;
                }
                let k2 = nb - k0b;
                b_count = k2;
                if k2 != 0 {
                    slice_advance(&mut dest, -k2);
                    slice_advance(&mut ssb, -k2);
                    slice_memcpy(&mut dest, 1, &mut ssb, 1, k2);
                    nb -= k2;
                    if nb == 1 {
                        flow = 2;
                        break 'outer;
                    }
                    if nb == 0 {
                        flow = 1;
                        break 'outer;
                    }
                }
                slice_copy_decr(&mut dest, &mut ssa);
                na -= 1;
                if na == 0 {
                    flow = 1;
                    break 'outer;
                }
                if a_count < MIN_GALLOP && b_count < MIN_GALLOP {
                    break;
                }
            }
            min_gallop += 1;
            (*ms).min_gallop = min_gallop;
        }
    }

    if flow == 2 {
        slice_memmove(&mut dest, 1 - na, &mut ssa, 1 - na, na);
        slice_advance(&mut dest, -na);
        slice_advance(&mut ssa, -na);
        slice_copy(&mut dest, 0, &mut ssb, 0);
        return 0;
    }
    if flow == 1 {
        result = 0;
    }
    if nb != 0 {
        let mut baseb_mut = baseb;
        slice_memcpy(&mut dest, -(nb - 1), &mut baseb_mut, 0, nb);
    }
    result
}

/// `merge_at(ms, i)` — يدمج المقطعين `i` و`i+1` بعد تقليم ما لا يلزم منهما.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listMergeAt(ms: *mut MergeState, i_in: i64) -> i64 {
    ensure_merge_layout();
    let i = i_in as usize;
    let mut ssa = (*ms).pending[i].base;
    let mut na = (*ms).pending[i].len_;
    let mut ssb = (*ms).pending[i + 1].base;
    let mut nb = (*ms).pending[i + 1].len_;

    (*ms).pending[i].len_ = na + nb;
    if i_in == (*ms).n_ as i64 - 3 {
        (*ms).pending[i + 1] = (*ms).pending[i + 2];
    }
    (*ms).n_ -= 1;

    let k = alifRustRun_listGallopRight(ms, *ssb.keys, ssa.keys, na, 0);
    if k < 0 {
        return -1;
    }
    slice_advance(&mut ssa, k);
    na -= k;
    if na == 0 {
        return 0;
    }

    let nb2 = alifRustRun_listGallopLeft(
        ms,
        *ssa.keys.add((na - 1) as usize),
        ssb.keys,
        nb,
        nb - 1,
    );
    if nb2 <= 0 {
        return nb2;
    }
    nb = nb2;

    if na <= nb {
        alifRustRun_listMergeLo(
            ms,
            &ssa as *const SortSlice as *const SortSlice,
            na,
            &ssb as *const SortSlice as *const SortSlice,
            nb,
        )
    } else {
        alifRustRun_listMergeHi(
            ms,
            &ssa as *const SortSlice as *const SortSlice,
            na,
            &ssb as *const SortSlice as *const SortSlice,
            nb,
        )
    }
}

/// `powerLoop` — رتبة الدمج لنقطتين في مخطّط القوى (powersort).
unsafe fn power_loop(s1: i64, n1: i64, n2: i64, n: i64) -> c_int {
    let mut result: c_int = 0;
    let mut a = 2 * s1 + n1;
    let mut b = a + n1 + n2;
    loop {
        result += 1;
        if a >= n {
            a -= n;
            b -= n;
        } else if b >= n {
            break;
        }
        a <<= 1;
        b <<= 1;
    }
    result
}

/// `found_newRun(ms, n2)` — يحسب رتبة المقطع الجديد ويُدمج ما يجب قبل دفعه.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listFoundNewRun(ms: *mut MergeState, n2: i64) -> c_int {
    ensure_merge_layout();
    if (*ms).n_ != 0 {
        let idx = ((*ms).n_ - 1) as usize;
        let s1 = (*ms).pending[idx]
            .base
            .keys
            .offset_from((*ms).base_keys) as i64;
        let n1 = (*ms).pending[idx].len_;
        let power = power_loop(s1, n1, n2, (*ms).list_len);
        while (*ms).n_ > 1
            && (*ms).pending[((*ms).n_ - 2) as usize].power > power
        {
            if alifRustRun_listMergeAt(ms, (*ms).n_ as i64 - 2) < 0 {
                return -1;
            }
        }
        (*ms).pending[((*ms).n_ - 1) as usize].power = power;
    }
    0
}

/// `merge_forceCollapse(ms)` — يدمج ما تبقّى من مقاطع حتى يبقى واحد.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listMergeForceCollapse(ms: *mut MergeState) -> c_int {
    ensure_merge_layout();
    while (*ms).n_ > 1 {
        let mut n = (*ms).n_ - 2;
        if n > 0
            && (*ms).pending[(n - 1) as usize].len_ < (*ms).pending[(n + 1) as usize].len_
        {
            n -= 1;
        }
        if alifRustRun_listMergeAt(ms, n as i64) < 0 {
            return -1;
        }
    }
    0
}

// --- `list_sortImpl`: حلقة الفرز كلها ----------------------------------------

extern "C" {
    fn alifRustC_lsCmpLatin() -> P;
    fn alifRustC_lsCmpLong() -> P;
    fn alifRustC_lsCmpFloat() -> P;
    fn alifRustC_lsCmpObjectUnsafe() -> P;
    fn alifRustC_lsCmpObjectSafe() -> P;
    fn alifRustC_lsCmpTupleUnsafe() -> P;
    fn alifRustC_lsTypeOf(o: P) -> P;
    fn alifRustC_lsTypeIs(o: P, t: P) -> c_int;
    fn alifRustC_lsTypeKind(t: P) -> c_int;
    fn alifRustC_lsTupleLen(o: P) -> i64;
    fn alifRustC_lsTupleItem(o: P, i: i64) -> P;
    fn alifRustC_lsLongCompact(o: P) -> c_int;
    fn alifRustC_lsUStrKind(o: P) -> c_int;
    fn alifRustC_lsTypeRichCompare(t: P) -> P;
}

type KeyCmp = unsafe extern "C" fn(P, P, *mut MergeState) -> c_int;
type RichCmp = unsafe extern "C" fn(P, P, c_int) -> P;

#[inline]
unsafe fn cmp_from(p: P) -> Option<KeyCmp> {
    if p.is_null() {
        None
    } else {
        Some(core::mem::transmute::<P, KeyCmp>(p))
    }
}

/// `merge_computeMinRun`.
fn merge_compute_minrun(mut n: i64) -> i64 {
    let mut r: i64 = 0;
    while n >= 64 {
        r |= n & 1;
        n >>= 1;
    }
    n + r
}

/// `list_sortImpl` — الحلقة كاملة: اختيار المقارن، ثم بناء المقاطع ودمجها.
/// ذاكرة كائن القائمة تبقى في ++C؛ هنا المقاطع و`MergeState` فقط.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_listSortRuns(
    ms: *mut MergeState,
    keys: *mut P,
    values: *mut P,
    size: i64,
    reverse: c_int,
    keyed: c_int,
) -> c_int {
    ensure_merge_layout();
    let mut lo = SortSlice { keys, values };

    if size > 1 {
        let first_key = if alifRustC_lsTypeKind(alifRustC_lsTypeOf(*keys)) == 0
            && alifRustC_lsTupleLen(*keys) > 0
        {
            alifRustC_lsTupleItem(*keys, 0)
        } else {
            *keys
        };
        let mut keys_are_in_tuples: bool = alifRustC_lsTypeKind(alifRustC_lsTypeOf(*keys)) == 0
            && alifRustC_lsTupleLen(*keys) > 0;
        let key_type = alifRustC_lsTypeOf(first_key);
        let key_kind = alifRustC_lsTypeKind(key_type);

        let mut keys_are_all_same_type: c_int = 1;
        let mut strings_are_latin: c_int = 1;
        let mut ints_are_bounded: c_int = 1;

        let mut i: i64 = 0;
        while i < size {
            if keys_are_in_tuples
                && !(alifRustC_lsTypeKind(alifRustC_lsTypeOf(*keys.offset(i as isize))) == 0
                    && alifRustC_lsTupleLen(*keys.offset(i as isize)) != 0)
            {
                keys_are_in_tuples = false;
                keys_are_all_same_type = 0;
                break;
            }
            let key = if keys_are_in_tuples {
                alifRustC_lsTupleItem(*keys.offset(i as isize), 0)
            } else {
                *keys.offset(i as isize)
            };
            if alifRustC_lsTypeIs(key, key_type) == 0 {
                keys_are_all_same_type = 0;
                if !keys_are_in_tuples {
                    break;
                }
            }
            if keys_are_all_same_type != 0 {
                if key_kind == 1 && ints_are_bounded != 0 && alifRustC_lsLongCompact(key) == 0 {
                    ints_are_bounded = 0;
                } else if key_kind == 3
                    && strings_are_latin != 0
                    && alifRustC_lsUStrKind(key) != 1
                {
                    strings_are_latin = 0;
                }
            }
            i += 1;
        }

        if keys_are_all_same_type != 0 {
            if key_kind == 3 && strings_are_latin != 0 {
                (*ms).key_compare = cmp_from(alifRustC_lsCmpLatin());
            } else if key_kind == 1 && ints_are_bounded != 0 {
                (*ms).key_compare = cmp_from(alifRustC_lsCmpLong());
            } else if key_kind == 2 {
                (*ms).key_compare = cmp_from(alifRustC_lsCmpFloat());
            } else {
                let rc = alifRustC_lsTypeRichCompare(key_type);
                if !rc.is_null() {
                    (*ms).key_richcompare =
                        Some(core::mem::transmute::<P, RichCmp>(rc));
                    (*ms).key_compare = cmp_from(alifRustC_lsCmpObjectUnsafe());
                } else {
                    (*ms).key_compare = cmp_from(alifRustC_lsCmpObjectSafe());
                }
            }
        } else {
            (*ms).key_compare = cmp_from(alifRustC_lsCmpObjectSafe());
        }

        if keys_are_in_tuples {
            if key_kind == 0 {
                (*ms).tuple_elem_compare = cmp_from(alifRustC_lsCmpObjectSafe());
            } else {
                (*ms).tuple_elem_compare = (*ms).key_compare;
            }
            (*ms).key_compare = cmp_from(alifRustC_lsCmpTupleUnsafe());
        }
    }

    alifRustRun_listMergeInit(ms, size, keyed, &lo as *const SortSlice);

    let mut nremaining = size;
    if nremaining < 2 {
        return 0;
    }
    if reverse != 0 {
        // ++C يعكس مصفوفة المفاتيح (عند وجود دالة مفتاح) ثم العناصر. هنا
        // `keys` هو أحدهما: مصفوفة المفاتيح، أو العناصر نفسها عند غياب المفتاح.
        reverse_ptr_slice(keys, keys.add(size as usize));
        if !values.is_null() {
            reverse_ptr_slice(values, values.add(size as usize));
        }
    }

    let minrun = merge_compute_minrun(nremaining);
    loop {
        let mut n = alifRustRun_listCountRun(ms, &mut lo as *mut SortSlice, nremaining);
        if n < 0 {
            return -1;
        }
        if n < minrun {
            let force = if nremaining <= minrun { nremaining } else { minrun };
            if alifRustRun_listBinarySort(ms, &lo as *const SortSlice, force, n) < 0 {
                return -1;
            }
            n = force;
        }
        if alifRustRun_listFoundNewRun(ms, n) < 0 {
            return -1;
        }
        let idx = (*ms).n_ as usize;
        (*ms).pending[idx].base = lo;
        (*ms).pending[idx].len_ = n;
        (*ms).n_ += 1;
        slice_advance(&mut lo, n);
        nremaining -= n;
        if nremaining == 0 {
            break;
        }
    }
    if alifRustRun_listMergeForceCollapse(ms) < 0 {
        return -1;
    }
    0
}
