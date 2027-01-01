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

// --- تبادل مخزَّن: الفحوص الأربعة -------------------------------------------

/// نصوص CHECK_INITIALIZED كما في BufferedIO.cpp بايتًا ببايت.
const MSG_DETACHED: &[u8] = b"\xd8\xa7\xd9\x84\xd8\xaa\xd8\xaf\xd9\x81\xd9\x82\x20\xd8\xa7\xd9\x84\xd8\xae\xd8\xa7\xd9\x85\x20\xd9\x84\xd9\x84\xd9\x86\xd8\xb5\x20\xd9\x82\xd8\xaf\x20\xd8\xaa\xd9\x85\x20\xd9\x81\xd8\xb5\xd9\x84\xd9\x87\0";
const MSG_NOT_INIT: &[u8] = b"\xd8\xb9\xd9\x85\xd9\x84\xd9\x8a\xd8\xa7\xd8\xaa\x20\xd8\xa8\xd8\xaa\xd8\xa7\xd8\xaf\xd9\x84\x20\xd8\xb9\xd9\x84\xd9\x89\x20\xd9\x83\xd8\xa7\xd8\xa6\xd9\x86\x20\xd8\xba\xd9\x8a\xd8\xb1\x20\xd9\x85\xd9\x87\xd9\x8a\xd8\xa6\0";

/// CHECK_INITIALIZED: تُعيد false بعد رفع الخطأ حين لا يكون الكائن مهيأً.
unsafe fn check_initialized(self_: P) -> bool {
    if alifRustC_bufOk(self_) <= 0 {
        if alifRustC_bufDetached(self_) != 0 {
            alifRustC_ioSetValueError(MSG_DETACHED.as_ptr() as *const _);
        } else {
            alifRustC_ioSetValueError(MSG_NOT_INIT.as_ptr() as *const _);
        }
        return false;
    }
    true
}

/// الفحص المشترك: تهيئة، ثم نداء الطريقة على التدفق الخام.
unsafe fn raw_capability(self_: P, id: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(alifRustC_bufRaw(self_), id)
}

/// _io_Buffered_seekableImpl
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_seekable(self_: P) -> P {
    raw_capability(self_, alifRustC_ioIdSeekable())
}

/// _io_Buffered_readableImpl
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_readable(self_: P) -> P {
    raw_capability(self_, alifRustC_ioIdReadable())
}

/// _io_Buffered_writableImpl
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_writable(self_: P) -> P {
    raw_capability(self_, alifRustC_ioIdWritable())
}

/// _io_Buffered_filenoImpl
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_fileno(self_: P) -> P {
    raw_capability(self_, alifRustC_ioIdFileno())
}

/// _io_Buffered_simpleFlushImpl
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_simpleFlush(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_callMethodNoArgs(alifRustC_bufRaw(self_), alifRustC_ioStrFlush())
}

/// _io_Buffered_closedGetImpl
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_closedGet(self_: P) -> P {
    if !check_initialized(self_) {
        return null_mut();
    }
    alifRustC_bufGetAttr(alifRustC_bufRaw(self_), alifRustC_ioIdClosed())
}

/// buffered_closed: 1 أو 0، أو -1 مع خطأ مرفوع.
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_closed(self_: P) -> c_int {
    if alifRustC_bufOk(self_) <= 0 {
        if alifRustC_bufDetached(self_) != 0 {
            alifRustC_ioSetValueError(MSG_DETACHED.as_ptr() as *const _);
        } else {
            alifRustC_ioSetValueError(MSG_NOT_INIT.as_ptr() as *const _);
        }
        return -1;
    }
    let res = alifRustC_bufGetAttr(alifRustC_bufRaw(self_), alifRustC_ioIdClosed());
    if res.is_null() {
        return -1;
    }
    let closed = alifRustC_ioIsTrue(res);
    alifRustC_decref(res);
    closed
}

/// _io_Buffered__deallocWarn
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_deallocWarn(self_: P, source: P) -> P {
    if alifRustC_bufOk(self_) != 0 && !alifRustC_bufRaw(self_).is_null() {
        let r = alifRustC_callMethodOneArg(
            alifRustC_bufRaw(self_),
            alifRustC_ioIdDeallocWarn(),
            source,
        );
        if !r.is_null() {
            alifRustC_decref(r);
        } else {
            alifRustC_errClear();
        }
    }
    alifRustC_ioNonePtr()
}

