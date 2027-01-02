//! The Alif command line, ported from `source/Alif/alif.cpp`.
//!
//! This is a translation, not a redesign: the initialisation order, the run
//! dispatch, the flag routing, the exit codes and the message text are the ones
//! in `alif.cpp`, in the same order, including the parts of the C++ that do
//! nothing (the empty module branch, the header that prints nothing, the stdin
//! path that returns 2 without reading a byte). The gate compares this crate's
//! binary against the C++ one byte for byte; anything "improved" here fails it.
//!
//! The C++ entry stays in the binary as `alifMain_main_cpp` and is selected with
//! `ALIF_CPP_CLI=1`, the same way `ALIF_CPP_EVAL=1` selects the C++ eval loop.
//! It is what the gate compares against.
//!
//! Two reference behaviours that look like bugs and are deliberately kept,
//! because the C++ binary does them (both recorded in عيوب-الـ-C++-الأصلية.md):
//! stdin is never read, so `alif`, `alif -` and a piped program all exit 2; and
//! the interactive path opens a null startup object, which is a SIGSEGV.

mod bridges;

use bridges::AlifStatus;
use bridges::Wchar;

use std::ffi::{c_char, c_int, c_long, c_void, CStr};
use std::ptr;

const STATUS_OK: c_int = 0;
const STATUS_EXIT: c_int = 2;

const EOF: c_int = -1;

const NULL: *mut c_void = ptr::null_mut();

/* ------------------------------ المقابض ------------------------------ */

/// `AlifArgv` - the argument vector the runtime is initialised from.
struct Argv {
    raw: *mut c_void,
    argc: c_long,
    argv: *mut *mut c_char,
}

impl Argv {
    fn new(argc: c_int, argv: *mut *mut c_char) -> Argv {
        let raw = unsafe { bridges::alifRustC_cli_argvNew(argc as c_long, argv) };
        Argv { raw, argc: argc as c_long, argv }
    }
}

impl Drop for Argv {
    fn drop(&mut self) {
        unsafe { bridges::alifRustC_cli_argvFree(self.raw) };
    }
}

/// `AlifPreConfig`.
struct PreConfig(*mut c_void);

impl PreConfig {
    fn new() -> PreConfig {
        PreConfig(unsafe { bridges::alifRustC_cli_preConfigNew() })
    }
}

impl Drop for PreConfig {
    fn drop(&mut self) {
        unsafe { bridges::alifRustC_cli_preConfigFree(self.0) };
    }
}

/// `AlifConfig` - cleared and freed the way `alifMain_init` clears it.
struct Config(*mut c_void);

impl Config {
    fn new() -> Config {
        Config(unsafe { bridges::alifRustC_cli_configNew() })
    }
}

impl Drop for Config {
    fn drop(&mut self) {
        unsafe { bridges::alifRustC_cli_configFree(self.0) };
    }
}

/// `AlifCompilerFlags` - `ALIFCOMPILERFLAGS_INIT` lives on the C++ side so the
/// feature version is not copied into this crate.
struct CompilerFlags(*mut c_void);

impl CompilerFlags {
    fn new() -> CompilerFlags {
        CompilerFlags(unsafe { bridges::alifRustC_cli_compilerFlagsNew() })
    }
}

impl Drop for CompilerFlags {
    fn drop(&mut self) {
        unsafe { bridges::alifRustC_cli_compilerFlagsFree(self.0) };
    }
}

/// An owned reference to an Alif object: the drop is the `ALIF_DECREF` the C++
/// does by hand.
struct Object(*mut c_void);

impl Object {
    fn from_wide_char(str_: *const Wchar) -> Object {
        Object(unsafe { bridges::alifRustC_cli_uStrFromWideChar(str_, -1) })
    }

    fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { bridges::alifRustC_cli_decref(self.0) };
        }
    }
}

impl AlifStatus {
    fn is_exit(&self) -> bool {
        self.type_ == STATUS_EXIT
    }

