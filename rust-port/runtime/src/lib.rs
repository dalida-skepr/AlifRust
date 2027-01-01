//! وقت التشغيل: تهيئة الحالة وإنهاؤها.
//!
//! `AlifRuntime` بنية ++C (فيها أقفال ومفاتيح TSS ومؤشرات) وتبقى في جسر
//! `bridges.cpp`؛ هذه الوحدة تحمل الترتيب والمنطق فقط، ولا تكرّر التخطيط.

use std::ffi::c_void;
use std::ptr::null_mut;

extern "C" {
    fn alifRustC_runtimeGlobal() -> *mut c_void;
    fn alifRustC_runtimeSaveAndReset(
        runtime: *mut c_void,
        saved: *mut *mut c_void,
        nextIndex: *mut i64,
    );
    fn alifRustC_gilTssInit(runtime: *mut c_void) -> i32;
    fn alifRustC_trashTssCreate(runtime: *mut c_void) -> i32;
    fn alifRustC_runtimeInitFields(
        runtime: *mut c_void,
        saved: *const *mut c_void,
        nextIndex: i64,
    );
    fn alifRustC_runtimeStateFini(runtime: *mut c_void);
}

/// عَلَم التهيئة، مقابل `runtimeInitialized` الساكن في ++C.
static mut RUNTIME_INITIALIZED: i32 = 0;

/// `_alifRuntimeState_init`: يحفظ الحقول القابلة للفقد، ويصفّر البنية إن كانت
/// مهيّأة سابقًا، ثم ينشئ مفاتيح TSS ويعيد الحقول.
///
/// ملاحظة مقصودة: ترتيب ++C يضع `runtimeInitialized = 1` **قبل** العمل في
/// `_alifRuntime_initialize`، فإذا فشلت التهيئة يبقى العَلَم مرفوعًا وتعود
/// النداءات التالية بالنجاح صامتة. هذا سلوك المرجع ويُكرَّر هنا حرفيًا،
/// ولا يُصلَح داخل النقل.
#[no_mangle]
pub unsafe extern "C" fn alifRustRuntime_stateInit(runtime: *mut c_void) -> i32 {
    let mut saved: [*mut c_void; 3] = [null_mut(); 3];
    let mut next_index: i64 = 0;

    alifRustC_runtimeSaveAndReset(runtime, saved.as_mut_ptr(), &mut next_index);

    if alifRustC_gilTssInit(runtime) != 0 {
        alifRustC_runtimeStateFini(runtime);
        return 0;
    }
    if alifRustC_trashTssCreate(runtime) != 0 {
        alifRustC_runtimeStateFini(runtime);
        return 0;
    }

    alifRustC_runtimeInitFields(runtime, saved.as_ptr(), next_index);
    1
}

/// `_alifRuntimeState_fini`: يحذف مفتاحي TSS إن كانا منشأين.
#[no_mangle]
pub unsafe extern "C" fn alifRustRuntime_stateFini(runtime: *mut c_void) {
    alifRustC_runtimeStateFini(runtime);
}

/// `_alifRuntime_initialize`: يرفع العَلَم قبل العمل، ثم يهيّئ الحالة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRuntime_initialize() -> i32 {
    if RUNTIME_INITIALIZED != 0 {
        return 1;
    }
    RUNTIME_INITIALIZED = 1;
    alifRustRuntime_stateInit(alifRustC_runtimeGlobal())
}

/// `_alifRuntime_finalize`: ينهي الحالة ويعيد العَلَم.
#[no_mangle]
pub unsafe extern "C" fn alifRustRuntime_finalize() {
    alifRustRuntime_stateFini(alifRustC_runtimeGlobal());
    RUNTIME_INITIALIZED = 0;
}

mod getopt;
mod tokenizer;
pub mod args;
pub mod config;
pub mod getpath;
pub mod formatspec;
pub mod gil;
pub mod hashtable;
pub mod layout;
pub mod pathconfig;
pub mod preconfig;
pub mod run;
pub mod status;
pub mod wstrlist;
