//! `GetPath`: تعبئة قاموس التكوين.
//!
//! الشريحة الأولى: `wchar_toDict` و`decode_toDict` و`int_toDict` — الدوالّ التي
//! تكتب قيم `التكوين` التي يقرأها سكربت «تحديد_المسارات» المجمَّد في كل بدء.
//! القاعدة نفسها: رست تحمل القرار، وعمليات الكائنات تبقى في ++C عبر حواشٍ.

use std::ffi::{c_char, c_int, c_void};

pub type P = *mut c_void;

extern "C" {
    fn alifRustC_gpUStrFromWideChar(s: *const i32, len: i64) -> P;
    fn alifRustC_gpDecodeLocale(s: *const c_char, lenOut: *mut u64) -> *mut i32;
    fn alifRustC_gpDataFree(p: *mut c_void);
    fn alifRustC_gpNoneRef() -> P;
    fn alifRustC_gpDecRef(obj: P);
    fn alifRustC_gpDictSetItemString(dict: P, key: *const c_char, value: P) -> c_int;
    fn alifRustC_gpLongFromLong(v: i64) -> P;
}

/// `wchar_toDict`: نصّ عريض ← كائن نص، أو `عدم` إن كان المؤشر فارغًا أو نصًّا فارغًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustGetPath_wcharToDict(
    dict: P,
    key: *const c_char,
    s: *const i32,
) -> c_int {
    let u = if !s.is_null() && *s != 0 {
        let u = alifRustC_gpUStrFromWideChar(s, -1);
        if u.is_null() {
            return 0;
        }
        u
    } else {
        alifRustC_gpNoneRef()
    };
    let r = (alifRustC_gpDictSetItemString(dict, key, u) == 0) as c_int;
    alifRustC_gpDecRef(u);
    r
}

/// `decode_toDict`: نصّ بالترميز المحلي ← كائن نص، أو `عدم`.
#[no_mangle]
pub unsafe extern "C" fn alifRustGetPath_decodeToDict(
    dict: P,
    key: *const c_char,
    s: *const c_char,
) -> c_int {
    let u = if !s.is_null() && *s != 0 {
        let mut len: u64 = 0;
        let w = alifRustC_gpDecodeLocale(s, &mut len);
        let mut u = std::ptr::null_mut();
        if !w.is_null() {
            u = alifRustC_gpUStrFromWideChar(w, len as i64);
            alifRustC_gpDataFree(w as *mut c_void);
        }
        if u.is_null() {
            return 0;
        }
        u
    } else {
        alifRustC_gpNoneRef()
    };
    let r = (alifRustC_gpDictSetItemString(dict, key, u) == 0) as c_int;
    alifRustC_gpDecRef(u);
    r
}

/// `int_toDict`
#[no_mangle]
pub unsafe extern "C" fn alifRustGetPath_intToDict(
    dict: P,
    key: *const c_char,
    v: c_int,
) -> c_int {
    let o = alifRustC_gpLongFromLong(v as i64);
    if o.is_null() {
        return 0;
    }
    let r = (alifRustC_gpDictSetItemString(dict, key, o) == 0) as c_int;
    alifRustC_gpDecRef(o);
    r
}

extern "C" {
    fn alifRustC_gpGetenv(name: *const c_char) -> *const c_char;
    fn alifRustC_gpUnsetenv(name: *const c_char) -> c_int;
    fn alifRustC_gpErrClear();
}

/// `env_toDict`: يقرأ متغير بيئة ويضع قيمته في القاموس، أو `عدم`.
///
/// **السلوك المعيب منقول حرفيًا:** الاسم يُقرأ من `&key[4]` أي بتخطّي أول أربعة
/// بايتات (بادئة `ALIF`)، وهو صحيح للمفاتيح اللاتينية وخاطئ لأي مفتاح عربي، لأن
/// التخطّي بالبايتات لا بالحروف. المرجع يفعل ذلك، والنقل يكرّره ولا يصلحه.
#[no_mangle]
pub unsafe extern "C" fn alifRustGetPath_envToDict(
    dict: P,
    key: *const c_char,
    andClear: c_int,
) -> c_int {
    let name = key.add(4);
    let v = alifRustC_gpGetenv(name);
    let mut u: P = std::ptr::null_mut();

    if !v.is_null() {
        let mut len: u64 = 0;
        let w = alifRustC_gpDecodeLocale(v, &mut len);
        if !w.is_null() {
            u = alifRustC_gpUStrFromWideChar(w, len as i64);
            if u.is_null() {
                alifRustC_gpErrClear();
            }
            alifRustC_gpDataFree(w as *mut c_void);
        }
    }

    let r = if !u.is_null() {
        let r = (alifRustC_gpDictSetItemString(dict, key, u) == 0) as c_int;
        alifRustC_gpDecRef(u);
        r
    } else {
        let none = alifRustC_gpNoneRef();
        let r = (alifRustC_gpDictSetItemString(dict, key, none) == 0) as c_int;
        alifRustC_gpDecRef(none);
        r
    };

    if r != 0 && andClear != 0 {
        alifRustC_gpUnsetenv(name);
    }
    r
}

