//! تصريحات جسور وحدة التبادل، ومساعدات صغيرة حولها.
//!
//! الجسور نفسها معرَّفة في modules/io_bridges.cpp. أسماء السمات الثابتة
//! (ALIF_ID/ALIF_STR) لا تُرى من رست، فتُطلَب بالاسم مرة واحدة وتُحفَظ:
//! النداء عليها في مسار ساخن (قراءة/كتابة مبطَّنة) لا يحتمل strcmp في كل مرة.

use crate::rt::P;
use std::ffi::{c_char, c_void, CStr};
use std::sync::OnceLock;

extern "C" {
    // ---- الأسماء ----
    pub fn alifRustC_ioId(name: *const c_char) -> P;
    pub fn alifRustC_ioLit(name: *const c_char) -> P;

    // ---- الكائنات ----
    pub fn alifRustC_hasAttrWithError(o: P, name: P) -> i32;
    pub fn alifRustC_getOptionalAttr(o: P, name: P, result: *mut P) -> i32;
    pub fn alifRustC_getAttr(o: P, name: P) -> P;
    pub fn alifRustC_setAttr(o: P, name: P, value: P) -> i32;
    pub fn alifRustC_getAttrString(o: P, name: *const c_char) -> P;
    pub fn alifRustC_setAttrString(o: P, name: *const c_char, value: P) -> i32;

    // ---- النداء ----
    pub fn alifRustC_callMethodNoArgs(o: P, name: P) -> P;
    pub fn alifRustC_callMethodOneArg(o: P, name: P, arg: P) -> P;
    pub fn alifRustC_callMethodSizeT(o: P, name: P, arg: i64) -> P;
    pub fn alifRustC_callFunction0(callable: P) -> P;

    // ---- الأخطاء ----
    pub fn alifRustC_errGetRaisedException() -> P;
    pub fn alifRustC_chainExceptions1(exc: P);
    pub fn alifRustC_excOSError() -> P;

    // ---- الأعداد والثمانيات ----
    pub fn alifRustC_longAsLong(o: P) -> i64;
    pub fn alifRustC_longGetOne() -> P;
    pub fn alifRustC_byteArrayFromStringAndSize(s: *const c_char, n: i64) -> P;
    pub fn alifRustC_byteArrayResize(o: P, n: i64) -> i32;
    pub fn alifRustC_byteArrayAsString(o: P) -> *mut c_char;
    pub fn alifRustC_byteArraySize(o: P) -> i64;
    pub fn alifRustC_bytesCheck(o: P) -> i32;
    pub fn alifRustC_bytesSize(o: P) -> i64;
    pub fn alifRustC_bytesAsString(o: P) -> *const c_char;
    pub fn alifRustC_bytesFromStringAndSize(s: *const c_char, n: i64) -> P;

    // ---- النوع والمراجع ----
    pub fn alifRustC_typeName(o: P) -> *const c_char;
    pub fn alifRustC_newref(o: P) -> P;
    pub fn alifRustC_true() -> P;
    pub fn alifRustC_false() -> P;
    pub fn alifRustC_isTrue(o: P) -> i32;
    pub fn alifRustC_isNone(o: P) -> i32;
    pub fn alifRustC_clear(op: *mut P);
    pub fn alifRustC_ioTrapEintr() -> i32;

    // من جسور الوحدات القائمة (math/random/time) — نستعملها كما هي.
    pub fn alifRustC_errSetString(exc: P, message: *const c_char);
    pub fn alifRustC_errOccurred() -> P;
    pub fn alifRustC_errClear();
    pub fn alifRustC_incref(o: P);
    pub fn alifRustC_decref(o: P);
    pub fn alifRustC_none() -> P;
    pub fn alifRustC_excValueError() -> P;
    pub fn alifRustC_excTypeError() -> P;
    pub fn alifRustC_callOneArg(func: P, arg: P) -> P;
}

/// مؤشر جاهز لعنصر `c_void` لمقارنة النوع؛ لا يُستعمل إلا في التحويلات.
pub type VoidP = *mut c_void;

/// يعيد اسم سمة ثابتة (ALIF_ID) ويدفع ثمن البحث مرة واحدة فقط.
#[inline]
pub unsafe fn id(slot: &OnceLock<usize>, name: &CStr) -> P {
    match slot.get() {
        Some(v) => *v as P,
        None => {
            let p = alifRustC_ioId(name.as_ptr());
            let _ = slot.set(p as usize);
            p
        }
    }
}

