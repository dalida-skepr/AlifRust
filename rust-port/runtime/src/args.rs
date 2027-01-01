//! `GetArgs.cpp`: عدّ المعاملات الموضعية.
//!
//! `_alifArg_checkPositional` (`GetArgs.cpp:2087`): القرار فقط — هل العدد داخل
//! `[min, max]`. حلقة `va_arg` في `unpack_stack` تبقى في ++C لأن `va_list`
//! لا يُقرأ من رست.
//!
//! الإثبات: تخريب `alifArg_unpackTuple` بـ`return 0` في أول الجسم حرّك البصمة
//! (87e1b28a → e9d4e59c) وأسقط **كل** الشواهد في الشريحتين 3 و5 (129/129 و128/128).

/// يعيد 1 لو العدد مقبول، و0 لرفض (كما في ++C: بلا رسالة).
/// الاسم المُشوَّه لـ`_alifArg_checkPositional(const char*, AlifSizeT, AlifSizeT, AlifSizeT)`
/// في `GetArgs.cpp`. يُصدَّر كما هو (`#[export_name]`) فيحلّ محل جسم ++C بلا غلاف؛
/// الوسائط كلها POD فالـABI مطابق. الجسم ++C مسفوح من `GetArgs.cpp`.
#[export_name = "_Z24_alifArg_checkPositionalPKclll"]
pub extern "C" fn alif_arg_check_positional(
    _name: *const i8,
    nargs: i64,
    min: i64,
    max: i64,
) -> i32 {
    if nargs < min {
        return 0;
    }
    if nargs == 0 {
        return 1;
    }
    if nargs > max {
        return 0;
    }
    1
}

type P = *mut core::ffi::c_void;

extern "C" {
    fn alifRustC_tupleGetSize(t: P) -> i64;
    fn alifRustC_tupleGetItem(t: P, i: i64) -> P;
    fn alifRustC_argsUStrEqual(a: P, b: P) -> i32;
    fn alifRustC_argsIncref(o: P);
}

/// `find_keyword` (`GetArgs.cpp:1515`): فهرس الكلمة المفتاحية في `kwnames` أو -1.
/// البحث بالهوية أولًا ثم بمساواة نصية — نفس ترتيب ++C. زيادة المرجع
/// (`ALIF_NEWREF`) تبقى في ++C لأنها ملكية.
///
/// الإثبات: تخريب الدالة في ++C (`return nullptr`) أسقط الشريحتين 3 و5
/// بالكامل (129/129 و128/128) والبصمة d29f16d8 → f150b267.
/// الاسم المُشوَّه لـ`find_keyword(AlifObject*, AlifObject* const*, AlifObject*)`.
/// يرجّع مؤشر العنصر بمرجع جديد (زيادة المرجع هنا)، أو null.
#[export_name = "_Z12find_keywordP10AlifObjectPKS0_S0_"]
pub unsafe extern "C" fn alif_args_find_keyword(kwnames: P, kwstack: *const P, key: P) -> P {
    let i = alifRustArgs_findKeyword(kwnames, key);
    if i < 0 {
        return core::ptr::null_mut();
    }
    let v = *kwstack.offset(i as isize);
    alifRustC_argsIncref(v);
    v
}

#[no_mangle]
pub unsafe extern "C" fn alifRustArgs_findKeyword(kwnames: P, key: P) -> i64 {
    let n = alifRustC_tupleGetSize(kwnames);
    let mut i: i64 = 0;
    while i < n {
        if alifRustC_tupleGetItem(kwnames, i) == key {
            return i;
        }
        i += 1;
    }
    i = 0;
    while i < n {
        if alifRustC_argsUStrEqual(alifRustC_tupleGetItem(kwnames, i), key) != 0 {
            return i;
        }
        i += 1;
    }
    -1
}

extern "C" {
    fn alifRustC_argsSetSystemError(msg: *const i8);
}

/// الاسم المُشوَّه لـ`scan_keywords(const char* const*, AlifIntT*, AlifIntT*)`.
/// عدّ الأسماء، وفصل الموضعية عن المسمّاة، ورسالة الخطأ — كلها هنا؛ الجسم ++C مسفوح.
#[export_name = "_Z13scan_keywordsPKPKcPiS3_"]
pub unsafe extern "C" fn alif_args_scan_keywords(
    keywords: *const *const i8,
    ptotal: *mut i32,
    pposonly: *mut i32,
) -> i32 {
    let mut i: isize = 0;
    while !(*keywords.offset(i)).is_null() && *(*keywords.offset(i)) == 0 {
        i += 1;
    }
    *pposonly = i as i32;
    while !(*keywords.offset(i)).is_null() {
        if *(*keywords.offset(i)) == 0 {
            alifRustC_argsSetSystemError("اسم كلمة مفتاحية فارغة\0".as_ptr() as *const i8);
            return -1;
        }
        i += 1;
    }
    *ptotal = i as i32;
    0
}
