//! `PreConfig`: طبقة التهيئة المسبقة — الحالة الافتراضية، والنسخ، وقيم البيئة.
//!
//! البنية تبقى ++C (`AlifPreConfig` صنف بحقول `AlifIntT` فقط)، ورست تكتب حقولها
//! عبر بنية معكوسة `#[repr(C)]`، وفي ++C `static_assert` على الحجم يمنع انحراف
//! التخطيط بصمت إذا أُضيف حقل هناك.

use std::ffi::{c_char, c_int, c_void};

pub type P = *mut c_void;

pub const INIT_COMPAT: i32 = 1;
pub const INIT_ALIF: i32 = 2;
pub const INIT_ISOLATED: i32 = 3;

/// معكوس `AlifPreConfig`: تسعة حقول `AlifIntT`، وعشرة على ويندوز.
///
/// الحقل العاشر `legacyWindowsFSEncoding` في ++C محاط بـ `#ifdef _WINDOWS` ويقع
/// بين `coerceCLocaleWarn` و`utf8Mode`، فكل حقل بعده ينزاح أربعة بايت هناك.
/// ترتيبه هنا هو ترتيبه في الصنف، والشرط في PreConfig.cpp يثبّت الإزاحة حقلًا حقلًا
/// على المنصتين.
#[repr(C)]
pub struct PreConfig {
    pub config_init: i32,
    pub parse_argv: i32,
    pub isolated: i32,
    pub use_environment: i32,
    pub configure_locale: i32,
    pub coerce_c_locale: i32,
    pub coerce_c_locale_warn: i32,
    #[cfg(windows)]
    pub legacy_windows_fs_encoding: i32,
    pub utf8_mode: i32,
    pub dev_mode: i32,
}

extern "C" {
    fn alifRustC_pcGetenv(name: *const c_char) -> *const c_char;
    fn alifRustC_pcGetIsolatedFlag() -> c_int;
    fn alifRustC_pcSetIsolatedFlag(v: c_int);
    fn alifRustC_pcGetIgnoreEnvironmentFlag() -> c_int;
    fn alifRustC_pcSetIgnoreEnvironmentFlag(v: c_int);
    fn alifRustC_pcGetUTF8Mode() -> c_int;
    fn alifRustC_pcSetUTF8Mode(v: c_int);
}

/// `_alifPreConfig_initCompatConfig`: كل الحقول صفر، ثم قيم وضع التوافق.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_initCompatConfig(cfg: P) {
    let c = &mut *(cfg as *mut PreConfig);
    #[allow(unused_mut)]
    let mut p = PreConfig {
        config_init: INIT_COMPAT,
        parse_argv: 0,
        isolated: -1,
        use_environment: -1,
        configure_locale: 1,
        coerce_c_locale: 0,
        coerce_c_locale_warn: 0,
        #[cfg(windows)]
        legacy_windows_fs_encoding: -1,
        utf8_mode: 0,
        dev_mode: -1,
    };
    *c = p;
}

/// `alifPreConfig_initAlifConfig`: وضع ألف فوق قيم التوافق.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_initAlifConfig(cfg: P) {
    alifRustPreConfig_initCompatConfig(cfg);
    let c = &mut *(cfg as *mut PreConfig);
    c.config_init = INIT_ALIF;
    c.isolated = 0;
    c.parse_argv = 1;
    c.use_environment = 1;
    c.coerce_c_locale = -1;
    c.coerce_c_locale_warn = -1;
    #[cfg(windows)]
    {
        c.legacy_windows_fs_encoding = 0;
    }
    c.utf8_mode = -1;
}

/// `alifPreConfig_initIsolatedConfig`: وضع العزل فوق قيم التوافق.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_initIsolatedConfig(cfg: P) {
    alifRustPreConfig_initCompatConfig(cfg);
    let c = &mut *(cfg as *mut PreConfig);
    c.config_init = INIT_ISOLATED;
    c.configure_locale = 0;
    c.isolated = 1;
    c.use_environment = 0;
    #[cfg(windows)]
    {
        c.legacy_windows_fs_encoding = 0;
    }
    c.utf8_mode = 0;
    c.dev_mode = 0;
}