// --- وحدة القراءة المخزَّنة: readAll ---------------------------------------

/// نصّا الخطأ كما في `BufferedIO.cpp` بايتًا ببايت (لاتينية، فتُكتب بايتات).
const MSG_READ_BYTES: &[u8] = b"read() should return bytes\0";
const MSG_READALL_BYTES: &[u8] = b"readall() should return bytes\0";

/// `_bufferedReader_readAll` — منقولة بحرفها من `BufferedIO.cpp`.
///
/// الفرع الأول (الخام يعرّف `readall`) هو مسار كل برنامج في المدونة. الفرع
/// الثاني (حلقة `chunks`) لا يبلغه شيء، وفيه `alifBytes_join` معلَّق في المرجع،
/// فيُسنَد `res = tmp` و`tmp` هو nullptr: تُرجع nullptr بلا استثناء. محفوظ كما هو.
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_readAll(self_: P) -> P {
    let mut res: P = null_mut();
    let mut data: P = null_mut();
    let mut tmp: P = null_mut();
    let mut chunks: P = null_mut();
    let mut readall: P = null_mut();
    let mut current_size: i64 = alifRustC_bufReadahead(self_);

    'cleanup: {
        /* أولًا ننسخ ما في المخزن الحالي */
        if current_size != 0 {
            data = alifRustC_bytesFromStringAndSize(
                alifRustC_bufBufferAt(self_) as *const std::ffi::c_char,
                current_size,
            );
            if data.is_null() {
                break 'cleanup;
            }
            alifRustC_bufAdvancePos(self_, current_size);
        }
        /* flushAndRewindUnlocked معلَّق في المرجع (self->writable) */
        if alifRustC_ioGetOptionalAttr(
            alifRustC_bufRaw(self_),
            alifRustC_ioIdReadAll(),
            &mut readall,
        ) < 0
        {
            break 'cleanup;
        }
        if !readall.is_null() {
            tmp = alifRustC_callNoArgs(readall);
            alifRustC_decref(readall);
            if tmp.is_null() {
                break 'cleanup;
            }
            if tmp != alifRustC_ioNonePtr() && alifRustC_bytesCheck(tmp) == 0 {
                alifRustC_errSetString(
                    alifRustC_excTypeError(),
                    MSG_READALL_BYTES.as_ptr() as *const _,
                );
                break 'cleanup;
            }
            if current_size == 0 {
                res = tmp;
            } else {
                if tmp != alifRustC_ioNonePtr() {
                    alifRustC_bytesConcat(&mut data, tmp);
                }
                res = data;
            }
            break 'cleanup;
        }

        chunks = alifRustC_listNew();
        if chunks.is_null() {
            break 'cleanup;
        }
        loop {
            if !data.is_null() {
                if alifRustC_listAppend(chunks, data) < 0 {
                    break 'cleanup;
                }
                data = null_mut();
            }
            /* نقرأ حتى نهاية التدفق أو حتى ترجع القراءة صفرًا */
            data = alifRustC_callMethodNoArgs(alifRustC_bufRaw(self_), alifRustC_ioIdRead());
            if data.is_null() {
                break 'cleanup;
            }
            if data != alifRustC_ioNonePtr() && alifRustC_bytesCheck(data) == 0 {
                alifRustC_errSetString(
                    alifRustC_excTypeError(),
                    MSG_READ_BYTES.as_ptr() as *const _,
                );
                break 'cleanup;
            }
            if data == alifRustC_ioNonePtr() || alifRustC_bytesGetSize(data) == 0 {
                if current_size == 0 {
                    res = data;
                } else {
                    /* المرجع: alifBytes_join معلَّق، وtmp nullptr هنا */
                    res = tmp;
                }
                break 'cleanup;
            }
            current_size += alifRustC_bytesGetSize(data);
            alifRustC_bufAbsPosAdd(self_, alifRustC_bytesGetSize(data));
        }
    }

    /* res إما nullptr أو مرجع مستعار، كما في تعليق المرجع */
    if !res.is_null() {
        alifRustC_incref(res);
    }
    if !data.is_null() {
        alifRustC_decref(data);
    }
    if !tmp.is_null() {
        alifRustC_decref(tmp);
    }
    if !chunks.is_null() {
        alifRustC_decref(chunks);
    }
    res
}

/// نص الخطأ كما في المرجع (لاتيني).
const MSG_READ_CLOSED: &[u8] = b"read of closed file\0";