/// يعيد نصًا ثابتًا (ALIF_STR) ويدفع ثمن البحث مرة واحدة فقط.
#[inline]
pub unsafe fn lit(slot: &OnceLock<usize>, name: &CStr) -> P {
    match slot.get() {
        Some(v) => *v as P,
        None => {
            let p = alifRustC_ioLit(name.as_ptr());
            let _ = slot.set(p as usize);
            p
        }
    }
}

extern "C" {
    // ---- ملف الأوصاف (FileIO): الحقول، من io_file_def.cpp ----
    pub fn alifRustC_fileIO_fd(o: P) -> *mut i32;
    pub fn alifRustC_fileIO_flag(o: P, which: i32) -> i32;
    pub fn alifRustC_fileIO_setFlag(o: P, which: i32, value: i32);
    pub fn alifRustC_fileIO_stat(o: P) -> *mut *mut c_void;

    // ---- نداءات النظام، من io_file_bridges.cpp ----
    pub fn alifRustC_openPath(path: *const c_char, flags: i32, err: *mut i32) -> i32;
    pub fn alifRustC_closeFd(fd: i32, err: *mut i32) -> i32;
    pub fn alifRustC_readFd(fd: i32, buf: *mut c_void, len: i64, err: *mut i32) -> i64;
    pub fn alifRustC_writeFd(fd: i32, buf: *const c_void, len: i64, err: *mut i32) -> i64;
    pub fn alifRustC_lseekFd(fd: i32, pos: i64, whence: i32) -> i64;
    pub fn alifRustC_isattyFd(fd: i32) -> i32;
    pub fn alifRustC_oflag(which: i32) -> i32;
    pub fn alifRustC_errnoCode(which: i32) -> i32;
    pub fn alifRustC_readMax() -> i64;
    pub fn alifRustC_sizeTMax() -> i64;
    pub fn alifRustC_smallChunk() -> i64;
    pub fn alifRustC_defaultBufferSize() -> i64;

    // ---- stat ----
    pub fn alifRustC_statAlloc() -> *mut c_void;
    pub fn alifRustC_statFree(stat: *mut c_void);
    pub fn alifRustC_fstatNoraise(fd: i32, stat: *mut c_void) -> i32;
    pub fn alifRustC_statSize(stat: *mut c_void) -> i64;
    pub fn alifRustC_statIsDir(stat: *mut c_void) -> i32;
    pub fn alifRustC_statIsChr(stat: *mut c_void) -> i32;
    pub fn alifRustC_statBlkSize(stat: *mut c_void) -> i64;

    // ---- AlifCore ----
    pub fn alifRustC_longAsInt(o: P) -> i32;
    pub fn alifRustC_longAsLongLong(o: P) -> i64;
    pub fn alifRustC_longFromLongLong(v: i64) -> P;
    pub fn alifRustC_longFromLong(v: i64) -> P;
    pub fn alifRustC_longFromSizeT(v: i64) -> P;
    pub fn alifRustC_boolFromLong(v: i64) -> P;
    pub fn alifRustC_longCheckObj(o: P) -> i32;
    pub fn alifRustC_uStrFsConverter(o: P, result: *mut P) -> i32;
    pub fn alifRustC_setFromErrnoWithFilenameObject(exc: P, filename: P) -> i32;
    pub fn alifRustC_bytesResize(p: *mut P, n: i64) -> i32;
    pub fn alifRustC_excOverflowError() -> P;
    pub fn alifRustC_setRaisedException(exc: P);
    pub fn alifRustC_typeAlloc(typ: P, nitems: i64) -> P;
    pub fn alifRustC_rawIOBaseClose(cls: P, self_: P) -> P;
    pub fn alifRustC_callFunctionOi(callable: P, name: P, flags: i32) -> P;
    pub fn alifRustC_errno() -> i32;
    pub fn alifRustC_setErrno(v: i32);
}

