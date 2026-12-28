//! وحدة التبادل (`_io`): الشريحة الأولى — أغلفة فحص القدرة الثلاثة.
//!
//! `_alifIOBase_checkSeekable` و`checkReadable` و`checkWritable` تنادي الطريقة
//! على الكائن وتقارن الناتج بـALIF_TRUE، وتُفرغ المرجع إن لم يكن صح. المنطق هنا
//! كما هو في `Modules/_io/IOBase.cpp` حرفيًا، والوصول إلى الكائنات يمر بجسور
//! مؤشرات في `bridges.cpp`.

use crate::rt::*;
use std::ffi::c_int;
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

// --- الحالة والإغلاق --------------------------------------------------------

/// نص الخطأ كما في IOBase.cpp بايتًا ببايت.
const MSG_FLUSH: &[u8] = "عملية تبادل على ملف مغلق.\0".as_bytes();
const MSG_CLOSED: &[u8] = "عملية تبادل على ملف مغلق\0".as_bytes();

/// ioBase_isClosed
unsafe fn is_closed(self_: P) -> c_int {
    alifRustC_ioHasAttrWithError(self_, alifRustC_ioIdIOBaseClosed())
}

/// iobase_checkClosed
unsafe fn check_closed(self_: P) -> c_int {
    let mut res: P = null_mut();
    let mut closed = alifRustC_ioGetOptionalAttr(self_, alifRustC_ioIdClosed(), &mut res);
    if closed > 0 {
        closed = alifRustC_ioIsTrue(res);
        alifRustC_decref(res);
        if closed > 0 {
            alifRustC_ioSetValueError(MSG_CLOSED.as_ptr() as *const _);
            return -1;
        }
    }
    closed
}

/// _alifIOBase_checkClosed
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_checkClosed(self_: P, _args: P) -> P {
    if check_closed(self_) != 0 {
        return null_mut();
    }
    alifRustC_ioNonePtr()
}

/// _io_IOBase_flushImpl
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_flushImpl(self_: P) -> P {
    let closed = is_closed(self_);
    if closed == 0 {
        return alifRustC_ioNonePtr();
    }
    if closed > 0 {
        alifRustC_ioSetValueError(MSG_FLUSH.as_ptr() as *const _);
    }
    null_mut()
}

/// _io_IOBase_closeImpl. rc1 في ++C معلَّق دائمًا صفرًا، فلا فرع له هنا.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_closeImpl(self_: P) -> P {
    let closed = is_closed(self_);
    if closed < 0 {
        return null_mut();
    }
    if closed != 0 {
        return alifRustC_ioNonePtr();
    }
    let exc = alifRustC_ioGetRaisedException();
    let rc2 = alifRustC_ioSetAttr(self_, alifRustC_ioIdIOBaseClosed(), alifRustC_truePtr());
    alifRustC_ioChainExceptions1(exc);
    if rc2 < 0 {
        return null_mut();
    }
    alifRustC_ioNonePtr()
}

/// iobase_enter
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_enter(self_: P, _args: P) -> P {
    if check_closed(self_) != 0 {
        return null_mut();
    }
    alifRustC_increfRet(self_)
}

/// iobase_exit
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_exit(self_: P, _args: P) -> P {
    alifRustC_callMethodNoArgs(self_, alifRustC_ioStrClose())
}
