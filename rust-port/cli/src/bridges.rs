//! Declarations for the C++ bridges in `bridges.cpp`.
//!
//! Every name here is one call the ported CLI makes into the C++ core, plus the
//! few macros that have no symbol on the C++ side. The comment on each group
//! says which part of `source/Alif/alif.cpp` uses it.
#![allow(non_snake_case)]

use std::ffi::{c_char, c_int, c_long, c_void};

/// `wchar_t` on the platforms this crate is built for (Linux, macOS).
pub type Wchar = c_int;

/// `class AlifStatus` from `InitConfig.h`, mirrored. The entry point checks this
/// mirror against the C++ size and offsets before it runs anything.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlifStatus {
    pub type_: c_int,
    pub func: *const c_char,
    pub errMsg: *const c_char,
    pub exitcode: c_int,
}

extern "C" {
    /* ------------------------------ AlifStatus ------------------------------ */
    pub fn alifRustC_cli_statusSize() -> usize;
    pub fn alifRustC_cli_statusOffsets(out: *mut usize);
    pub fn alifRustC_cli_statusNoMemory(func: *const c_char) -> AlifStatus;

    /* ------------------------- التهيئة (alifMain_init) ------------------------- */
    pub fn alifRustC_cli_runtimeInitialize() -> AlifStatus;
    pub fn alifRustC_cli_mainMemoryInit() -> c_int;
    pub fn alifRustC_cli_preConfigNew() -> *mut c_void;
    pub fn alifRustC_cli_preConfigFree(pre: *mut c_void);
    pub fn alifRustC_cli_preInitializeFromArgv(pre: *mut c_void, args: *mut c_void) -> AlifStatus;
    pub fn alifRustC_cli_argvNew(argc: c_long, argv: *mut *mut c_char) -> *mut c_void;
    pub fn alifRustC_cli_argvFree(args: *mut c_void);
    pub fn alifRustC_cli_configNew() -> *mut c_void;
    pub fn alifRustC_cli_configSetBytesArgv(config: *mut c_void, argc: c_long, argv: *mut *mut c_char) -> AlifStatus;
    pub fn alifRustC_cli_initFromConfig(config: *mut c_void) -> AlifStatus;
    pub fn alifRustC_cli_configFree(config: *mut c_void);

    /* ------------------- الإعدادات (runAlif و runFile و runStdin) ------------------- */
    pub fn alifRustC_cli_configRunCommand(config: *mut c_void) -> *const Wchar;
    pub fn alifRustC_cli_configRunModule(config: *mut c_void) -> *const Wchar;
    pub fn alifRustC_cli_configRunFilename(config: *mut c_void) -> *const Wchar;
    pub fn alifRustC_cli_configProgramName(config: *mut c_void) -> *const Wchar;
    pub fn alifRustC_cli_configSkipFirstLine(config: *mut c_void) -> c_int;
    pub fn alifRustC_cli_configInteractive(config: *mut c_void) -> c_int;
    pub fn alifRustC_cli_configUseEnvironment(config: *mut c_void) -> c_int;
    pub fn alifRustC_cli_configSafePath(config: *mut c_void) -> c_int;
    pub fn alifRustC_cli_configSetSysPath0(config: *mut c_void, path0: *const Wchar);
    pub fn alifRustC_cli_configSetInspect(config: *mut c_void, inspect: c_int);
    pub fn alifRustC_cli_stdinIsTty() -> c_int;

    /* ---------------------------- الكائنات النصية ---------------------------- */
    pub fn alifRustC_cli_uStrFromWideChar(str_: *const Wchar, len: c_long) -> *mut c_void;
    pub fn alifRustC_cli_uStrAsUTF8String(obj: *mut c_void) -> *mut c_void;
    pub fn alifRustC_cli_uStrData(obj: *mut c_void) -> *const c_char;
    pub fn alifRustC_cli_bytesAsString(obj: *mut c_void) -> *const c_char;
    pub fn alifRustC_cli_uStrAsWideCharString(obj: *mut c_void) -> *mut Wchar;
    pub fn alifRustC_cli_wcsDup(str_: *const Wchar) -> *mut Wchar;
    pub fn alifRustC_cli_dataFree(ptr: *mut c_void);
    pub fn alifRustC_cli_decref(obj: *mut c_void);

    /* ------------------------------- الملفات ------------------------------- */
    pub fn alifRustC_cli_fOpenObj(name: *mut c_void, mode: *const c_char) -> *mut c_void;
    pub fn alifRustC_cli_getc(fp: *mut c_void) -> c_int;
    pub fn alifRustC_cli_ungetc(ch: c_int, fp: *mut c_void) -> c_int;
    pub fn alifRustC_cli_fclose(fp: *mut c_void) -> c_int;
    pub fn alifRustC_cli_errno() -> c_int;
    pub fn alifRustC_cli_setErrno(errnum: c_int);
    pub fn alifRustC_cli_stdoutWrite(bytes: *const c_char, length: usize);

    /* ------------------------------- التشغيل ------------------------------- */
    pub fn alifRustC_cli_compilerFlagsNew() -> *mut c_void;
    pub fn alifRustC_cli_compilerFlagsFree(flags: *mut c_void);
    pub fn alifRustC_cli_compilerFlagsIgnoreCookie(flags: *mut c_void);
    pub fn alifRustC_cli_runFileObject(fp: *mut c_void, filename: *mut c_void, closeIt: c_int, flags: *mut c_void) -> c_int;
    pub fn alifRustC_cli_runSimpleFileObject(fp: *mut c_void, filename: *mut c_void, closeIt: c_int, flags: *mut c_void) -> c_int;
    pub fn alifRustC_cli_runSimpleStringFlagsWithName(command: *const c_char, name: *const c_char, flags: *mut c_void) -> c_int;

    /* -------------------------------- الأخطاء -------------------------------- */
    pub fn alifRustC_cli_handleSystemExit(exitcode: *mut c_int) -> c_int;
    pub fn alifRustC_cli_errPrint();
    pub fn alifRustC_cli_errClear();
    pub fn alifRustC_cli_errOccurred() -> c_int;
    pub fn alifRustC_cli_errSetFromErrnoWithFilename(filename: *mut c_void);
    pub fn alifRustC_cli_exitStatusException(status: AlifStatus);

    /* ----------------------------- مسار النظام ----------------------------- */
    pub fn alifRustC_cli_interpreterGet() -> *mut c_void;
    pub fn alifRustC_cli_interpreterConfig(interp: *mut c_void) -> *mut c_void;
    pub fn alifRustC_cli_interpreterSysDict(interp: *mut c_void) -> *mut c_void;
    pub fn alifRustC_cli_globalStringPath() -> *mut c_void;
    pub fn alifRustC_cli_dictGetItemWithError(dict: *mut c_void, key: *mut c_void) -> *mut c_void;
    pub fn alifRustC_cli_listInsert(list: *mut c_void, index: c_long, item: *mut c_void) -> c_int;
    pub fn alifRustC_cli_interpreterSetRunningMain(interp: *mut c_void) -> c_int;
    pub fn alifRustC_cli_interpreterSetNotRunningMain(interp: *mut c_void);
    pub fn alifRustC_cli_pathConfigUpdateGlobal(config: *mut c_void) -> c_int;
    pub fn alifRustC_cli_pathConfigComputeSysPath0(config: *mut c_void, path0: *mut *mut c_void) -> c_int;

    /* -------------------------------- الإنهاء -------------------------------- */
    pub fn alifRustC_cli_freeRuntime();
    pub fn alifRustC_cli_flushStd();
}