/// `preconfig_copy`: نسخ كل الحقول من `src` إلى `dst`.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_copy(dst: P, src: *const c_void) {
    let d = &mut *(dst as *mut PreConfig);
    let s = &*(src as *const PreConfig);
    d.config_init = s.config_init;
    d.parse_argv = s.parse_argv;
    d.isolated = s.isolated;
    d.use_environment = s.use_environment;
    d.configure_locale = s.configure_locale;
    d.coerce_c_locale = s.coerce_c_locale;
    d.coerce_c_locale_warn = s.coerce_c_locale_warn;
    #[cfg(windows)]
    {
        d.legacy_windows_fs_encoding = s.legacy_windows_fs_encoding;
    }
    d.utf8_mode = s.utf8_mode;
    d.dev_mode = s.dev_mode;
}

/// `_alifPreConfig_initFromPreConfig`: تهيئة ألف ثم نسخ ما جاء من الخارج.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_initFromPreConfig(dst: P, src: *const c_void) {
    alifRustPreConfig_initAlifConfig(dst);
    alifRustPreConfig_copy(dst, src);
}

/// `_alif_getEnv`: القيمة غير الفارغة من البيئة، أو لا شيء عند تعطيل البيئة.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_getEnv(
    use_environment: c_int,
    name: *const c_char,
) -> *const c_char {
    if use_environment == 0 {
        return std::ptr::null();
    }
    let v = alifRustC_pcGetenv(name);
    if v.is_null() || *v == 0 {
        return std::ptr::null();
    }
    v
}

/// `preconfig_getGlobalVars`: قيم الأعلام العامة تملأ ما تبقّى سالبًا، لوضع التوافق فقط.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_getGlobalVars(cfg: P) {
    let c = &mut *(cfg as *mut PreConfig);
    if c.config_init != INIT_COMPAT {
        return;
    }
    if c.isolated < 0 {
        c.isolated = alifRustC_pcGetIsolatedFlag();
    }
    if c.use_environment < 0 {
        c.use_environment = (alifRustC_pcGetIgnoreEnvironmentFlag() == 0) as i32;
    }
    let utf8 = alifRustC_pcGetUTF8Mode();
    if utf8 > 0 {
        c.utf8_mode = utf8;
    }
}

/// `preConfig_setGlobalVars`: ما هو غير سالب في التهيئة يصبح علمًا عامًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_setGlobalVars(cfg: *const c_void) {
    let c = &*(cfg as *const PreConfig);
    if c.isolated >= 0 {
        alifRustC_pcSetIsolatedFlag(c.isolated);
    }
    if c.use_environment >= 0 {
        alifRustC_pcSetIgnoreEnvironmentFlag((c.use_environment == 0) as i32);
    }
    if c.utf8_mode >= 0 {
        alifRustC_pcSetUTF8Mode(c.utf8_mode);
    }
}

/// معكوس `AlifPreCmdline` على لينكس: قائمتا نصوص ثم أربعة حقول `AlifIntT`.
#[repr(C)]
pub struct PreCmdline {
    pub argv_length: isize,
    pub argv_items: *mut *mut i32,
    pub xopts_length: isize,
    pub xopts_items: *mut *mut i32,
    pub isolated: i32,
    pub use_environment: i32,
    pub dev_mode: i32,
    pub warn_default_encoding: i32,
}

extern "C" {
    fn alifRustC_pcCfgGetInt(cfg: *const c_void, field: c_int) -> c_int;
}

const CFG_PARSE_ARGV: c_int = 0;
const CFG_ISOLATED: c_int = 1;
const CFG_USE_ENVIRONMENT: c_int = 2;
const CFG_DEV_MODE: c_int = 3;
const CFG_CONFIG_INIT: c_int = 4;

