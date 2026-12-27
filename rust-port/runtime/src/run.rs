//! `AlifRun`: منطق التشغيل.
//!
//! البداية بـ`parse_exitCode` وحدها: قراءة رمز الخروج من كائن `SystemExit`.
//! كل عمليات الكائنات تبقى في ++C وتُنادى عبر حواشٍ؛ رست تحمل القرار فقط.

use std::ffi::{c_int, c_void};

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
