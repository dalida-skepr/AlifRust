//! وحدة التبادل: نقل BufferedIO.cpp إلى رست — قاعدة المخزن، والقارئ، والكاتب،
//! والعشوائي.
//!
//! الحالة كلها في الكائن (المخزن، المواضع، الأعلام)، وتُقرأ من هنا عبر دوال
//! في io_buffered_def.cpp. الأقفال: كل `ENTER_BUFFERED`/`LEAVE_BUFFERED` في ++C
//! معلَّقة، فلم يُنقل منها شيء؛ ما بقي هو حجز القفل في `_buffered_init` وتحريره.
//!
//! `_alifIO_trapEintr` ينتقل هنا لأنه كان يُعرَّف في BufferedIO.cpp ويستدعيه
//! IOBase وTextIO أيضًا؛ تعريفه في هذا الملف يحفظ الرمز عند استبعاد الكائن ++C.

use super::bridges::*;
use crate::rt::P;
use std::ffi::{c_void, CStr};
use std::ptr::null_mut;
use std::sync::OnceLock;

const MSG_DETACHED: &CStr = c"التدفق الخام للنص قد تم فصله";
const MSG_NOT_INIT: &CStr = c"عمليات بتادل على كائن غير مهيئ";
const MSG_FLUSH_CLOSED: &CStr = c"flush of closed file";
const MSG_READ_CLOSED: &CStr = c"محاولة قراءة ملف مغلق";
const MSG_READ1_CLOSED: &CStr = c"read of closed file";
const MSG_NEGATIVE_READ: &CStr = c"read length must be non-negative or -1";
const MSG_BUFFER_SIZE: &CStr = c"buffer size must be strictly positive";
const MSG_LOCK: &CStr = c"لم يستطع حجز قفل القراءة";
const MSG_READALL_TYPE: &CStr = c"readall() should return bytes";
const MSG_READ_TYPE: &CStr = c"read() should return bytes";
const MSG_WRITE_CLOSED: &CStr = c"write to closed file";

// حقول الأعداد
const F_OK: i32 = 0;
const F_DETACHED: i32 = 1;
const F_READABLE: i32 = 2;
const F_WRITABLE: i32 = 3;
const F_FINALIZING: i32 = 4;
const F_FAST_CLOSED: i32 = 5;

// حقول المواضع
const O_ABS_POS: i32 = 0;
const O_POS: i32 = 1;
const O_RAW_POS: i32 = 2;
const O_READ_END: i32 = 3;
const O_WRITE_POS: i32 = 4;
const O_WRITE_END: i32 = 5;
const O_BUFFER_SIZE: i32 = 6;
const O_BUFFER_MASK: i32 = 7;

static ID_CLOSED: OnceLock<usize> = OnceLock::new();
static ID_SEEKABLE: OnceLock<usize> = OnceLock::new();
static ID_READABLE: OnceLock<usize> = OnceLock::new();
static ID_WRITABLE: OnceLock<usize> = OnceLock::new();
static ID_FILENO: OnceLock<usize> = OnceLock::new();
static ID_READ_INTO: OnceLock<usize> = OnceLock::new();
static ID_READ_ALL: OnceLock<usize> = OnceLock::new();
static ID_READ: OnceLock<usize> = OnceLock::new();
static ID_DEALLOC_WARN: OnceLock<usize> = OnceLock::new();
static LIT_FLUSH: OnceLock<usize> = OnceLock::new();
static LIT_CLOSE: OnceLock<usize> = OnceLock::new();
static LIT_WRITE: OnceLock<usize> = OnceLock::new();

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
unsafe fn id_fileno() -> P {
    id(&ID_FILENO, c"Fileno")
}
#[inline]
unsafe fn id_read_into() -> P {
    id(&ID_READ_INTO, c"ReadInto")
}
#[inline]
unsafe fn id_read_all() -> P {
    id(&ID_READ_ALL, c"ReadAll")
}
#[inline]
unsafe fn id_read() -> P {
    id(&ID_READ, c"Read")
}
#[inline]
unsafe fn id_dealloc_warn() -> P {
    id(&ID_DEALLOC_WARN, c"_deallocWarn")
}
#[inline]
unsafe fn lit_flush() -> P {
    lit(&LIT_FLUSH, c"Flush")
}
#[inline]
unsafe fn lit_close() -> P {
    lit(&LIT_CLOSE, c"Close")
}
#[inline]
unsafe fn lit_write() -> P {
    lit(&LIT_WRITE, c"Write")
}

