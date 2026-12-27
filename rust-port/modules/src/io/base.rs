//! قاعدة التبادل: نقل IOBase.cpp إلى رست.
//!
//! هنا: `قاعدة` (IOBase) و`خام` (RawIOBase) — الحالة المغلقة، والفحوص
//! الثلاثة (قراءة/كتابة/إزاحة)، والغلافان `__ادخل__`/`__اخرج__`،
//! و`اقرا_سطر` الافتراضية المبنية على `اختلس`/`اقرا`.
//!
//! رسائل الخطأ منقولة حرفًا بحرف من ++C لأن البوابة تقارن الخرج كاملًا،
//! بما فيها علامة الترقيم في آخر الرسالة.

use super::bridges::*;
use crate::rt::P;
use std::ffi::CStr;
use std::ptr::null_mut;
use std::sync::OnceLock;

const MSG_CLOSED_FLUSH: &CStr = c"عملية تبادل على ملف مغلق.";
const MSG_CLOSED: &CStr = c"عملية تبادل على ملف مغلق";

static ID_IOBASE_CLOSED: OnceLock<usize> = OnceLock::new();
static ID_CLOSED: OnceLock<usize> = OnceLock::new();
static ID_SEEKABLE: OnceLock<usize> = OnceLock::new();
static ID_READABLE: OnceLock<usize> = OnceLock::new();
static ID_WRITABLE: OnceLock<usize> = OnceLock::new();
static ID_PEEK: OnceLock<usize> = OnceLock::new();
static ID_READ: OnceLock<usize> = OnceLock::new();
static LIT_CLOSE: OnceLock<usize> = OnceLock::new();

#[inline]
unsafe fn id_ioBaseClosed() -> P {
    id(&ID_IOBASE_CLOSED, c"__IOBaseClosed")
}
#[inline]
unsafe fn id_closed() -> P {
    id(&ID_CLOSED, c"Closed")
}
#[inline]
unsafe fn id_seekable() -> P {
    id(&ID_SEEKABLE, c"Seekable")
}
#[inline]
unsafe fn id_readable() -> P {
    id(&ID_READABLE, c"Readable")
}
#[inline]
unsafe fn id_writable() -> P {
    id(&ID_WRITABLE, c"Writable")
}
#[inline]
unsafe fn id_peek() -> P {
    id(&ID_PEEK, c"Peek")
}
#[inline]
unsafe fn id_read() -> P {
    id(&ID_READ, c"Read")
}
#[inline]
unsafe fn lit_close() -> P {
    lit(&LIT_CLOSE, c"Close")
}

#[inline]
unsafe fn set_err(exc: P, message: &CStr) {
    alifRustC_errSetString(exc, message.as_ptr());
}

/// `%.200s` في ++C: اسم النوع مقصوص عند 200 بايت في رسالة الخطأ.
unsafe fn type_name_200(o: P) -> String {
    let p = alifRustC_typeName(o);
    if p.is_null() {
        return String::new();
    }
    let bytes = CStr::from_ptr(p).to_bytes();
    let cut = bytes.len().min(200);
    String::from_utf8_lossy(&bytes[..cut]).into_owned()
}

unsafe fn set_err_owned(exc: P, message: String) {
    if let Ok(c) = std::ffi::CString::new(message) {
        alifRustC_errSetString(exc, c.as_ptr());
    }
}

/// `ioBase_isClosed`: هل تحمل الذات السمة `__IOBaseClosed`؟
unsafe fn io_base_is_closed(self_: P) -> i32 {
    alifRustC_hasAttrWithError(self_, id_ioBaseClosed())
}

/// `iobase_checkClosed`: يرفع خطأ القيمة إن كان الملف مغلقًا.
unsafe fn io_base_check_closed(self_: P) -> i32 {
    let mut res: P = null_mut();
    let mut closed = alifRustC_getOptionalAttr(self_, id_closed(), &mut res);
    if closed > 0 {
        closed = alifRustC_isTrue(res);
        alifRustC_decref(res);
        if closed > 0 {
            set_err(alifRustC_excValueError(), MSG_CLOSED);
            return -1;
        }
    }
    closed
}

/// `_io_IOBase_flushImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_flush(self_: P) -> P {
    let closed = io_base_is_closed(self_);
    if closed == 0 {
        return alifRustC_none();
    }
    if closed > 0 {
        set_err(alifRustC_excValueError(), MSG_CLOSED_FLUSH);
    }
    null_mut()
}

/// `_alifIOBase_checkClosed`: تُنادى من الوحدات الأخرى كوصف دوال.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_checkClosed(self_: P, _args: P) -> P {
    if io_base_check_closed(self_) != 0 {
        return null_mut();
    }
    alifRustC_none()
}

/// `_io_IOBase_closeImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_close(self_: P) -> P {
    let closed = io_base_is_closed(self_);
    if closed < 0 {
        return null_mut();
    }
    if closed != 0 {
        return alifRustC_none();
    }

    // rc1 (المباشرة) معطَّل في ++C نفسه، فلا نداء له هنا.
    let rc1: i32 = 0;
    let exc = alifRustC_errGetRaisedException();
    let rc2 = alifRustC_setAttr(self_, id_ioBaseClosed(), alifRustC_true());
    alifRustC_chainExceptions1(exc);
    if rc1 < 0 || rc2 < 0 {
        return null_mut();
    }
    alifRustC_none()
}

/// `_io_IOBase_seekableImpl`: الافتراضي خطأ.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_seekable(_self: P) -> P {
    alifRustC_false()
}