/// `_alifPreConfig_getConfig`: كل حقل في `AlifConfig` ليس -1 يغلب التهيئة المسبقة.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_getConfig(pre: P, cfg: *const c_void) {
    let c = &mut *(pre as *mut PreConfig);
    let mut v = alifRustC_pcCfgGetInt(cfg, CFG_PARSE_ARGV);
    if v != -1 {
        c.parse_argv = v;
    }
    v = alifRustC_pcCfgGetInt(cfg, CFG_ISOLATED);
    if v != -1 {
        c.isolated = v;
    }
    v = alifRustC_pcCfgGetInt(cfg, CFG_USE_ENVIRONMENT);
    if v != -1 {
        c.use_environment = v;
    }
    v = alifRustC_pcCfgGetInt(cfg, CFG_DEV_MODE);
    if v != -1 {
        c.dev_mode = v;
    }
}

/// `_alifPreConfig_initFromConfig`: التهيئة المسبقة بحسب نوع التكوين، ثم ما جاء منه.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_initFromConfig(pre: P, cfg: *const c_void) {
    match alifRustC_pcCfgGetInt(cfg, CFG_CONFIG_INIT) {
        INIT_ISOLATED => alifRustPreConfig_initIsolatedConfig(pre),
        INIT_ALIF => alifRustPreConfig_initAlifConfig(pre),
        _ => alifRustPreConfig_initCompatConfig(pre),
    }
    alifRustPreConfig_getConfig(pre, cfg);
}

/// `preCMDLine_getPreConfig`: ما ليس -1 في التهيئة المسبقة ينتقل إلى سطر الأوامر.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreCmdline_getPreConfig(cl: P, pre: *const c_void) {
    let c = &mut *(cl as *mut PreCmdline);
    let p = &*(pre as *const PreConfig);
    if p.isolated != -1 {
        c.isolated = p.isolated;
    }
    if p.use_environment != -1 {
        c.use_environment = p.use_environment;
    }
    if p.dev_mode != -1 {
        c.dev_mode = p.dev_mode;
    }
}

/// `preCMDLine_setPreConfig`: قيم سطر الأوامر تُكتب في التهيئة المسبقة كما هي.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreCmdline_setPreConfig(cl: *const c_void, pre: P) {
    let c = &*(cl as *const PreCmdline);
    let p = &mut *(pre as *mut PreConfig);
    p.isolated = c.isolated;
    p.use_environment = c.use_environment;
    p.dev_mode = c.dev_mode;
}

/// حالة `AlifStatus` مسطّحة للحدود، كما في `getpath`.
#[repr(C)]
pub struct PcStatus {
    pub type_: i32,
    pub err_msg: *const c_char,
    pub exitcode: i32,
}

const MSG_NO_MEMORY: &[u8] = "فشل الحجز في الذاكرة\0".as_bytes();

extern "C" {
    fn alifRustC_pcResetGetOpt();
    fn alifRustC_pcSetOptErr(v: c_int);
    fn alifRustC_pcGetOpt(argc: isize, argv: *mut *const i32, longindex: *mut c_int) -> c_int;
    fn alifRustC_pcOptArg() -> *const i32;
    fn alifRustC_pcWStrListAppend(list: P, s: *const i32) -> c_int;
    fn alifRustC_pcGetXOption(list: *const c_void, name: *const i32) -> *const i32;
}

unsafe fn set_fail(out: *mut PcStatus, msg: *const c_char) {
    (*out).type_ = 1;
    (*out).err_msg = msg;
    (*out).exitcode = 0;
}

/// نصّ عريض ثابت (`wchar_t` = 4 بايت على لينكس) لتمرير أسماء الأعلام.
unsafe fn wkey(s: &str) -> *const i32 {
    let mut v: Vec<i32> = s.bytes().map(|b| b as i32).collect();
    v.push(0);
    let p = v.as_ptr();
    std::mem::forget(v);
    p
}

unsafe fn ckey(s: &str) -> *const c_char {
    let mut v: Vec<u8> = s.bytes().collect();
    v.push(0);
    let p = v.as_ptr() as *const c_char;
    std::mem::forget(v);
    p
}