/// `_io_Buffered_read1Impl` — منقولة بحرفها. حيّة: الغلاف النصي ينادي `Read1`
/// على المخزن حين `hasRead1`، فكل `اقرا(n)` على ملف نصي يمرّ بها.
#[no_mangle]
pub unsafe extern "C" fn alifRustBuf_read1(self_: P, mut n: i64) -> P {
    if alifRustC_bufOk(self_) <= 0 {
        if alifRustC_bufDetached(self_) != 0 {
            alifRustC_ioSetValueError(MSG_DETACHED.as_ptr() as *const _);
        } else {
            alifRustC_ioSetValueError(MSG_NOT_INIT.as_ptr() as *const _);
        }
        return null_mut();
    }
    if n < 0 {
        n = alifRustC_bufBufferSize(self_);
    }
    if alifRustC_bufIsClosed(self_) != 0 && alifRustC_bufReadahead(self_) == 0 {
        alifRustC_ioSetValueError(MSG_READ_CLOSED.as_ptr() as *const _);
        return null_mut();
    }
    if n == 0 {
        return alifRustC_bytesFromStringAndSize(std::ptr::null(), 0);
    }
    let have: i64 = alifRustC_bufReadahead(self_);
    if have > 0 {
        let m = if have < n { have } else { n };
        return alifRustC_bufReadFast(self_, m);
    }
    let mut res = alifRustC_bytesFromStringAndSize(std::ptr::null(), n);
    if res.is_null() {
        return null_mut();
    }
    if alifRustC_bufEnter(self_) == 0 {
        alifRustC_decref(res);
        return null_mut();
    }
    /* تفريغ مخزن الكتابة إن لزم */
    if alifRustC_bufWritable(self_) != 0 {
        let r = alifRustC_bufFlushAndRewind(self_);
        if r.is_null() {
            alifRustC_bufLeave(self_);
            alifRustC_decref(res);
            return null_mut();
        }
        alifRustC_decref(r);
    }
    alifRustC_bufResetBuf(self_);
    let mut r = alifRustC_bufRawRead(self_, alifRustC_bytesAsStringBuf(res), n);
    alifRustC_bufLeave(self_);
    if r == -1 {
        alifRustC_decref(res);
        return null_mut();
    }
    if r == -2 {
        r = 0;
    }
    if n > r {
        alifRustC_bytesResize(&mut res, r);
    }
    res
}

// --- الغلاف النصي: readline ------------------------------------------------

