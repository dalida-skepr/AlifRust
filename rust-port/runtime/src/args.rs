//! `GetArgs.cpp`: عدّ المعاملات الموضعية.
//!
//! `_alifArg_checkPositional` (`GetArgs.cpp:2087`): القرار فقط — هل العدد داخل
//! `[min, max]`. حلقة `va_arg` في `unpack_stack` تبقى في ++C لأن `va_list`
//! لا يُقرأ من رست.
//!
//! الإثبات: تخريب `alifArg_unpackTuple` بـ`return 0` في أول الجسم حرّك البصمة
//! (87e1b28a → e9d4e59c) وأسقط **كل** الشواهد في الشريحتين 3 و5 (129/129 و128/128).

/// يعيد 1 لو العدد مقبول، و0 لرفض (كما في ++C: بلا رسالة).
#[no_mangle]
pub extern "C" fn alifRustArgs_checkPositional(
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

/// `scan_keywords` (`GetArgs.cpp:1325`): عدّ أسماء الكلمات المفتاحية، وفصل
/// الموضعية عن المسمّاة. يعيد 0 للنجاح، و-1 لاسم فارغ بعد موضع الفصل
/// (الرسالة تُرفع في ++C). الإثبات: تخريبها (`*_ptotal = 0`) أسقط **كل**
/// شواهد الشريحة 5 (128/128)، والبصمة تحركت f3b255ad → 06326ba3.
#[no_mangle]
pub unsafe extern "C" fn alifRustArgs_scanKeywords(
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
            return -1;
        }
        i += 1;
    }
    *ptotal = i as i32;
    0
}