#[inline]
unsafe fn set_err(exc: P, message: &CStr) {
    alifRustC_errSetString(exc, message.as_ptr());
}

unsafe fn set_err_owned(exc: P, message: String) {
    if let Ok(c) = std::ffi::CString::new(message) {
        alifRustC_errSetString(exc, c.as_ptr());
    }
}

/* ---- الحقول ---- */

unsafe fn raw(self_: P) -> P {
    *alifRustC_buffered_raw(self_)
}

unsafe fn set_raw(self_: P, value: P) {
    *alifRustC_buffered_raw(self_) = value;
}

unsafe fn int_field(self_: P, which: i32) -> i32 {
    alifRustC_buffered_int(self_, which)
}

unsafe fn set_int_field(self_: P, which: i32, value: i32) {
    alifRustC_buffered_setInt(self_, which, value);
}

unsafe fn off_field(self_: P, which: i32) -> i64 {
    alifRustC_buffered_off(self_, which)
}

unsafe fn set_off_field(self_: P, which: i32, value: i64) {
    alifRustC_buffered_setOff(self_, which, value);
}

unsafe fn buffer_ptr(self_: P) -> *mut std::ffi::c_char {
    *alifRustC_buffered_buffer(self_)
}

unsafe fn set_buffer_ptr(self_: P, value: *mut std::ffi::c_char) {
    *alifRustC_buffered_buffer(self_) = value;
}

unsafe fn buffer_at(self_: P, offset: i64) -> *mut std::ffi::c_char {
    buffer_ptr(self_).offset(offset as isize)
}

/* ---- الماكروات المنقولة كدوال ---- */

unsafe fn valid_read_buffer(self_: P) -> bool {
    int_field(self_, F_READABLE) != 0 && off_field(self_, O_READ_END) != -1
}

unsafe fn valid_write_buffer(self_: P) -> bool {
    int_field(self_, F_WRITABLE) != 0 && off_field(self_, O_WRITE_END) != -1
}

unsafe fn readahead(self_: P) -> i64 {
    if int_field(self_, F_READABLE) != 0 && valid_read_buffer(self_) {
        off_field(self_, O_READ_END) - off_field(self_, O_POS)
    } else {
        0
    }
}

unsafe fn raw_offset(self_: P) -> i64 {
    if (valid_read_buffer(self_) || valid_write_buffer(self_)) && off_field(self_, O_RAW_POS) >= 0 {
        off_field(self_, O_RAW_POS) - off_field(self_, O_POS)
    } else {
        0
    }
}

unsafe fn adjust_position(self_: P, new_pos: i64) {
    set_off_field(self_, O_POS, new_pos);
    if valid_read_buffer(self_) && off_field(self_, O_READ_END) < off_field(self_, O_POS) {
        set_off_field(self_, O_READ_END, off_field(self_, O_POS));
    }
}

unsafe fn buffered_closed(self_: P) -> i32 {
    if int_field(self_, F_OK) <= 0 {
        if int_field(self_, F_DETACHED) != 0 {
            set_err(alifRustC_excValueError(), MSG_DETACHED);
        } else {
            set_err(alifRustC_excValueError(), MSG_NOT_INIT);
        }
        return -1;
    }
    let res = alifRustC_getAttr(raw(self_), id_closed());
    if res.is_null() {
        return -1;
    }
    let closed = alifRustC_isTrue(res);
    alifRustC_decref(res);
    closed
}

unsafe fn is_closed(self_: P) -> bool {
    if buffer_ptr(self_).is_null() {
        return true;
    }
    if int_field(self_, F_FAST_CLOSED) != 0 {
        return alifRustC_fileIO_closed(raw(self_)) != 0;
    }
    buffered_closed(self_) != 0
}

