//! وحدة التبادل: نقل FileIO.cpp إلى رست.
//!
//! كل المنطق هنا: تحليل نمط الفتح إلى أعلام، وفتح الوصف، وقراءة/كتابة/إزاحة،
//! و`اقرا_الكل` بنمو المخزن كما في ++C. نداءات النظام نفسها (open/read/write/
//! lseek/isatty/fstat/close) تبقى في ++C لأن رست لا يصل إليها بلا مكتبة نظام،
//! والوصول إلى حقول الكائن عبر دوال في io_file_def.cpp حيث يُعرَّف التخطيط.
//!
//! رسائل الخطأ منقولة حرفًا بحرف، بما فيها الرسالة الإنجليزية الوحيدة
//! `I/O operation on closed file` لأن ++C يكتبها هكذا.

use super::bridges::*;
use crate::rt::P;
use std::ffi::{c_void, CStr};
use std::ptr::null_mut;
use std::sync::OnceLock;

const MSG_CLOSED: &CStr = c"I/O operation on closed file";
const MSG_UNBOUNDED_READ: &CStr = c"القراءة غير المحدودة قامت بإرجاع عددا من الثمانيات أكبر من عدد الثمانيات التي يمكن أن يستوعبها كائن ألف";
const MSG_NEGATIVE_FD: &CStr = c"negative file descriptor";

const LARGE_BUFFER_CUTOFF_SIZE: u64 = 65536;

// أعلام الكائن: نفس ترتيب الحقول في FileIO.cpp
const FLAG_CREATED: i32 = 0;
const FLAG_READABLE: i32 = 1;
const FLAG_WRITABLE: i32 = 2;
const FLAG_APPENDING: i32 = 3;
const FLAG_SEEKABLE: i32 = 4;
const FLAG_CLOSEFD: i32 = 5;
const FLAG_FINALIZING: i32 = 6;

// أعلام الفتح
const OF_RDONLY: i32 = 0;
const OF_WRONLY: i32 = 1;
const OF_RDWR: i32 = 2;
const OF_CREAT: i32 = 3;
const OF_EXCL: i32 = 4;
const OF_TRUNC: i32 = 5;
const OF_APPEND: i32 = 6;
const OF_CLOEXEC: i32 = 7;
const OF_BINARY: i32 = 8;

// قيم errno
const EINTR_CODE: i32 = 0;
const EAGAIN_CODE: i32 = 1;
const ESPIPE_CODE: i32 = 2;
const EBADF_CODE: i32 = 3;
const EISDIR_CODE: i32 = 4;

// whence
const SEEK_SET_: i32 = 0;
const SEEK_CUR_: i32 = 1;
const SEEK_END_: i32 = 2;

static LIT_NAME: OnceLock<usize> = OnceLock::new();

#[inline]
unsafe fn lit_name() -> P {
    lit(&LIT_NAME, c"Name")
}

#[inline]
unsafe fn set_err(exc: P, message: &CStr) {
    alifRustC_errSetString(exc, message.as_ptr());
}

unsafe fn err_closed() -> P {
    set_err(alifRustC_excValueError(), MSG_CLOSED);
    null_mut()
}

/* ---- حالة الكائن، عبر دوال التخطيط في io_file_def.cpp ---- */

unsafe fn fd(self_: P) -> i32 {
    *alifRustC_fileIO_fd(self_)
}

unsafe fn set_fd(self_: P, value: i32) {
    *alifRustC_fileIO_fd(self_) = value;
}

unsafe fn flag(self_: P, which: i32) -> i32 {
    alifRustC_fileIO_flag(self_, which)
}

unsafe fn set_flag(self_: P, which: i32, value: i32) {
    alifRustC_fileIO_setFlag(self_, which, value);
}

unsafe fn stat_at_open(self_: P) -> *mut c_void {
    *alifRustC_fileIO_stat(self_)
}

unsafe fn set_stat_at_open(self_: P, value: *mut c_void) {
    *alifRustC_fileIO_stat(self_) = value;
}

/* ---- الإغلاق الداخلي ---- */

unsafe fn internal_close(self_: P) -> i32 {
    let mut err: i32 = 0;
    let mut save_errno: i32 = 0;
    if fd(self_) >= 0 {
        let f = fd(self_);
        set_fd(self_, -1);
        err = alifRustC_closeFd(f, &mut save_errno);
    }
    let stat = stat_at_open(self_);
    if !stat.is_null() {
        alifRustC_statFree(stat);
    }
    set_stat_at_open(self_, null_mut());
    if err < 0 {
        alifRustC_setErrno(save_errno);
        return -1;
    }
    0
}

