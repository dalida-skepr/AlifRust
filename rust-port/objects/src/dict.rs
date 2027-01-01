//! القاموس: المقارنة (`dict_equal` و`dict_richCompare`).
//!
//! هذه الشريحة لا تلمس التزامن: البحث نفسه (`alifDict_lookupThreadSafe`) يبقى في ++C
//! بجسر واحد، لأن الجسر يخفي قفلًا والبوابة لا ترى السباق. المنقول هنا هو منطق
//! المقارنة وحده: عدّ المفاتيح، والمرور على واحد ومقارنة كل قيمة في الآخر.

use core::ffi::{c_char, c_void};

use crate::{alifRustBool_fromLong, AlifIntT, AlifSizeT};


extern "C" {
    fn alifRustC_dict_isDict(o: *mut c_void) -> AlifIntT;
    fn alifRustC_dict_usedLoad(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_dict_setKeyError(key: *mut c_void);
    fn alifRustC_dict_setItem(mp: *mut c_void, key: *mut c_void, value: *mut c_void) -> AlifIntT;
    fn alifRustC_dict_delItem(mp: *mut c_void, key: *mut c_void) -> AlifIntT;
    fn alifRustC_dict_size(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_dict_next(
        o: *mut c_void,
        pos: *mut AlifSizeT,
        key: *mut *mut c_void,
        value: *mut *mut c_void,
    ) -> AlifIntT;
    fn alifRustC_dict_getItemWithError(o: *mut c_void, key: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_richCompareBool(a: *mut c_void, b: *mut c_void, op: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_errOccurred() -> AlifIntT;
    fn alifRustC_objects_notImplementedBorrowed() -> *mut c_void;
}

/// `dict_length` (`DictObject.cpp:3228`): سلوت `طول` للقاموس — قراءة `used`.
/// هذا هو المسار الذي يمشيه `طول(قاموس)` فعلًا؛ `alifDict_size` مسار آخر (kwargs
/// والتفكيك) ولا يمرّ منه الشاهد.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_length(o: *mut c_void) -> AlifSizeT {
    alifRustC_dict_usedLoad(o)
}

/// `dict_subscript` (`DictObject.cpp:3234`): `ق[مفتاح]`. البحث نفسه (`lookupThreadSafe`)
/// يبقى في ++C، والقرار هنا: خطأ التجزئة، ثم خطأ البحث، ثم مفتاح ناقص (`خطأ_مفتاح`)،
/// وإلا القيمة. مسار `__missing__` معلَّق في ++C كما هو.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_subscript(o: *mut c_void, key: *mut c_void) -> *mut c_void {
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        return core::ptr::null_mut();
    }
    let mut value: *mut c_void = core::ptr::null_mut();
    let ix = alifRustC_dict_lookupThreadSafe(o, key, hash, &mut value);
    if ix == DKIX_ERROR {
        return core::ptr::null_mut();
    }
    if ix == DKIX_EMPTY || value.is_null() {
        alifRustC_dict_setKeyError(key);
        return core::ptr::null_mut();
    }
    value
}

/// `dict_assSub` (`DictObject.cpp:3269`): `ق[مفتاح] = قيمة`. قرار واحد: قيمة غائبة
/// (`nullptr`) تعني حذف المفتاح، وإلا إسناد. العمل نفسه في ++C عبر جسرين قائمين.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_assSub(
    mp: *mut c_void, key: *mut c_void, value: *mut c_void,
) -> AlifIntT {
    if value.is_null() {
        alifRustC_dict_delItem(mp, key)
    } else {
        alifRustC_dict_setItem(mp, key, value)
    }
}

const ALIF_EQ: AlifIntT = 2;
const ALIF_NE: AlifIntT = 3;

/// `dict_equal`: قاموسان متساويان إن كان لكل مفتاح في الثاني قيمة مساوية في الأول،
/// والعددان متساويان. `-1` خطأ، و`0` عدم تساوٍ، و`1` تساوٍ. القيمة المرجَعة من
/// `richCompareBool` قد تكون سالبة، فتُمرَّر كما هي بدل أن تُقلَب إلى «خطأ».
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_equal(a: *mut c_void, b: *mut c_void) -> AlifIntT {
    if alifRustC_dict_size(a) != alifRustC_dict_size(b) {
        return 0;
    }
    let mut pos: AlifSizeT = 0;
    let mut key: *mut c_void = core::ptr::null_mut();
    let mut value: *mut c_void = core::ptr::null_mut();
    while alifRustC_dict_next(b, &mut pos, &mut key, &mut value) != 0 {
        let bval = alifRustC_dict_getItemWithError(a, key);
        if bval.is_null() {
            if alifRustC_objects_errOccurred() != 0 {
                return -1;
            }
            return 0;
        }
        let cmp = alifRustC_objects_richCompareBool(bval, value, ALIF_EQ);
        if cmp <= 0 {
            return cmp;
        }
    }
    1
}