/// `_textIOWrapper_readline` — منقولة بحرفها من `TextIO.cpp:1308` (147 سطرًا).
///
/// الحالة تنتقل بين دورات الحلقة (`decodedChars`، `decodedCharsUsed`،
/// `snapshot`، و`remaining`/`chunked` المحليّان)، فلا خيط داخل الجسم: النصف
/// جسم نصف آلة. والدوال الساكنة الثلاث تبقى في ++C خلف جسور.
#[no_mangle]
pub unsafe extern "C" fn alifRustText_readline(self_: P, limit: i64) -> P {
    let mut line: P = null_mut();
    let mut chunks: P = null_mut();
    let mut remaining: P = null_mut();
    let mut start: i64 = 0;
    let mut endpos: i64 = 0;
    let mut chunked: i64 = 0;
    let mut offset_to_buffer: i64 = 0;
    let mut failed = false;

    if alifRustC_textCheckClosed(self_).is_null() {
        return null_mut();
    }
    if alifRustC_textWriteFlush(self_) < 0 {
        return null_mut();
    }

    'outer: loop {
        /* أولًا: نجلب بيانات إن لزم */
        let mut consumed: i64 = 0;
        let mut res: i32 = 1;
        loop {
            let dc = alifRustC_textDecodedChars(self_);
            if !dc.is_null() && alifRustC_uStrLen(dc) != 0 {
                break;
            }
            res = alifRustC_textReadChunk(self_, 0);
            if res < 0 {
                if alifRustC_ioTrapEintr() != 0 {
                    continue;
                }
                failed = true;
                break 'outer;
            }
            if res == 0 {
                break;
            }
        }
        if res == 0 {
            /* نهاية التدفق */
            alifRustC_textSetDecodedChars(self_, null_mut());
            alifRustC_textClearSnapshot(self_);
            start = 0;
            endpos = 0;
            offset_to_buffer = 0;
            break 'outer;
        }

        if remaining.is_null() {
            line = alifRustC_increfRet(alifRustC_textDecodedChars(self_));
            start = alifRustC_textDecodedCharsUsed(self_);
            offset_to_buffer = 0;
        } else {
            line = alifRustC_uStrConcat(remaining, alifRustC_textDecodedChars(self_));
            start = 0;
            offset_to_buffer = alifRustC_uStrLen(remaining);
            alifRustC_decref(remaining);
            remaining = null_mut();
            if line.is_null() {
                failed = true;
                break 'outer;
            }
        }

        let ptr = alifRustC_uStrData(line);
        let line_len = alifRustC_uStrLen(line);
        let kind = alifRustC_uStrKind(line);
        let mut translate: i32 = 0;
        let mut universal: i32 = 0;
        let mut nl: P = null_mut();
        alifRustC_textReadFlags(self_, &mut translate, &mut universal, &mut nl);

        let k = kind as isize;
        endpos = alifRustC_findLineEnding(
            translate,
            universal,
            nl,
            kind,
            ptr.offset(k * start as isize),
            ptr.offset(k * line_len as isize),
            &mut consumed,
        );
        if endpos >= 0 {
            endpos += start;
            if limit >= 0 && (endpos - start) + chunked >= limit {
                endpos = start + limit - chunked;
            }
            break 'outer;
        }

        /* نضع جانبًا حتى endpos */
        endpos = consumed + start;
        if limit >= 0 && (endpos - start) + chunked >= limit {
            endpos = start + limit - chunked;
            break 'outer;
        }

        if endpos > start {
            if chunks.is_null() {
                chunks = alifRustC_listNew();
                if chunks.is_null() {
                    failed = true;
                    break 'outer;
                }
            }
            let s = alifRustC_uStrSubString(line, start, endpos);
            if s.is_null() {
                failed = true;
                break 'outer;
            }
            if alifRustC_listAppend(chunks, s) < 0 {
                alifRustC_decref(s);
                failed = true;
                break 'outer;
            }
            chunked += alifRustC_uStrLen(s);
            alifRustC_decref(s);
        }
        if endpos < line_len {
            remaining = alifRustC_uStrSubString(line, endpos, line_len);
            if remaining.is_null() {
                failed = true;
                break 'outer;
            }
        }
        alifRustC_decref(line);
        line = null_mut();
        /* استهلكنا المخزن */
        alifRustC_textSetDecodedChars(self_, null_mut());
    }

    if !failed {
        'tail: {
            if !line.is_null() {
                alifRustC_textSetDecodedCharsUsed(self_, endpos - offset_to_buffer);
                if start > 0 || endpos < alifRustC_uStrLen(line) {
                    let s = alifRustC_uStrSubString(line, start, endpos);
                    alifRustC_decref(line);
                    line = null_mut();
                    if s.is_null() {
                        failed = true;
                        break 'tail;
                    }
                    line = s;
                }
            }
            if !remaining.is_null() {
                if chunks.is_null() {
                    chunks = alifRustC_listNew();
                    if chunks.is_null() {
                        failed = true;
                        break 'tail;
                    }
                }
                if alifRustC_listAppend(chunks, remaining) < 0 {
                    failed = true;
                    break 'tail;
                }
                alifRustC_decref(remaining);
                remaining = null_mut();
            }
            if !chunks.is_null() {
                if !line.is_null() {
                    if alifRustC_listAppend(chunks, line) < 0 {
                        failed = true;
                        break 'tail;
                    }
                    alifRustC_decref(line);
                }
                line = alifRustC_uStrJoin(alifRustC_strEmpty(), chunks);
                if line.is_null() {
                    failed = true;
                    break 'tail;
                }
                alifRustC_decref(chunks);
                chunks = null_mut();
            }
            if line.is_null() {
                line = alifRustC_strEmpty();
            }
        }
    }

    if failed {
        if !chunks.is_null() {
            alifRustC_decref(chunks);
        }
        if !remaining.is_null() {
            alifRustC_decref(remaining);
        }
        if !line.is_null() {
            alifRustC_decref(line);
        }
        return null_mut();
    }
    line
}

/// `_ioTextIOWrapper_readlineImpl` — غلاف أربعة أسطر: CHECK_ATTACHED ثم النداء.
#[no_mangle]
pub unsafe extern "C" fn alifRustText_readlineImpl(self_: P, size: i64) -> P {
    if alifRustC_textCheckAttached(self_).is_null() {
        return null_mut();
    }
    alifRustText_readline(self_, size)
}

