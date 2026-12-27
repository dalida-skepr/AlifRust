//! وحدة التبادل: نقل TextIO.cpp إلى رست — مفكك نهاية السطر المتزايد، وقاعدة
//! النص، وغلاف النص.
//!
//! محددات النص (kind/data/read/write) تُجسر كدوال وصول محضة، ومنطق البحث عن
//! نهاية السطر والترجمة هنا وحده، فلا تتكرر قاعدة تمثيل النص.
//!
//! سلوك ++C مُنقَل كما هو، ومنه موضعان معروفان: `_textIOWrapper_decode` يمرّر
//! صنف المفكك بدل كائنه (العيب ١٣ في عيوب-الـ-C++-الأصلية.md)، والمفكك يتجاهل
//! `decoder` المضبوط ويفكّ كأنه UTF-8 دائمًا. النقل يعيد هذا عمدًا لأن بوابة
//! التكافؤ تقارن بالمرجع.

use super::bridges::*;
use crate::io::buffered::alifRustIO_trapEintr;
use crate::rt::P;
use std::ffi::{c_char, c_void, CStr};
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

const MSG_NOT_INIT_DECODER: &CStr = c"IncrementalNewlineDecoder.__init__() not called";
const MSG_UNINIT: &CStr = c"I/O operation on uninitialized object";
const MSG_DETACHED: &CStr = c"underlying buffer has been detached";
const MSG_CLOSED: &CStr = c"عملية تبادل على ملف مغلق";
const MSG_NO_ENCODING: &CStr = c"لم يستطع تحديد ترميز إفتراضي";

const SEEN_CR: i32 = 1;
const SEEN_LF: i32 = 2;
const SEEN_CRLF: i32 = 4;
const SEEN_ALL: i32 = SEEN_CR | SEEN_LF | SEEN_CRLF;

const D_PENDINGCR: i32 = 0;
const D_TRANSLATE: i32 = 1;
const D_SEENNL: i32 = 2;

const T_OK: i32 = 0;
const T_DETACHED: i32 = 1;
const T_LINE_BUFFERING: i32 = 2;
const T_WRITE_THROUGH: i32 = 3;
const T_READ_UNIVERSAL: i32 = 4;
const T_READ_TRANSLATE: i32 = 5;
const T_WRITE_TRANSLATE: i32 = 6;
const T_SEEKABLE: i32 = 7;
const T_HAS_READ1: i32 = 8;
const T_TELLING: i32 = 9;
const T_FINALIZING: i32 = 10;
const T_ENCODING_SOS: i32 = 11;
const T_ENCODE_FUNC: i32 = 12;

const O_CHUNK_SIZE: i32 = 0;
const O_DECODED_USED: i32 = 1;
const O_PENDING_COUNT: i32 = 2;

static ID_STRICT: OnceLock<usize> = OnceLock::new();
static ID_CLOSED: OnceLock<usize> = OnceLock::new();
static ID_SEEKABLE: OnceLock<usize> = OnceLock::new();
static ID_READABLE: OnceLock<usize> = OnceLock::new();
static ID_WRITABLE: OnceLock<usize> = OnceLock::new();
static ID_ENCODE: OnceLock<usize> = OnceLock::new();
static ID_READ1: OnceLock<usize> = OnceLock::new();
static ID_READ: OnceLock<usize> = OnceLock::new();
static LIT_RAW: OnceLock<usize> = OnceLock::new();
static ID_RESET: OnceLock<usize> = OnceLock::new();
static ID_FILENO: OnceLock<usize> = OnceLock::new();
static ID_DEALLOC_WARN: OnceLock<usize> = OnceLock::new();
static LIT_WRITE: OnceLock<usize> = OnceLock::new();
static LIT_FLUSH: OnceLock<usize> = OnceLock::new();
static LIT_CLOSE: OnceLock<usize> = OnceLock::new();
static LIT_UTF8: OnceLock<usize> = OnceLock::new();
static LIT_READ: OnceLock<usize> = OnceLock::new();