extern "C" {
    fn alifRustC_gpMethodCount() -> c_int;
    fn alifRustC_gpMethodAt(i: c_int) -> P;
    fn alifRustC_gpMethodName(m: P) -> *const c_char;
    fn alifRustC_gpFuncNew(m: P) -> P;
    fn alifRustC_gpWarnMethod(warnings: c_int) -> P;
}

/// `funcs_toDict`: كل دوالّ `GetPath` في القاموس، ثم دالّة التحذير أو الدالّة
/// الصامتة بحسب `warnings`. ترجع 1 عند النجاح و0 عند أول فشل، كما في الأصل.
#[no_mangle]
pub unsafe extern "C" fn alifRustGetPath_funcsToDict(dict: P, warnings: c_int) -> c_int {
    let n = alifRustC_gpMethodCount();
    let mut i: c_int = 0;
    while i < n {
        let m = alifRustC_gpMethodAt(i);
        if m.is_null() {
            return 0;
        }
        let f = alifRustC_gpFuncNew(m);
        if f.is_null() {
            return 0;
        }
        if alifRustC_gpDictSetItemString(dict, alifRustC_gpMethodName(m), f) < 0 {
            alifRustC_gpDecRef(f);
            return 0;
        }
        alifRustC_gpDecRef(f);
        i += 1;
    }
    let m2 = alifRustC_gpWarnMethod(if warnings != 0 { 1 } else { 0 });
    if m2.is_null() {
        return 0;
    }
    let f = alifRustC_gpFuncNew(m2);
    if f.is_null() {
        return 0;
    }
    if alifRustC_gpDictSetItemString(dict, alifRustC_gpMethodName(m2), f) < 0 {
        alifRustC_gpDecRef(f);
        return 0;
    }
    alifRustC_gpDecRef(f);
    1
}

/// `progname_toDict`: مسار التنفيذ الحقيقي من `/proc/self/exe` لا من `argv[0]`.
/// السبب: سكربت `تحديد_المسارات` يشتق `مجلد_التنفيذي` من هذا الحقل ثم يصعد منه
/// بحثًا عن `library/`؛ لو جاء `عدم` سقط إلى الـcwd، فيعمل الثنائي من جذر الشجرة
/// وحده ويفشل من أي مجلد آخر. الـcwd احتياط أخير (عبر `عدم`) لا خيار أول.
#[no_mangle]
pub unsafe extern "C" fn alifRustGetPath_prognameToDict(dict: P, key: *const c_char) -> c_int {
    if let Ok(p) = std::fs::read_link("/proc/self/exe") {
        let mut buf = p.to_string_lossy().into_owned().into_bytes();
        buf.push(0);
        if alifRustGetPath_decodeToDict(dict, key, buf.as_ptr() as *const c_char) != 0 {
            return 1;
        }
    }
    none_to_dict(dict, key)
}

/// `library_toDict`: على لينكس بلا إطار Next تُكتب `عدم` كما في الأصل.
#[no_mangle]
pub unsafe extern "C" fn alifRustGetPath_libraryToDict(dict: P, key: *const c_char) -> c_int {
    none_to_dict(dict, key)
}

/// يكتب `عدم` في القاموس تحت المفتاح، ويرجع 1 عند النجاح.
unsafe fn none_to_dict(dict: P, key: *const c_char) -> c_int {
    let none = alifRustC_gpNoneRef();
    if none.is_null() {
        return 0;
    }
    let r = (alifRustC_gpDictSetItemString(dict, key, none) == 0) as c_int;
    alifRustC_gpDecRef(none);
    r
}

/// حالة تهيئة المسارات كما تُرجعها ++C (`AlifStatus` مبسّطة للحواشي).
#[repr(C)]
pub struct GpStatus {
    pub type_: i32,
    pub err_msg: *const c_char,
    pub exitcode: i32,
}

