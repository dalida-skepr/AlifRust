//! وحدة الإشارة: نقل SignalModule.cpp إلى رست.
//!
//! المنطق كله هنا: تصفير عدّادات الإشارات المطلقة، وتهيئة المقبضين الافتراضي
//! والمتجاهَل، وتجاهل الإشارات القاتلة عند البدء. الوصول إلى حالة وقت التشغيل
//! (`_alifRuntime_.signals`) يجري عبر جسور مؤشرات في bridges.cpp حتى لا يُكرَّر
//! تخطيط البنية في رست.

use crate::rt::*;
use std::ffi::c_void;
use std::ptr::null_mut;

/// قيمتا المقبضين كما تمرّان إلى `alifOS_setSig` (SIG_DFL = 0، SIG_IGN = 1).
const SIG_DFL_VALUE: usize = 0;
const SIG_IGN_VALUE: usize = 1;

/// تجاهل الإشارات التي تقتل العملية عند الكتابة إلى أنبوب مغلق.
unsafe fn install_handlers() -> i32 {
    for signum in [alifRustC_sigPipe(), alifRustC_sigXfz(), alifRustC_sigXfsz()] {
        if signum > 0 {
            alifRustC_setSig(signum, SIG_IGN_VALUE as i32);
        }
    }
    0
}

/// `_alifSignal_init`: يهيّئ حالة الإشارات ويثبّت المتجاهَل منها عند الطلب.
#[no_mangle]
pub unsafe extern "C" fn alifRustSignal_init(install_signal_handlers: i32) -> i32 {
    let default_handler = alifRustC_longFromVoidPtr(SIG_DFL_VALUE as *mut c_void);
    if default_handler.is_null() {
        return -1;
    }
    *alifRustC_defaultHandlerSlot() = default_handler;

    let ignore_handler = alifRustC_longFromVoidPtr(SIG_IGN_VALUE as *mut c_void);
    if ignore_handler.is_null() {
        return -1;
    }
    *alifRustC_ignoreHandlerSlot() = ignore_handler;

    let nsig = alifRustC_nsig();
    let mut signum: i32 = 1;
    while signum < nsig {
        let tripped = alifRustC_handlerTripped(signum);
        if !tripped.is_null() {
            alifRustC_atomicStoreIntRelaxed(tripped, 0);
        }
        signum += 1;
    }

    if install_signal_handlers != 0 {
        return install_handlers();
    }
    0
}

/// `_alifOS_isMainThread`: هل الخيط الحالي هو الذي يستطيع معالجة الإشارات؟
#[no_mangle]
pub unsafe extern "C" fn alifRustSignal_isMainThread() -> i32 {
    let interp = alifRustC_interpreterGet();
    if interp.is_null() {
        return 0;
    }
    alifRustC_threadCanHandleSignals(interp)
}

/// يبقي `null_mut` مستوردًا حتى لا يتحول إلى تحذير عند تغيير الشيفرة.
#[allow(dead_code)]
fn _unused(_p: P) -> P {
    null_mut()
}