/// `preCmdline_parseCmdline`: يقرأ `-E` و`-I` و`-X` من سطر الأوامر.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreCmdline_parseCmdline(cl: P, out: *mut PcStatus) -> c_int {
    let c = &mut *(cl as *mut PreCmdline);
    alifRustC_pcResetGetOpt();
    alifRustC_pcSetOptErr(0);
    loop {
        let mut longindex: c_int = -1;
        let opt = alifRustC_pcGetOpt(c.argv_length, c.argv_items as *mut *const i32, &mut longindex);
        if opt == -1 || opt == 'c' as c_int || opt == 'm' as c_int {
            break;
        }
        if opt == 'E' as c_int {
            c.use_environment = 0;
        } else if opt == 'I' as c_int {
            c.isolated = 1;
        } else if opt == 'X' as c_int {
            if alifRustC_pcWStrListAppend(cl, alifRustC_pcOptArg()) != 0 {
                set_fail(out, MSG_NO_MEMORY.as_ptr() as *const c_char);
                return 1;
            }
        }
    }
    (*out).type_ = 0;
    0
}

/// `_alifPreCMDLine_read`: قيم التهيئة المسبقة، ثم الأعلام، ثم devMode وتحذير الترميز.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreCmdline_read(
    cl: P,
    pre: *const c_void,
    out: *mut PcStatus,
) -> c_int {
    alifRustPreCmdline_getPreConfig(cl, pre);
    let parse = (*(pre as *const PreConfig)).parse_argv;
    if parse != 0 && alifRustPreCmdline_parseCmdline(cl, out) != 0 {
        return 1;
    }
    let c = &mut *(cl as *mut PreCmdline);
    if c.isolated < 0 {
        c.isolated = 0;
    }
    if c.isolated > 0 {
        c.use_environment = 0;
    }
    if c.use_environment < 0 {
        c.use_environment = 0;
    }
    if c.dev_mode < 0
        && (!alifRustC_pcGetXOption(cl, wkey("dev")).is_null()
            || !alifRustPreConfig_getEnv(c.use_environment, ckey("ALIFDEVMODE")).is_null())
    {
        c.dev_mode = 1;
    }
    if c.dev_mode < 0 {
        c.dev_mode = 0;
    }
    if !alifRustC_pcGetXOption(cl, wkey("warnDefaultEncoding")).is_null()
        || !alifRustPreConfig_getEnv(c.use_environment, ckey("ALIFWARNDEFAULTENCODING")).is_null()
    {
        c.warn_default_encoding = 1;
    }
    (*out).type_ = 0;
    0
}

/// معكوس `AlifArgv` على لينكس.
#[repr(C)]
pub struct Argv {
    pub argc: isize,
    pub use_bytes: i32,
    pub bytes_argv: *const *const c_char,
    pub wchar_argv: *const *const i32,
}

/// معكوس `AlifWStringList` على لينكس.
#[repr(C)]
pub struct WStrList {
    pub length: isize,
    pub items: *mut *mut i32,
}

const MSG_CANNOT_DECODE: &[u8] = "cannot decode command line arguments\0".as_bytes();

extern "C" {
    fn alifRustC_pcDataAlloc(bytes: isize) -> *mut c_void;
    fn alifRustC_pcDecodeLocale(s: *const c_char, len_out: *mut u64) -> *const i32;
    fn alifRustC_pcWStrListClear(list: P);
    fn alifRustC_pcWStrListCopy(dst: P, src: *const c_void) -> c_int;
}