/// `_alifFileIO_closed`: الوصف مغلق إذا كان fd سالبًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_closed(self_: P) -> i32 {
    if fd(self_) < 0 {
        1
    } else {
        0
    }
}

/// `fileIO_deallocWarn`: لا تحذير في ++C اليوم، والدالة تبقى للإرجاع فقط.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_deallocWarn(self_: P, _source: P) -> P {
    if fd(self_) >= 0 && flag(self_, FLAG_CLOSEFD) != 0 {
        let exc = alifRustC_errGetRaisedException();
        alifRustC_setRaisedException(exc);
    }
    alifRustC_none()
}

/// `_ioFileIO_closeImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_close(self_: P, cls: P) -> P {
    let res = alifRustC_rawIOBaseClose(cls, self_);
    if flag(self_, FLAG_CLOSEFD) == 0 {
        set_fd(self_, -1);
        return res;
    }

    let mut exc: P = null_mut();
    if res.is_null() {
        exc = alifRustC_errGetRaisedException();
    }
    if flag(self_, FLAG_FINALIZING) != 0 {
        let r = alifRustIO_fileIO_deallocWarn(self_, self_);
        if !r.is_null() {
            alifRustC_decref(r);
        } else {
            alifRustC_errClear();
        }
    }
    let rc = internal_close(self_);
    if res.is_null() {
        alifRustC_chainExceptions1(exc);
    }
    if rc < 0 {
        let mut cleared = res;
        alifRustC_clear(&mut cleared);
        return null_mut();
    }
    res
}

/// `fileio_new`: تخصيص الكائن وتصفير حالته.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_new(typ: P, _args: P, _kwds: P) -> P {
    let self_ = alifRustC_typeAlloc(typ, 0);
    if self_.is_null() {
        return null_mut();
    }
    set_fd(self_, -1);
    set_flag(self_, FLAG_CREATED, 0);
    set_flag(self_, FLAG_READABLE, 0);
    set_flag(self_, FLAG_WRITABLE, 0);
    set_flag(self_, FLAG_APPENDING, 0);
    set_flag(self_, FLAG_SEEKABLE, -1);
    set_stat_at_open(self_, null_mut());
    set_flag(self_, FLAG_CLOSEFD, 1);
    self_
}