/// ثوابت البناء التي تحقنها ++C: أسماء النظام والمسارات وأرقام الإصدار.
#[repr(C)]
pub struct GpConsts {
    pub system: *const c_char,
    pub prefix: *const c_char,
    pub exec_prefix: *const c_char,
    pub alif_path: *const c_char,
    pub vpath: *const c_char,
    pub platlibdir: *const c_char,
    pub debug_ext: *const c_char,
    pub winver: *const c_char,
    pub next_framework: i32,
    pub major: i32,
    pub minor: i32,
}

extern "C" {
    fn alifRustC_gpConsts(o: *mut GpConsts);
    fn alifRustC_gpPathConfigReadGlobal(cfg: P, out: *mut GpStatus) -> c_int;
    fn alifRustC_gpThreadGet() -> P;
    fn alifRustC_gpConfigAsDict(cfg: P) -> P;
    fn alifRustC_gpDictNew() -> P;
    fn alifRustC_gpCodeObject() -> P;
    fn alifRustC_gpCodeCheck(co: P) -> c_int;
    fn alifRustC_gpEvalCode(co: P, globals: P, locals: P) -> P;
    fn alifRustC_gpConfigFromDict(cfg: P, d: P) -> c_int;
    fn alifRustC_gpEvalGetBuiltins() -> P;
    fn alifRustC_gpGlobalModuleSearchPath() -> *const i32;
    fn alifRustC_gpPathConfigWarnings(cfg: P) -> c_int;
    fn alifRustC_gpXDecRef(o: P);
}

unsafe fn set_status(out: *mut GpStatus, msg: *const c_char) -> c_int {
    (*out).type_ = 1;
    (*out).err_msg = msg;
    (*out).exitcode = 0;
    1
}

const MSG_NO_THREAD: &[u8] = "لا يمكن إيجاد المسارات\0".as_bytes();
const MSG_FROZEN: &[u8] = "error reading frozen getpath.alif\0".as_bytes();
const MSG_INITIAL: &[u8] = "error evaluating initial values\0".as_bytes();
const MSG_EVAL: &[u8] = "error evaluating path\0".as_bytes();
const MSG_RESULTS: &[u8] = "error getting getpath results\0".as_bytes();

unsafe fn key(s: &str) -> *const c_char {
    s.as_ptr() as *const c_char
}

