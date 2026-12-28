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
