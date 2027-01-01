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