/// `_ioFileIO___init__Impl`: تحليل النمط، ثم فتح الوصف أو استعمال الموصوف.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_init(
    self_: P,
    nameobj: P,
    mode: *const std::ffi::c_char,
    closefd: i32,
    opener: P,
) -> i32 {
    let mut stringobj: P = null_mut();
    let mut fd_is_own = 0;

    if fd(self_) >= 0 {
        if flag(self_, FLAG_CLOSEFD) != 0 {
            if internal_close(self_) < 0 {
                return -1;
            }
        } else {
            set_fd(self_, -1);
        }
    }

    // تحذير "bool كوصف ملف" معطَّل في ++C
    let mut file_fd = alifRustC_longAsInt(nameobj);
    if file_fd < 0 {
        if alifRustC_errOccurred().is_null() {
            set_err(alifRustC_excValueError(), MSG_NEGATIVE_FD);
            return -1;
        }
        alifRustC_errClear();
    }

    let mut name_ptr: *const std::ffi::c_char = std::ptr::null();
    if file_fd < 0 {
        if alifRustC_uStrFsConverter(nameobj, &mut stringobj) == 0 {
            return -1;
        }
        name_ptr = alifRustC_bytesAsString(stringobj);
    }

    let mut rwa = 0;
    let mut plus = 0;
    let mut flags: i32 = 0;

    let mode_bytes = CStr::from_ptr(mode).to_bytes();
    for &c in mode_bytes {
        match c {
            b'x' => {
                if rwa != 0 {
                    return init_error(self_, fd_is_own, stringobj);
                }
                rwa = 1;
                set_flag(self_, FLAG_CREATED, 1);
                set_flag(self_, FLAG_WRITABLE, 1);
                flags |= alifRustC_oflag(OF_EXCL) | alifRustC_oflag(OF_CREAT);
            }
            b'r' => {
                if rwa != 0 {
                    return init_error(self_, fd_is_own, stringobj);
                }
                rwa = 1;
                set_flag(self_, FLAG_READABLE, 1);
            }
            b'w' => {
                if rwa != 0 {
                    return init_error(self_, fd_is_own, stringobj);
                }
                rwa = 1;
                set_flag(self_, FLAG_WRITABLE, 1);
                flags |= alifRustC_oflag(OF_CREAT) | alifRustC_oflag(OF_TRUNC);
            }
            b'a' => {
                if rwa != 0 {
                    return init_error(self_, fd_is_own, stringobj);
                }
                rwa = 1;
                set_flag(self_, FLAG_WRITABLE, 1);
                set_flag(self_, FLAG_APPENDING, 1);
                flags |= alifRustC_oflag(OF_APPEND) | alifRustC_oflag(OF_CREAT);
            }
            b'b' => {}
            b'+' => {
                if plus != 0 {
                    return init_error(self_, fd_is_own, stringobj);
                }
                set_flag(self_, FLAG_READABLE, 1);
                set_flag(self_, FLAG_WRITABLE, 1);
                plus = 1;
            }
            _ => {
                return init_error(self_, fd_is_own, stringobj);
            }
        }
    }

    if rwa == 0 {
        return init_error(self_, fd_is_own, stringobj);
    }

    if flag(self_, FLAG_READABLE) != 0 && flag(self_, FLAG_WRITABLE) != 0 {
        flags |= alifRustC_oflag(OF_RDWR);
    } else if flag(self_, FLAG_READABLE) != 0 {
        flags |= alifRustC_oflag(OF_RDONLY);
    } else {
        flags |= alifRustC_oflag(OF_WRONLY);
    }

    flags |= alifRustC_oflag(OF_BINARY);
    flags |= alifRustC_oflag(OF_CLOEXEC);

    if file_fd >= 0 {
        set_fd(self_, file_fd);
        set_flag(self_, FLAG_CLOSEFD, closefd);
    } else {
        set_flag(self_, FLAG_CLOSEFD, 1);
        if closefd == 0 {
            // رسالة الخطأ معطَّلة في ++C: يخرج بلا خطأ مرفوع
            return init_error(self_, fd_is_own, stringobj);
        }

        alifRustC_setErrno(0);
        if opener == alifRustC_none() {
            loop {
                let mut err = 0;
                let new_fd = alifRustC_openPath(name_ptr, flags, &mut err);
                set_fd(self_, new_fd);
                if !(new_fd < 0 && err == alifRustC_errnoCode(EINTR_CODE)) {
                    break;
                }
            }
            if fd(self_) < 0 {
                alifRustC_setFromErrnoWithFilenameObject(alifRustC_excOSError(), nameobj);
                return init_error(self_, fd_is_own, stringobj);
            }
        } else {
            let fdobj = alifRustC_callFunctionOi(opener, nameobj, flags);
            if fdobj.is_null() {
                return init_error(self_, fd_is_own, stringobj);
            }
            if alifRustC_longCheckObj(fdobj) == 0 {
                alifRustC_decref(fdobj);
                return init_error(self_, fd_is_own, stringobj);
            }
            set_fd(self_, alifRustC_longAsInt(fdobj));
            alifRustC_decref(fdobj);
            if fd(self_) < 0 {
                return init_error(self_, fd_is_own, stringobj);
            }
        }
        fd_is_own = 1;
    }

    let old_stat = stat_at_open(self_);
    if !old_stat.is_null() {
        alifRustC_statFree(old_stat);
    }
    let new_stat = alifRustC_statAlloc();
    set_stat_at_open(self_, new_stat);
    if new_stat.is_null() {
        return init_error(self_, fd_is_own, stringobj);
    }
    if alifRustC_fstatNoraise(fd(self_), new_stat) < 0 {
        if alifRustC_errnoCode(EBADF_CODE) == alifRustC_errno() {
            // EBADF: يبقى الخطأ كما هو في ++C (لا رسالة مرفوعة)
            return init_error(self_, fd_is_own, stringobj);
        }
        alifRustC_statFree(new_stat);
        set_stat_at_open(self_, null_mut());
    } else if alifRustC_statIsDir(new_stat) != 0 {
        alifRustC_setErrno(alifRustC_errnoCode(EISDIR_CODE));
        alifRustC_setFromErrnoWithFilenameObject(alifRustC_excOSError(), nameobj);
        return init_error(self_, fd_is_own, stringobj);
    }

    if alifRustC_setAttr(self_, lit_name(), nameobj) < 0 {
        return init_error(self_, fd_is_own, stringobj);
    }

    if flag(self_, FLAG_APPENDING) != 0 {
        let pos = portable_lseek(self_, null_mut(), SEEK_END_, 1);
        if pos.is_null() {
            return init_error(self_, fd_is_own, stringobj);
        }
        alifRustC_decref(pos);
    }

    if !stringobj.is_null() {
        alifRustC_decref(stringobj);
    }
    0
}

