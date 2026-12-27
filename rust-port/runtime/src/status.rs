//! `AlifStatus`: حالة مرحلة التهيئة.
//!
//! الصنف يبقى في ++C (فيه `const char*` ومُعدِّد)، ورست تملأ حقوله بحواشٍ
//! بدل محاكاة تخطيطه. النصّان العربيان والاسم `alifStatus_error` مأخوذان
//! حرفيًا من `InitConfig.cpp` و`AlifCore_InitConfig.h`.

use std::ffi::{c_char, c_int, c_void};

pub type P = *mut c_void;

extern "C" {
    fn alifRustC_statusClear(s: P);
    fn alifRustC_statusSetType(s: P, t: c_int);
    fn alifRustC_statusSetFunc(s: P, f: *const c_char);
    fn alifRustC_statusSetErrMsg(s: P, m: *const c_char);
    fn alifRustC_statusSetExitCode(s: P, code: i32);
    fn alifRustC_statusType(s: P) -> c_int;
}

const TYPE_OK: c_int = 0;
const TYPE_ERROR: c_int = 1;
const TYPE_EXIT: c_int = 2;

/// `__func__` كما يكتبه `ALIFSTATUS_ERR` داخل `alifStatus_error`.
static FUNC_ERROR: &[u8] = b"alifStatus_error\0";
/// رسالة `alifStatus_noMemory` نفسها، لا `ALIFSTATUS_NO_MEMORY_ERRMSG`.
static NO_MEMORY_MSG: &[u8] = "لم يتمكن من الحجز في الذاكرة\0".as_bytes();

/// `alifStatus_ok`
#[no_mangle]
pub unsafe extern "C" fn alifRustStatus_ok(out: P) {
    alifRustC_statusClear(out);
    alifRustC_statusSetType(out, TYPE_OK);
}

/// `alifStatus_error`
#[no_mangle]
pub unsafe extern "C" fn alifRustStatus_error(out: P, msg: *const c_char) {
    alifRustC_statusClear(out);
    alifRustC_statusSetType(out, TYPE_ERROR);
    alifRustC_statusSetFunc(out, FUNC_ERROR.as_ptr() as *const c_char);
    alifRustC_statusSetErrMsg(out, msg);
}

/// `alifStatus_noMemory`
#[no_mangle]
pub unsafe extern "C" fn alifRustStatus_noMemory(out: P) {
    alifRustStatus_error(out, NO_MEMORY_MSG.as_ptr() as *const c_char);
}

/// `alifStatus_exit`
#[no_mangle]
pub unsafe extern "C" fn alifRustStatus_exit(out: P, code: i32) {
    alifRustC_statusClear(out);
    alifRustC_statusSetType(out, TYPE_EXIT);
    alifRustC_statusSetExitCode(out, code);
}

/// `alifStatus_exception`: صحيح إذا لم تكن الحالة `OK`.
#[no_mangle]
pub unsafe extern "C" fn alifRustStatus_exception(s: P) -> c_int {
    (alifRustC_statusType(s) != TYPE_OK) as c_int
}