extern "C" {
    // ---- المخزن (BufferedIO): الحقول، من io_buffered_def.cpp ----
    pub fn alifRustC_buffered_raw(o: P) -> *mut P;
    pub fn alifRustC_buffered_int(o: P, which: i32) -> i32;
    pub fn alifRustC_buffered_setInt(o: P, which: i32, value: i32);
    pub fn alifRustC_buffered_off(o: P, which: i32) -> i64;
    pub fn alifRustC_buffered_setOff(o: P, which: i32, value: i64);
    pub fn alifRustC_buffered_buffer(o: P) -> *mut *mut c_char;
    pub fn alifRustC_buffered_allocLock() -> *mut c_void;
    pub fn alifRustC_buffered_setLock(o: P, lock: *mut c_void);
    pub fn alifRustC_buffered_setOwner(o: P, owner: u64);
    pub fn alifRustC_memAlloc(size: i64) -> *mut c_void;
    pub fn alifRustC_memFree(p: *mut c_void);

    // ---- المخزن: نداءات وبروتوكول، من io_buffered_bridges.cpp ----
    pub fn alifRustC_rawReadIntoCall(raw: P, start: *mut c_char, len: i64) -> P;
    pub fn alifRustC_rawWriteCall(raw: P, start: *mut c_char, len: i64, errnum: *mut i32) -> P;
    pub fn alifRustC_numberAsSizeT(o: P, exc: P) -> i64;
    pub fn alifRustC_exceptionMatches(exc: P) -> i32;
    pub fn alifRustC_osErrorErrno(exc: P) -> P;
    pub fn alifRustC_longAsLongAndOverflow(o: P, overflow: *mut i32) -> i64;
    pub fn alifRustC_blockingWritten() -> *mut i64;
    pub fn alifRustC_callNoArgsObj(callable: P) -> P;
    pub fn alifRustC_bytesConcat(p: *mut P, b: P) -> i32;
    pub fn alifRustC_ioStateByCls(cls: P) -> *mut c_void;
    pub fn alifRustC_ioStateByDef(self_: P) -> *mut c_void;
    pub fn alifRustC_ioStateUnsupported(state: *mut c_void) -> P;
    pub fn alifRustC_ioStateReaderType(state: *mut c_void) -> P;
    pub fn alifRustC_ioStateWriterType(state: *mut c_void) -> P;
    pub fn alifRustC_ioStateRandomType(state: *mut c_void) -> P;
    pub fn alifRustC_ioStateFileType(state: *mut c_void) -> P;
    pub fn alifRustC_isType(o: P, cls: P) -> i32;
    pub fn alifRustC_ioBaseCheckReadable(state: *mut c_void, self_: P, args: P) -> P;
    pub fn alifRustC_ioBaseCheckWritable(state: *mut c_void, self_: P, args: P) -> P;
    pub fn alifRustC_ioBaseCheckSeekable(state: *mut c_void, self_: P, args: P) -> P;
    pub fn alifRustC_excRuntimeError() -> P;
    pub fn alifRustC_fileIO_closed(o: P) -> i32;
}

