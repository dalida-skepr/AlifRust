//! وحدة التبادل (`_io`): الشريحة الأولى — أغلفة فحص القدرة الثلاثة.
//!
//! `_alifIOBase_checkSeekable` و`checkReadable` و`checkWritable` تنادي الطريقة
//! على الكائن وتقارن الناتج بـALIF_TRUE، وتُفرغ المرجع إن لم يكن صح. المنطق هنا
//! كما هو في `Modules/_io/IOBase.cpp` حرفيًا، والوصول إلى الكائنات يمر بجسور
//! مؤشرات في `bridges.cpp`.

use crate::rt::*;
use std::ptr::null_mut;

/// فحص قدرة واحدة: يُعيد مرجعًا مملوكًا لـALIF_TRUE، أو nullptr مع خطأ مرفوع.
unsafe fn check_capability(self_: P, id: P, args: P) -> P {
    let res = alifRustC_callMethodNoArgs(self_, id);
    if res.is_null() {
        return null_mut();
    }
    if res != alifRustC_truePtr() {
        alifRustC_decref(res);
        return null_mut();
    }
    if args == alifRustC_truePtr() {
        alifRustC_decref(res);
    }
    res
}

/// `_alifIOBase_checkSeekable`
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_checkSeekable(_state: P, self_: P, args: P) -> P {
    check_capability(self_, alifRustC_ioIdSeekable(), args)
}

/// `_alifIOBase_checkReadable`
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_checkReadable(_state: P, self_: P, args: P) -> P {
    check_capability(self_, alifRustC_ioIdReadable(), args)
}

/// `_alifIOBase_checkWritable`
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_checkWritable(_state: P, self_: P, args: P) -> P {
    check_capability(self_, alifRustC_ioIdWritable(), args)
}