/// `dict_richCompare`: `==` و`!=` فقط، وغير ذلك `NotImplemented` **مستعارًا** كما
/// كان في ++C (المفرد خالد، فلا حاجة إلى مرجع جديد)، والهوية تُحسم قبل المرور على
/// المفاتيح لأن قاموسًا يساوي نفسه دائمًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_richCompare(
    v: *mut c_void,
    w: *mut c_void,
    op: AlifIntT,
) -> *mut c_void {
    if alifRustC_dict_isDict(v) == 0
        || alifRustC_dict_isDict(w) == 0
        || (op != ALIF_EQ && op != ALIF_NE)
    {
        return alifRustC_objects_notImplementedBorrowed();
    }
    if v == w {
        return alifRustBool_fromLong(if op == ALIF_EQ { 1 } else { 0 });
    }
    let mut eq = alifRustDict_equal(v, w);
    if eq < 0 {
        return core::ptr::null_mut();
    }
    if op == ALIF_NE {
        eq = if eq == 0 { 1 } else { 0 };
    }
    alifRustBool_fromLong(eq as isize)
}



// ---- مسار القراءة: `in` و`getItem*` و`loadGlobal` ---------------------------
//
// كل هذه الدوال غلاف حول `alifDict_lookupThreadSafe`، وهو يبقى في ++C: فيه أقفال
// مفاتيح وفحص `version`، والخطوة العاشرة ترفض إعادة كتابته بجسور. المنقول هو
// الدلالة حوله: متى يكون الخطأ `-1`، ومتى تكون القيمة مستعارة، ومتى تُحرَّر.
const DKIX_EMPTY: AlifSizeT = -1;
const DKIX_ERROR: AlifSizeT = -3;

extern "C" {
    fn alifRustC_objects_hashFast(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_xdecref(o: *mut c_void);
    fn alifRustC_objects_uStrFromString(s: *const c_char) -> *mut c_void;
    fn alifRustC_dict_typeHash(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_dict_lookupThreadSafe(
        mp: *mut c_void,
        key: *mut c_void,
        hash: AlifSizeT,
        value: *mut *mut c_void,
    ) -> AlifSizeT;
}

/// `alifDict_containsKnownHash`: `1` موجود، `0` غائب، `-1` خطأ. القيمة تعود
/// بمرجع جديد من البحث، فتُحرَّر هنا: السؤال عن الوجود لا عن القيمة.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_containsKnownHash(
    op: *mut c_void,
    key: *mut c_void,
    hash: AlifSizeT,
) -> AlifIntT {
    let mut value: *mut c_void = core::ptr::null_mut();
    let ix = alifRustC_dict_lookupThreadSafe(op, key, hash, &mut value);
    if ix == DKIX_ERROR {
        return -1;
    }
    if ix != DKIX_EMPTY && !value.is_null() {
        alifRustC_objects_xdecref(value);
        return 1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDict_contains(op: *mut c_void, key: *mut c_void) -> AlifIntT {
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        return -1;
    }
    alifRustDict_containsKnownHash(op, key, hash)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDict_containsString(
    op: *mut c_void,
    key: *const c_char,
) -> AlifIntT {
    let key_obj = alifRustC_objects_uStrFromString(key);
    if key_obj.is_null() {
        return -1;
    }
    let res = alifRustDict_contains(op, key_obj);
    alifRustC_objects_decref(key_obj);
    res
}

/// `alifDict_getItemRefKnownHash`: `1` موجودة، `0` غائبة، `-1` خطأ، والقيمة
/// المستعارة تُكتب في `result`.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_getItemRefKnownHash(
    op: *mut c_void,
    key: *mut c_void,
    hash: AlifSizeT,
    result: *mut *mut c_void,
) -> AlifIntT {
    let mut value: *mut c_void = core::ptr::null_mut();
    let ix = alifRustC_dict_lookupThreadSafe(op, key, hash, &mut value);
    if ix == DKIX_ERROR {
        *result = core::ptr::null_mut();
        return -1;
    }
    if value.is_null() {
        *result = core::ptr::null_mut();
        return 0;
    }
    *result = value;
    1
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDict_getItemRef(
    op: *mut c_void,
    key: *mut c_void,
    result: *mut *mut c_void,
) -> AlifIntT {
    if alifRustC_dict_isDict(op) == 0 {
        *result = core::ptr::null_mut();
        return -1;
    }
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        *result = core::ptr::null_mut();
        return -1;
    }
    alifRustDict_getItemRefKnownHash(op, key, hash, result)
}

/// `_alifDict_getItemKnownHash`: القيمة تُحرَّر فورًا وتُعاد **مستعارة**، وهذا
/// مقصود في ++C: البحث يعطي مرجعًا جديدًا والواجهة تعيد مستعارًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_getItemKnownHash(
    op: *mut c_void,
    key: *mut c_void,
    hash: AlifSizeT,
) -> *mut c_void {
    if alifRustC_dict_isDict(op) == 0 {
        return core::ptr::null_mut();
    }
    let mut value: *mut c_void = core::ptr::null_mut();
    alifRustC_dict_lookupThreadSafe(op, key, hash, &mut value);
    alifRustC_objects_xdecref(value);
    value
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDict_getItemWithError(
    op: *mut c_void,
    key: *mut c_void,
) -> *mut c_void {
    if alifRustC_dict_isDict(op) == 0 {
        return core::ptr::null_mut();
    }
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        return core::ptr::null_mut();
    }
    let mut value: *mut c_void = core::ptr::null_mut();
    alifRustC_dict_lookupThreadSafe(op, key, hash, &mut value);
    alifRustC_objects_xdecref(value);
    value
}

/// `_alifDict_getItemWithError`: الهاش من خانة النوع لا من `hashFast`.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_getItemByTypeHash(
    op: *mut c_void,
    key: *mut c_void,
) -> *mut c_void {
    let hash = alifRustC_dict_typeHash(key);
    if hash == -1 {
        return core::ptr::null_mut();
    }
    alifRustDict_getItemKnownHash(op, key, hash)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDict_getItemStringRef(
    op: *mut c_void,
    key: *const c_char,
    result: *mut *mut c_void,
) -> AlifIntT {
    let key_obj = alifRustC_objects_uStrFromString(key);
    if key_obj.is_null() {
        *result = core::ptr::null_mut();
        return -1;
    }
    let res = alifRustDict_getItemRef(op, key_obj, result);
    alifRustC_objects_decref(key_obj);
    res
}

/// `_alifDict_loadGlobal`: أسماء العامة أولًا ثم المدمجات. البحث في المدمجات
/// لا يفحص `DKIX_ERROR` في ++C، وهذا محفوظ كما هو لا مصحَّحًا: تصحيحه هنا يغيّر
/// سلوكًا لا يملكه هذا النقل.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_loadGlobal(
    globals: *mut c_void,
    builtins: *mut c_void,
    key: *mut c_void,
) -> *mut c_void {
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        return core::ptr::null_mut();
    }
    let mut value: *mut c_void = core::ptr::null_mut();
    let ix = alifRustC_dict_lookupThreadSafe(globals, key, hash, &mut value);
    if ix == DKIX_ERROR {
        return core::ptr::null_mut();
    }
    if ix != DKIX_EMPTY && !value.is_null() {
        return value;
    }
    alifRustC_dict_lookupThreadSafe(builtins, key, hash, &mut value);
    value
}

