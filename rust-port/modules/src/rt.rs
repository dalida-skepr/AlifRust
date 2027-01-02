//! جسور وقت التشغيل التي تحتاجها الوحدات المنقولة إلى رست.
//!
//! كل دالة هنا تقابل دالة في AlifCore أو في مكتبة الرياضيات في النظام،
//! معرَّفة في bridges.cpp بترابط C حتى تبقى الأنواع على حدود اللغة واحدة.

use std::ffi::{c_char, c_void};

/// كائن ألف مبهم: لا نعرف تركيبه الداخلي من رست، ولا نحتاج.
#[repr(C)]
pub struct AlifObject {
    _private: [u8; 0],
}

pub type P = *mut AlifObject;

extern "C" {
    // ---- الكائنات ----
    pub fn alifRustC_floatFromDouble(v: f64) -> P;
    pub fn alifRustC_floatAsDouble(o: P) -> f64;
    pub fn alifRustC_floatValue(o: P) -> f64;
    pub fn alifRustC_floatCheckExact(o: P) -> i32;

    pub fn alifRustC_longCheck(o: P) -> i32;
    pub fn alifRustC_longCheckExact(o: P) -> i32;
    pub fn alifRustC_longFromLong(v: i64) -> P;
    pub fn alifRustC_longFromUnsignedLong(v: u64) -> P;
    pub fn alifRustC_longFromDouble(v: f64) -> P;
    pub fn alifRustC_longAsDouble(o: P) -> f64;
    pub fn alifRustC_longAsLongAndOverflow(o: P, overflow: *mut i32) -> i64;
    pub fn alifRustC_longGcd(a: P, b: P) -> P;
    pub fn alifRustC_longLShift(o: P, shift: i64) -> P;
    pub fn alifRustC_longFrexp(o: P, exponent: *mut i64) -> f64;
    pub fn alifRustC_longIsZero(o: P) -> i32;
    pub fn alifRustC_longIsPositive(o: P) -> i32;
    pub fn alifRustC_longOne() -> P;
    pub fn alifRustC_longZero() -> P;

    pub fn alifRustC_numberIndex(o: P) -> P;
    pub fn alifRustC_numberAbsolute(o: P) -> P;
    pub fn alifRustC_numberFloorDivide(a: P, b: P) -> P;
    pub fn alifRustC_numberMultiply(a: P, b: P) -> P;
    pub fn alifRustC_numberTrueDivide(a: P, b: P) -> P;

    pub fn alifRustC_incref(o: P);
    pub fn alifRustC_decref(o: P);
    // _io: أغلفة فحص القدرة
    pub fn alifRustC_callMethodNoArgs(o: P, name: P) -> P;
    pub fn alifRustC_truePtr() -> P;
    pub fn alifRustC_ioIdSeekable() -> P;
    pub fn alifRustC_ioIdReadable() -> P;
    pub fn alifRustC_ioIdWritable() -> P;
    // _io: الحالة والإغلاق
    pub fn alifRustC_ioIdClosed() -> P;
    pub fn alifRustC_ioIdIOBaseClosed() -> P;
    pub fn alifRustC_ioStrClose() -> P;
    pub fn alifRustC_ioNonePtr() -> P;
    pub fn alifRustC_ioHasAttrWithError(o: P, name: P) -> i32;
    pub fn alifRustC_ioGetOptionalAttr(o: P, name: P, res: *mut P) -> i32;
    pub fn alifRustC_ioIsTrue(o: P) -> i32;
    pub fn alifRustC_ioSetAttr(o: P, name: P, v: P) -> i32;
    pub fn alifRustC_ioGetRaisedException() -> P;
    pub fn alifRustC_ioChainExceptions1(e: P);
    pub fn alifRustC_ioSetValueError(msg: *const std::ffi::c_char);
    // تبادل مخزَّن
    pub fn alifRustC_bufOk(o: P) -> i32;
    pub fn alifRustC_bufDetached(o: P) -> i32;
    pub fn alifRustC_bufRaw(o: P) -> P;
    pub fn alifRustC_ioIdFileno() -> P;
    pub fn alifRustC_ioStrFlush() -> P;
    pub fn alifRustC_bufGetAttr(o: P, name: P) -> P;
    pub fn alifRustC_ioIdDeallocWarn() -> P;
    pub fn alifRustC_callMethodOneArg(o: P, name: P, arg: P) -> P;
    pub fn alifRustC_errClear();
    // _io: وحدة القراءة المخزَّنة
    pub fn alifRustC_bufReadahead(o: P) -> i64;
    pub fn alifRustC_bufBufferAt(o: P) -> *const std::ffi::c_void;
    pub fn alifRustC_bufAdvancePos(o: P, n: i64);
    pub fn alifRustC_bufAbsPosAdd(o: P, n: i64);
    pub fn alifRustC_ioIdRead() -> P;
    pub fn alifRustC_ioIdReadAll() -> P;
    pub fn alifRustC_bytesGetSize(o: P) -> i64;
    pub fn alifRustC_bytesConcat(dst: *mut P, src: P);
    // _io: read1
    pub fn alifRustC_bufBufferSize(o: P) -> i64;
    pub fn alifRustC_bufIsClosed(o: P) -> i32;
    pub fn alifRustC_bufWritable(o: P) -> i32;
    pub fn alifRustC_bufEnter(o: P) -> i32;
    pub fn alifRustC_bufLeave(o: P);
    pub fn alifRustC_bufReadFast(o: P, n: i64) -> P;
    pub fn alifRustC_bufFlushAndRewind(o: P) -> P;
    pub fn alifRustC_bufResetBuf(o: P);
    pub fn alifRustC_bufRawRead(o: P, buf: *mut std::ffi::c_void, n: i64) -> i64;
    pub fn alifRustC_bytesAsStringBuf(o: P) -> *mut std::ffi::c_void;
    pub fn alifRustC_bytesResize(res: *mut P, n: i64) -> i32;
    // _io: readline — نصوص وحقول ودوال ساكنة
    pub fn alifRustC_uStrData(o: P) -> *const std::ffi::c_char;
    pub fn alifRustC_uStrLen(o: P) -> i64;
    pub fn alifRustC_uStrKind(o: P) -> i32;
    pub fn alifRustC_uStrConcat(a: P, b: P) -> P;
    pub fn alifRustC_uStrSubString(o: P, start: i64, end: i64) -> P;
    pub fn alifRustC_uStrJoin(sep: P, seq: P) -> P;
    pub fn alifRustC_strEmpty() -> P;
    pub fn alifRustC_textDecodedChars(o: P) -> P;
    pub fn alifRustC_textDecodedCharsUsed(o: P) -> i64;
    pub fn alifRustC_textSetDecodedCharsUsed(o: P, v: i64);
    pub fn alifRustC_textClearSnapshot(o: P);
    pub fn alifRustC_textReadFlags(o: P, translate: *mut i32, universal: *mut i32, nl: *mut P);
    pub fn alifRustC_textWriteFlush(o: P) -> i32;
    pub fn alifRustC_textReadChunk(o: P, hint: i64) -> i32;
    pub fn alifRustC_textSetDecodedChars(o: P, chars: P);
    pub fn alifRustC_findLineEnding(
        translated: i32, universal: i32, readnl: P, kind: i32,
        start: *const std::ffi::c_char, end: *const std::ffi::c_char,
        consumed: *mut i64,
    ) -> i64;
    pub fn alifRustC_ioTrapEintr() -> i32;
    pub fn alifRustC_textCheckClosed(o: P) -> P;
    pub fn alifRustC_textCheckAttached(o: P) -> P;

    // ---- الأخطاء ----
    pub fn alifRustC_errSetString(exc: P, message: *const c_char);
    pub fn alifRustC_boolFromLong(v: i32) -> P;
    pub fn alifRustC_osErrorArabic(message: *const c_char) -> P;
    pub fn alifRustC_osErrorArabicErrno(errno: i32, message: *const c_char) -> P;
    pub fn alifRustC_dirDot() -> P;
    pub fn alifRustC_errOccurred() -> P;
    pub fn alifRustC_errExceptionMatches(exc: P) -> i32;
    pub fn alifRustC_excValueError() -> P;
    pub fn alifRustC_excOverflowError() -> P;

    // ---- الوسائط ----
    pub fn alifRustC_argCheckPositional(
        name: *const c_char,
        nargs: i64,
        min: i64,
        max: i64,
    ) -> i32;

    // ---- البحث والنداء ----
    pub fn alifRustC_lookupSpecial(o: P, name: P) -> P;
    pub fn alifRustC_callNoArgs(func: P) -> P;
    pub fn alifRustC_internFromString(s: *const c_char) -> P;

    // ---- المترابطات ----
    pub fn alifRustC_tupleCheck(o: P) -> i32;
    pub fn alifRustC_tupleSize(o: P) -> i64;
    pub fn alifRustC_tupleItem(o: P, index: i64) -> P;
    pub fn alifRustC_sequenceTuple(o: P) -> P;

    // ---- الوحدة ----
    pub fn alifRustC_moduleState(module: P) -> *mut c_void;
    pub fn alifRustC_moduleAdd(module: P, name: *const c_char, value: P) -> i32;

    // ---- الترميزات ----
    pub fn alifRustC_codecRegister(searchFunction: P) -> i32;
    pub fn alifRustC_none() -> P;

    // ---- عشوائي ----
    pub fn alifRustC_randomState(self_: P) -> *mut u32;
    pub fn alifRustC_randomIndex(self_: P) -> *mut i32;
    pub fn alifRustC_randomWithLock(
        self_: P,
        func: unsafe extern "C" fn(P) -> P,
    ) -> P;
    pub fn alifRustC_randomSeedWithLock(
        self_: P,
        n: P,
        func: unsafe extern "C" fn(P, P) -> P,
    ) -> P;
    pub fn alifRustC_randomBitsWithLock(
        self_: P,
        k: i32,
        func: unsafe extern "C" fn(P, i32) -> P,
    ) -> P;
    pub fn alifRustC_randomTypeFromSpec(module: P) -> P;
    pub fn alifRustC_randomTypeCheck(self_: P) -> i32;
    pub fn alifRustC_randomLongAbs() -> P;
    pub fn alifRustC_uRandomNonBlock(buf: *mut u8, size: i64) -> i32;
    pub fn alifRustC_timeNow(out: *mut i64) -> i32;
    pub fn alifRustC_monotonic(out: *mut i64) -> i32;
    pub fn alifRustC_getpid() -> i32;
    pub fn alifRustC_objectHash(o: P) -> i64;
    pub fn alifRustC_callOneArg(func: P, arg: P) -> P;
    pub fn alifRustC_longFromSizeT(v: i64) -> P;
    pub fn alifRustC_longNumBits(o: P) -> i64;
    pub fn alifRustC_longAsByteArrayLittle(o: P, buf: *mut u8, size: u64) -> i32;
    pub fn alifRustC_longFromByteArray(buf: *const u8, size: u64, little: i32, signed: i32) -> P;
    pub fn alifRustC_longAsInt(o: P) -> i32;
    pub fn alifRustC_excTypeError() -> P;
    pub fn alifRustC_noKeywords(name: *const c_char, kwds: P) -> i32;
    pub fn alifRustC_moduleAddType(module: P, type_object: P) -> i32;

    // ---- الوقت ----
    pub fn alifRustC_secondsDouble(t: i64) -> f64;
    pub fn alifRustC_fromSecondsObject(o: P, out: *mut i64) -> i32;
    pub fn alifRustC_asTimeSpec(t: i64, sec: *mut i64, nsec: *mut i64) -> i32;
    pub fn alifRustC_clockNanosleepAbs(sec: i64, nsec: i64) -> i32;
    pub fn alifRustC_eintr() -> i32;
    pub fn alifRustC_parseTimeTArg(args: P, out: *mut i64) -> i32;
    pub fn alifRustC_localtime(when: i64, tm: *mut c_void) -> i32;
    pub fn alifRustC_tmSize() -> i64;
    pub fn alifRustC_tmZero(tm: *mut c_void);
    pub fn alifRustC_tmField(tm: *mut c_void, field: i32) -> i64;
    pub fn alifRustC_tmSet(tm: *mut c_void, field: i32, value: i64);
    pub fn alifRustC_tmSetRaw(tm: *mut c_void, field: i32, value: i64);
    pub fn alifRustC_tmZone(tm: *mut c_void) -> P;
    pub fn alifRustC_tmGmtoff(tm: *mut c_void) -> i64;
    pub fn alifRustC_unpackOneArg(args: P, name: *const c_char, out: *mut P) -> i32;
    pub fn alifRustC_unpackTmFields(args: P, out: *mut i32, withMessage: i32) -> i32;
    pub fn alifRustC_isStructTime(args: P) -> i32;
    pub fn alifRustC_structSeqItem(args: P, index: i64) -> P;
    pub fn alifRustC_tmSetZone(tm: *mut c_void, o: P) -> i32;
    pub fn alifRustC_tmSetGmtoff(tm: *mut c_void, o: P) -> i32;
    pub fn alifRustC_dictNew() -> P;
    pub fn alifRustC_dictSetItemString(d: P, key: *const c_char, value: P) -> i32;
    pub fn alifRustC_uStrFromRustStr(ptr: *const c_char, len: i64) -> P;
    pub fn alifRustC_timeStructTimeType() -> P;
    pub fn alifRustC_tmZoneName(tm: *mut c_void) -> P;
    pub fn alifRustC_tmGmtoffDiff(tm: *mut c_void, when: i64) -> i64;
    pub fn alifRustC_hasTmZone() -> i32;
    pub fn alifRustC_tmRawField(tm: *mut c_void, field: i32) -> i64;

    // ---- متفرقات ----
    pub fn alifRustC_bitLength(v: u64) -> i32;
    pub fn alifRustC_errno() -> i32;
    pub fn alifRustC_setErrno(v: i32);
    pub fn alifRustC_edom() -> i32;
    pub fn alifRustC_erange() -> i32;

    // ---- مكتبة الرياضيات في النظام (نفس دوال ++C حتى يتصرف errno بالمثل) ----
    pub fn alifRustC_sin(x: f64) -> f64;
    pub fn alifRustC_cos(x: f64) -> f64;
    pub fn alifRustC_tan(x: f64) -> f64;
    pub fn alifRustC_exp(x: f64) -> f64;
    pub fn alifRustC_sqrt(x: f64) -> f64;
    pub fn alifRustC_fabs(x: f64) -> f64;
    pub fn alifRustC_log(x: f64) -> f64;
    pub fn alifRustC_ceil(x: f64) -> f64;
    pub fn alifRustC_floor(x: f64) -> f64;
    pub fn alifRustC_fma(x: f64, y: f64, z: f64) -> f64;
    pub fn alifRustC_frexp(x: f64, e: *mut i32) -> f64;
    pub fn alifRustC_ldexp(x: f64, e: i32) -> f64;

    // ---- الإشارة ----
    pub fn alifRustC_longFromVoidPtr(p: *mut c_void) -> P;
    pub fn alifRustC_defaultHandlerSlot() -> *mut P;
    pub fn alifRustC_ignoreHandlerSlot() -> *mut P;
    pub fn alifRustC_nsig() -> i32;
    pub fn alifRustC_handlerTripped(signum: i32) -> *mut i32;
    pub fn alifRustC_atomicStoreIntRelaxed(p: *mut i32, v: i32);
    pub fn alifRustC_setSig(signum: i32, handlerValue: i32) -> i32;
    pub fn alifRustC_sigPipe() -> i32;
    pub fn alifRustC_sigXfz() -> i32;
    pub fn alifRustC_sigXfsz() -> i32;
    pub fn alifRustC_interpreterGet() -> *mut c_void;
    pub fn alifRustC_threadCanHandleSignals(interp: *mut c_void) -> i32;

    // ---- نظام_التشغيل ----
    pub fn alifRustC_cpuCountConfig() -> i64;
    pub fn alifRustC_sysconfCpuCount() -> i64;
    pub fn alifRustC_getcwd(buflen: i64) -> *mut c_char;
    pub fn alifRustC_freeCwd(buf: *mut c_char);
    pub fn alifRustC_strlen(s: *const c_char) -> i64;
    pub fn alifRustC_enoent() -> i32;
    pub fn alifRustC_defaultDirFd() -> i32;
    pub fn alifRustC_mkdir(narrow: *const c_char, mode: i32, dirFd: i32) -> i32;
    pub fn alifRustC_pathObjectError(path: P) -> P;
    pub fn alifRustC_posixStatResultType() -> P;
    pub fn alifRustC_posixStateSetStatType(module: P, type_: P);
    pub fn alifRustC_posixStateStatType(module: P) -> P;
    pub fn alifRustC_posixStateSetBillion(module: P, billion: P);
    pub fn alifRustC_posixStateBillion(module: P) -> P;
    pub fn alifRustC_posixModuleAddConstants(module: P) -> i32;
    pub fn alifRustC_moduleAddObjectRef(module: P, name: *const c_char, obj: P) -> i32;
    pub fn alifRustC_posixDirEntryType(module: P) -> P;
    pub fn alifRustC_posixNewSimpleType(which: i32) -> P;
    pub fn alifRustC_bytesFromStringAndSize(s: *const c_char, len: i64) -> P;
    pub fn alifRustC_uStrDecodeFSDefault(s: *const c_char) -> P;
    pub fn alifRustC_uStrDecodeFSDefaultSize(s: *const c_char, len: i64) -> P;
    pub fn alifRustC_uStrCheck(o: P) -> i32;
    pub fn alifRustC_bytesCheck(o: P) -> i32;
    pub fn alifRustC_increfRet(o: P) -> P;
    pub fn alifRustC_fsPathFallback(o: P) -> P;
    pub fn alifRustC_bytesAsString(o: P) -> *const c_char;
    pub fn alifRustC_longAsIntChecked(o: P) -> i32;
    pub fn alifRustC_dirFdConverter(o: P, out: *mut i32) -> i32;
    pub fn alifRustC_pathToNarrow(o: P, allowFd: i32, outBytes: *mut P, outFd: *mut i32) -> i32;
    pub fn alifRustC_unpackKeywords(
        fname: *const c_char,
        keywords: *const *const c_char,
        args: *const P,
        nargs: i64,
        kwnames: P,
        out: *mut P,
        nOut: i32,
        minpos: i32,
        maxpos: i32,
        minkw: i32,
    ) -> i32;
    pub fn alifRustC_statCall(
        fd: i32,
        narrow: *const c_char,
        dirFd: i32,
        follow: i32,
        out: *mut i64,
    ) -> i32;
    pub fn alifRustC_statResultNew(module: P) -> P;
    pub fn alifRustC_structSeqSetItem(seq: P, index: i64, value: P);
    pub fn alifRustC_longFromTimeT(t: i64) -> P;
    pub fn alifRustC_numberAdd(a: P, b: P) -> P;
    pub fn alifRustC_longFromLongLong(v: i64) -> P;
    pub fn alifRustC_longFromUnsignedLongLong(v: u64) -> P;
    pub fn alifRustC_opendir(name: *const c_char) -> *mut c_void;
    pub fn alifRustC_readdir(dirp: *mut c_void, len: *mut i64) -> *const c_char;
    pub fn alifRustC_closedir(dirp: *mut c_void);
    pub fn alifRustC_listNew() -> P;
    pub fn alifRustC_listAppend(list: P, item: P) -> i32;
    pub fn alifRustC_objectIsTrue(o: P) -> i32;
}
