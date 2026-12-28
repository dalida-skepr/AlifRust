//! `AlifEvalGIL`: تهيئة الـGIL وإنهاؤه — الجزء الأول.
//!
//! القرار والتسلسل في رست، والعمليات على `AlifInterpreter` و`AlifThread` وبُنى
//! المزامنة تعبر حواشي صغيرة، فلا تُنسخ تخطيطات تلك الأصناف إلى رست.

use std::ffi::{c_char, c_int, c_void};

pub type P = *mut c_void;

extern "C" {
    fn alifRustC_gilCreate(gil: P);
    fn alifRustC_gilDestroy(gil: P);
    fn alifRustC_gilLoadLocked(gil: P) -> c_int;
    fn alifRustC_interpSetGil(interp: P, gil: P, own: c_int);
    fn alifRustC_interpOwnGil(interp: P) -> c_int;
    fn alifRustC_interpGil(interp: P) -> P;
    fn alifRustC_interpGilAddr(interp: P) -> P;
    fn alifRustC_interpMain() -> P;
    fn alifRustC_threadInterp(thread: P) -> P;
    fn alifRustC_threadAttach(thread: P);
    fn alifRustC_gilCheck(interp: P, phase: c_int) -> c_int;
    fn alifRustC_gilViolation(what: *const c_char);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustGIL_created(gil: P) -> c_int {
    if gil.is_null() {
        return 0;
    }
    (alifRustC_gilLoadLocked(gil) >= 0) as c_int
}

#[no_mangle]
pub unsafe extern "C" fn alifRustGIL_initShared(interp: P, gil: P) {
    alifRustC_interpSetGil(interp, gil, 0);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustGIL_initOwn(interp: P, gil: P) {
    alifRustC_gilCreate(gil);
    alifRustC_interpSetGil(interp, gil, 1);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustGIL_init(thread: P, own_gil: c_int) {
    if own_gil == 0 {
        let main_interp = alifRustC_interpMain();
        let gil = alifRustC_interpGil(main_interp);
        alifRustGIL_initShared(alifRustC_threadInterp(thread), gil);
    } else {
        let interp = alifRustC_threadInterp(thread);
        alifRustGIL_initOwn(interp, alifRustC_interpGilAddr(interp));
    }
    alifRustC_threadAttach(thread);
    check(alifRustC_threadInterp(thread), 0);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustGIL_fini(interp: P) {
    let gil = alifRustC_interpGil(interp);
    if gil.is_null() {
        return;
    }
    if alifRustC_interpOwnGil(interp) == 0 {
        alifRustC_interpSetGil(interp, std::ptr::null_mut(), 0);
        return;
    }
    if alifRustGIL_created(gil) == 0 {
        return;
    }
    alifRustC_gilDestroy(gil);
    alifRustC_interpSetGil(interp, std::ptr::null_mut(), 0);
    check(interp, 1);
}

/// فحص الثوابت بعد كل تهيئة أو إنهاء: خرق واحد يُسقط التشغيل باسمه.
unsafe fn check(interp: P, phase: c_int) {
    if alifRustC_gilCheck(interp, phase) == 0 {
        let msg: &[u8] = if phase == 0 {
            b"GIL INVARIANT: after init: gil_/ownGIL/locked/lastHolder inconsistent\0"
        } else {
            b"GIL INVARIANT: after fini: gil_ not cleared\0"
        };
        alifRustC_gilViolation(msg.as_ptr() as *const c_char);
    }
}