// ---- واجهة المفاتيح النصية ---------------------------------------------------
//
// `setItemString`/`delItemString`/`popString`: تحويل النص إلى كائن، ثم النداء، ثم
// تحرير الكائن. المفتاح النصي يُدخل في جدول النصوص الخالدة قبل الإسناد، وهو ما
// يجعل مقارنة المفاتيح لاحقًا بالهوية لا بالمحتوى.
extern "C" {
    fn alifRustC_dict_setItem(op: *mut c_void, key: *mut c_void, item: *mut c_void) -> AlifIntT;
    fn alifRustC_dict_delItem(op: *mut c_void, key: *mut c_void) -> AlifIntT;
    fn alifRustC_dict_pop(op: *mut c_void, key: *mut c_void, result: *mut *mut c_void) -> AlifIntT;
    fn alifRustC_objects_internImmortal(key: *mut *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDict_popString(
    op: *mut c_void,
    key: *const c_char,
    result: *mut *mut c_void,
) -> AlifIntT {
    let key_obj = alifRustC_objects_uStrFromString(key);
    if key_obj.is_null() {
        if !result.is_null() {
            *result = core::ptr::null_mut();
        }
        return -1;
    }
    let res = alifRustC_dict_pop(op, key_obj, result);
    alifRustC_objects_decref(key_obj);
    res
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDict_delItemString(
    op: *mut c_void,
    key: *const c_char,
) -> AlifIntT {
    let kv = alifRustC_objects_uStrFromString(key);
    if kv.is_null() {
        return -1;
    }
    let err = alifRustC_dict_delItem(op, kv);
    alifRustC_objects_decref(kv);
    err
}

/// المفتاح يُدخل في جدول النصوص الخالدة **قبل** الإسناد، لأن المفاتيح الخالدة
/// تُقارن بالهوية، وهي خاصية تُبنى عند الإدخال لا بعده.
#[no_mangle]
pub unsafe extern "C" fn alifRustDict_setItemString(
    op: *mut c_void,
    key: *const c_char,
    item: *mut c_void,
) -> AlifIntT {
    let mut kv = alifRustC_objects_uStrFromString(key);
    if kv.is_null() {
        return -1;
    }
    alifRustC_objects_internImmortal(&mut kv);
    let err = alifRustC_dict_setItem(op, kv, item);
    alifRustC_objects_decref(kv);
    err
}