/// `CHECK_INITIALIZED`: يعيد false إن كان الكائن غير مهيأ (وقد رُفع الخطأ).
unsafe fn check_initialized(self_: P) -> bool {
    if int_field(self_, F_OK) > 0 {
        return true;
    }
    if int_field(self_, F_DETACHED) != 0 {
        set_err(alifRustC_excValueError(), MSG_DETACHED);
    } else {
        set_err(alifRustC_excValueError(), MSG_NOT_INIT);
    }
    false
}

/// `CHECK_CLOSED`: يعيد false إن كان مغلقًا وبلا قراءة متبقية.
unsafe fn check_closed(self_: P, message: &CStr) -> bool {
    if is_closed(self_) && readahead(self_) == 0 {
        set_err(alifRustC_excValueError(), message);
        return false;
    }
    true
}

unsafe fn buffered_reader_reset_buf(self_: P) {
    set_off_field(self_, O_READ_END, -1);
}

unsafe fn buffered_writer_reset_buf(self_: P) {
    set_off_field(self_, O_WRITE_POS, 0);
    set_off_field(self_, O_WRITE_END, -1);
}

/* ---- `_alifIO_trapEintr`، انتقل من BufferedIO.cpp ---- */

/// هل الخطأ المرفوع هو EINTR؟ (يُبتلع ويُعاد المحاولة)
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_trapEintr() -> i32 {
    if alifRustC_exceptionMatches(alifRustC_excOSError()) == 0 {
        return 0;
    }
    let exc = alifRustC_errGetRaisedException();
    let errno_obj = alifRustC_osErrorErrno(exc);
    if !errno_obj.is_null() {
        let mut overflow = 0;
        let my_errno = alifRustC_longAsLongAndOverflow(errno_obj, &mut overflow);
        alifRustC_errClear();
        if my_errno == alifRustC_errnoCode(0) as i64 {
            alifRustC_decref(exc);
            return 1;
        }
    }
    alifRustC_setRaisedException(exc);
    0
}

/* ---- `_buffered_init` ---- */

unsafe fn buffered_init(self_: P) -> i32 {
    if off_field(self_, O_BUFFER_SIZE) <= 0 {
        set_err(alifRustC_excValueError(), MSG_BUFFER_SIZE);
        return -1;
    }
    let old = buffer_ptr(self_);
    if !old.is_null() {
        alifRustC_memFree(old as *mut c_void);
    }
    let buffer = alifRustC_memAlloc(off_field(self_, O_BUFFER_SIZE)) as *mut std::ffi::c_char;
    set_buffer_ptr(self_, buffer);
    if buffer.is_null() {
        return -1;
    }

    alifRustC_buffered_setLock(self_, null_mut());
    let lock = alifRustC_buffered_allocLock();
    if lock.is_null() {
        set_err(alifRustC_excRuntimeError(), MSG_LOCK);
        return -1;
    }
    alifRustC_buffered_setLock(self_, lock);
    alifRustC_buffered_setOwner(self_, 0);

    // هل حجم المخزن قوة للعدد 2؟
    let size = off_field(self_, O_BUFFER_SIZE);
    let mut n = size - 1;
    while n & 1 != 0 {
        n >>= 1;
    }
    if n == 0 {
        set_off_field(self_, O_BUFFER_MASK, size - 1);
    } else {
        set_off_field(self_, O_BUFFER_MASK, 0);
    }
    0
}