extern "C" {
    // ---- النص (TextIO): محددات UStr والترميز، من io_text_bridges.cpp ----
    pub fn alifRustC_ustrKind(o: P) -> i32;
    pub fn alifRustC_ustrData(o: P) -> *const c_void;
    pub fn alifRustC_ustrLen(o: P) -> i64;
    pub fn alifRustC_ustrRead(kind: i32, data: *const c_void, index: i64) -> u32;
    pub fn alifRustC_ustrWrite(kind: i32, data: *mut c_void, index: i64, value: u32);
    pub fn alifRustC_ustr1ByteData(o: P) -> *const c_char;
    pub fn alifRustC_ustrIsAscii(o: P) -> i32;
    pub fn alifRustC_ustrCheck(o: P) -> i32;
    pub fn alifRustC_ustrSubString(o: P, start: i64, end: i64) -> P;
    pub fn alifRustC_ustrFromKindAndData(kind: i32, data: *const c_void, len: i64) -> P;
    pub fn alifRustC_ustrConcat(a: P, b: P) -> P;
    pub fn alifRustC_ustrAppendAndDel(p: *mut P, s: P);
    pub fn alifRustC_ustrJoin(sep: P, seq: P) -> P;
    pub fn alifRustC_ustrFindChar(o: P, ch: u32, start: i64, end: i64, forward: i32) -> i64;
    pub fn alifRustC_ustrFromString(s: *const c_char) -> P;
    pub fn alifRustC_ustrAsUTF8(o: P) -> *const c_char;
    pub fn alifRustC_ustrAsUTF8NoNUL(o: P) -> *const c_char;
    pub fn alifRustC_ustrDecodeUTF8Stateful(s: *const c_char, len: i64, consumed: *mut i64, is_final: i32) -> P;
    pub fn alifRustC_ustrEncodeUTF8(errors: P, text: P) -> P;
    pub fn alifRustC_emptyStr() -> P;
    pub fn alifRustC_localeEncoding() -> P;
    pub fn alifRustC_utf8Mode() -> i32;
    pub fn alifRustC_decodeUtf8FromBuffer(input: P, is_final: i32) -> P;
    pub fn alifRustC_ioStateNlDecoderType(state: *mut c_void) -> P;
    pub fn alifRustC_ioStateTextWrapperType(state: *mut c_void) -> P;

    pub fn alifRustC_listCheckExact(o: P) -> i32;
    pub fn alifRustC_listNew(n: i64) -> P;
    pub fn alifRustC_listAppend(list: P, item: P) -> i32;
    pub fn alifRustC_listSetItem(list: P, i: i64, item: P);
    pub fn alifRustC_listSize(list: P) -> i64;
    pub fn alifRustC_listItem(list: P, i: i64) -> P;

    pub fn alifRustC_bytesAsStringAndSize(o: P, s: *mut *mut c_char, len: *mut i64) -> i32;
    pub fn alifRustC_bufferLength(o: P, len: *mut i64) -> i32;
    pub fn alifRustC_fileFlush(o: P) -> i32;
    pub fn alifRustC_replaceNewline(text: P, nl: *const c_char) -> P;
    pub fn alifRustC_ioBaseCheckClosed(self_: P, args: P) -> P;

    // ---- حقول مفكك نهاية السطر وغلاف النص، من io_text_def.cpp ----
    pub fn alifRustC_nlDecoder_decoder(o: P) -> *mut P;
    pub fn alifRustC_nlDecoder_errors(o: P) -> *mut P;
    pub fn alifRustC_nlDecoder_int(o: P, which: i32) -> i32;
    pub fn alifRustC_nlDecoder_setInt(o: P, which: i32, value: i32);

    pub fn alifRustC_text_buffer(o: P) -> *mut P;
    pub fn alifRustC_text_encoding(o: P) -> *mut P;
    pub fn alifRustC_text_encoder(o: P) -> *mut P;
    pub fn alifRustC_text_decoder(o: P) -> *mut P;
    pub fn alifRustC_text_readnl(o: P) -> *mut P;
    pub fn alifRustC_text_errors(o: P) -> *mut P;
    pub fn alifRustC_text_decodedChars(o: P) -> *mut P;
    pub fn alifRustC_text_pendingBytes(o: P) -> *mut P;
    pub fn alifRustC_text_snapshot(o: P) -> *mut P;
    pub fn alifRustC_text_raw(o: P) -> *mut P;
    pub fn alifRustC_text_int(o: P, which: i32) -> i32;
    pub fn alifRustC_text_setInt(o: P, which: i32, value: i32);
    pub fn alifRustC_text_off(o: P, which: i32) -> i64;
    pub fn alifRustC_text_setOff(o: P, which: i32, value: i64);
    pub fn alifRustC_text_ratio(o: P) -> f64;
    pub fn alifRustC_text_setRatio(o: P, v: f64);
    pub fn alifRustC_text_writenl(o: P) -> *const c_char;
    pub fn alifRustC_text_setWritenl(o: P, v: *const c_char);
    pub fn alifRustC_text_state(o: P) -> *mut c_void;
    pub fn alifRustC_text_setState(o: P, state: *mut c_void);
    pub fn alifRustC_text_setEncodeFunc(o: P, on: i32);
}

extern "C" {
    // ---- الوحدة نفسها، من io_module_bridges.cpp ----
    pub fn alifRustC_ioTypeFromSpec(module: P, which: i32, base: P) -> P;
    pub fn alifRustC_moduleAddType(module: P, type_object: P) -> i32;
    pub fn alifRustC_moduleAddInt(module: P, name: *const c_char, value: i64) -> i32;
    pub fn alifRustC_moduleAddObjectRef(module: P, name: *const c_char, obj: P) -> i32;
    pub fn alifRustC_createUnsupportedOperation() -> P;
    pub fn alifRustC_excBlockingIOError() -> P;
    pub fn alifRustC_errFormatRepr(exc: P, prefix: *const c_char, obj: P);
    pub fn alifRustC_errFormatString(exc: P, prefix: *const c_char, s: *const c_char);
    pub fn alifRustC_numberCheck(o: P) -> i32;
    pub fn alifRustC_osFsPath(o: P) -> P;
    pub fn alifRustC_callFileIO(cls: P, path: P, mode: *const c_char, closefd: P, opener: P) -> P;
    pub fn alifRustC_callBuffered(cls: P, raw: P, buffering: i32) -> P;
    pub fn alifRustC_callTextWrapper(cls: P, buffer: P, encoding: *const c_char, errors: *const c_char, newline: *const c_char, lineBuffering: P) -> P;
    pub fn alifRustC_ioStateByModule(module: P) -> *mut c_void;
    pub fn alifRustC_openCodeObject(path: P) -> P;
}