/// `_alifArgv_asWStrList`: سطر الأوامر إلى قائمة نصوص عريضة، بالبايت أو بالحروف.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreCmdline_argvAsWStrList(
    args: *const c_void,
    list: P,
    out: *mut PcStatus,
) -> c_int {
    let a = &*(args as *const Argv);
    if a.use_bytes != 0 {
        let items = alifRustC_pcDataAlloc(a.argc * std::mem::size_of::<*mut i32>() as isize)
            as *mut *mut i32;
        if items.is_null() {
            set_fail(out, MSG_NO_MEMORY.as_ptr() as *const c_char);
            return 1;
        }
        let mut n: isize = 0;
        let mut i: isize = 0;
        while i < a.argc {
            let mut len: u64 = 0;
            let s = alifRustC_pcDecodeLocale(*a.bytes_argv.offset(i), &mut len);
            if s.is_null() {
                let tmp = WStrList { length: n, items };
                alifRustC_pcWStrListClear(&tmp as *const WStrList as P);
                if len == u64::MAX - 1 {
                    set_fail(out, MSG_CANNOT_DECODE.as_ptr() as *const c_char);
                } else {
                    set_fail(out, MSG_NO_MEMORY.as_ptr() as *const c_char);
                }
                return 1;
            }
            *items.offset(n) = s as *mut i32;
            n += 1;
            i += 1;
        }
        let tmp = WStrList { length: n, items };
        alifRustC_pcWStrListClear(list);
        *(list as *mut WStrList) = tmp;
    } else {
        let tmp = WStrList {
            length: a.argc,
            items: a.wchar_argv as *mut *mut i32,
        };
        if alifRustC_pcWStrListCopy(list, &tmp as *const WStrList as *const c_void) != 0 {
            set_fail(out, MSG_NO_MEMORY.as_ptr() as *const c_char);
            return 1;
        }
    }
    (*out).type_ = 0;
    0
}

/// `_alifPreCMDLine_clear`: تفريغ قائمتي argv وxoptions.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreCmdline_clear(cl: P) {
    alifRustC_pcWStrListClear(cl);
    alifRustC_pcWStrListClear((cl as *mut u8).add(std::mem::size_of::<WStrList>()) as P);
}

/// `_alifPreCMDLine_setArgv`: قائمة argv في سطر الأوامر من `AlifArgv`.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreCmdline_setArgv(
    cl: P,
    args: *const c_void,
    out: *mut PcStatus,
) -> c_int {
    alifRustPreCmdline_argvAsWStrList(args, cl, out)
}

extern "C" {
    fn alifRustC_pcWStrListExtend(dst: P, src: *const c_void) -> c_int;
    fn alifRustC_pcCfgXOptions(cfg: P) -> P;
    fn alifRustC_pcCfgSetInt(cfg: P, field: c_int, v: c_int);
    fn alifRustC_pcStrtol(s: *const c_char, end: *mut *const c_char) -> i64;
    fn alifRustC_pcGetErrno() -> c_int;
    fn alifRustC_pcSetErrno(v: c_int);
}

const ERANGE_V: c_int = 34;

/// `_alifPreCMDLine_setConfig`: تمديد خيارات `-X` في التكوين ثم نقل أربعة حقول.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreCmdline_setConfig(
    cl: *const c_void,
    cfg: P,
    out: *mut PcStatus,
) -> c_int {
    let cl_x = (cl as *mut u8).add(std::mem::size_of::<WStrList>()) as P;
    if alifRustC_pcWStrListExtend(alifRustC_pcCfgXOptions(cfg), cl_x) != 0 {
        set_fail(out, MSG_NO_MEMORY.as_ptr() as *const c_char);
        return 1;
    }
    let c = &*(cl as *const PreCmdline);
    alifRustC_pcCfgSetInt(cfg, 0, c.isolated);
    alifRustC_pcCfgSetInt(cfg, 1, c.use_environment);
    alifRustC_pcCfgSetInt(cfg, 2, c.dev_mode);
    alifRustC_pcCfgSetInt(cfg, 3, c.warn_default_encoding);
    (*out).type_ = 0;
    0
}

/// `_alif_strToInt`: عدد صحيح عشري كامل، أو -1 عند أي زيادة أو فشل.
#[no_mangle]
pub unsafe extern "C" fn alifRustPreConfig_strToInt(s: *const c_char, result: *mut c_int) -> c_int {
    alifRustC_pcSetErrno(0);
    let mut end: *const c_char = s;
    let value = alifRustC_pcStrtol(s, &mut end);
    if !end.is_null() && *end != 0 {
        return -1;
    }
    if alifRustC_pcGetErrno() == ERANGE_V {
        return -1;
    }
    if value < i32::MIN as i64 || value > i32::MAX as i64 {
        return -1;
    }
    *result = value as c_int;
    0
}