/// `_io_IOBase_readableImpl`: الافتراضي خطأ.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_readable(_self: P) -> P {
    alifRustC_false()
}

/// `_io_IOBase_writableImpl`: الافتراضي خطأ.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_writable(_self: P) -> P {
    alifRustC_false()
}

/// `iobase_checkReadable/Writable/Seekable` في ++C: نداء السمة ثم فحص النتيجة.
/// السلوك (ومنها إرجاع nullptr بلا خطأ مرفوع) منقول كما هو.
unsafe fn check_method(method: P, self_: P, args: P) -> P {
    let res = alifRustC_callMethodNoArgs(self_, method);
    if res.is_null() {
        return null_mut();
    }
    if res != alifRustC_true() {
        let mut cleared = res;
        alifRustC_clear(&mut cleared);
        return null_mut();
    }
    if args == alifRustC_true() {
        alifRustC_decref(res);
    }
    res
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_checkSeekable(
    _state: *mut std::ffi::c_void,
    self_: P,
    args: P,
) -> P {
    check_method(id_seekable(), self_, args)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_checkReadable(
    _state: *mut std::ffi::c_void,
    self_: P,
    args: P,
) -> P {
    check_method(id_readable(), self_, args)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_checkWritable(
    _state: *mut std::ffi::c_void,
    self_: P,
    args: P,
) -> P {
    check_method(id_writable(), self_, args)
}

/// `iobase_enter`: يُرجع الذات بعد التأكد أنها ليست مغلقة.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_enter(self_: P, _args: P) -> P {
    if io_base_check_closed(self_) != 0 {
        return null_mut();
    }
    alifRustC_newref(self_)
}

/// `iobase_exit`: يُغلق ثم يُرجع نتيجة الإغلاق.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_exit(self_: P, _args: P) -> P {
    alifRustC_callMethodNoArgs(self_, lit_close())
}

/// `_io_IOBase_readlineImpl`: يقرأ حتى السطر أو الحد، عبر `اختلس`/`اقرا`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_ioBase_readline(self_: P, limit: i64) -> P {
    let mut peek: P = null_mut();
    if alifRustC_getOptionalAttr(self_, id_peek(), &mut peek) < 0 {
        return null_mut();
    }

    let buffer = alifRustC_byteArrayFromStringAndSize(std::ptr::null(), 0);
    if buffer.is_null() {
        if !peek.is_null() {
            alifRustC_decref(peek);
        }
        return null_mut();
    }

    let mut failed = false;
    loop {
        if !(limit < 0 || alifRustC_byteArraySize(buffer) < limit) {
            break;
        }
        let mut nreadahead: i64 = 1;

        if !peek.is_null() {
            let readahead = alifRustC_callOneArg(peek, alifRustC_longGetOne());
            if readahead.is_null() {
                if alifRustC_ioTrapEintr() != 0 {
                    continue;
                }
                failed = true;
                break;
            }
            if alifRustC_bytesCheck(readahead) == 0 {
                let name = type_name_200(readahead);
                set_err_owned(
                    alifRustC_excOSError(),
                    format!("اختلس() يجب أن تقوم بإرجاع كائن من نوع ثمانيات, وليس '{name}'"),
                );
                alifRustC_decref(readahead);
                failed = true;
                break;
            }
            let n_bytes = alifRustC_bytesSize(readahead);
            if n_bytes > 0 {
                let buf = alifRustC_bytesAsString(readahead);
                let mut n: i64 = 0;
                loop {
                    if n >= n_bytes || (limit >= 0 && n >= limit) {
                        break;
                    }
                    let c = *buf.offset(n as isize);
                    n += 1;
                    if c == b'\n' as i8 {
                        break;
                    }
                }
                nreadahead = n;
            }
            alifRustC_decref(readahead);
        }

        let b = alifRustC_callMethodSizeT(self_, id_read(), nreadahead);
        if b.is_null() {
            if alifRustC_ioTrapEintr() != 0 {
                continue;
            }
            failed = true;
            break;
        }
        if alifRustC_bytesCheck(b) == 0 {
            let name = type_name_200(b);
            set_err_owned(
                alifRustC_excOSError(),
                format!("اقرا() يجب أن تقوم بإرجاع كائن من نوع ثمانيات, وليس '{name}'"),
            );
            alifRustC_decref(b);
            failed = true;
            break;
        }
        let got = alifRustC_bytesSize(b);
        if got == 0 {
            alifRustC_decref(b);
            break;
        }

        let old_size = alifRustC_byteArraySize(buffer);
        if alifRustC_byteArrayResize(buffer, old_size + got) < 0 {
            alifRustC_decref(b);
            failed = true;
            break;
        }
        std::ptr::copy_nonoverlapping(
            alifRustC_bytesAsString(b),
            alifRustC_byteArrayAsString(buffer).offset(old_size as isize),
            got as usize,
        );
        alifRustC_decref(b);

        let size = alifRustC_byteArraySize(buffer);
        if *alifRustC_byteArrayAsString(buffer).offset(size as isize - 1) == b'\n' as i8 {
            break;
        }
    }

    let mut result: P = null_mut();
    if !failed {
        result = alifRustC_bytesFromStringAndSize(
            alifRustC_byteArrayAsString(buffer),
            alifRustC_byteArraySize(buffer),
        );
    }
    if !peek.is_null() {
        alifRustC_decref(peek);
    }
    alifRustC_decref(buffer);
    result
}