/// مسار الخطأ المشترك في `__init__`: يغلق ما فُتح، ويحرّر الوصف غير المملوك.
unsafe fn init_error(self_: P, fd_is_own: i32, stringobj: P) -> i32 {
    if fd_is_own == 0 {
        set_fd(self_, -1);
    }
    if fd(self_) >= 0 {
        let exc = alifRustC_errGetRaisedException();
        internal_close(self_);
        alifRustC_chainExceptions1(exc);
    }
    let stat = stat_at_open(self_);
    if !stat.is_null() {
        alifRustC_statFree(stat);
    }
    set_stat_at_open(self_, null_mut());
    if !stringobj.is_null() {
        alifRustC_decref(stringobj);
    }
    -1
}

/// `portable_lseek`: الإزاحة مع تسجيل خاصية الإزاحة عند أول نجاح.
unsafe fn portable_lseek(self_: P, pos_obj: P, whence: i32, suppress_pipe_error: i32) -> P {
    let mut pos: i64 = 0;
    if !pos_obj.is_null() {
        pos = alifRustC_longAsLongLong(pos_obj);
        if !alifRustC_errOccurred().is_null() {
            return null_mut();
        }
    }

    let mut res = alifRustC_lseekFd(fd(self_), pos, whence);
    if flag(self_, FLAG_SEEKABLE) < 0 {
        set_flag(self_, FLAG_SEEKABLE, if res >= 0 { 1 } else { 0 });
    }
    if res < 0 {
        if suppress_pipe_error != 0 && alifRustC_errno() == alifRustC_errnoCode(ESPIPE_CODE) {
            res = 0;
        }
    }
    alifRustC_longFromLongLong(res)
}

/// `_ioFileIO_filenoImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_fileno(self_: P) -> P {
    if fd(self_) < 0 {
        return err_closed();
    }
    alifRustC_longFromLong(fd(self_) as i64)
}

/// `_ioFileIO_readableImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_readable(self_: P) -> P {
    if fd(self_) < 0 {
        return err_closed();
    }
    alifRustC_boolFromLong(flag(self_, FLAG_READABLE) as i64)
}

/// `_ioFileIO_writableImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_writable(self_: P) -> P {
    if fd(self_) < 0 {
        return err_closed();
    }
    alifRustC_boolFromLong(flag(self_, FLAG_WRITABLE) as i64)
}

/// `_ioFileIO_seekableImpl`: يسأل النظام مرة واحدة ثم يتذكر.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_seekable(self_: P) -> P {
    if fd(self_) < 0 {
        return err_closed();
    }
    if flag(self_, FLAG_SEEKABLE) < 0 {
        let pos = portable_lseek(self_, null_mut(), SEEK_CUR_, 0);
        if pos.is_null() {
            alifRustC_errClear();
        } else {
            alifRustC_decref(pos);
        }
    }
    alifRustC_boolFromLong(flag(self_, FLAG_SEEKABLE) as i64)
}

/// `_ioFileIO_readintoImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_readinto(
    self_: P,
    _cls: P,
    buf: *mut c_void,
    len: i64,
) -> P {
    if fd(self_) < 0 {
        return err_closed();
    }
    // فحص قابلية القراءة معطَّل في ++C (err_mode معلَّق)

    let mut err: i32 = 0;
    let n = alifRustC_readFd(fd(self_), buf, len, &mut err);
    if n == -1 {
        if err == alifRustC_errnoCode(EAGAIN_CODE) {
            alifRustC_errClear();
            return alifRustC_none();
        }
        return null_mut();
    }
    alifRustC_longFromSizeT(n)
}

/// `new_bufferSize`: نمو المخزن كما في ++C.
unsafe fn new_buffer_size(current: u64) -> u64 {
    let addend = if current > LARGE_BUFFER_CUTOFF_SIZE {
        current >> 3
    } else {
        256 + current
    };
    let addend = if addend < alifRustC_smallChunk() as u64 {
        alifRustC_smallChunk() as u64
    } else {
        addend
    };
    addend + current
}

