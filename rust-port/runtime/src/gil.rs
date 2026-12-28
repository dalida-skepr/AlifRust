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
    fn alifRustC_gilEnabled(gil: P) -> c_int;
    fn alifRustC_gilLockedGet(gil: P) -> c_int;
    fn alifRustC_gilLockedSet(gil: P, value: c_int);
    fn alifRustC_gilLastHolderGet(gil: P) -> P;
    fn alifRustC_gilLastHolderSet(gil: P, thread: P);
    fn alifRustC_gilSwitchNumber(gil: P) -> u64;
    fn alifRustC_gilSwitchNumberInc(gil: P);
    fn alifRustC_gilInterval(gil: P) -> u64;
    fn alifRustC_gilMutexLock(gil: P);
    fn alifRustC_gilMutexUnlock(gil: P);
    fn alifRustC_gilCondSignal(gil: P);
    fn alifRustC_gilCondWait(gil: P);
    fn alifRustC_gilCondTimedWait(gil: P, interval: u64) -> c_int;
    fn alifRustC_gilSwitchMutexLock(gil: P);
    fn alifRustC_gilSwitchMutexUnlock(gil: P);
    fn alifRustC_gilSwitchCondSignal(gil: P);
    fn alifRustC_gilSwitchCondWait(gil: P);
    fn alifRustC_threadHoldsGIL(thread: P) -> c_int;
    fn alifRustC_threadSetHoldsGIL(thread: P, value: c_int);
    fn alifRustC_threadMustExit(thread: P) -> c_int;
    fn alifRustC_threadHang();
    fn alifRustC_breakerIsSet(thread: P, bit: c_int) -> c_int;
    fn alifRustC_breakerSet(thread: P, bit: c_int);
    fn alifRustC_breakerUnset(thread: P, bit: c_int);
    fn alifRustC_breakerUpdate(interp: P, thread: P);
    fn alifRustC_gilDropRequestBit() -> c_int;
    fn alifRustC_errnoGet() -> c_int;
    fn alifRustC_errnoSet(value: c_int);
    fn alifRustC_writeErr(ptr: *const c_char, len: usize);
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

// --- الجزء الثاني: مسار القفل ---------------------------------------------------
//
// drop_gil وtake_gil منقولا كما هما: نفس الترتيب، ونفس القرارات، ونفس نقاط
// الإفلات المبكر. العمليات على mutex/cond تعبر حواشي، فالحِزمة لا تعتمد على libc.

/// أثر اختياري يُثبت أن المسار المنقول يُنفَّذ فعلًا: `ALIF_GIL_TRACE=1` يطبع
/// سطرًا لكل نداء على stderr. بلا المتغيّر لا يخرج شيء.
unsafe fn trace(what: &str) {
    if std::env::var_os("ALIF_GIL_TRACE").is_some() {
        let msg = format!("[gil] {}\n", what);
        alifRustC_writeErr(msg.as_ptr() as *const c_char, msg.len());
    }
}

unsafe fn drop_impl(thread: P, gil: P) {
    alifRustC_gilMutexLock(gil);
    alifRustC_gilLockedSet(gil, 0);
    if !thread.is_null() {
        alifRustC_threadSetHoldsGIL(thread, 0);
    }
    alifRustC_gilCondSignal(gil);
    alifRustC_gilMutexUnlock(gil);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustGIL_drop(interp: P, thread: P, final_release: c_int) {
    let gil = alifRustC_interpGil(interp);
    if gil.is_null() {
        return;
    }
    if !thread.is_null() && alifRustC_threadHoldsGIL(thread) == 0 {
        return;
    }
    if alifRustC_gilLockedGet(gil) == 0 {
        return;
    }
    if final_release == 0 {
        alifRustC_gilLastHolderSet(gil, thread);
    }
    trace("drop");
    drop_impl(thread, gil);
    if final_release == 0 && alifRustC_breakerIsSet(thread, alifRustC_gilDropRequestBit()) != 0 {
        alifRustC_gilSwitchMutexLock(gil);
        if alifRustC_gilLastHolderGet(gil) == thread {
            alifRustC_breakerUnset(thread, alifRustC_gilDropRequestBit());
            alifRustC_gilSwitchCondWait(gil);
        }
        alifRustC_gilSwitchMutexUnlock(gil);
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustGIL_take(thread: P) {
    let saved_errno = alifRustC_errnoGet();
    if alifRustC_threadMustExit(thread) != 0 {
        alifRustC_threadHang();
    }
    let interp = alifRustC_threadInterp(thread);
    let gil = alifRustC_interpGil(interp);
    if gil.is_null() {
        return;
    }
    if alifRustC_gilEnabled(gil) == 0 {
        return;
    }

    trace("take");
    alifRustC_gilMutexLock(gil);

    let mut drop_requested = 0;
    while alifRustC_gilLockedGet(gil) != 0 {
        let saved_switch = alifRustC_gilSwitchNumber(gil);
        let mut interval = alifRustC_gilInterval(gil);
        if interval < 1 {
            interval = 1;
        }
        let timed_out = alifRustC_gilCondTimedWait(gil, interval);
        if timed_out != 0
            && alifRustC_gilLockedGet(gil) != 0
            && alifRustC_gilSwitchNumber(gil) == saved_switch
        {
            let holder = alifRustC_gilLastHolderGet(gil);
            if alifRustC_threadMustExit(thread) != 0 {
                alifRustC_gilMutexUnlock(gil);
                if drop_requested != 0 {
                    alifRustC_breakerUnset(holder, alifRustC_gilDropRequestBit());
                }
                alifRustC_threadHang();
            }
            alifRustC_breakerSet(holder, alifRustC_gilDropRequestBit());
            drop_requested = 1;
        }
    }

    if alifRustC_gilEnabled(gil) == 0 {
        alifRustC_gilCondSignal(gil);
        alifRustC_gilMutexUnlock(gil);
        return;
    }

    alifRustC_gilSwitchMutexLock(gil);

    // صرنا نملك الـGIL
    alifRustC_gilLockedSet(gil, 1);
    if alifRustC_gilLastHolderGet(gil) != thread {
        alifRustC_gilLastHolderSet(gil, thread);
        alifRustC_gilSwitchNumberInc(gil);
    }

    alifRustC_gilSwitchCondSignal(gil);
    alifRustC_gilSwitchMutexUnlock(gil);

    if alifRustC_threadMustExit(thread) != 0 {
        alifRustC_gilMutexUnlock(gil);
        alifRustGIL_drop(interp, std::ptr::null_mut(), 1);
        alifRustC_threadHang();
    }

    alifRustC_threadSetHoldsGIL(thread, 1);
    alifRustC_breakerUnset(thread, alifRustC_gilDropRequestBit());
    alifRustC_breakerUpdate(interp, thread);

    alifRustC_gilMutexUnlock(gil);
    alifRustC_errnoSet(saved_errno);
}