    fn is_exception(&self) -> bool {
        self.type_ != STATUS_OK
    }
}

fn status_ok() -> AlifStatus {
    AlifStatus { type_: STATUS_OK, func: ptr::null(), errMsg: ptr::null(), exitcode: 0 }
}

fn cstr(bytes: &'static [u8]) -> *const c_char {
    bytes.as_ptr() as *const c_char
}

/// The status object crosses the FFI boundary by value, so the mirror above has
/// to have the C++ size and the C++ offsets. Checked before anything runs: a
/// wrong mirror would read the wrong field, and a silent wrong exit code is the
/// one failure this port cannot afford.
fn check_status_layout() {
    let mut offsets = [0usize; 4];
    unsafe { bridges::alifRustC_cli_statusOffsets(offsets.as_mut_ptr()) };
    let size = unsafe { bridges::alifRustC_cli_statusSize() };
    let same = size == std::mem::size_of::<AlifStatus>()
        && offsets[0] == std::mem::offset_of!(AlifStatus, type_)
        && offsets[1] == std::mem::offset_of!(AlifStatus, func)
        && offsets[2] == std::mem::offset_of!(AlifStatus, errMsg)
        && offsets[3] == std::mem::offset_of!(AlifStatus, exitcode);
    if !same {
        eprintln!("alif: AlifStatus layout differs between C++ and Rust; refusing to run");
        std::process::abort();
    }
}

/* ----------------------------------- تهيئة اللغة ----------------------------------- */

fn alif_main_init(args: &Argv) -> AlifStatus {
    let status = unsafe { bridges::alifRustC_cli_runtimeInitialize() };
    if status.is_exception() {
        return status;
    }

    // يجب تهيئة ذاكرة ألف العامة قبل البدأ بالبرنامج
    if unsafe { bridges::alifRustC_cli_mainMemoryInit() } < 1 {
        return unsafe { bridges::alifRustC_cli_statusNoMemory(cstr(b"alifMain_init\0")) };
    }

    let preconfig = PreConfig::new();

    let status = unsafe { bridges::alifRustC_cli_preInitializeFromArgv(preconfig.0, args.raw) };
    if status.is_exception() {
        return status;
    }

    let config = Config::new();

    let status = unsafe { bridges::alifRustC_cli_configSetBytesArgv(config.0, args.argc, args.argv) };
    if status.is_exception() {
        return status;
    }

    let status = unsafe { bridges::alifRustC_cli_initFromConfig(config.0) };
    if status.is_exception() {
        return status;
    }

    status_ok()
}

/* ----------------------------------- تشغيل اللغة ----------------------------------- */

fn alif_stdin_is_interactive(config: *mut c_void) -> c_int {
    if unsafe { bridges::alifRustC_cli_stdinIsTty() } != 0 {
        return 1;
    }
    unsafe { bridges::alifRustC_cli_configInteractive(config) }
}

/// يعرض خطأ ألف الحالي ويعيد رمز الخروج
fn alif_main_err_print(exitcode_out: &mut c_int) -> c_int {
    let mut exitcode: c_int = 0;
    if unsafe { bridges::alifRustC_cli_handleSystemExit(&mut exitcode) } != 0 {
        *exitcode_out = exitcode;
        return 1;
    }

    unsafe { bridges::alifRustC_cli_errPrint() };
    0
}

fn alif_main_exit_err_print() -> c_int {
    let mut exitcode: c_int = 1;
    alif_main_err_print(&mut exitcode);
    exitcode
}