// ===== `iomodule_exec` =====
// القرار كله هنا: أي صنف يُسجَّل، بأي وصف، وبأي أساس، وبأي ترتيب. الأوصاف نفسها
// تبقى في ++C لأنها تخطيطات كائنات، وتوصل بالفهرس عبر جسور في `_IOModule.cpp`.
extern "C" {
    fn alifRustC_ioState(m: P) -> P;
    fn alifRustC_ioAddType(m: P, slot: c_int, spec: c_int, baseSlot: c_int) -> c_int;
    fn alifRustC_ioAddIntMacro(m: P, name: *const i8, v: c_int) -> c_int;
    fn alifRustC_ioAddObjectRef(m: P, name: *const i8, o: P) -> c_int;
    fn alifRustC_ioNewUnsupported() -> P;
    fn alifRustC_ioBlockingIOError() -> P;
    fn alifRustC_ioSetUnsupported(st: P, o: P) -> P;
}

/// `(الخانة، الوصف، خانة الأساس)` — الأساس `-1` يعني `عدم`.
/// الترتيب مهم: كل صنف يحتاج أساسه مسجَّلًا قبله.
const IO_TYPES: [(c_int, c_int, c_int); 10] = [
    (0, 0, -1), // مفكّك السطور التزايدي
    (1, 1, -1), // IOBase
    (2, 2, 1),  // TextIOBase ← IOBase
    (3, 3, 1),  // BufferedIOBase ← IOBase
    (4, 4, 1),  // RawIOBase ← IOBase
    (5, 5, 3),  // BufferedWriter ← BufferedIOBase
    (6, 6, 3),  // BufferedReader ← BufferedIOBase
    (7, 7, 3),  // BufferedRandom ← BufferedIOBase
    (8, 8, 4),  // FileIO ← RawIOBase
    (9, 9, 2),  // TextIOWrapper ← TextIOBase
];

#[no_mangle]
pub unsafe extern "C" fn alifRustRun_ioModuleExec(m: P) -> c_int {
    let st = alifRustC_ioState(m);
    if st.is_null() {
        return -1;
    }
    if alifRustC_ioAddIntMacro(m, c"DEFAULT_BUFFER_SIZE".as_ptr(), 8 * 1024) < 0 {
        return -1;
    }
    let unsupported = alifRustC_ioNewUnsupported();
    if unsupported.is_null() {
        return -1;
    }
    alifRustC_ioSetUnsupported(st, unsupported);
    if alifRustC_ioAddObjectRef(m, c"UnsupportedOperation".as_ptr(), unsupported) < 0 {
        return -1;
    }
    // للتوافق: نفس صنف الاستثناء المدمج.
    if alifRustC_ioAddObjectRef(m, c"BlockingIOError".as_ptr(), alifRustC_ioBlockingIOError()) < 0 {
        return -1;
    }
    for (slot, spec, base) in IO_TYPES {
        if alifRustC_ioAddType(m, slot, spec, base) < 0 {
            return -1;
        }
    }
    0
}

// ===== فكّ نمط الفتح والتحقق من الوسائط (`_io_openImpl`، الجزء الأول) =====
extern "C" {
    fn alifRustC_ioValueError() -> P;
    fn alifRustC_errSetString(exc: P, message: *const i8);
}

unsafe fn value_error(msg: &str) {
    let c = std::ffi::CString::new(msg).unwrap();
    alifRustC_errSetString(alifRustC_ioValueError(), c.as_ptr());
}

