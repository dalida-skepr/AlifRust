//! `AlifPathConfig`: حالة إعداد المسار، وقراءتها من `AlifConfig` وكتابتها فيه.
//!
//! الحالة تسكن هنا الآن، والنصوص تبقى على مُخصِّص ++C (`alifMem_wcsDup` /
//! `alifMem_dataFree` / `alifMem_dataAlloc`) لأن ++C يحرّرها ويقارنها، فبقاء
//! الملكية على مخصِّص واحد أأمن من نسخها.

use std::ffi::{c_int, c_void};

pub type P = *mut c_void;

extern "C" {
    fn alifRustC_pcDup(text: P) -> P;
    fn alifRustC_pcFree(text: P);
    fn alifRustC_pcAlloc(count: usize) -> P;
    fn alifRustC_pcDelim() -> u32;
    fn alifRustC_pcWcsLen(text: P) -> usize;

    fn alifRustC_cfgStr(config: P, which: c_int) -> P;
    fn alifRustC_cfgInt(config: P, which: c_int) -> c_int;
    fn alifRustC_cfgListLen(config: P) -> isize;
    fn alifRustC_cfgSetStr(config: P, which: c_int, value: P) -> c_int;
    fn alifRustC_cfgIntSet(config: P, which: c_int, value: c_int);
    fn alifRustC_cfgListItem(config: P, index: isize) -> P;
}

// ترتيب الحقول كما تستعمله الجسور في ++C؛ تغييره يغيّر المعنى من الجهتين.
const F_PREFIX: c_int = 0;
const F_EXEC_PREFIX: c_int = 1;
const F_STD_LIB_DIR: c_int = 2;
const F_PROGRAM_NAME: c_int = 3;
const F_HOME: c_int = 4;
const F_EXECUTABLE: c_int = 5;
const F_IS_ALIF_BUILD: c_int = 6;

#[repr(C)]
pub struct PathState {
    pub program_full_path: P,
    pub prefix: P,
    pub exec_prefix: P,
    pub std_lib_dir: P,
    pub module_search_path: P,
    pub calculated_module_search_path: P,
    pub program_name: P,
    pub home: P,
    pub is_alif_build: c_int,
}

pub static mut STATE: PathState = PathState {
    program_full_path: std::ptr::null_mut(),
    prefix: std::ptr::null_mut(),
    exec_prefix: std::ptr::null_mut(),
    std_lib_dir: std::ptr::null_mut(),
    module_search_path: std::ptr::null_mut(),
    calculated_module_search_path: std::ptr::null_mut(),
    program_name: std::ptr::null_mut(),
    home: std::ptr::null_mut(),
    is_alif_build: 0,
};

unsafe fn copy_field(dst: *mut P, value: P) -> bool {
    if value.is_null() {
        return true;
    }
    alifRustC_pcFree(*dst);
    let dup = alifRustC_pcDup(value);
    if dup.is_null() {
        return false;
    }
    *dst = dup;
    true
}

/// `_alifPathConfig_getGlobalModuleSearchPath`
#[no_mangle]
pub unsafe extern "C" fn alifRustPathConfig_getGlobalModuleSearchPath() -> P {
    STATE.module_search_path
}