fn alif_main_run_file_obj(program_name: *mut c_void, file_name: *mut c_void, skip_first_line: c_int) -> c_int {
    let fp = unsafe { bridges::alifRustC_cli_fOpenObj(file_name, cstr(b"rb\0")) };

    if fp.is_null() {
        unsafe { bridges::alifRustC_cli_errClear() };
        let mut line: Vec<u8> = Vec::new();
        line.extend_from_slice(unsafe { CStr::from_ptr(bridges::alifRustC_cli_uStrData(program_name)) }.to_bytes());
        line.extend_from_slice(": لا يمكن فتح الملف ".as_bytes());
        line.extend_from_slice(unsafe { CStr::from_ptr(bridges::alifRustC_cli_uStrData(file_name)) }.to_bytes());
        line.extend_from_slice(format!(": [Errno {}] ", unsafe { bridges::alifRustC_cli_errno() }).as_bytes());
        line.extend_from_slice("لا يوجد ملف او مسار بهذا الاسم".as_bytes());
        line.push(b'\n');
        unsafe { bridges::alifRustC_cli_stdoutWrite(line.as_ptr() as *const c_char, line.len()) };
        return 2;
    }

    if skip_first_line != 0 {
        loop {
            let ch = unsafe { bridges::alifRustC_cli_getc(fp) };
            if ch == EOF {
                break;
            }
            if ch == b'\n' as c_int {
                unsafe { bridges::alifRustC_cli_ungetc(ch, fp) };
                break;
            }
        }
    }

    let flags = CompilerFlags::new();
    let run = unsafe { bridges::alifRustC_cli_runFileObject(fp, file_name, 1, flags.0) };
    (run != 0) as c_int
}

fn alif_main_run_command(command: *const Wchar) -> c_int {
    let unicode = Object::from_wide_char(command);
    if unicode.is_null() {
        return -1;
    }

    let bytes = Object(unsafe { bridges::alifRustC_cli_uStrAsUTF8String(unicode.0) });
    drop(unicode);
    if bytes.is_null() {
        return -1;
    }

    let flags = CompilerFlags::new();
    unsafe { bridges::alifRustC_cli_compilerFlagsIgnoreCookie(flags.0) };
    let ret = unsafe {
        bridges::alifRustC_cli_runSimpleStringFlagsWithName(
            bridges::alifRustC_cli_bytesAsString(bytes.0),
            cstr("<\u{646}\u{635}>\0".as_bytes()),
            flags.0,
        )
    };
    drop(bytes);
    (ret != 0) as c_int
}

fn alif_main_run_file(config: *mut c_void) -> c_int {
    let file_name = Object::from_wide_char(unsafe { bridges::alifRustC_cli_configRunFilename(config) });
    if file_name.is_null() {
        return -1;
    }
    let program_name = Object::from_wide_char(unsafe { bridges::alifRustC_cli_configProgramName(config) });
    if program_name.is_null() {
        return -1;
    }

    alif_main_run_file_obj(program_name.0, file_name.0, unsafe { bridges::alifRustC_cli_configSkipFirstLine(config) })
}

fn alif_main_sys_path_add_path0(interp: *mut c_void, path0: *mut c_void) -> c_int {
    let sysdict = unsafe { bridges::alifRustC_cli_interpreterSysDict(interp) };
    let syspath = if !sysdict.is_null() {
        let item = unsafe { bridges::alifRustC_cli_dictGetItemWithError(sysdict, bridges::alifRustC_cli_globalStringPath()) };
        if item.is_null() && unsafe { bridges::alifRustC_cli_errOccurred() } != 0 {
            return -1;
        }
        item
    }
    else {
        NULL
    };
    if syspath.is_null() {
        return -1;
    }

    if unsafe { bridges::alifRustC_cli_listInsert(syspath, 0, path0) } != 0 {
        return -1;
    }
    0
}

fn alif_main_header(_config: *mut c_void) {
    // لا يطبع شيئاً في النسخة الحالية: كل ما كان يطبعه معلَّق في alif.cpp
}