/// `_alifConfig_initPathConfig`: يقرأ التكوين العام، ويهيّئ قاموس المسارات،
/// ويشغّل شيفرة `GetPath` المجمّدة، ثم يقرأ نتائجها إلى `_config`.
/// يرجع 1 والحالة في `out` عند أي فشل، و0 عند النجاح.
#[no_mangle]
pub unsafe extern "C" fn alifRustGetPath_initPathConfig(
    cfg: P,
    compute: c_int,
    out: *mut GpStatus,
) -> c_int {
    if alifRustC_gpPathConfigReadGlobal(cfg, out) != 0 || compute == 0 {
        return 1;
    }
    if alifRustC_gpThreadGet().is_null() {
        return set_status(out, MSG_NO_THREAD.as_ptr() as *const c_char);
    }
    let config_dict = alifRustC_gpConfigAsDict(cfg);
    if config_dict.is_null() {
        alifRustC_gpErrClear();
        (*out).type_ = 1;
        (*out).err_msg = "فشل الحجز في الذاكرة\0".as_ptr() as *const c_char;
        (*out).exitcode = 0;
        return 1;
    }
    let dict = alifRustC_gpDictNew();
    if dict.is_null() {
        alifRustC_gpErrClear();
        alifRustC_gpDecRef(config_dict);
        (*out).type_ = 1;
        (*out).err_msg = "فشل الحجز في الذاكرة\0".as_ptr() as *const c_char;
        (*out).exitcode = 0;
        return 1;
    }
    if alifRustC_gpDictSetItemString(dict, key("التكوين\0"), config_dict) < 0 {
        alifRustC_gpErrClear();
        alifRustC_gpDecRef(config_dict);
        alifRustC_gpDecRef(dict);
        (*out).type_ = 1;
        (*out).err_msg = "فشل الحجز في الذاكرة\0".as_ptr() as *const c_char;
        (*out).exitcode = 0;
        return 1;
    }
    alifRustC_gpDecRef(config_dict);

    let co = alifRustC_gpCodeObject();
    if co.is_null() || alifRustC_gpCodeCheck(co) == 0 {
        alifRustC_gpErrClear();
        alifRustC_gpXDecRef(co);
        alifRustC_gpDecRef(dict);
        return set_status(out, MSG_FROZEN.as_ptr() as *const c_char);
    }

    let mut c = GpConsts {
        system: std::ptr::null(),
        prefix: std::ptr::null(),
        exec_prefix: std::ptr::null(),
        alif_path: std::ptr::null(),
        vpath: std::ptr::null(),
        platlibdir: std::ptr::null(),
        debug_ext: std::ptr::null(),
        winver: std::ptr::null(),
        next_framework: 0,
        major: 0,
        minor: 0,
    };
    alifRustC_gpConsts(&mut c);

    let mut ok = alifRustGetPath_decodeToDict(dict, key("النظام\0"), c.system) != 0;
    ok = ok && alifRustGetPath_intToDict(dict, key("مع_إطار_عمل_تالي\0"), c.next_framework) != 0;
    ok = ok && alifRustGetPath_decodeToDict(dict, key("_السابقة\0"), c.prefix) != 0;
    ok = ok && alifRustGetPath_decodeToDict(dict, key("_سابقة_التنفيذي\0"), c.exec_prefix) != 0;
    ok = ok && alifRustGetPath_decodeToDict(dict, key("_مسار_ألف\0"), c.alif_path) != 0;
    ok = ok && alifRustGetPath_decodeToDict(dict, key("_مسار_افتراضي\0"), c.vpath) != 0;
    ok = ok && alifRustGetPath_decodeToDict(dict, key("_مجلد_مكتبة_المنصة\0"), c.platlibdir) != 0;
    ok = ok && alifRustGetPath_decodeToDict(dict, key("ALIFDEBUGEXT\0"), c.debug_ext) != 0;
    ok = ok && alifRustGetPath_intToDict(dict, key("VERSION_MAJOR\0"), c.major) != 0;
    ok = ok && alifRustGetPath_intToDict(dict, key("VERSION_MINOR\0"), c.minor) != 0;
    ok = ok && alifRustGetPath_decodeToDict(dict, key("ALIFWINVER\0"), c.winver) != 0;
    ok = ok && alifRustGetPath_wcharToDict(dict, key("_لاحقة_التنفيذي\0"), std::ptr::null()) != 0;
    ok = ok && alifRustGetPath_envToDict(dict, key("_مسارات_البيئة\0"), 0) != 0;
    ok = ok && alifRustGetPath_envToDict(dict, key("_بيئة_ألف_الرئيسية\0"), 0) != 0;
    ok = ok && alifRustGetPath_envToDict(dict, key("_بيئة_ألف_تنفيذي\0"), 0) != 0;
    ok = ok && alifRustGetPath_envToDict(dict, key("_بيئة_اطلاق_بيئة_افتراضية\0"), 1) != 0;
    ok = ok && alifRustGetPath_prognameToDict(dict, key("تنفيذي_حقيقي\0")) != 0;
    ok = ok && alifRustGetPath_libraryToDict(dict, key("مكتبة\0")) != 0;
    ok = ok && alifRustGetPath_wcharToDict(dict, key("مجلد_التنفيذي\0"), std::ptr::null()) != 0;
    ok = ok
        && alifRustGetPath_wcharToDict(
            dict,
            key("ألف_اضبط_المسار\0"),
            alifRustC_gpGlobalModuleSearchPath(),
        ) != 0;
    ok = ok && alifRustGetPath_funcsToDict(dict, alifRustC_gpPathConfigWarnings(cfg)) != 0;
    ok = ok && alifRustGetPath_decodeToDict(dict, key("ABI_THREAD\0"), key("t\0")) != 0;
    if ok {
        let none = alifRustC_gpNoneRef();
        ok = alifRustC_gpDictSetItemString(dict, key("winreg\0"), none) >= 0;
        alifRustC_gpDecRef(none);
    }
    if ok {
        ok = alifRustC_gpDictSetItemString(dict, key("__builtins__\0"), alifRustC_gpEvalGetBuiltins()) >= 0;
    }
    if !ok {
        alifRustC_gpDecRef(co);
        alifRustC_gpDecRef(dict);
        return set_status(out, MSG_INITIAL.as_ptr() as *const c_char);
    }

    let r = alifRustC_gpEvalCode(co, dict, dict);
    alifRustC_gpDecRef(co);
    if r.is_null() {
        alifRustC_gpDecRef(dict);
        return set_status(out, MSG_EVAL.as_ptr() as *const c_char);
    }
    alifRustC_gpDecRef(r);

    if alifRustC_gpConfigFromDict(cfg, config_dict) < 0 {
        alifRustC_gpDecRef(dict);
        return set_status(out, MSG_RESULTS.as_ptr() as *const c_char);
    }
    alifRustC_gpDecRef(dict);
    (*out).type_ = 0;
    (*out).err_msg = std::ptr::null();
    (*out).exitcode = 0;
    0
}
