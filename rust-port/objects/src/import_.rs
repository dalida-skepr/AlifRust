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

/// `remove_importLibFrames(tstate)` — يقلّم إطارات `Importlib` من تتبّع
/// الاستثناء المرفوع. يُنادى فقط عند فشل الاستيراد (`finalMod == nullptr`).
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_removeImportLibFrames(thread: P) {
    const IMPORTLIB: &[u8] = "<مصرف Importlib._bootstrap>\0".as_bytes();
    const EXTERNAL: &[u8] = "<مصرف Importlib._bootstrap_external>\0".as_bytes();
    const REMOVE_FRAMES: &[u8] = "_استدعي_بدون_إطار\0".as_bytes();

    let exc = alifRustErr_getRaisedException(thread);
    if exc.is_null() || alifRustC_impVerbose(thread) != 0 {
        alifRustErr_setRaisedException(thread, exc);
        return;
    }

    let always_trim = alifRustC_impIsImportError(exc) != 0;
    let mut base: P = alifRustException_getTraceback(exc);
    // `prev` يشير إلى الخانة التي تُكتب عند التقليم: `base` أو `tb->next`.
    let mut prev: *mut P = &mut base as *mut P;
    let mut outer: *mut P = core::ptr::null_mut();
    let mut in_importlib: i32 = 0;
    let mut tb = base;
    while !tb.is_null() {
        let next = alifRustC_impTbNext(tb);
        let frame = alifRustC_impTbFrame(tb);
        let code = alifRustC_impFrameCode(frame);
        let filename = alifRustC_impCodeFilename(code);
        let now_in = (alifRustC_impUStrEqUtf8(filename, IMPORTLIB.as_ptr() as *const c_char) != 0)
            || (alifRustC_impUStrEqUtf8(filename, EXTERNAL.as_ptr() as *const c_char) != 0);
        if now_in && in_importlib == 0 {
            // وصلة أول كتلة Importlib في هذا التتبّع.
            outer = prev;
        }
        in_importlib = if now_in { 1 } else { 0 };
        let trim = in_importlib != 0
            && (always_trim
                || alifRustC_impUStrEqUtf8(
                    alifRustC_impCodeName(code),
                    REMOVE_FRAMES.as_ptr() as *const c_char,
                ) != 0);
        if trim {
            // `ALIF_XSETREF(*outerLink, ALIF_XNEWREF(next))`: المرجع الجديد مملوك،
            // والقديم يُحرَّر.
            let owned = next;
            // `ALIF_XNEWREF`: الـX يعني «احتمل العدم» — بلا هذا الشرط كان
            // التقليم إلى نهاية السلسلة يفكّ مرجعًا للعدم وينهار.
            if !owned.is_null() {
                alifRustC_objects_incref(owned);
            }
            let old = *outer;
            *outer = owned;
            if !old.is_null() {
                alifRustC_objects_decref(old);
            }
            prev = outer;
        } else {
            prev = alifRustC_impTbNextSlot(tb) as *mut P;
        }
        alifRustC_objects_decref(code);
        tb = next;
    }
    if base.is_null() {
        base = alifRustC_objects_noneObj();
        alifRustC_objects_incref(base);
    }
    alifRustC_impSetExcTraceback(exc, base);
    if !base.is_null() {
        alifRustC_objects_decref(base);
    }
    alifRustErr_setRaisedException(thread, exc);
}

extern "C" {
    fn alifRustC_impVerbose(thread: P) -> i32;
    fn alifRustC_impIsImportError(exc: P) -> i32;
    fn alifRustC_impTbNext(tb: P) -> P;
    fn alifRustC_impTbNextSlot(tb: P) -> *mut P;
    fn alifRustC_impTbFrame(tb: P) -> P;
    fn alifRustC_impFrameCode(frame: P) -> P;
    fn alifRustC_impCodeFilename(code: P) -> P;
    fn alifRustC_impCodeName(code: P) -> P;
    fn alifRustC_impUStrEqUtf8(s: P, u: *const c_char) -> i32;
    fn alifRustC_impSetExcTraceback(exc: P, tb: P) -> i32;
    fn alifRustC_objects_incref(o: P);
    fn alifRustC_objects_decref(o: P);
    fn alifRustC_objects_noneObj() -> P;
    fn alifRustErr_getRaisedException(thread: P) -> P;
    fn alifRustErr_setRaisedException(thread: P, exc: P);
    fn alifRustException_getTraceback(exc: P) -> P;
}

/// `create_builtin(tstate, name, spec)` — يبحث الوحدة في كاش الامتدادات، ثم في
/// جدول `INITTABLE`، ثم يحمّلها. `finally` في الأصل يصير تنظيفًا واحدًا هنا.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_createBuiltin(thread: P, name: P, spec: P) -> P {
    let info = alifRustC_impInfoNew();
    if info.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustC_impInfoInitForBuiltin(info, name) < 0 {
        alifRustC_impInfoFree(info);
        return core::ptr::null_mut();
    }
    let mut cached: P = core::ptr::null_mut();
    let mut mod_: P = alifRustRun_importFindExtension(thread, info, &mut cached as *mut P as P);
    if mod_.is_null() && alifRustC_impErrOccurred(thread) == 0 {
        if !cached.is_null() {
            alifRustC_impCacheDelete(alifRustC_impInfoPath(info), alifRustC_impInfoName(info));
        }
        let mut found: isize = -1;
        let count = alifRustC_impInitTableCount();
        let mut i: isize = 0;
        while i < count {
            let entry = alifRustC_impInitTableName(i);
            if !entry.is_null() && alifRustC_impUStrEqUtf8(alifRustC_impInfoName(info), entry) != 0 {
                found = i;
            }
            i += 1;
        }
        if found < 0 {
            // غير موجود: الأصل يرجع `عدم` بمرجع جديد.
            mod_ = alifRustC_objects_noneObj();
            alifRustC_objects_incref(mod_);
        } else {
            let p0 = alifRustC_impInitTableInitFunc(found);
            if p0.is_null() {
                mod_ = alifRustRun_importAddModule(thread, alifRustC_impInfoName(info));
            } else {
                let modules = alifRustC_impModulesDict(thread, 1);
                mod_ = alifRustC_impRunExtension(thread, p0, info, spec, modules);
            }
        }
    }
    alifRustC_impInfoFree(info);
    mod_
}

extern "C" {
    fn alifRustC_impInfoNew() -> P;
    fn alifRustC_impInfoFree(info: P);
    fn alifRustC_impInfoInitForBuiltin(info: P, name: P) -> i32;
    fn alifRustC_impInfoName(info: P) -> P;
    fn alifRustC_impInfoPath(info: P) -> P;
    fn alifRustC_impErrOccurred(thread: P) -> i32;
    fn alifRustC_impCacheDelete(path: P, name: P);
    fn alifRustC_impInitTableCount() -> isize;
    fn alifRustC_impInitTableName(index: isize) -> *const c_char;
    fn alifRustC_impInitTableInitFunc(index: isize) -> P;
    fn alifRustC_impRunExtension(thread: P, p0: P, info: P, spec: P, modules: P) -> P;
}