/* ---- القاعدة ---- */

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_bufferedIOBase_read1(
    self_: P,
    cls: P,
    _size: i32,
) -> P {
    let state = alifRustC_ioStateByCls(cls);
    let unsupported = alifRustC_ioStateUnsupported(state);
    set_err(unsupported, c"read1");
    null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_deallocWarn(self_: P, source: P) -> P {
    if int_field(self_, F_OK) != 0 && !raw(self_).is_null() {
        let r = alifRustC_callMethodOneArg(raw(self_), id_dealloc_warn(), source);
        if !r.is_null() {
            alifRustC_decref(r);
        } else {
            alifRustC_errClear();
        }
    }
    alifRustC_none()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_simpleFlush(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(raw(self_), lit_flush())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_closedGet(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_getAttr(raw(self_), id_closed())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_close(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }

    let r = buffered_closed(self_);
    if r < 0 {
        return null_mut();
    }
    if r > 0 {
        return alifRustC_newref(alifRustC_none());
    }

    if int_field(self_, F_FINALIZING) != 0 {
        let warned = alifRustIO_buffered_deallocWarn(self_, self_);
        if !warned.is_null() {
            alifRustC_decref(warned);
        } else {
            alifRustC_errClear();
        }
    }

    // المباشرة معطَّلة في ++C (rc1 لا يُستعمل)، فالخطأ لا يُرفع هنا
    let res = alifRustC_callMethodNoArgs(raw(self_), lit_close());

    let buffer = buffer_ptr(self_);
    if !buffer.is_null() {
        alifRustC_memFree(buffer as *mut c_void);
        set_buffer_ptr(self_, null_mut());
    }

    set_off_field(self_, O_READ_END, 0);
    set_off_field(self_, O_POS, 0);
    res
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_seekable(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(raw(self_), id_seekable())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_readable(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(raw(self_), id_readable())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_writable(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(raw(self_), id_writable())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_fileno(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(raw(self_), id_fileno())
}

/* ---- المباشرة ---- */

unsafe fn flush_and_rewind_unlocked(self_: P) -> P {
    let res = alifRustIO_bufferedWriter_flushUnlocked(self_);
    if res.is_null() {
        return null_mut();
    }
    alifRustC_decref(res);

    if int_field(self_, F_READABLE) != 0 {
        buffered_reader_reset_buf(self_);
    }
    alifRustC_none()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_flush(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    if !check_closed(self_, MSG_FLUSH_CLOSED) {
        return null_mut();
    }
    flush_and_rewind_unlocked(self_)
}

/* ---- القراءة ---- */

unsafe fn reader_read_fast(self_: P, n: i64) -> P {
    let current = readahead(self_);
    if n <= current {
        let res = alifRustC_bytesFromStringAndSize(buffer_at(self_, off_field(self_, O_POS)), n);
        if !res.is_null() {
            set_off_field(self_, O_POS, off_field(self_, O_POS) + n);
        }
        return res;
    }
    alifRustC_none()
}

unsafe fn reader_raw_read(self_: P, start: *mut std::ffi::c_char, len: i64) -> i64 {
    let mut res: P;
    loop {
        res = alifRustC_rawReadIntoCall(raw(self_), start, len);
        if !res.is_null() || alifRustIO_trapEintr() == 0 {
            break;
        }
    }
    if res.is_null() {
        return -1;
    }
    if res == alifRustC_none() {
        alifRustC_decref(res);
        return -2;
    }
    let n = alifRustC_numberAsSizeT(res, alifRustC_excValueError());
    alifRustC_decref(res);

    if n == -1 && !alifRustC_errOccurred().is_null() {
        return -1;
    }
    if n < 0 || n > len {
        set_err_owned(
            alifRustC_excOSError(),
            format!(
                "اقرا_في() الخام تقوم بإرجاع طول غير صحيح {n} (يجب أن تكون بين 0 و {len})"
            ),
        );
        return -1;
    }
    if n > 0 && off_field(self_, O_ABS_POS) != -1 {
        set_off_field(self_, O_ABS_POS, off_field(self_, O_ABS_POS) + n);
    }
    n
}

unsafe fn reader_read_all(self_: P) -> P {
    let mut current_size = readahead(self_);
    let mut data: P = null_mut();
    let mut tmp: P = null_mut();
    let mut res: P = null_mut();

    if current_size != 0 {
        data = alifRustC_bytesFromStringAndSize(buffer_at(self_, off_field(self_, O_POS)), current_size);
        if data.is_null() {
            return null_mut();
        }
        set_off_field(self_, O_POS, off_field(self_, O_POS) + current_size);
    }
    buffered_reader_reset_buf(self_);

    let mut readall: P = null_mut();
    if alifRustC_getOptionalAttr(raw(self_), id_read_all(), &mut readall) < 0 {
        return read_all_cleanup(res, data, tmp);
    }
    if !readall.is_null() {
        tmp = alifRustC_callNoArgsObj(readall);
        alifRustC_decref(readall);
        if tmp.is_null() {
            return read_all_cleanup(res, data, tmp);
        }
        if tmp != alifRustC_none() && alifRustC_bytesCheck(tmp) == 0 {
            set_err(alifRustC_excTypeError(), MSG_READALL_TYPE);
            return read_all_cleanup(res, data, tmp);
        }
        if current_size == 0 {
            res = tmp;
        } else {
            if tmp != alifRustC_none() && alifRustC_bytesConcat(&mut data, tmp) < 0 {
                return read_all_cleanup(res, data, tmp);
            }
            res = data;
        }
        return read_all_cleanup(res, data, tmp);
    }

    // بلا ReadAll: نداء اقرا() مرارًا (كما في ++C، وجمعه هنا لا يكتمل)
    loop {
        if !data.is_null() {
            alifRustC_decref(data);
            data = null_mut();
        }
        let chunk = alifRustC_callMethodNoArgs(raw(self_), id_read());
        if chunk.is_null() {
            return read_all_cleanup(res, data, tmp);
        }
        if chunk != alifRustC_none() && alifRustC_bytesCheck(chunk) == 0 {
            set_err(alifRustC_excTypeError(), MSG_READ_TYPE);
            alifRustC_decref(chunk);
            return read_all_cleanup(res, data, tmp);
        }
        if chunk == alifRustC_none() || alifRustC_bytesSize(chunk) == 0 {
            if current_size == 0 {
                res = chunk;
            } else {
                // ++C يجمع القطع في قائمة ثم يضع res = tmp، وtmp فارغ هناك.
                res = tmp;
            }
            if chunk != alifRustC_none() {
                alifRustC_decref(chunk);
            }
            return read_all_cleanup(res, data, tmp);
        }
        current_size += alifRustC_bytesSize(chunk);
        if off_field(self_, O_ABS_POS) != -1 {
            set_off_field(self_, O_ABS_POS, off_field(self_, O_ABS_POS) + alifRustC_bytesSize(chunk));
        }
        alifRustC_decref(chunk);
        data = null_mut();
        return read_all_cleanup(res, data, tmp);
    }
}

unsafe fn read_all_cleanup(res: P, data: P, tmp: P) -> P {
    if !res.is_null() {
        alifRustC_incref(res);
    }
    if !data.is_null() {
        alifRustC_decref(data);
    }
    if !tmp.is_null() {
        alifRustC_decref(tmp);
    }
    res
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_read(self_: P, n: i64) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    if n < -1 {
        set_err(alifRustC_excValueError(), MSG_NEGATIVE_READ);
        return null_mut();
    }
    if !check_closed(self_, MSG_READ_CLOSED) {
        return null_mut();
    }

    if n == -1 {
        return reader_read_all(self_);
    }

    let res = reader_read_fast(self_, n);
    if res != alifRustC_none() {
        return res;
    }
    alifRustC_decref(res);
    // readGeneric معلَّقة في ++C، فتعود عدم هنا كما هناك
    alifRustC_none()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_buffered_read1(self_: P, n: i64) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    let mut n = n;
    if n < 0 {
        n = off_field(self_, O_BUFFER_SIZE);
    }
    if !check_closed(self_, MSG_READ1_CLOSED) {
        return null_mut();
    }
    if n == 0 {
        return alifRustC_bytesFromStringAndSize(std::ptr::null(), 0);
    }

    let have = readahead(self_);
    if have > 0 {
        let take = if have < n { have } else { n };
        return reader_read_fast(self_, take);
    }

    let mut res = alifRustC_bytesFromStringAndSize(std::ptr::null(), n);
    if res.is_null() {
        return null_mut();
    }
    if int_field(self_, F_WRITABLE) != 0 {
        let r = flush_and_rewind_unlocked(self_);
        if r.is_null() {
            alifRustC_decref(res);
            return null_mut();
        }
        alifRustC_decref(r);
    }
    buffered_reader_reset_buf(self_);
    let r = reader_raw_read(self_, alifRustC_bytesAsString(res) as *mut std::ffi::c_char, n);
    if r == -1 {
        alifRustC_decref(res);
        return null_mut();
    }
    let r = if r == -2 { 0 } else { r };
    if n > r && alifRustC_bytesResize(&mut res, r) < 0 {
        return null_mut();
    }
    res
}

/* ---- الكاتب ---- */

unsafe fn writer_raw_write(self_: P, start: *mut std::ffi::c_char, len: i64) -> i64 {
    let mut res: P;
    let mut errnum = 0;
    loop {
        res = alifRustC_rawWriteCall(raw(self_), start, len, &mut errnum);
        if !res.is_null() || alifRustIO_trapEintr() == 0 {
            break;
        }
    }
    if res.is_null() {
        return -1;
    }
    if res == alifRustC_none() {
        alifRustC_decref(res);
        alifRustC_setErrno(errnum);
        return -2;
    }
    let n = alifRustC_numberAsSizeT(res, alifRustC_excValueError());
    alifRustC_decref(res);
    if n < 0 || n > len {
        set_err_owned(
            alifRustC_excOSError(),
            format!("اكتب() الخام تقوم بإرجاع طول غير صحيح {n} (يجب أن تكون بين 0 و {len})"),
        );
        return -1;
    }
    if n > 0 && off_field(self_, O_ABS_POS) != -1 {
        set_off_field(self_, O_ABS_POS, off_field(self_, O_ABS_POS) + n);
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_bufferedWriter_flushUnlocked(self_: P) -> P {
    if valid_write_buffer(self_) && off_field(self_, O_WRITE_POS) != off_field(self_, O_WRITE_END) {
        // الإرجاع إلى موضع الخام معطَّل في ++C (الاستدعاء معلَّق هناك)
        let rewind = raw_offset(self_) + (off_field(self_, O_POS) - off_field(self_, O_WRITE_POS));
        let _ = rewind;

        while off_field(self_, O_WRITE_POS) < off_field(self_, O_WRITE_END) {
            let n = writer_raw_write(
                self_,
                buffer_at(self_, off_field(self_, O_WRITE_POS)),
                off_field(self_, O_WRITE_END) - off_field(self_, O_WRITE_POS),
            );
            if n == -1 || n == -2 {
                return null_mut();
            }
            set_off_field(self_, O_WRITE_POS, off_field(self_, O_WRITE_POS) + n);
            set_off_field(self_, O_RAW_POS, off_field(self_, O_WRITE_POS));
        }
    }
    buffered_writer_reset_buf(self_);
    alifRustC_none()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_bufferedWriter_write(
    self_: P,
    buf: *const c_void,
    len: i64,
) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    if is_closed(self_) {
        set_err(alifRustC_excValueError(), MSG_WRITE_CLOSED);
        return null_mut();
    }

    // المسار السريع: البيانات كلها تتسع في المخزن
    if !valid_read_buffer(self_) && !valid_write_buffer(self_) {
        set_off_field(self_, O_POS, 0);
        set_off_field(self_, O_RAW_POS, 0);
    }
    let mut avail = off_field(self_, O_BUFFER_SIZE) - off_field(self_, O_POS);
    if len <= avail && len < off_field(self_, O_BUFFER_SIZE) {
        std::ptr::copy_nonoverlapping(
            buf as *const std::ffi::c_char,
            buffer_at(self_, off_field(self_, O_POS)),
            len as usize,
        );
        if !valid_write_buffer(self_) || off_field(self_, O_WRITE_POS) > off_field(self_, O_POS) {
            set_off_field(self_, O_WRITE_POS, off_field(self_, O_POS));
        }
        adjust_position(self_, off_field(self_, O_POS) + len);
        if off_field(self_, O_POS) > off_field(self_, O_WRITE_END) {
            set_off_field(self_, O_WRITE_END, off_field(self_, O_POS));
        }
        return alifRustC_longFromSizeT(len);
    }

    // أولًا: تفريغ المخزن الحالي
    let res = alifRustIO_bufferedWriter_flushUnlocked(self_);
    if res.is_null() {
        let written = alifRustC_blockingWritten();
        if written.is_null() {
            return null_mut();
        }
        if int_field(self_, F_READABLE) != 0 {
            buffered_reader_reset_buf(self_);
        }
        let move_len = off_field(self_, O_WRITE_END) - off_field(self_, O_WRITE_POS);
        std::ptr::copy(
            buffer_at(self_, off_field(self_, O_WRITE_POS)),
            buffer_ptr(self_),
            move_len as usize,
        );
        set_off_field(self_, O_WRITE_END, off_field(self_, O_WRITE_END) - off_field(self_, O_WRITE_POS));
        set_off_field(self_, O_RAW_POS, off_field(self_, O_RAW_POS) - off_field(self_, O_WRITE_POS));
        set_off_field(self_, O_POS, off_field(self_, O_POS) - off_field(self_, O_WRITE_POS));
        set_off_field(self_, O_WRITE_POS, 0);
        avail = off_field(self_, O_BUFFER_SIZE) - off_field(self_, O_WRITE_END);
        if len <= avail {
            alifRustC_errClear();
            std::ptr::copy_nonoverlapping(
                buf as *const std::ffi::c_char,
                buffer_at(self_, off_field(self_, O_WRITE_END)),
                len as usize,
            );
            set_off_field(self_, O_WRITE_END, off_field(self_, O_WRITE_END) + len);
            set_off_field(self_, O_POS, off_field(self_, O_POS) + len);
            return alifRustC_longFromSizeT(len);
        }
        std::ptr::copy_nonoverlapping(
            buf as *const std::ffi::c_char,
            buffer_at(self_, off_field(self_, O_WRITE_END)),
            avail as usize,
        );
        set_off_field(self_, O_WRITE_END, off_field(self_, O_WRITE_END) + avail);
        set_off_field(self_, O_POS, off_field(self_, O_POS) + avail);
        return null_mut();
    }
    let mut cleared = res;
    alifRustC_clear(&mut cleared);

    let offset = raw_offset(self_);
    if offset != 0 {
        set_off_field(self_, O_RAW_POS, off_field(self_, O_RAW_POS) - offset);
    }

    let mut remaining = len;
    let mut written: i64 = 0;
    while remaining >= off_field(self_, O_BUFFER_SIZE) {
        let n = writer_raw_write(
            self_,
            (buf as *const std::ffi::c_char).offset(written as isize) as *mut std::ffi::c_char,
            len - written,
        );
        if n == -1 {
            return null_mut();
        } else if n == -2 {
            if remaining > off_field(self_, O_BUFFER_SIZE) {
                std::ptr::copy_nonoverlapping(
                    (buf as *const std::ffi::c_char).offset(written as isize),
                    buffer_ptr(self_),
                    off_field(self_, O_BUFFER_SIZE) as usize,
                );
                set_off_field(self_, O_RAW_POS, 0);
                adjust_position(self_, off_field(self_, O_BUFFER_SIZE));
                set_off_field(self_, O_WRITE_END, off_field(self_, O_BUFFER_SIZE));
                return null_mut();
            }
            alifRustC_errClear();
            break;
        }
        written += n;
        remaining -= n;
    }

    if int_field(self_, F_READABLE) != 0 {
        buffered_reader_reset_buf(self_);
    }
    if remaining > 0 {
        std::ptr::copy_nonoverlapping(
            (buf as *const std::ffi::c_char).offset(written as isize),
            buffer_ptr(self_),
            remaining as usize,
        );
        written += remaining;
    }
    set_off_field(self_, O_WRITE_POS, 0);
    set_off_field(self_, O_WRITE_END, remaining);
    adjust_position(self_, remaining);
    set_off_field(self_, O_RAW_POS, 0);

    alifRustC_longFromSizeT(written)
}

/* ---- التهيئة ---- */

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_bufferedReader_init(
    self_: P,
    rawobj: P,
    buffer_size: i64,
) -> i32 {
    set_int_field(self_, F_OK, 0);
    set_int_field(self_, F_DETACHED, 0);

    let state = alifRustC_ioStateByDef(self_);
    if alifRustC_ioBaseCheckReadable(state, rawobj, alifRustC_true()).is_null() {
        return -1;
    }

    set_raw(self_, alifRustC_newref(rawobj));
    set_off_field(self_, O_BUFFER_SIZE, buffer_size);
    set_int_field(self_, F_READABLE, 1);
    set_int_field(self_, F_WRITABLE, 0);

    if buffered_init(self_) < 0 {
        return -1;
    }
    buffered_reader_reset_buf(self_);

    let fast = alifRustC_isType(self_, alifRustC_ioStateReaderType(state)) != 0
        && alifRustC_isType(rawobj, alifRustC_ioStateFileType(state)) != 0;
    set_int_field(self_, F_FAST_CLOSED, if fast { 1 } else { 0 });

    set_int_field(self_, F_OK, 1);
    0
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_bufferedWriter_init(
    self_: P,
    rawobj: P,
    buffer_size: i64,
) -> i32 {
    set_int_field(self_, F_OK, 0);
    set_int_field(self_, F_DETACHED, 0);

    let state = alifRustC_ioStateByDef(self_);
    if alifRustC_ioBaseCheckWritable(state, rawobj, alifRustC_true()).is_null() {
        return -1;
    }

    alifRustC_incref(rawobj);
    let old = raw(self_);
    if old != rawobj {
        set_raw(self_, rawobj);
        if !old.is_null() {
            alifRustC_decref(old);
        }
    }
    set_int_field(self_, F_READABLE, 0);
    set_int_field(self_, F_WRITABLE, 1);

    set_off_field(self_, O_BUFFER_SIZE, buffer_size);
    if buffered_init(self_) < 0 {
        return -1;
    }
    buffered_writer_reset_buf(self_);
    set_off_field(self_, O_POS, 0);

    let fast = alifRustC_isType(self_, alifRustC_ioStateWriterType(state)) != 0
        && alifRustC_isType(rawobj, alifRustC_ioStateFileType(state)) != 0;
    set_int_field(self_, F_FAST_CLOSED, if fast { 1 } else { 0 });

    set_int_field(self_, F_OK, 1);
    0
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_bufferedRandom_init(
    self_: P,
    rawobj: P,
    buffer_size: i64,
) -> i32 {
    set_int_field(self_, F_OK, 0);
    set_int_field(self_, F_DETACHED, 0);

    let state = alifRustC_ioStateByDef(self_);
    if alifRustC_ioBaseCheckSeekable(state, rawobj, alifRustC_true()).is_null() {
        return -1;
    }
    if alifRustC_ioBaseCheckReadable(state, rawobj, alifRustC_true()).is_null() {
        return -1;
    }
    if alifRustC_ioBaseCheckWritable(state, rawobj, alifRustC_true()).is_null() {
        return -1;
    }

    alifRustC_incref(rawobj);
    let old = raw(self_);
    if old != rawobj {
        set_raw(self_, rawobj);
        if !old.is_null() {
            alifRustC_decref(old);
        }
    }
    set_off_field(self_, O_BUFFER_SIZE, buffer_size);
    set_int_field(self_, F_READABLE, 1);
    set_int_field(self_, F_WRITABLE, 1);

    if buffered_init(self_) < 0 {
        return -1;
    }
    buffered_reader_reset_buf(self_);
    buffered_writer_reset_buf(self_);
    set_off_field(self_, O_POS, 0);

    let fast = alifRustC_isType(self_, alifRustC_ioStateRandomType(state)) != 0
        && alifRustC_isType(rawobj, alifRustC_ioStateFileType(state)) != 0;
    set_int_field(self_, F_FAST_CLOSED, if fast { 1 } else { 0 });

    set_int_field(self_, F_OK, 1);
    0
}