/// حقول الحالة لقراءة ++C منها بعد أن انتقلت الملكية إلى هنا.
#[no_mangle]
pub unsafe extern "C" fn alifRustPathConfig_field(which: c_int) -> P {
    match which {
        0 => STATE.program_full_path,
        1 => STATE.prefix,
        2 => STATE.exec_prefix,
        3 => STATE.std_lib_dir,
        4 => STATE.module_search_path,
        5 => STATE.calculated_module_search_path,
        6 => STATE.program_name,
        7 => STATE.home,
        _ => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustPathConfig_isAlifBuild() -> c_int {
    STATE.is_alif_build
}

/// `_alifPathConfig_updateGlobal` — نفس الترتيب: نسخ الحقول، ثم إسقاط مساري
/// البحث، ثم بناء المسار المحسوب من قائمة `moduleSearchPaths` بفاصل `DELIM`
/// وحذف الفواصل الزائدة من آخره.
#[no_mangle]
pub unsafe extern "C" fn alifRustPathConfig_updateGlobal(config: P) -> c_int {
    if config.is_null() {
        return -1;
    }
    let pairs: [(c_int, *mut P); 5] = [
        (F_PREFIX, &mut STATE.prefix as *mut P),
        (F_EXEC_PREFIX, &mut STATE.exec_prefix as *mut P),
        (F_STD_LIB_DIR, &mut STATE.std_lib_dir as *mut P),
        (F_PROGRAM_NAME, &mut STATE.program_name as *mut P),
        (F_HOME, &mut STATE.home as *mut P),
    ];
    for (which, slot) in pairs {
        if !copy_field(slot, alifRustC_cfgStr(config, which)) {
            return -1;
        }
    }
    if !copy_field(&mut STATE.program_full_path as *mut P, alifRustC_cfgStr(config, F_EXECUTABLE)) {
        return -1;
    }
    let is_build = alifRustC_cfgInt(config, F_IS_ALIF_BUILD);
    if is_build > 0 {
        STATE.is_alif_build = is_build;
    }

    alifRustC_pcFree(STATE.module_search_path);
    STATE.module_search_path = std::ptr::null_mut();
    alifRustC_pcFree(STATE.calculated_module_search_path);
    STATE.calculated_module_search_path = std::ptr::null_mut();

    let len = alifRustC_cfgListLen(config);
    let delim = alifRustC_pcDelim();
    let mut count: usize = 1;
    for i in 0..len {
        count += 1 + alifRustC_pcWcsLen(alifRustC_cfgListItem(config, i));
    }

    let path = alifRustC_pcAlloc(count * std::mem::size_of::<u32>()) as *mut u32;
    if path.is_null() {
        return -1;
    }
    let mut at: usize = 0;
    for i in 0..len {
        let item = alifRustC_cfgListItem(config, i) as *const u32;
        let mut k: usize = 0;
        loop {
            let ch = *item.add(k);
            *path.add(at) = ch;
            at += 1;
            if ch == 0 {
                break;
            }
            k += 1;
        }
        // بعد الحلقة يقف at بعد المحرف الصفري الذي كتبناه للتو. ++C يستبدل ذلك
        // الصفري بالفاصل ثم يكتب صفريًا بعده، فيبدأ العنصر التالي من موضعه.
        *path.add(at - 1) = delim;
        *path.add(at) = 0;
    }
    // at يقف على المحرف الصفري الأخير، فالتقليم يبدأ من الذي قبله مباشرة.
    let mut tail = at;
    while tail > 0 {
        tail -= 1;
        if *path.add(tail) == delim {
            *path.add(tail) = 0;
        } else {
            break;
        }
    }
    // ++C يضع المسار المحسوب وحده، ويترك moduleSearchPath فارغًا لمن يملأه لاحقًا.
    STATE.calculated_module_search_path = path as P;
    0
}

/// `_alifPathConfig_readGlobal` — كل حقل يُنسخ إلى الإعداد فقط إن كان حقل الإعداد
/// فارغًا، و`executable` يأخذ `programFullPath`، و`isAlifBuild` يُنسخ إن كان
/// الإعداد غير موجب. نفس ترتيب ++C ونفس الشروط.
#[no_mangle]
pub unsafe extern "C" fn alifRustPathConfig_readGlobal(config: P) -> c_int {
    if config.is_null() {
        return -1;
    }
    let pairs: [(c_int, c_int); 5] = [(1, 0), (2, 1), (3, 2), (6, 3), (7, 4)];
    for (state_field, cfg_field) in pairs {
        let value = alifRustPathConfig_field(state_field);
        if value.is_null() || !alifRustC_cfgStr(config, cfg_field).is_null() {
            continue;
        }
        if alifRustC_cfgSetStr(config, cfg_field, value) != 0 {
            return -1;
        }
    }

    let full = alifRustPathConfig_field(0);
    if !full.is_null() && alifRustC_cfgStr(config, 5).is_null() {
        if alifRustC_cfgSetStr(config, 5, full) != 0 {
            return -1;
        }
    }

    let is_build = alifRustPathConfig_isAlifBuild();
    if is_build >= 0 && alifRustC_cfgInt(config, 6) <= 0 {
        alifRustC_cfgIntSet(config, 6, is_build);
    }
    0
}
