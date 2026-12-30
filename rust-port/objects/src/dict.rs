//! القاموس: المقارنة (`dict_equal` و`dict_richCompare`).
//!
//! هذه الشريحة لا تلمس التزامن: البحث نفسه (`alifDict_lookupThreadSafe`) يبقى في ++C
//! بجسر واحد، لأن الجسر يخفي قفلًا والبوابة لا ترى السباق. المنقول هنا هو منطق
//! المقارنة وحده: عدّ المفاتيح، والمرور على واحد ومقارنة كل قيمة في الآخر.

use core::ffi::c_void;

use crate::{alifRustBool_fromLong, AlifIntT, AlifSizeT};


extern "C" {
    fn alifRustC_dict_isDict(o: *mut c_void) -> AlifIntT;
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