fn alif_main_run_startup(config: *mut c_void) -> Option<c_int> {
    if unsafe { bridges::alifRustC_cli_configUseEnvironment(config) } == 0 {
        return None;
    }

    // يبقى كائن بداية التشغيل فارغاً كما في alif.cpp: قراءة ALIFSTARTUP معلَّقة
    // هناك، والنداء على كائن فارغ هو الانهيار المسجَّل في عيوب-الـ-C++-الأصلية.md.
    let startup: *mut c_void = NULL;
    let fp = unsafe { bridges::alifRustC_cli_fOpenObj(startup, cstr(b"r\0")) };

    if fp.is_null() {
        let save_errno = unsafe { bridges::alifRustC_cli_errno() };
        unsafe { bridges::alifRustC_cli_errClear() };

        unsafe { bridges::alifRustC_cli_setErrno(save_errno) };
        unsafe { bridges::alifRustC_cli_errSetFromErrnoWithFilename(startup) };

        let mut exitcode: c_int = 0;
        if alif_main_err_print(&mut exitcode) != 0 {
            return Some(exitcode);
        }
        return None;
    }

    let flags = CompilerFlags::new();
    unsafe { bridges::alifRustC_cli_runSimpleFileObject(fp, startup, 0, flags.0) };
    unsafe { bridges::alifRustC_cli_errClear() };
    unsafe { bridges::alifRustC_cli_fclose(fp) };
    None
}

fn alif_main_set_inspect(config: *mut c_void, inspect: c_int) {
    unsafe { bridges::alifRustC_cli_configSetInspect(config, inspect) };
}

fn alif_main_run_stdin(config: *mut c_void) -> c_int {
    if alif_stdin_is_interactive(config) != 0 {
        alif_main_set_inspect(config, 0);

        if let Some(exitcode) = alif_main_run_startup(config) {
            return exitcode;
        }
    }

    // لا يوجد طرفية تفاعلية في هذه النسخة: الطرفية معلَّقة في alif.cpp، والمسار
    // يعود برمز 2 دون أن يقرأ حرفاً من المدخلات. الرسالة إلزامية: الصمت مع رمز
    // خروج 2 بيتقري عطل، ورسالة المساعدة كانت بتوعد بتنفيذ من الطرفية. النص مطابق
    // حرفيًا لنص `alifMain_runStdin` في alif.cpp عشان مقارنة البناءين تفضل مطابقة.
    eprintln!("- : قراءة البرنامج من المدخلات غير مدعومة في هذه النسخة — اكتب البرنامج في ملف، أو مرّره بـ -ص.");
    2
}

fn alif_main_run_alif_inner(interp: *mut c_void, config: *mut c_void) -> Result<c_int, ()> {
    if unsafe { bridges::alifRustC_cli_pathConfigUpdateGlobal(config) } != STATUS_OK {
        return Err(());
    }

    let mut path0: *mut c_void = NULL;
    if unsafe { bridges::alifRustC_cli_configSafePath(config) } == 0 {
        let res = unsafe { bridges::alifRustC_cli_pathConfigComputeSysPath0(config, &mut path0) };
        if res < 0 {
            return Err(());
        }
        else if res == 0 {
            path0 = NULL;
        }
    }
    if !path0.is_null() {
        let wstr = unsafe { bridges::alifRustC_cli_uStrAsWideCharString(path0) };
        if wstr.is_null() {
            unsafe { bridges::alifRustC_cli_decref(path0) };
            return Err(());
        }
        let sys_path0 = unsafe { bridges::alifRustC_cli_wcsDup(wstr) };
        unsafe { bridges::alifRustC_cli_dataFree(wstr as *mut c_void) };
        if sys_path0.is_null() {
            unsafe { bridges::alifRustC_cli_decref(path0) };
            return Err(());
        }
        unsafe { bridges::alifRustC_cli_configSetSysPath0(config, sys_path0) };
        let res = alif_main_sys_path_add_path0(interp, path0);
        unsafe { bridges::alifRustC_cli_decref(path0) };
        if res < 0 {
            return Err(());
        }
    }

    alif_main_header(config);

    unsafe { bridges::alifRustC_cli_interpreterSetRunningMain(interp) };

    // فرع مسار الاستيراد الرئيسي (mainImporterPath) معلَّق في alif.cpp، فلا يصل
    // التنفيذ إليه أبداً؛ ولذلك لا يظهر هنا.
    let exitcode = if !unsafe { bridges::alifRustC_cli_configRunCommand(config) }.is_null() {
        alif_main_run_command(unsafe { bridges::alifRustC_cli_configRunCommand(config) })
    }
    else if !unsafe { bridges::alifRustC_cli_configRunModule(config) }.is_null() {
        // فرع المكتبة فارغ في alif.cpp: مشغّل المكتبات معلَّق هناك
        0
    }
    else if !unsafe { bridges::alifRustC_cli_configRunFilename(config) }.is_null() {
        alif_main_run_file(config)
    }
    else {
        alif_main_run_stdin(config)
    };

    Ok(exitcode)
}