/// يفكّ `mode` إلى أعلام، ويبني النمط المطبَّع في `rawmode`، ويتحقق من الوسائط.
/// الأعلام: `[creating, reading, writing, appending, updating, text, binary]`.
/// يرجع 0 عند النجاح، و-1 مع استثناء مرفوع.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_ioDecodeMode(
    mode: *const i8,
    buffering: c_int,
    encoding: *const i8,
    errors: *const i8,
    newline: *const i8,
    out: *mut c_int,
    rawmode: *mut i8,
    rawcap: c_int,
) -> c_int {
    if mode.is_null() || out.is_null() || rawmode.is_null() || rawcap < 6 {
        return -1;
    }
    let bytes = std::ffi::CStr::from_ptr(mode).to_bytes();
    let mut flags = [0 as c_int; 7];
    for (i, &c) in bytes.iter().enumerate() {
        // محارف الاستمرار في الترميز لا تعني شيئًا في النمط.
        if c == 216 || c == 217 {
            continue;
        }
        let slot = match c {
            172 | b'x' => 0, // جديد
            130 | b'r' => 1, // قراءة
            131 | b'w' => 2, // كتابة
            182 | b'a' => 3, // إضافة
            b'+' => 4,
            b't' => 5,
            171 | b'b' => 6, // ثنائي
            _ => {
                value_error(&format!("مُدخل غير صحيح: '{}'", std::ffi::CStr::from_ptr(mode).to_string_lossy()));
                return -1;
            }
        };
        // لا يُسمح بتكرار المحرف نفسه في النمط.
        if bytes[i + 1..].contains(&c) {
            value_error(&format!("مُدخل غير صحيح: '{}'", std::ffi::CStr::from_ptr(mode).to_string_lossy()));
            return -1;
        }
        flags[slot] = 1;
    }

    // النمط المطبَّع: ترتيب ثابت كما في الأصل.
    let mut at = 0usize;
    for (flag, ch) in [(0usize, b'x'), (1, b'r'), (2, b'w'), (3, b'a'), (4, b'+')] {
        if flags[flag] != 0 {
            *rawmode.add(at) = ch as i8;
            at += 1;
        }
    }
    *rawmode.add(at) = 0;

    let text = flags[5];
    let binary = flags[6];
    if text != 0 && binary != 0 {
        value_error("can't have text and binary mode at once");
        return -1;
    }
    if flags[0] + flags[1] + flags[2] + flags[3] > 1 {
        value_error("يجب أن يمتلك واحد فقط من هذه الخيارات جديد/قراءة/كتابة/إضافة");
        return -1;
    }
    if binary != 0 && !encoding.is_null() {
        value_error("binary mode doesn't take an encoding argument");
        return -1;
    }
    if binary != 0 && !errors.is_null() {
        value_error("binary mode doesn't take an errors argument");
        return -1;
    }
    if binary != 0 && !newline.is_null() {
        value_error("binary mode doesn't take a newline argument");
        return -1;
    }
    let _ = buffering;
    for i in 0..7 {
        *out.add(i) = flags[i];
    }
    0
}

// ===== سياسة التخزين في `_io_openImpl` =====
extern "C" {
    fn alifRustC_ioIsAttyId() -> P;
    fn alifRustC_ioBlksizeId() -> P;
    fn alifRustC_ioGetAttr(o: P, name: P) -> P;
    fn alifRustC_ioIsTrue(o: P) -> c_int;
    fn alifRustC_callMethodNoArgs(o: P, name: P) -> P;
    fn alifRustC_longAsLongAndOverflow(o: P, overflow: *mut c_int) -> i64;
    fn alifRustC_errOccurred() -> P;
    fn alifRustC_decref(o: P);
}

/// يقرر حجم التخزين الفعلي ونمط السطر. يرجع 0 عند النجاح، و-1 مع استثناء.
/// `buffering < 0` يعني «افحص isatty»، و`1` يعني تخزين أسطر، و`0` بلا تخزين.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_ioBuffering(
    raw: P,
    buffering_in: c_int,
    out_buffering: *mut c_int,
    out_line: *mut c_int,
) -> c_int {
    if raw.is_null() || out_buffering.is_null() || out_line.is_null() {
        return -1;
    }
    let mut buffering = buffering_in;
    let mut isatty: c_int = 0;
    if buffering < 0 {
        let res = alifRustC_callMethodNoArgs(raw, alifRustC_ioIsAttyId());
        if res.is_null() {
            return -1;
        }
        isatty = alifRustC_ioIsTrue(res);
        alifRustC_decref(res);
        if isatty < 0 {
            return -1;
        }
    }

    let mut line_buffering: c_int = 0;
    if buffering == 1 || isatty != 0 {
        buffering = -1;
        line_buffering = 1;
    }

    if buffering < 0 {
        let blk = alifRustC_ioGetAttr(raw, alifRustC_ioBlksizeId());
        if blk.is_null() {
            return -1;
        }
        let mut overflow: c_int = 0;
        buffering = alifRustC_longAsLongAndOverflow(blk, &mut overflow) as c_int;
        alifRustC_decref(blk);
        if buffering == -1 && !alifRustC_errOccurred().is_null() {
            return -1;
        }
    }
    if buffering < 0 {
        value_error("invalid buffering size");
        return -1;
    }
    *out_buffering = buffering;
    *out_line = line_buffering;
    0
}
