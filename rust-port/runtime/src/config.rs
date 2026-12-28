//! `_alifConfig_read`: ترتيب قراءة التكوين.
//!
//! `AlifConfig` و`AlifPreCmdline` بنيتان ++C، وتبقيان كذلك؛ رست تحمل الترتيب
//! والتحقق فقط، وتصل إلى الحقول بحواشٍ في `InitConfig.cpp` (حيث الدوالّ الساكنة
//! `config_getGlobalVars` و`core_readPreCMDLine` و`config_readCMDLine` و`config_read`
//! مرئية في نفس وحدة الترجمة).

use std::ffi::{c_int, c_void};

use crate::wstrlist::alifRustWStringList_copy;

pub type P = *mut c_void;

extern "C" {
    fn alifRustC_cfgPreInitialize(cfg: P, statusOut: P);
    fn alifRustC_cfgGlobalVars(cfg: P);
    fn alifRustC_cfgOrigArgv(cfg: P) -> P;
    fn alifRustC_cfgArgv(cfg: P) -> P;
    fn alifRustC_cfgIsolated(cfg: P) -> c_int;
    fn alifRustC_cfgSetSafePath(cfg: P, value: c_int);
    fn alifRustC_cfgSetUseEnvironment(cfg: P, value: c_int);
    fn alifRustC_cfgSetUserSiteDirectory(cfg: P, value: c_int);
    fn alifRustC_preCMDLineNew() -> P;
    fn alifRustC_preCMDLineDelete(line: P);
    fn alifRustC_preCMDLineClear(line: P);
    fn alifRustC_cfgCoreReadPreCMDLine(cfg: P, line: P, statusOut: P);
    fn alifRustC_cfgReadCMDLine(cfg: P, statusOut: P);
    fn alifRustC_cfgRead(cfg: P, computePath: c_int, statusOut: P);

    fn alifRustC_statusType(status: P) -> c_int;
    fn alifRustStatus_noMemory(status: P);

    fn alifRustC_wslLength(list: P) -> i64;
    fn alifRustC_wslItems(list: P) -> *mut *mut i32;
    fn wcscmp(a: *const i32, b: *const i32) -> c_int;
}

const TYPE_OK: c_int = 0;

static EMPTY_WIDE: [i32; 1] = [0];

/// هل الحالة الحالية استثناء (أي ليست `OK`)؟ مقابل `ALIFSTATUS_EXCEPTION`.
unsafe fn is_exception(status: P) -> bool {
    alifRustC_statusType(status) != TYPE_OK
}

/// `_alifConfig_read`
#[no_mangle]
pub unsafe extern "C" fn alifRustConfig_read(cfg: P, computePath: c_int, statusOut: P) {
    alifRustC_cfgPreInitialize(cfg, statusOut);
    if is_exception(statusOut) {
        return;
    }

    alifRustC_cfgGlobalVars(cfg);

    let origArgv = alifRustC_cfgOrigArgv(cfg);
    let argv = alifRustC_cfgArgv(cfg);

    // الشرط كما في ++C حرفيًا: انسخ argv إلى origArgv إن كان فارغًا، إلا إذا كان
    // argv عنصرًا واحدًا هو النص الفارغ.
    let argvIsSingleEmpty = alifRustC_wslLength(argv) == 1
        && wcscmp(*alifRustC_wslItems(argv), EMPTY_WIDE.as_ptr()) == 0;

    if alifRustC_wslLength(origArgv) == 0 && !argvIsSingleEmpty {
        if alifRustWStringList_copy(origArgv, argv) < 0 {
            alifRustStatus_noMemory(statusOut);
            return;
        }
    }

    let line = alifRustC_preCMDLineNew();

    alifRustC_cfgCoreReadPreCMDLine(cfg, line, statusOut);
    if is_exception(statusOut) {
        alifRustC_preCMDLineClear(line);
        alifRustC_preCMDLineDelete(line);
        return;
    }

    if alifRustC_cfgIsolated(cfg) != 0 {
        alifRustC_cfgSetSafePath(cfg, 1);
        alifRustC_cfgSetUseEnvironment(cfg, 0);
        alifRustC_cfgSetUserSiteDirectory(cfg, 0);
    }

    alifRustC_cfgReadCMDLine(cfg, statusOut);
    if is_exception(statusOut) {
        alifRustC_preCMDLineClear(line);
        alifRustC_preCMDLineDelete(line);
        return;
    }

    alifRustC_cfgRead(cfg, computePath, statusOut);
    if is_exception(statusOut) {
        alifRustC_preCMDLineClear(line);
        alifRustC_preCMDLineDelete(line);
        return;
    }

    // نجاح: الحالة OK، ثم تحرير سطر الأوامر المسبق.
    crate::status::alifRustStatus_ok(statusOut);
    alifRustC_preCMDLineClear(line);
    alifRustC_preCMDLineDelete(line);
}
