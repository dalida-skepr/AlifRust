//! وحدة التبادل: نقل _IOModule.cpp إلى رست — إنشاء الأنواع، والدالة `افتح`،
//! و`افتح_الشيفرة`.
//!
//! هذا آخر جزء: باستبعاد `_IOModule.o` من الربط لا يبقى من ++C في الوحدة إلا
//! تعريفات الأنواع في io_*_def.cpp (المواضع الثابتة التي تُخزَّن في كائنات ألف).
//!
//! `alifOS_fsPath` يُستدعى كما هو في ++C اليوم؛ نقله إلى رست عملُ عامل posix
//! على فرع آخر، فلا يُلمس هنا.

use super::bridges::*;
use crate::rt::P;
use std::ffi::{c_char, c_void, CStr};
use std::ptr::null_mut;
use std::sync::OnceLock;

const MSG_BAD_FILE: &CStr = c"ملف غير مجدي: ";
const MSG_BAD_MODE: &CStr = c"مُدخل غير صحيح: ";
const MSG_TEXT_AND_BINARY: &CStr = c"can't have text and binary mode at once";
const MSG_ONE_OF_FOUR: &CStr = c"يجب أن يمتلك واحد فقط من هذه الخيارات جديد/قراءة/كتابة/إضافة";
const MSG_BINARY_ENCODING: &CStr = c"binary mode doesn't take an encoding argument";
const MSG_BINARY_ERRORS: &CStr = c"binary mode doesn't take an errors argument";
const MSG_BINARY_NEWLINE: &CStr = c"binary mode doesn't take a newline argument";
const MSG_INVALID_BUFFERING: &CStr = c"invalid buffering size";
const MSG_UNBUFFERED_TEXT: &CStr = c"can't have unbuffered text I/O";
const MSG_UNKNOWN_MODE: &CStr = c"unknown mode: ";

// ترتيب الأنواع في iomodule_exec
const SPEC_NL_DECODER: i32 = 0;
const SPEC_IO_BASE: i32 = 1;
const SPEC_TEXT_IO_BASE: i32 = 2;
const SPEC_BUFFERED_IO_BASE: i32 = 3;
const SPEC_RAW_IO_BASE: i32 = 4;
const SPEC_BUFFERED_WRITER: i32 = 5;
const SPEC_BUFFERED_READER: i32 = 6;
const SPEC_BUFFERED_RANDOM: i32 = 7;
const SPEC_FILE_IO: i32 = 8;
const SPEC_TEXT_IO_WRAPPER: i32 = 9;

static ID_IS_ATTY_OPEN_ONLY: OnceLock<usize> = OnceLock::new();
static ID_BLKSIZE: OnceLock<usize> = OnceLock::new();
static ID_MODE: OnceLock<usize> = OnceLock::new();
static LIT_CLOSE: OnceLock<usize> = OnceLock::new();

#[inline]
unsafe fn id_is_atty_open_only() -> P {
    id(&ID_IS_ATTY_OPEN_ONLY, c"_isAttyOpenOnly")
}
#[inline]
unsafe fn id_blksize() -> P {
    id(&ID_BLKSIZE, c"_blksize")
}
#[inline]
unsafe fn id_mode() -> P {
    id(&ID_MODE, c"Mode")
}
#[inline]
unsafe fn lit_close() -> P {
    lit(&LIT_CLOSE, c"Close")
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

/// `iomodule_exec`: يضيف الثابت، ونوع UnsupportedOperation، ثم الأنواع العشرة.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_module_exec(module: P) -> i32 {
    if alifRustC_moduleAddInt(module, c"DEFAULT_BUFFER_SIZE".as_ptr(), 8 * 1024) < 0 {
        return -1;
    }

    let unsupported = alifRustC_createUnsupportedOperation();
    if unsupported.is_null() {
        return -1;
    }
    if alifRustC_moduleAddObjectRef(module, c"UnsupportedOperation".as_ptr(), unsupported) < 0 {
        return -1;
    }
    if alifRustC_moduleAddObjectRef(
        module,
        c"BlockingIOError".as_ptr(),
        alifRustC_excBlockingIOError(),
    ) < 0 {
        return -1;
    }

    let null_base = null_mut();

    // الأنواع الأساسية
    if alifRustC_moduleAddType(module, alifRustC_ioTypeFromSpec(module, SPEC_NL_DECODER, null_base))
        < 0
    {
        return -1;
    }
    let io_base = alifRustC_ioTypeFromSpec(module, SPEC_IO_BASE, null_base);
    if io_base.is_null() || alifRustC_moduleAddType(module, io_base) < 0 {
        return -1;
    }

    // أبناء قاعدة التبادل
    let text_base = alifRustC_ioTypeFromSpec(module, SPEC_TEXT_IO_BASE, io_base);
    if text_base.is_null() || alifRustC_moduleAddType(module, text_base) < 0 {
        return -1;
    }
    let buffered_base = alifRustC_ioTypeFromSpec(module, SPEC_BUFFERED_IO_BASE, io_base);
    if buffered_base.is_null() || alifRustC_moduleAddType(module, buffered_base) < 0 {
        return -1;
    }
    let raw_base = alifRustC_ioTypeFromSpec(module, SPEC_RAW_IO_BASE, io_base);
    if raw_base.is_null() || alifRustC_moduleAddType(module, raw_base) < 0 {
        return -1;
    }

    // أبناء قاعدة المخزن
    for spec in [SPEC_BUFFERED_WRITER, SPEC_BUFFERED_READER, SPEC_BUFFERED_RANDOM] {
        let t = alifRustC_ioTypeFromSpec(module, spec, buffered_base);
        if t.is_null() || alifRustC_moduleAddType(module, t) < 0 {
            return -1;
        }
    }

    // أبناء الخام والنص
    let file_io = alifRustC_ioTypeFromSpec(module, SPEC_FILE_IO, raw_base);
    if file_io.is_null() || alifRustC_moduleAddType(module, file_io) < 0 {
        return -1;
    }
    let text_wrapper = alifRustC_ioTypeFromSpec(module, SPEC_TEXT_IO_WRAPPER, text_base);
    if text_wrapper.is_null() || alifRustC_moduleAddType(module, text_wrapper) < 0 {
        return -1;
    }

    0
}