/// `_ioFileIO_readallImpl`: يقرأ حتى النهاية بنمو المخزن.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_readall(self_: P) -> P {
    if fd(self_) < 0 {
        return err_closed();
    }

    let mut end: i64 = -1;
    let stat = stat_at_open(self_);
    if !stat.is_null() && alifRustC_statSize(stat) < alifRustC_readMax() {
        end = alifRustC_statSize(stat);
    }

    let mut bufsize: u64;
    if end <= 0 {
        bufsize = alifRustC_smallChunk() as u64;
    } else {
        if end > alifRustC_readMax() - 1 {
            bufsize = alifRustC_readMax() as u64;
        } else {
            bufsize = (end as u64) + 1;
        }
        if bufsize > LARGE_BUFFER_CUTOFF_SIZE {
            let pos = alifRustC_lseekFd(fd(self_), 0, SEEK_CUR_);
            if end >= pos && pos >= 0 && (end - pos) < (alifRustC_readMax() - 1) {
                bufsize = ((end - pos) as u64) + 1;
            }
        }
    }

    let mut result = alifRustC_bytesFromStringAndSize(std::ptr::null(), bufsize as i64);
    if result.is_null() {
        return null_mut();
    }

    let mut bytes_read: i64 = 0;
    loop {
        if bytes_read >= bufsize as i64 {
            bufsize = new_buffer_size(bytes_read as u64);
            if bufsize > alifRustC_sizeTMax() as u64 || bufsize == 0 {
                set_err(alifRustC_excOverflowError(), MSG_UNBOUNDED_READ);
                alifRustC_decref(result);
                return null_mut();
            }
            if alifRustC_bytesSize(result) < bufsize as i64
                && alifRustC_bytesResize(&mut result, bufsize as i64) < 0
            {
                return null_mut();
            }
        }

        let mut err: i32 = 0;
        let n = alifRustC_readFd(
            fd(self_),
            alifRustC_bytesAsString(result).add(bytes_read as usize) as *mut c_void,
            (bufsize as i64) - bytes_read,
            &mut err,
        );

        if n == 0 {
            break;
        }
        if n == -1 {
            if err == alifRustC_errnoCode(EAGAIN_CODE) {
                alifRustC_errClear();
                if bytes_read > 0 {
                    break;
                }
                alifRustC_decref(result);
                return alifRustC_none();
            }
            alifRustC_decref(result);
            return null_mut();
        }
        bytes_read += n;
    }

    if alifRustC_bytesSize(result) > bytes_read
        && alifRustC_bytesResize(&mut result, bytes_read) < 0
    {
        return null_mut();
    }
    result
}

/// `_ioFileIO_writeImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_write(
    self_: P,
    _cls: P,
    buf: *const c_void,
    len: i64,
) -> P {
    if fd(self_) < 0 {
        return err_closed();
    }
    // فحص قابلية الكتابة معطَّل في ++C (err_mode معلَّق)

    let mut err: i32 = 0;
    let n = alifRustC_writeFd(fd(self_), buf, len, &mut err);
    if n < 0 {
        if err == alifRustC_errnoCode(EAGAIN_CODE) {
            alifRustC_errClear();
            return alifRustC_none();
        }
        return null_mut();
    }
    alifRustC_longFromSizeT(n)
}

/// `_ioFileIO_isAttyImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_isAtty(self_: P) -> P {
    if fd(self_) < 0 {
        return err_closed();
    }
    alifRustC_boolFromLong(alifRustC_isattyFd(fd(self_)) as i64)
}

/// `_ioFileIO_isAttyOpenOnly`: الملف العادي ليس طرفية.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_isAttyOpenOnly(self_: P, _ignored: P) -> P {
    let stat = stat_at_open(self_);
    if !stat.is_null() && alifRustC_statIsChr(stat) == 0 {
        return alifRustC_false();
    }
    alifRustIO_fileIO_isAtty(self_)
}

/// `fileIO_getClosed`: كائن وصف سالب يعني مغلقًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_getClosed(self_: P) -> P {
    alifRustC_boolFromLong(if fd(self_) < 0 { 1 } else { 0 })
}

/// `fileIO_getBlkSize`: حجم الكتلة من stat إن وُجد، وإلا الحجم الافتراضي.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_fileIO_getBlkSize(self_: P) -> P {
    let stat = stat_at_open(self_);
    if !stat.is_null() {
        let blk = alifRustC_statBlkSize(stat);
        if blk > 1 {
            return alifRustC_longFromLong(blk);
        }
    }
    alifRustC_longFromLong(alifRustC_defaultBufferSize() as i64)
}
