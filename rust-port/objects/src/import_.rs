//! `Import`: قرارات جدول الوحدات. الوصول إلى ++C عبر جسور فقط.
use core::ffi::{c_int, c_void};

type P = *mut c_void;

extern "C" {
    fn alifRustC_impModulesByIndexGet(interp: P) -> P;
    fn alifRustC_impModulesByIndexSet(interp: P, v: P);
    fn alifRustC_impListNew(n: i64) -> P;
    fn alifRustC_impListAppend(list: P, item: P) -> c_int;
    fn alifRustC_impListSetItem(list: P, i: i64, item: P) -> c_int;
    fn alifRustC_impListSize(list: P) -> i64;
    fn alifRustC_impNone() -> P;
    fn alifRustC_impIncref(o: P);
}

/// `_modulesByIndex_set(interp, index, module)` — ثلاث قرارات:
/// إنشاء القائمة كسولًا عند أول استخدام، نموّها بـ`عدم` حتى الفهرس المطلوب
/// (الفهرس قد يقفز فوق الحجم الحالي)، ثم إسناد الوحدة بأخذ مرجع جديد.
/// أي فشل في أي خطوة يعيد `-1` ويترك ما سبق كما هو، كالأصل.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_importModulesByIndexSet(
    interp: P,
    index: i64,
    module: P,
) -> c_int {
    let mut list = alifRustC_impModulesByIndexGet(interp);
    if list.is_null() {
        list = alifRustC_impListNew(0);
        if list.is_null() {
            return -1;
        }
        alifRustC_impModulesByIndexSet(interp, list);
    }
    let none = alifRustC_impNone();
    while alifRustC_impListSize(list) <= index {
        if alifRustC_impListAppend(list, none) < 0 {
            return -1;
        }
    }
    alifRustC_impIncref(module);
    alifRustC_impListSetItem(list, index, module)
}