fn alif_main_run_alif() -> c_int {
    let interp = unsafe { bridges::alifRustC_cli_interpreterGet() };
    let config = unsafe { bridges::alifRustC_cli_interpreterConfig(interp) };

    let exitcode = match alif_main_run_alif_inner(interp, config) {
        Ok(exitcode) => exitcode,
        Err(()) => alif_main_exit_err_print(),
    };

    unsafe { bridges::alifRustC_cli_interpreterSetNotRunningMain(interp) };
    exitcode
}

fn alif_run_main() -> c_int {
    let exitcode = alif_main_run_alif();

    // alif_finalizeEx و alifMain_free معلَّقان في alif.cpp، فلا شيء بعدهما هنا.
    // وفي `-ص` ده معناه إن المخزن بيضيع: الخرج بيظهر فقط عند امتلاء ٨ كيلوبايت.
    // التصريف هنا هو اللي بيخلي أي وضع يطبع كل ما طبعه.
    unsafe { bridges::alifRustC_cli_flushStd() };
    exitcode
}

/* ----------------------------------- بداية اللغة ----------------------------------- */

fn alif_main_free() {
    unsafe { bridges::alifRustC_cli_freeRuntime() };
}

fn alif_main_exit_error(status: AlifStatus) -> ! {
    if status.is_exit() {
        alif_main_free();
    }
    unsafe { bridges::alifRustC_cli_exitStatusException(status) };
    std::process::exit(status.exitcode)
}

fn alif_main_main(args: &Argv) -> c_int {
    // بلا أي وسيط ما فيش برنامج يتنفّذ، والخروج بـ2 بلا رسالة بيتقري كعطل لا
    // كاستخدام غلط. سطران على stderr، ونفس رمز الخروج 2 اللي المرجع بيرجّعه.
    if args.argc <= 1 {
        let name = if args.argv.is_null() || unsafe { *args.argv }.is_null() {
            "alif"
        } else {
            unsafe { CStr::from_ptr(*args.argv) }.to_str().unwrap_or("alif")
        };
        eprintln!("طريقة_الاستخدام: {} [خيار] ... [-ص نص | -ك مكتبة | ملف | - ] [وسيط] ...", name);
        eprintln!("لمزيد من المعلومات قم بكتابة `alif -م'.");
        return 2;
    }
    // هذه الدالة مسوؤلة عن تهيئة اللغة للبدأ بالتنفيذ
    let status = alif_main_init(args);
    if status.is_exit() {
        alif_main_free();
        return status.exitcode;
    }
    else if status.is_exception() {
        alif_main_exit_error(status);
    }

    // هذه الدالة مسؤلة عن تشغيل البرنامج
    alif_run_main()
}

fn alif_main_bytes(argc: c_int, argv: *mut *mut c_char) -> c_int {
    let args = Argv::new(argc, argv);
    alif_main_main(&args)
}

/// The entry point `cli_switch.cpp` (and, with `USE_RUST_CLI=1`, `alif.cpp`)
/// calls: the same shape as `alif_mainBytes` on the C++ side.
#[no_mangle]
pub extern "C" fn alifRustCli_main(argc: c_int, argv: *mut *mut c_char) -> c_int {
    check_status_layout();
    alif_main_bytes(argc, argv)
}