#[inline]
unsafe fn id_strict() -> P {
    id(&ID_STRICT, c"strict")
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
unsafe fn id_encode() -> P {
    id(&ID_ENCODE, c"Encode")
}
#[inline]
unsafe fn id_read1() -> P {
    id(&ID_READ1, c"Read1")
}
#[inline]
unsafe fn id_read() -> P {
    id(&ID_READ, c"Read")
}
#[inline]
unsafe fn lit_raw() -> P {
    lit(&LIT_RAW, c"Raw")
}
#[inline]
unsafe fn id_reset() -> P {
    id(&ID_RESET, c"Reset")
}
#[inline]
unsafe fn id_fileno() -> P {
    id(&ID_FILENO, c"Fileno")
}
#[inline]
unsafe fn id_dealloc_warn() -> P {
    id(&ID_DEALLOC_WARN, c"_deallocWarn")
}
#[inline]
unsafe fn lit_write() -> P {
    lit(&LIT_WRITE, c"Write")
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
unsafe fn lit_read() -> P {
    lit(&LIT_READ, c"Read")
}
#[inline]
unsafe fn lit_utf8() -> P {
    lit(&LIT_UTF8, c"utf_8")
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

unsafe fn type_name_200(o: P) -> String {
    let p = alifRustC_typeName(o);
    if p.is_null() {
        return String::new();
    }
    let bytes = CStr::from_ptr(p).to_bytes();
    let cut = bytes.len().min(200);
    String::from_utf8_lossy(&bytes[..cut]).into_owned()
}

/* ---- محددات النص ---- */

/// قراءة محرف من المخزن؛ ما بعد النهاية يُقرأ صفرًا كما يفعل ++C مع
/// النص المنتهي بصفر.
unsafe fn read_char(kind: i32, data: *const u8, index: i64, len: i64) -> u32 {
    if index >= len {
        return 0;
    }
    alifRustC_ustrRead(kind, data as *const c_void, index)
}

/// `find_controlChar`: أول موضع فيه المحرف، أو nullptr.
unsafe fn find_control_char(kind: i32, s: *const u8, end: *const u8, ch: u32) -> *const u8 {
    if kind == 1 {
        let len = end.offset_from(s) as usize;
        let slice = std::slice::from_raw_parts(s, len);
        return match slice.iter().position(|&b| b as u32 == ch) {
            Some(i) => s.add(i),
            None => null(),
        };
    }
    let step = kind as usize;
    let mut p = s;
    loop {
        while alifRustC_ustrRead(kind, p as *const c_void, 0) > ch {
            p = p.add(step);
        }
        if alifRustC_ustrRead(kind, p as *const c_void, 0) == ch {
            return p;
        }
        if p == end {
            return null();
        }
        p = p.add(step);
    }
}

/// `_alifIO_findLineEnding`: موضع نهاية السطر، أو -1 مع عدد المحارف المستهلكة.
unsafe fn find_line_ending(
    translated: i32,
    universal: i32,
    readnl: P,
    kind: i32,
    start: *const u8,
    end: *const u8,
    consumed: &mut i64,
) -> i64 {
    let len = (end.offset_from(start) as i64) / (kind as i64);

    if translated != 0 {
        let pos = find_control_char(kind, start, end, b'\n' as u32);
        if !pos.is_null() {
            return (pos.offset_from(start) as i64) / (kind as i64) + 1;
        }
        *consumed = len;
        return -1;
    } else if universal != 0 {
        let step = kind as usize;
        let mut s = start;
        loop {
            while alifRustC_ustrRead(kind, s as *const c_void, 0) > b'\r' as u32 {
                s = s.add(step);
            }
            if s >= end {
                *consumed = len;
                return -1;
            }
            let ch = alifRustC_ustrRead(kind, s as *const c_void, 0);
            s = s.add(step);
            if ch == b'\n' as u32 {
                return (s.offset_from(start) as i64) / (kind as i64);
            }
            if ch == b'\r' as u32 {
                if alifRustC_ustrRead(kind, s as *const c_void, 0) == b'\n' as u32 {
                    return (s.offset_from(start) as i64) / (kind as i64) + 1;
                } else {
                    return (s.offset_from(start) as i64) / (kind as i64);
                }
            }
        }
    } else {
        // نمط غير شامل: نهاية السطر المضبوطة صراحةً
        let readnl_len = alifRustC_ustrLen(readnl);
        let nl = alifRustC_ustr1ByteData(readnl) as *const u8;
        if readnl_len == 1 {
            let pos = find_control_char(kind, start, end, *nl as u32);
            if !pos.is_null() {
                return (pos.offset_from(start) as i64) / (kind as i64) + 1;
            }
            *consumed = len;
            return -1;
        }
        let mut s = start;
        let mut e = end.offset(-((readnl_len - 1) * (kind as i64)) as isize);
        if e < s {
            e = s;
        }
        while s < e {
            let pos = find_control_char(kind, s, end, *nl as u32);
            if pos.is_null() || pos >= e {
                break;
            }
            let mut i = 1;
            while i < readnl_len {
                if alifRustC_ustrRead(kind, pos as *const c_void, i) != *nl.offset(i as isize) as u32 {
                    break;
                }
                i += 1;
            }
            if i == readnl_len {
                return (pos.offset_from(start) as i64) / (kind as i64) + readnl_len;
            }
            s = pos.add(kind as usize);
        }
        let pos = find_control_char(kind, e, end, *nl as u32);
        if pos.is_null() {
            *consumed = len;
        } else {
            *consumed = (pos.offset_from(start) as i64) / (kind as i64);
        }
        return -1;
    }
}

/* ---- مفكك نهاية السطر المتزايد ---- */

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_nlDecoder_init(
    self_: P,
    decoder: P,
    translate: i32,
    errors: P,
) -> i32 {
    let errors = if errors.is_null() {
        id_strict()
    } else {
        alifRustC_newref(errors)
    };
    let old_errors = *alifRustC_nlDecoder_errors(self_);
    *alifRustC_nlDecoder_errors(self_) = errors;
    if !old_errors.is_null() {
        alifRustC_decref(old_errors);
    }
    let old_decoder = *alifRustC_nlDecoder_decoder(self_);
    *alifRustC_nlDecoder_decoder(self_) = alifRustC_newref(decoder);
    if !old_decoder.is_null() {
        alifRustC_decref(old_decoder);
    }
    alifRustC_nlDecoder_setInt(self_, D_TRANSLATE, if translate != 0 { 1 } else { 0 });
    alifRustC_nlDecoder_setInt(self_, D_SEENNL, 0);
    alifRustC_nlDecoder_setInt(self_, D_PENDINGCR, 0);
    0
}

/// `check_decoded`: الناتج يجب أن يكون نصًا.
unsafe fn check_decoded(decoded: P) -> i32 {
    if decoded.is_null() {
        return -1;
    }
    if alifRustC_ustrCheck(decoded) == 0 {
        let name = type_name_200(decoded);
        set_err_owned(
            alifRustC_excTypeError(),
            format!("decoder should return a string result, not '{name}'"),
        );
        alifRustC_decref(decoded);
        return -1;
    }
    0
}

/// `_alifIncrementalNewlineDecoder_decode` — نفس الخطوات، ومنها تجاهل المفكك.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_nlDecoder_decode(self_: P, input: P, is_final: i32) -> P {
    let mut output = alifRustC_decodeUtf8FromBuffer(input, is_final);
    if check_decoded(output) < 0 {
        return null_mut();
    }

    let mut output_len = alifRustC_ustrLen(output);
    let mut pendingcr = alifRustC_nlDecoder_int(self_, D_PENDINGCR);

    if is_final == 0 && output_len > 0 {
        let kind = alifRustC_ustrKind(output);
        let data = alifRustC_ustrData(output) as *const u8;
        if read_char(kind, data, output_len - 1, output_len) == b'\r' as u32 {
            let modified = alifRustC_ustrSubString(output, 0, output_len - 1);
            if modified.is_null() {
                alifRustC_decref(output);
                return null_mut();
            }
            alifRustC_decref(output);
            output = modified;
            pendingcr = 1;
        }
    }
    alifRustC_nlDecoder_setInt(self_, D_PENDINGCR, pendingcr);

    let len = alifRustC_ustrLen(output);
    if len == 0 {
        return output;
    }

    let kind = alifRustC_ustrKind(output);
    let data = alifRustC_ustrData(output) as *const u8;
    let bytes = std::slice::from_raw_parts(data, (kind as i64 * len) as usize);
    let mut seennl = alifRustC_nlDecoder_int(self_, D_SEENNL);
    let translate = alifRustC_nlDecoder_int(self_, D_TRANSLATE);

    let only_if = if seennl == SEEN_LF || seennl == 0 {
        !bytes.iter().any(|&b| b == b'\r')
    } else {
        false
    };

    if only_if {
        if seennl == 0 && bytes.iter().any(|&b| b == b'\n') {
            if kind == 1 {
                seennl |= SEEN_LF;
            } else {
                let mut i: i64 = 0;
                loop {
                    while read_char(kind, data, i, len) > b'\n' as u32 {
                        i += 1;
                    }
                    let c = read_char(kind, data, i, len);
                    i += 1;
                    if c == b'\n' as u32 {
                        seennl |= SEEN_LF;
                        break;
                    }
                    if i >= len {
                        break;
                    }
                }
            }
        }
    } else if translate == 0 {
        if seennl != SEEN_ALL {
            let mut i: i64 = 0;
            loop {
                while read_char(kind, data, i, len) > b'\r' as u32 {
                    i += 1;
                }
                let c = read_char(kind, data, i, len);
                i += 1;
                if c == b'\n' as u32 {
                    seennl |= SEEN_LF;
                } else if c == b'\r' as u32 {
                    if read_char(kind, data, i, len) == b'\n' as u32 {
                        seennl |= SEEN_CRLF;
                        i += 1;
                    } else {
                        seennl |= SEEN_CR;
                    }
                }
                if i >= len {
                    break;
                }
                if seennl == SEEN_ALL {
                    break;
                }
            }
        }
    } else {
        let translated = alifRustC_memAlloc(kind as i64 * len) as *mut u8;
        if translated.is_null() {
            alifRustC_decref(output);
            return null_mut();
        }
        let mut input_i: i64 = 0;
        let mut out_i: i64 = 0;
        loop {
            let mut c;
            loop {
                c = read_char(kind, data, input_i, len);
                input_i += 1;
                if c <= b'\r' as u32 {
                    break;
                }
                alifRustC_ustrWrite(kind, translated as *mut c_void, out_i, c);
                out_i += 1;
            }
            if c == b'\n' as u32 {
                alifRustC_ustrWrite(kind, translated as *mut c_void, out_i, c);
                out_i += 1;
                seennl |= SEEN_LF;
                continue;
            }
            if c == b'\r' as u32 {
                if read_char(kind, data, input_i, len) == b'\n' as u32 {
                    input_i += 1;
                    seennl |= SEEN_CRLF;
                } else {
                    seennl |= SEEN_CR;
                }
                alifRustC_ustrWrite(kind, translated as *mut c_void, out_i, b'\n' as u32);
                out_i += 1;
                continue;
            }
            if input_i > len {
                break;
            }
            alifRustC_ustrWrite(kind, translated as *mut c_void, out_i, c);
            out_i += 1;
        }
        alifRustC_decref(output);
        output = alifRustC_ustrFromKindAndData(kind, translated as *const c_void, out_i);
        alifRustC_memFree(translated as *mut c_void);
        if output.is_null() {
            return null_mut();
        }
    }

    alifRustC_nlDecoder_setInt(self_, D_SEENNL, seennl | alifRustC_nlDecoder_int(self_, D_SEENNL));
    output
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_nlDecoder_reset(self_: P) -> P {
    if (*alifRustC_nlDecoder_errors(self_)).is_null() {
        set_err(alifRustC_excValueError(), MSG_NOT_INIT_DECODER);
        return null_mut();
    }
    alifRustC_nlDecoder_setInt(self_, D_SEENNL, 0);
    alifRustC_nlDecoder_setInt(self_, D_PENDINGCR, 0);
    let decoder = *alifRustC_nlDecoder_decoder(self_);
    if decoder != alifRustC_none() && !decoder.is_null() {
        return alifRustC_callMethodNoArgs(decoder, id_reset());
    }
    alifRustC_none()
}

/* ---- قاعدة النص ---- */

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIOBase_errorsGet(_self: P) -> P {
    alifRustC_none()
}

/* ---- غلاف النص: الحالة ---- */

unsafe fn t_int(self_: P, which: i32) -> i32 {
    alifRustC_text_int(self_, which)
}

unsafe fn t_set_int(self_: P, which: i32, value: i32) {
    alifRustC_text_setInt(self_, which, value);
}

unsafe fn t_off(self_: P, which: i32) -> i64 {
    alifRustC_text_off(self_, which)
}

unsafe fn t_set_off(self_: P, which: i32, value: i64) {
    alifRustC_text_setOff(self_, which, value);
}

unsafe fn buffer(self_: P) -> P {
    *alifRustC_text_buffer(self_)
}

unsafe fn decoder(self_: P) -> P {
    *alifRustC_text_decoder(self_)
}

unsafe fn decoded_chars(self_: P) -> P {
    *alifRustC_text_decodedChars(self_)
}

unsafe fn set_decoded_chars(self_: P, chars: P) {
    let old = *alifRustC_text_decodedChars(self_);
    *alifRustC_text_decodedChars(self_) = chars;
    if !old.is_null() {
        alifRustC_decref(old);
    }
    t_set_off(self_, O_DECODED_USED, 0);
}

/// `CHECK_INITIALIZED`: يعيد false إن لم يُهيَّأ الكائن.
unsafe fn check_initialized(self_: P) -> bool {
    if t_int(self_, T_OK) > 0 {
        return true;
    }
    set_err(alifRustC_excValueError(), MSG_UNINIT);
    false
}

/// `CHECK_ATTACHED`: مهيَّأ وغير مفصول.
unsafe fn check_attached(self_: P) -> bool {
    if !check_initialized(self_) {
        return false;
    }
    if t_int(self_, T_DETACHED) != 0 {
        set_err(alifRustC_excValueError(), MSG_DETACHED);
        return false;
    }
    true
}

/// `CHECK_CLOSED`: يفحص الملف الخام إن كان معروفًا، وإلا `Closed` في المخزن.
unsafe fn check_closed(self_: P) -> bool {
    let state = alifRustC_text_state(self_);
    let is_wrapper = alifRustC_isType(self_, alifRustC_ioStateTextWrapperType(state)) != 0;
    let mut closed: i32;
    if is_wrapper {
        let raw = *alifRustC_text_raw(self_);
        if !raw.is_null() {
            closed = alifRustC_fileIO_closed(raw);
        } else {
            let res = alifRustIO_textIO_closedGet(self_);
            if res.is_null() {
                return false;
            }
            closed = alifRustC_isTrue(res);
            alifRustC_decref(res);
            if closed < 0 {
                return false;
            }
        }
        if closed > 0 {
            set_err(alifRustC_excValueError(), MSG_CLOSED);
            return false;
        }
        true
    } else {
        alifRustC_ioBaseCheckClosed(self_, alifRustC_true()).is_null() == false
    }
}

/* ---- غلاف النص: التهيئة ---- */

/// `validate_newline`: القيم المقبولة لا شيء، ""، "\n"، "\r"، "\r\n".
unsafe fn validate_newline(newline: *const c_char) -> i32 {
    if !newline.is_null() {
        let b = CStr::from_ptr(newline).to_bytes();
        if !(b.is_empty() || b == b"\n" || b == b"\r" || b == b"\r\n") {
            return -1;
        }
    }
    0
}

/// `set_newline`.
unsafe fn set_newline(self_: P, newline: *const c_char) -> i32 {
    let old = *alifRustC_text_readnl(self_);
    if newline.is_null() {
        *alifRustC_text_readnl(self_) = null_mut();
    } else {
        let readnl = alifRustC_ustrFromString(newline);
        if readnl.is_null() {
            *alifRustC_text_readnl(self_) = old;
            return -1;
        }
        *alifRustC_text_readnl(self_) = readnl;
    }
    let universal = newline.is_null() || CStr::from_ptr(newline).to_bytes().is_empty();
    t_set_int(self_, T_READ_UNIVERSAL, if universal { 1 } else { 0 });
    t_set_int(self_, T_READ_TRANSLATE, if newline.is_null() { 1 } else { 0 });
    let write_translate = newline.is_null() || !CStr::from_ptr(newline).to_bytes().is_empty();
    t_set_int(self_, T_WRITE_TRANSLATE, if write_translate { 1 } else { 0 });

    let readnl = *alifRustC_text_readnl(self_);
    if !universal && !readnl.is_null() {
        let p = alifRustC_ustr1ByteData(readnl);
        alifRustC_text_setWritenl(self_, if CStr::from_ptr(p).to_bytes() == b"\n" { null() } else { p });
    } else {
        alifRustC_text_setWritenl(self_, null());
    }
    if !old.is_null() {
        alifRustC_decref(old);
    }
    0
}

/// `_textIOWrapper_setDecoder`: لا يضبط مفككًا في ++C (النداء معلَّق).
unsafe fn set_decoder(self_: P) -> i32 {
    let res = alifRustC_callMethodNoArgs(buffer(self_), id_readable());
    if res.is_null() {
        return -1;
    }
    let r = alifRustC_isTrue(res);
    alifRustC_decref(res);
    if r == -1 {
        return -1;
    }
    if r != 1 {
        return 0;
    }
    let old = *alifRustC_text_decoder(self_);
    if !old.is_null() {
        alifRustC_decref(old);
        *alifRustC_text_decoder(self_) = null_mut();
    }
    0
}

/// `_textIOWrapper_setEncoder`: يضبط علم المرمِّز فقط (utf-8 هو المسجَّل وحده).
unsafe fn set_encoder(self_: P) -> i32 {
    let res = alifRustC_callMethodNoArgs(buffer(self_), id_writable());
    if res.is_null() {
        return -1;
    }
    let r = alifRustC_isTrue(res);
    alifRustC_decref(res);
    if r == -1 {
        return -1;
    }
    if r != 1 {
        return 0;
    }
    let old = *alifRustC_text_encoder(self_);
    if !old.is_null() {
        alifRustC_decref(old);
        *alifRustC_text_encoder(self_) = null_mut();
    }
    alifRustC_text_setEncodeFunc(self_, 1);
    0
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_init(
    self_: P,
    buffer_obj: P,
    encoding: *const c_char,
    errors: P,
    newline: *const c_char,
    line_buffering: i32,
    write_through: i32,
) -> i32 {
    t_set_int(self_, T_OK, 0);
    t_set_int(self_, T_DETACHED, 0);

    let errors_obj = if errors == alifRustC_none() {
        id_strict()
    } else {
        if alifRustC_ustrCheck(errors) == 0 {
            return -1;
        }
        errors
    };
    let errors_str = alifRustC_ustrAsUTF8NoNUL(errors_obj);
    if errors_str.is_null() {
        return -1;
    }
    if validate_newline(newline) < 0 {
        return -1;
    }

    // تصفير الحقول القديمة
    for slot in [
        alifRustC_text_buffer(self_),
        alifRustC_text_encoding(self_),
        alifRustC_text_encoder(self_),
        alifRustC_text_decoder(self_),
        alifRustC_text_readnl(self_),
        alifRustC_text_decodedChars(self_),
        alifRustC_text_pendingBytes(self_),
        alifRustC_text_snapshot(self_),
        alifRustC_text_errors(self_),
        alifRustC_text_raw(self_),
    ] {
        let old = *slot;
        if !old.is_null() {
            alifRustC_decref(old);
            *slot = null_mut();
        }
    }
    t_set_off(self_, O_DECODED_USED, 0);
    t_set_off(self_, O_PENDING_COUNT, 0);
    alifRustC_text_setEncodeFunc(self_, 0);
    alifRustC_text_setRatio(self_, 0.0);

    let mut enc = encoding;
    if enc.is_null() {
        // النمط الافتراضي: utf-8 إن كان نمط utf-8 مفعّلًا، وإلا الترميز المحلي
        let enc_obj = if alifRustC_utf8Mode() != 0 {
            lit_utf8()
        } else {
            let locale = alifRustC_localeEncoding();
            if locale.is_null() {
                return -1;
            }
            locale
        };
        *alifRustC_text_encoding(self_) = enc_obj;
        enc = alifRustC_ustrAsUTF8(enc_obj);
        if enc.is_null() {
            return -1;
        }
    } else {
        let enc_obj = alifRustC_ustrFromString(enc);
        if enc_obj.is_null() {
            return -1;
        }
        *alifRustC_text_encoding(self_) = enc_obj;
    }
    let _ = lit_utf8();

    *alifRustC_text_errors(self_) = alifRustC_newref(errors_obj);
    t_set_off(self_, O_CHUNK_SIZE, 8192);
    t_set_int(self_, T_LINE_BUFFERING, if line_buffering != 0 { 1 } else { 0 });
    t_set_int(self_, T_WRITE_THROUGH, if write_through != 0 { 1 } else { 0 });
    if set_newline(self_, newline) < 0 {
        return -1;
    }

    *alifRustC_text_buffer(self_) = alifRustC_newref(buffer_obj);

    let state = alifRustC_ioStateByDef(self_);
    alifRustC_text_setState(self_, state);
    if set_decoder(self_) != 0 {
        return -1;
    }
    if set_encoder(self_) != 0 {
        return -1;
    }

    let is_buffered = alifRustC_isType(buffer_obj, alifRustC_ioStateReaderType(state)) != 0
        || alifRustC_isType(buffer_obj, alifRustC_ioStateWriterType(state)) != 0
        || alifRustC_isType(buffer_obj, alifRustC_ioStateRandomType(state)) != 0;
    if is_buffered {
        let mut raw: P = null_mut();
        if alifRustC_getOptionalAttr(buffer_obj, lit_raw(), &mut raw) < 0 {
            return -1;
        }
        if !raw.is_null() {
            if alifRustC_isType(raw, alifRustC_ioStateFileType(state)) != 0 {
                *alifRustC_text_raw(self_) = raw;
            } else {
                alifRustC_decref(raw);
            }
        }
    }

    let res = alifRustC_callMethodNoArgs(buffer_obj, id_seekable());
    if res.is_null() {
        return -1;
    }
    let r = alifRustC_isTrue(res);
    alifRustC_decref(res);
    if r < 0 {
        return -1;
    }
    t_set_int(self_, T_SEEKABLE, r);
    t_set_int(self_, T_TELLING, r);

    let has_read1 = alifRustC_hasAttrWithError(buffer_obj, id_read1());
    if has_read1 < 0 {
        return -1;
    }
    t_set_int(self_, T_HAS_READ1, if has_read1 != 0 { 1 } else { 0 });

    t_set_int(self_, T_ENCODING_SOS, 0);
    t_set_int(self_, T_OK, 1);
    0
}

/* ---- الكتابة ---- */

/// `_textIOWrapper_writeFlush`: تفريغ الثمانيات المنتظرة إلى المخزن.
unsafe fn write_flush(self_: P) -> i32 {
    let pending = *alifRustC_text_pendingBytes(self_);
    if pending.is_null() {
        return 0;
    }

    let b: P;
    if alifRustC_bytesCheck(pending) != 0 {
        b = alifRustC_newref(pending);
    } else if alifRustC_ustrCheck(pending) != 0 {
        b = alifRustC_bytesFromStringAndSize(
            alifRustC_ustrData(pending) as *const c_char,
            alifRustC_ustrLen(pending),
        );
        if b.is_null() {
            return -1;
        }
    } else {
        b = alifRustC_bytesFromStringAndSize(null(), t_off(self_, O_PENDING_COUNT));
        if b.is_null() {
            return -1;
        }
        let buf = alifRustC_bytesAsString(b) as *mut u8;
        let mut pos: i64 = 0;
        let n = alifRustC_listSize(pending);
        for i in 0..n {
            let obj = alifRustC_listItem(pending, i);
            let (src, len) = if alifRustC_ustrCheck(obj) != 0 {
                (alifRustC_ustrData(obj) as *const u8, alifRustC_ustrLen(obj))
            } else {
                let mut s: *mut c_char = null_mut();
                let mut l: i64 = 0;
                if alifRustC_bytesAsStringAndSize(obj, &mut s, &mut l) < 0 {
                    alifRustC_decref(b);
                    return -1;
                }
                (s as *const u8, l)
            };
            std::ptr::copy_nonoverlapping(src, buf.offset(pos as isize), len as usize);
            pos += len;
        }
    }

    t_set_off(self_, O_PENDING_COUNT, 0);
    *alifRustC_text_pendingBytes(self_) = null_mut();
    alifRustC_decref(pending);

    let mut ret: P;
    loop {
        ret = alifRustC_callMethodOneArg(buffer(self_), lit_write(), b);
        if !ret.is_null() || alifRustIO_trapEintr() == 0 {
            break;
        }
    }
    alifRustC_decref(b);
    if ret.is_null() {
        return -1;
    }
    alifRustC_decref(ret);
    0
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_write(self_: P, text: P) -> P {
    if !check_attached(self_) {
        return null_mut();
    }
    if !check_closed(self_) {
        return null_mut();
    }

    alifRustC_incref(text);
    let mut text = text;
    let textlen = alifRustC_ustrLen(text);
    let mut haslf = 0;

    let writenl = alifRustC_text_writenl(self_);
    let write_translate = t_int(self_, T_WRITE_TRANSLATE) != 0;
    if (write_translate && !writenl.is_null()) || t_int(self_, T_LINE_BUFFERING) != 0 {
        if alifRustC_ustrFindChar(text, b'\n' as u32, 0, alifRustC_ustrLen(text), 1) != -1 {
            haslf = 1;
        }
    }

    if haslf != 0 && write_translate && !writenl.is_null() {
        let newtext = alifRustC_replaceNewline(text, writenl);
        alifRustC_decref(text);
        if newtext.is_null() {
            return null_mut();
        }
        text = newtext;
    }

    let mut text_needflush = 0;
    let mut needflush = 0;
    if t_int(self_, T_WRITE_THROUGH) != 0 {
        text_needflush = 1;
    }
    if t_int(self_, T_LINE_BUFFERING) != 0
        && (haslf != 0
            || alifRustC_ustrFindChar(text, b'\r' as u32, 0, alifRustC_ustrLen(text), 1) != -1)
    {
        needflush = 1;
    }

    let b: P;
    if t_int(self_, T_ENCODE_FUNC) != 0 {
        if alifRustC_ustrIsAscii(text) != 0
            && alifRustC_ustrLen(text) <= t_off(self_, O_CHUNK_SIZE)
        {
            b = alifRustC_newref(text);
        } else {
            b = alifRustC_ustrEncodeUTF8(*alifRustC_text_errors(self_), text);
        }
        t_set_int(self_, T_ENCODING_SOS, 0);
    } else {
        b = alifRustC_callMethodOneArg(*alifRustC_text_encoder(self_), id_encode(), text);
    }

    alifRustC_decref(text);
    if b.is_null() {
        return null_mut();
    }
    let is_bytes = alifRustC_bytesCheck(b) != 0;
    if !is_bytes && b != text {
        let name = type_name_200(b);
        set_err_owned(
            alifRustC_excTypeError(),
            format!("encoder should return a bytes object, not '{name}'"),
        );
        alifRustC_decref(b);
        return null_mut();
    }

    let bytes_len = if b == text {
        alifRustC_ustrLen(b)
    } else {
        alifRustC_bytesSize(b)
    };

    if bytes_len >= t_off(self_, O_CHUNK_SIZE) {
        while !(*alifRustC_text_pendingBytes(self_)).is_null() {
            if write_flush(self_) < 0 {
                alifRustC_decref(b);
                return null_mut();
            }
        }
    }

    let pending = *alifRustC_text_pendingBytes(self_);
    if pending.is_null() {
        *alifRustC_text_pendingBytes(self_) = b;
    } else if alifRustC_listCheckExact(pending) == 0 {
        let list = alifRustC_listNew(2);
        if list.is_null() {
            alifRustC_decref(b);
            return null_mut();
        }
        alifRustC_listSetItem(list, 0, pending);
        alifRustC_listSetItem(list, 1, b);
        *alifRustC_text_pendingBytes(self_) = list;
    } else {
        if alifRustC_listAppend(pending, b) < 0 {
            alifRustC_decref(b);
            return null_mut();
        }
        alifRustC_decref(b);
    }

    t_set_off(self_, O_PENDING_COUNT, t_off(self_, O_PENDING_COUNT) + bytes_len);
    if t_off(self_, O_PENDING_COUNT) >= t_off(self_, O_CHUNK_SIZE)
        || needflush != 0
        || text_needflush != 0
    {
        if write_flush(self_) < 0 {
            return null_mut();
        }
    }

    if needflush != 0 && alifRustC_fileFlush(buffer(self_)) < 0 {
        return null_mut();
    }

    if !(*alifRustC_text_snapshot(self_)).is_null() {
        set_decoded_chars(self_, null_mut());
        let snap = *alifRustC_text_snapshot(self_);
        if !snap.is_null() {
            alifRustC_decref(snap);
            *alifRustC_text_snapshot(self_) = null_mut();
        }
    }

    let dec = decoder(self_);
    if !dec.is_null() {
        let ret = alifRustC_callMethodNoArgs(dec, id_reset());
        if ret.is_null() {
            return null_mut();
        }
        alifRustC_decref(ret);
    }

    alifRustC_longFromSizeT(textlen)
}

/* ---- القراءة ---- */

/// `textIOWrapper_getDecodedChars`: حتى n محرفًا من المخزن المفكوك.
unsafe fn get_decoded_chars(self_: P, n: i64) -> P {
    let chars = decoded_chars(self_);
    if chars.is_null() {
        return alifRustC_emptyStr();
    }
    let avail = alifRustC_ustrLen(chars) - t_off(self_, O_DECODED_USED);
    let take = if n < 0 || n > avail { avail } else { n };

    let out = if t_off(self_, O_DECODED_USED) > 0 || take < avail {
        let s = alifRustC_ustrSubString(
            chars,
            t_off(self_, O_DECODED_USED),
            t_off(self_, O_DECODED_USED) + take,
        );
        if s.is_null() {
            return null_mut();
        }
        s
    } else {
        alifRustC_newref(chars)
    };

    t_set_off(self_, O_DECODED_USED, t_off(self_, O_DECODED_USED) + take);
    out
}

/// `textIOWrapper_readChunk`: يقرأ قطعة من المخزن ويفكّها. يعيد 1 لا نهاية،
/// 0 عند نهاية الملف، -1 عند الخطأ.
unsafe fn read_chunk(self_: P, size_hint: i64) -> i32 {
    let mut size_hint = size_hint;
    if size_hint > 0 {
        let ratio = alifRustC_text_ratio(self_);
        let ratio = if ratio < 1.0 { 1.0 } else { ratio };
        size_hint = (ratio * size_hint as f64) as i64;
    }
    let chunk = if t_off(self_, O_CHUNK_SIZE) > size_hint {
        t_off(self_, O_CHUNK_SIZE)
    } else {
        size_hint
    };
    let chunk_size = alifRustC_longFromSizeT(chunk);
    if chunk_size.is_null() {
        return -1;
    }

    let method = if t_int(self_, T_HAS_READ1) != 0 {
        id_read1()
    } else {
        id_read()
    };
    let input_chunk = alifRustC_callMethodOneArg(buffer(self_), method, chunk_size);
    alifRustC_decref(chunk_size);
    if input_chunk.is_null() {
        return -1;
    }

    let mut nbytes: i64 = 0;
    if alifRustC_bufferLength(input_chunk, &mut nbytes) < 0 {
        let name = type_name_200(input_chunk);
        let which = if t_int(self_, T_HAS_READ1) != 0 { "read1" } else { "read" };
        set_err_owned(
            alifRustC_excTypeError(),
            format!(
                "underlying {which}() should have returned a bytes-like object, not '{name}'"
            ),
        );
        alifRustC_decref(input_chunk);
        return -1;
    }

    let mut eof = nbytes == 0;
    let state = alifRustC_text_state(self_);
    let decoder_type = alifRustC_ioStateNlDecoderType(state);
    let decoded = alifRustIO_nlDecoder_decode(decoder_type, input_chunk, if eof { 1 } else { 0 });
    if decoded.is_null() {
        alifRustC_decref(input_chunk);
        return -1;
    }

    set_decoded_chars(self_, decoded);
    let nchars = alifRustC_ustrLen(decoded);
    if nchars > 0 {
        alifRustC_text_setRatio(self_, nbytes as f64 / nchars as f64);
    } else {
        alifRustC_text_setRatio(self_, 0.0);
    }
    if nchars > 0 {
        eof = false;
    }

    alifRustC_decref(input_chunk);
    if eof { 0 } else { 1 }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_read(self_: P, n: i64) -> P {
    if !check_attached(self_) {
        return null_mut();
    }
    if !check_closed(self_) {
        return null_mut();
    }
    if write_flush(self_) < 0 {
        return null_mut();
    }

    if n < 0 {
        let bytes = alifRustC_callMethodNoArgs(buffer(self_), lit_read());
        if bytes.is_null() {
            return null_mut();
        }
        let state = alifRustC_text_state(self_);
        let decoder_type = alifRustC_ioStateNlDecoderType(state);
        *alifRustC_text_decoder(self_) = decoder_type;
        let decoded = alifRustIO_nlDecoder_decode(decoder_type, bytes, 1);
        alifRustC_decref(bytes);
        if check_decoded(decoded) < 0 {
            return null_mut();
        }

        let mut result = get_decoded_chars(self_, -1);
        if result.is_null() {
            alifRustC_decref(decoded);
            return null_mut();
        }
        alifRustC_ustrAppendAndDel(&mut result, decoded);
        if result.is_null() {
            return null_mut();
        }

        let snap = *alifRustC_text_snapshot(self_);
        if !snap.is_null() {
            set_decoded_chars(self_, null_mut());
            alifRustC_decref(snap);
            *alifRustC_text_snapshot(self_) = null_mut();
        }
        return result;
    }

    let mut result = get_decoded_chars(self_, n);
    if result.is_null() {
        return null_mut();
    }
    let mut remaining = n - alifRustC_ustrLen(result);
    let mut chunks: P = null_mut();

    while remaining > 0 {
        let res = read_chunk(self_, remaining);
        if res < 0 {
            if alifRustIO_trapEintr() != 0 {
                continue;
            }
            if !chunks.is_null() {
                alifRustC_decref(chunks);
            }
            alifRustC_decref(result);
            return null_mut();
        }
        if res == 0 {
            break;
        }
        if chunks.is_null() {
            chunks = alifRustC_listNew(0);
            if chunks.is_null() {
                alifRustC_decref(result);
                return null_mut();
            }
        }
        if alifRustC_ustrLen(result) > 0 && alifRustC_listAppend(chunks, result) < 0 {
            alifRustC_decref(chunks);
            alifRustC_decref(result);
            return null_mut();
        }
        alifRustC_decref(result);
        result = get_decoded_chars(self_, remaining);
        if result.is_null() {
            alifRustC_decref(chunks);
            return null_mut();
        }
        remaining -= alifRustC_ustrLen(result);
    }

    if !chunks.is_null() {
        if !result.is_null() && alifRustC_listAppend(chunks, result) < 0 {
            alifRustC_decref(chunks);
            alifRustC_decref(result);
            return null_mut();
        }
        let joined = alifRustC_ustrJoin(alifRustC_emptyStr(), chunks);
        if !result.is_null() {
            alifRustC_decref(result);
        }
        alifRustC_decref(chunks);
        if joined.is_null() {
            return null_mut();
        }
        return joined;
    }
    result
}

/// `_textIOWrapper_readline`.
#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_readline(self_: P, limit: i64) -> P {
    if !check_attached(self_) {
        return null_mut();
    }
    if !check_closed(self_) {
        return null_mut();
    }
    if write_flush(self_) < 0 {
        return null_mut();
    }

    let mut line: P = null_mut();
    let mut chunks: P = null_mut();
    let mut remaining: P = null_mut();
    let mut chunked: i64 = 0;
    let mut start: i64;
    let mut endpos: i64;
    let mut offset_to_buffer: i64;

    loop {
        let mut res = 1;
        while decoded_chars(self_).is_null() || alifRustC_ustrLen(decoded_chars(self_)) == 0 {
            res = read_chunk(self_, 0);
            if res < 0 {
                if alifRustIO_trapEintr() != 0 {
                    continue;
                }
                return readline_error(line, chunks, remaining);
            }
            if res == 0 {
                break;
            }
        }
        if res == 0 {
            set_decoded_chars(self_, null_mut());
            let snap = *alifRustC_text_snapshot(self_);
            if !snap.is_null() {
                alifRustC_decref(snap);
                *alifRustC_text_snapshot(self_) = null_mut();
            }
            start = 0;
            endpos = 0;
            offset_to_buffer = 0;
            break;
        }

        if remaining.is_null() {
            line = alifRustC_newref(decoded_chars(self_));
            start = t_off(self_, O_DECODED_USED);
            offset_to_buffer = 0;
        } else {
            line = alifRustC_ustrConcat(remaining, decoded_chars(self_));
            start = 0;
            offset_to_buffer = alifRustC_ustrLen(remaining);
            alifRustC_decref(remaining);
            remaining = null_mut();
            if line.is_null() {
                return readline_error(line, chunks, remaining);
            }
        }

        let kind = alifRustC_ustrKind(line);
        let ptr = alifRustC_ustrData(line) as *const u8;
        let line_len = alifRustC_ustrLen(line);
        let mut consumed: i64 = 0;

        let mut found = find_line_ending(
            t_int(self_, T_READ_TRANSLATE),
            t_int(self_, T_READ_UNIVERSAL),
            *alifRustC_text_readnl(self_),
            kind,
            ptr.offset((kind as i64 * start) as isize),
            ptr.offset((kind as i64 * line_len) as isize),
            &mut consumed,
        );

        if found >= 0 {
            found += start;
            if limit >= 0 && (found - start) + chunked >= limit {
                found = start + limit - chunked;
            }
            endpos = found;
            break;
        }

        endpos = consumed + start;
        if limit >= 0 && (endpos - start) + chunked >= limit {
            endpos = start + limit - chunked;
            break;
        }

        if endpos > start {
            if chunks.is_null() {
                chunks = alifRustC_listNew(0);
                if chunks.is_null() {
                    return readline_error(line, chunks, remaining);
                }
            }
            let s = alifRustC_ustrSubString(line, start, endpos);
            if s.is_null() {
                return readline_error(line, chunks, remaining);
            }
            if alifRustC_listAppend(chunks, s) < 0 {
                alifRustC_decref(s);
                return readline_error(line, chunks, remaining);
            }
            chunked += alifRustC_ustrLen(s);
            alifRustC_decref(s);
        }
        if endpos < line_len {
            remaining = alifRustC_ustrSubString(line, endpos, line_len);
            if remaining.is_null() {
                return readline_error(line, chunks, remaining);
            }
        }
        alifRustC_decref(line);
        line = null_mut();
        set_decoded_chars(self_, null_mut());
    }

    if !line.is_null() {
        t_set_off(self_, O_DECODED_USED, endpos - offset_to_buffer);
        if start > 0 || endpos < alifRustC_ustrLen(line) {
            let s = alifRustC_ustrSubString(line, start, endpos);
            alifRustC_decref(line);
            if s.is_null() {
                return readline_error(line, chunks, remaining);
            }
            line = s;
        }
    }
    if !remaining.is_null() {
        if chunks.is_null() {
            chunks = alifRustC_listNew(0);
            if chunks.is_null() {
                return readline_error(line, chunks, remaining);
            }
        }
        if alifRustC_listAppend(chunks, remaining) < 0 {
            return readline_error(line, chunks, remaining);
        }
        alifRustC_decref(remaining);
        remaining = null_mut();
    }
    if !chunks.is_null() {
        if !line.is_null() {
            if alifRustC_listAppend(chunks, line) < 0 {
                return readline_error(line, chunks, remaining);
            }
            alifRustC_decref(line);
        }
        line = alifRustC_ustrJoin(alifRustC_emptyStr(), chunks);
        if line.is_null() {
            return readline_error(line, chunks, remaining);
        }
        alifRustC_decref(chunks);
    }
    if line.is_null() {
        return alifRustC_emptyStr();
    }
    line
}

unsafe fn readline_error(line: P, chunks: P, remaining: P) -> P {
    for p in [line, chunks, remaining] {
        if !p.is_null() {
            alifRustC_decref(p);
        }
    }
    null_mut()
}

/* ---- الباقي ---- */

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_fileno(self_: P) -> P {
    if !check_attached(self_) {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(buffer(self_), id_fileno())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_flush(self_: P) -> P {
    if !check_attached(self_) {
        return null_mut();
    }
    if !check_closed(self_) {
        return null_mut();
    }
    t_set_int(self_, T_TELLING, t_int(self_, T_SEEKABLE));
    if write_flush(self_) < 0 {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(buffer(self_), lit_flush())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_closedGet(self_: P) -> P {
    if !check_attached(self_) {
        return null_mut();
    }
    alifRustC_getAttr(buffer(self_), id_closed())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_errorsGet(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_newref(*alifRustC_text_errors(self_))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustIO_textIO_close(self_: P) -> P {
    if !check_attached(self_) {
        return null_mut();
    }

    let res = alifRustIO_textIO_closedGet(self_);
    if res.is_null() {
        return null_mut();
    }
    let r = alifRustC_isTrue(res);
    alifRustC_decref(res);
    if r < 0 {
        return null_mut();
    }
    if r > 0 {
        return alifRustC_none();
    }

    let mut exc: P = null_mut();
    if t_int(self_, T_FINALIZING) != 0 {
        let warned = alifRustC_callMethodOneArg(buffer(self_), id_dealloc_warn(), self_);
        if !warned.is_null() {
            alifRustC_decref(warned);
        } else {
            alifRustC_errClear();
        }
    }
    if alifRustC_fileFlush(self_) < 0 {
        exc = alifRustC_errGetRaisedException();
    }

    let res = alifRustC_callMethodNoArgs(buffer(self_), lit_close());
    if !exc.is_null() {
        alifRustC_chainExceptions1(exc);
        let mut cleared = res;
        alifRustC_clear(&mut cleared);
        return null_mut();
    }
    res
}
