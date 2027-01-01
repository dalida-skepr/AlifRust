//! `Import`: قرارات جدول الوحدات. الوصول إلى ++C عبر جسور فقط.
use core::ffi::{c_char, c_int, c_void};

type P = *mut c_void;

extern "C" {
    fn alifRustC_impModulesDict(thread: P, fatal: i32) -> P;
    fn alifRustC_impMappingGetOptional(d: P, k: P, v: *mut P) -> c_int;
    fn alifRustC_impModuleCheck(o: P) -> c_int;
    fn alifRustC_impModuleNewObject(name: P) -> P;
    fn alifRustC_impSetItem(d: P, k: P, v: P) -> c_int;
    fn alifRustC_impIncref(o: P);
    fn alifRustC_impCacheGet(info: P) -> P;
    fn alifRustC_impNameAsUtf8(info: P) -> *const c_char;
    fn alifRustC_impCheckSubinterp(name: *const c_char) -> c_int;
    fn alifRustC_impReloadSinglephase(tstate: P, cached: P, info: P) -> P;
    fn alifRustC_impDecref(o: P);
    fn alifRustC_impXDecref(o: P);
    fn alifRustC_impModulesByIndexGet(interp: P) -> P;
    fn alifRustC_impModulesByIndexSet(interp: P, v: P);
    fn alifRustC_impListNew(n: i64) -> P;
    fn alifRustC_impListAppend(list: P, item: P) -> c_int;
    fn alifRustC_impListSetItem(list: P, i: i64, item: P) -> c_int;
    fn alifRustC_impListSize(list: P) -> i64;
    fn alifRustC_impNone() -> P;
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

/// `import_addModule(thread, name)` — قرارات: القاموس قد يكون غائبًا، والبحث
/// قد يفشل، والموجود يُعاد كما هو **إن كان وحدة** (وإلا يُحرَّر ويُنشأ جديد)،
/// وفشل الإسناد في القاموس يحرّر الوحدة الجديدة ويعيد الخطأ. الترتيب كالأصل.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_importAddModule(thread: P, name: P) -> P {
    let modules = alifRustC_impModulesDict(thread, 0);
    if modules.is_null() {
        return core::ptr::null_mut();
    }
    let mut existing: P = core::ptr::null_mut();
    if alifRustC_impMappingGetOptional(modules, name, &mut existing) < 0 {
        return core::ptr::null_mut();
    }
    if !existing.is_null() && alifRustC_impModuleCheck(existing) != 0 {
        return existing;
    }
    alifRustC_impXDecref(existing);
    let created = alifRustC_impModuleNewObject(name);
    if created.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustC_impSetItem(modules, name, created) != 0 {
        alifRustC_impDecref(created);
        return core::ptr::null_mut();
    }
    created
}

/// `import_getModule(thread, name)` — قرار واحد: القاموس قد يكون غائبًا فتُرجَّع
/// لا شيء. القاموس يُثبَّت بمرجع حول البحث (كما في الأصل)، وفشل البحث **يُبتلع**
/// (`(void)` في ++C) وتُرجَّع القيمة كما هي — حتى لو كانت `عدم`.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_importGetModule(thread: P, name: P) -> P {
    let modules = alifRustC_impModulesDict(thread, 0);
    if modules.is_null() {
        return core::ptr::null_mut();
    }
    let mut m: P = core::ptr::null_mut();
    alifRustC_impIncref(modules);
    let _ = alifRustC_impMappingGetOptional(modules, name, &mut m);
    alifRustC_impDecref(modules);
    m
}

/// `import_findExtension(tstate, info, p_cached)` — قرارات: غياب الوحدة من
/// كاش الإمتدادات يعني «لا شيء» **قبل** أي عمل آخر (فلا يُكتب `p_cached`)،
/// ثم فحص توافق الوحدة مع التفسير الفرعي (سالب = فشل)، ثم إعادة التحميل.
/// `p_cached` يُكتب فقط بعد نجاح البحث، كالأصل.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_importFindExtension(
    tstate: P,
    info: P,
    p_cached: P,
) -> P {
    let cached = alifRustC_impCacheGet(info);
    if cached.is_null() {
        return core::ptr::null_mut();
    }
    *(p_cached as *mut P) = cached;
    let name_buf = alifRustC_impNameAsUtf8(info);
    if alifRustC_impCheckSubinterp(name_buf) < 0 {
        return core::ptr::null_mut();
    }
    alifRustC_impReloadSinglephase(tstate, cached, info)
}