/// `_io_openImpl`: تحليل النمط ثم بناء خام/مخزن/غلاف نص.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_open(
    module: P,
    file: P,
    mode: *const c_char,
    buffering: i32,
    encoding: *const c_char,
    errors: *const c_char,
    newline: *const c_char,
    closefd: i32,
    opener: P,
) -> P {
    let mut buffering = buffering;
    let mut encoding = encoding;
    let mut creating = 0;
    let mut reading = 0;
    let mut writing = 0;
    let mut appending = 0;
    let mut updating = 0;
    let mut text = 0;
    let mut binary = 0;
    let mut line_buffering = 0;
    let mut isatty = 0;
    let mut rawmode = [0u8; 6];

    let is_number = alifRustC_numberCheck(file) != 0;
    let mut path_or_fd: P;
    if is_number {
        path_or_fd = alifRustC_newref(file);
    } else {
        path_or_fd = alifRustC_osFsPath(file);
        if path_or_fd.is_null() {
            return null_mut();
        }
    }

    if !is_number && alifRustC_ustrCheck(path_or_fd) == 0 && alifRustC_bytesCheck(path_or_fd) == 0 {
        alifRustC_errFormatRepr(alifRustC_excTypeError(), MSG_BAD_FILE.as_ptr(), file);
        return open_error(null_mut(), path_or_fd, null_mut());
    }

    // تحليل النمط: البايتات كما هي، ومنها الحروف العربية (ج ق ك ض ث)
    let mode_bytes = CStr::from_ptr(mode).to_bytes();
    let mut i = 0usize;
    while i < mode_bytes.len() {
        let c = mode_bytes[i];
        if c == 216 || c == 217 {
            i += 1;
            continue;
        }
        let ok = match c {
            172 | b'x' => {
                creating = 1;
                true
            }
            130 | b'r' => {
                reading = 1;
                true
            }
            131 | b'w' => {
                writing = 1;
                true
            }
            182 | b'a' => {
                appending = 1;
                true
            }
            b'+' => {
                updating = 1;
                true
            }
            b't' => {
                text = 1;
                true
            }
            171 | b'b' => {
                binary = 1;
                true
            }
            _ => false,
        };
        if !ok || mode_bytes[i + 1..].iter().any(|&x| x == c) {
            alifRustC_errFormatString(
                alifRustC_excValueError(),
                MSG_BAD_MODE.as_ptr(),
                mode,
            );
            return open_error(null_mut(), path_or_fd, null_mut());
        }
        i += 1;
    }

    let mut m = 0usize;
    if creating != 0 {
        rawmode[m] = b'x';
        m += 1;
    }
    if reading != 0 {
        rawmode[m] = b'r';
        m += 1;
    }
    if writing != 0 {
        rawmode[m] = b'w';
        m += 1;
    }
    if appending != 0 {
        rawmode[m] = b'a';
        m += 1;
    }
    if updating != 0 {
        rawmode[m] = b'+';
        m += 1;
    }
    rawmode[m] = 0;
    let rawmode_ptr = rawmode.as_ptr() as *const c_char;

    // التحقق من الوسائط
    if text != 0 && binary != 0 {
        set_err(alifRustC_excValueError(), MSG_TEXT_AND_BINARY);
        return open_error(null_mut(), path_or_fd, null_mut());
    }
    if creating + reading + writing + appending > 1 {
        set_err(alifRustC_excValueError(), MSG_ONE_OF_FOUR);
        return open_error(null_mut(), path_or_fd, null_mut());
    }
    if binary != 0 && !encoding.is_null() {
        set_err(alifRustC_excValueError(), MSG_BINARY_ENCODING);
        return open_error(null_mut(), path_or_fd, null_mut());
    }
    if binary != 0 && !errors.is_null() {
        set_err(alifRustC_excValueError(), MSG_BINARY_ERRORS);
        return open_error(null_mut(), path_or_fd, null_mut());
    }
    if binary != 0 && !newline.is_null() {
        set_err(alifRustC_excValueError(), MSG_BINARY_NEWLINE);
        return open_error(null_mut(), path_or_fd, null_mut());
    }

    let state = alifRustC_ioStateByModule(module);

    // الخام
    let raw = alifRustC_callFileIO(
        alifRustC_ioStateFileType(state),
        path_or_fd,
        rawmode_ptr,
        if closefd != 0 { alifRustC_true() } else { alifRustC_false() },
        opener,
    );
    if raw.is_null() {
        return open_error(null_mut(), path_or_fd, null_mut());
    }
    let mut result = raw;
    alifRustC_decref(path_or_fd);
    path_or_fd = null_mut();

    let modeobj = alifRustC_ustrFromString(mode);
    if modeobj.is_null() {
        return open_error(result, null_mut(), null_mut());
    }

    // التخزين المؤقت
    if buffering < 0 {
        let res = alifRustC_callMethodNoArgs(raw, id_is_atty_open_only());
        if res.is_null() {
            return open_error(result, null_mut(), modeobj);
        }
        isatty = alifRustC_isTrue(res);
        alifRustC_decref(res);
        if isatty < 0 {
            return open_error(result, null_mut(), modeobj);
        }
    }

    if buffering == 1 || isatty != 0 {
        buffering = -1;
        line_buffering = 1;
    } else {
        line_buffering = 0;
    }

    if buffering < 0 {
        let blk = alifRustC_getAttr(raw, id_blksize());
        if blk.is_null() {
            return open_error(result, null_mut(), modeobj);
        }
        buffering = alifRustC_longAsInt(blk);
        alifRustC_decref(blk);
        if buffering == -1 && !alifRustC_errOccurred().is_null() {
            return open_error(result, null_mut(), modeobj);
        }
    }
    if buffering < 0 {
        set_err(alifRustC_excValueError(), MSG_INVALID_BUFFERING);
        return open_error(result, null_mut(), modeobj);
    }

    if buffering == 0 {
        if binary == 0 {
            set_err(alifRustC_excValueError(), MSG_UNBUFFERED_TEXT);
            return open_error(result, null_mut(), modeobj);
        }
        alifRustC_decref(modeobj);
        return result;
    }

    // الغلاف المخزن
    let buffered_class = if updating != 0 {
        alifRustC_ioStateRandomType(state)
    } else if creating != 0 || writing != 0 || appending != 0 {
        alifRustC_ioStateWriterType(state)
    } else if reading != 0 {
        alifRustC_ioStateReaderType(state)
    } else {
        alifRustC_errFormatString(alifRustC_excValueError(), MSG_UNKNOWN_MODE.as_ptr(), mode);
        return open_error(result, null_mut(), modeobj);
    };

    let buffer = alifRustC_callBuffered(buffered_class, raw, buffering);
    if buffer.is_null() {
        return open_error(result, null_mut(), modeobj);
    }
    result = buffer;
    alifRustC_decref(raw);

    if binary != 0 {
        alifRustC_decref(modeobj);
        return result;
    }

    // غلاف النص
    let wrapper = alifRustC_callTextWrapper(
        alifRustC_ioStateTextWrapperType(state),
        buffer,
        encoding,
        errors,
        newline,
        if line_buffering != 0 {
            alifRustC_true()
        } else {
            alifRustC_false()
        },
    );
    if wrapper.is_null() {
        return open_error(result, null_mut(), modeobj);
    }
    result = wrapper;
    alifRustC_decref(buffer);

    if alifRustC_setAttr(wrapper, id_mode(), modeobj) < 0 {
        return open_error(result, null_mut(), modeobj);
    }
    alifRustC_decref(modeobj);
    result
}

/// مسار الخطأ: إغلاق ما بُني، مع تمرير الاستثناء الأصلي كما في ++C.
unsafe fn open_error(result: P, path_or_fd: P, modeobj: P) -> P {
    if !result.is_null() {
        let exc = alifRustC_errGetRaisedException();
        let close_result = alifRustC_callMethodNoArgs(result, lit_close());
        alifRustC_chainExceptions1(exc);
        if !close_result.is_null() {
            alifRustC_decref(close_result);
        }
        alifRustC_decref(result);
    }
    if !path_or_fd.is_null() {
        alifRustC_decref(path_or_fd);
    }
    if !modeobj.is_null() {
        alifRustC_decref(modeobj);
    }
    null_mut()
}

/// `_io_openCodeImpl`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_openCode(_module: P, path: P) -> P {
    alifRustC_openCodeObject(path)
}
