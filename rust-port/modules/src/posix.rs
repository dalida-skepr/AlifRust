//! وحدة نظام_التشغيل: نقل PosixModule.cpp إلى رست.
//!
//! الدوال الخمس التي تُعرّضها الوحدة على لينكس: حالة، محتويات_المجلد،
//! اوجد_مجلد، اجلب_مسار_العمل، عدد_المعالجات. `_المسار_افصل_الجذر` ليست هنا
//! لأنها في ++C داخل `#if defined(_WINDOWS)` فقط.
//! نداءات النظام و`struct stat` و`DIR` خلف جسور في posix_def.cpp، فلا يتكرر
//! تخطيط بنية النظام في رست.

use crate::rt::*;
use std::ffi::{c_char, c_void, CStr};
use std::os::unix::ffi::OsStrExt;
use std::ptr::{null, null_mut};

const NAME_STAT: &CStr = c"حالة";
const NAME_LISTDIR: &CStr = c"محتويات_المجلد";
const NAME_MKDIR: &CStr = c"اوجد_مجلد";
const NAME_EXISTS: &CStr = c"موجود";
const NAME_REMOVE: &CStr = c"ازل";
const NAME_DIRNAME: &CStr = c"اسم_المجلد";
const KW_PATH: &CStr = c"مسار";
const KW_PATH_CAP: &CStr = c"المسار";
const KW_DIR_FD: &CStr = c"مجلد_واصف_ملف";
const KW_FOLLOW: &CStr = c"روابط_رمزية";
const KW_MODE: &CStr = c"الوضع";
const DEFAULT_DIR_FD: i32 = -100;

const STAT_FIELDS: usize = 16;

/// `os_cpuCountImpl`
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_cpuCount(_module: P, _ignored: P) -> P {
    let configured = alifRustC_cpuCountConfig();
    if configured > 0 {
        return alifRustC_longFromLong(configured);
    }
    let ncpu = alifRustC_sysconfCpuCount();
    if ncpu < 1 {
        return alifRustC_none();
    }
    alifRustC_longFromLong(ncpu)
}

/// `posix_getcwd`: يكبّر المخزن 1024 بايت كل مرة حتى ينجح النداء.
unsafe fn getcwd(use_bytes: i32) -> P {
    let mut buflen: i64 = 0;
    loop {
        buflen += 1024;
        let cwd = alifRustC_getcwd(buflen);
        if cwd.is_null() {
            if alifRustC_errno() == alifRustC_erange() {
                continue;
            }
            return null_mut();
        }
        let len = alifRustC_strlen(cwd);
        let first = *cwd;
        let obj = if use_bytes != 0 {
            alifRustC_bytesFromStringAndSize(cwd, len)
        } else {
            alifRustC_uStrDecodeFSDefault(cwd)
        };
        alifRustC_freeCwd(cwd);
        if obj.is_null() {
            return null_mut();
        }
        // على لينكس قد يعود مسار نسبي يبدأ بـ (unreachable)؛ الأصل يرفض ذلك
        if first != b'/' as c_char {
            alifRustC_setErrno(alifRustC_enoent());
            alifRustC_decref(obj);
            return alifRustC_pathObjectError(null_mut());
        }
        return obj;
    }
}

/// `os_getcwdImpl`
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_getcwd(_module: P, _ignored: P) -> P {
    getcwd(0)
}

/// مسار مفكوك: كائن الثمانيات ومقبض الملف إن كان الوسيط عددًا.
struct ParsedPath {
    bytes: P,
    fd: i32,
}

unsafe fn convert_path(obj: P, allow_fd: i32) -> Option<ParsedPath> {
    let mut bytes: P = null_mut();
    let mut fd: i32 = -1;
    if alifRustC_pathToNarrow(obj, allow_fd, &mut bytes, &mut fd) == 0 {
        return None;
    }
    Some(ParsedPath { bytes, fd })
}

unsafe fn release(path: &ParsedPath) {
    if !path.bytes.is_null() {
        alifRustC_decref(path.bytes);
    }
}

/// `_alifStat_fromStructStat`: يبني مترابطة الحالة من 16 قيمة من نداء النظام.
unsafe fn stat_result(module: P, values: &[i64; STAT_FIELDS]) -> P {
    let seq = alifRustC_statResultNew(module);
    if seq.is_null() {
        return null_mut();
    }
    let mode = alifRustC_longFromLong(values[0]);
    if mode.is_null() {
        alifRustC_decref(seq);
        return null_mut();
    }
    alifRustC_structSeqSetItem(seq, 0, mode);
    let ino = alifRustC_longFromUnsignedLongLong(values[1] as u64);
    if ino.is_null() {
        alifRustC_decref(seq);
        return null_mut();
    }
    alifRustC_structSeqSetItem(seq, 1, ino);
    let dev = alifRustC_longFromUnsignedLongLong(values[2] as u64);
    if dev.is_null() {
        alifRustC_decref(seq);
        return null_mut();
    }
    alifRustC_structSeqSetItem(seq, 2, dev);
    for (index, value) in [(3usize, values[3]), (4, values[4]), (5, values[5])] {
        let obj = alifRustC_longFromLong(value);
        if obj.is_null() {
            alifRustC_decref(seq);
            return null_mut();
        }
        alifRustC_structSeqSetItem(seq, index as i64, obj);
    }
    let size = alifRustC_longFromLongLong(values[6]);
    if size.is_null() {
        alifRustC_decref(seq);
        return null_mut();
    }
    alifRustC_structSeqSetItem(seq, 6, size);

    for (index, value) in [(16usize, values[13]), (17, values[14]), (18, values[15])] {
        let obj = alifRustC_longFromLong(value);
        if obj.is_null() {
            alifRustC_decref(seq);
            return null_mut();
        }
        alifRustC_structSeqSetItem(seq, index as i64, obj);
    }
    if fill_time(module, seq, 7, 10, 13, values[7], values[8] as u64) < 0
        || fill_time(module, seq, 8, 11, 14, values[9], values[10] as u64) < 0
        || fill_time(module, seq, 9, 12, 15, values[11], values[12] as u64) < 0
    {
        alifRustC_decref(seq);
        return null_mut();
    }
    seq
}

/// `fill_time`: الثانية، والثانية كسرية، والإجمالي بالنانوثانية.
unsafe fn fill_time(
    module: P,
    seq: P,
    s_index: i64,
    f_index: i64,
    ns_index: i64,
    sec: i64,
    nsec: u64,
) -> i32 {
    let s = alifRustC_longFromTimeT(sec);
    let ns_fractional = alifRustC_longFromUnsignedLongLong(nsec);
    if s.is_null() || ns_fractional.is_null() {
        if !s.is_null() {
            alifRustC_decref(s);
        }
        if !ns_fractional.is_null() {
            alifRustC_decref(ns_fractional);
        }
        return -1;
    }
    let billion = alifRustC_posixStateBillion(module);
    let s_in_ns = alifRustC_numberMultiply(s, billion);
    if s_in_ns.is_null() {
        alifRustC_decref(s);
        alifRustC_decref(ns_fractional);
        return -1;
    }
    let ns_total = alifRustC_numberAdd(s_in_ns, ns_fractional);
    if ns_total.is_null() {
        alifRustC_decref(s);
        alifRustC_decref(ns_fractional);
        alifRustC_decref(s_in_ns);
        return -1;
    }
    let float_s = alifRustC_floatFromDouble(sec as f64 + 1e-9 * nsec as f64);
    if float_s.is_null() {
        alifRustC_decref(s);
        alifRustC_decref(ns_fractional);
        alifRustC_decref(s_in_ns);
        alifRustC_decref(ns_total);
        return -1;
    }
    alifRustC_structSeqSetItem(seq, s_index, s);
    alifRustC_structSeqSetItem(seq, f_index, float_s);
    alifRustC_structSeqSetItem(seq, ns_index, ns_total);
    alifRustC_decref(s_in_ns);
    alifRustC_decref(ns_fractional);
    0
}

/// `posix_doStat` + `os_statImpl`
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_stat(
    module: P,
    args: *const P,
    nargs: i64,
    kwnames: P,
) -> P {
    let keywords: [*const c_char; 4] = [KW_PATH.as_ptr(), KW_DIR_FD.as_ptr(), KW_FOLLOW.as_ptr(), null()];
    let mut parsed: [P; 3] = [null_mut(); 3];
    if alifRustC_unpackKeywords(
        NAME_STAT.as_ptr(),
        keywords.as_ptr(),
        args,
        nargs,
        kwnames,
        parsed.as_mut_ptr(),
        3,
        1,
        1,
        0,
    ) == 0
    {
        return null_mut();
    }
    let mut dir_fd: i32 = DEFAULT_DIR_FD;
    if !parsed[1].is_null() && alifRustC_dirFdConverter(parsed[1], &mut dir_fd) == 0 {
        return null_mut();
    }
    let mut follow: i32 = 1;
    if !parsed[2].is_null() {
        follow = alifRustC_objectIsTrue(parsed[2]);
        if follow < 0 {
            return null_mut();
        }
    }
    let Some(path) = convert_path(parsed[0], 1) else {
        return null_mut();
    };
    if path.fd != -1 && dir_fd != DEFAULT_DIR_FD {
        alifRustC_errSetString(alifRustC_excTypeError(), c"حالة: مجلد_واصف_ملف و المسار لا يمكن استخدامهما معًا".as_ptr());
        release(&path);
        return null_mut();
    }
    if path.fd != -1 && follow == 0 {
        alifRustC_errSetString(alifRustC_excTypeError(), c"حالة: لا يمكن استخدام روابط_رمزية مع مسار من نوع عدد صحيح".as_ptr());
        release(&path);
        return null_mut();
    }
    let mut values = [0i64; STAT_FIELDS];
    let narrow = if path.bytes.is_null() {
        null_mut()
    } else {
        alifRustC_bytesAsString(path.bytes)
    };
    let result = alifRustC_statCall(path.fd, narrow, dir_fd, follow, values.as_mut_ptr());
    if result != 0 {
        let res = alifRustC_pathObjectError(parsed[0]);
        release(&path);
        return res;
    }
    let seq = stat_result(module, &values);
    release(&path);
    seq
}

/// `_posix_listdir` + `os_listdirImpl`
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_listdir(
    _module: P,
    args: *const P,
    nargs: i64,
    kwnames: P,
) -> P {
    let keywords: [*const c_char; 2] = [KW_PATH_CAP.as_ptr(), null()];
    let mut parsed: [P; 1] = [null_mut()];
    if alifRustC_unpackKeywords(
        NAME_LISTDIR.as_ptr(),
        keywords.as_ptr(),
        args,
        nargs,
        kwnames,
        parsed.as_mut_ptr(),
        1,
        0,
        1,
        0,
    ) == 0
    {
        return null_mut();
    }
    let mut path_obj = parsed[0];
    if path_obj.is_null() {
        path_obj = alifRustC_none();
    }
    if path_obj == alifRustC_none() {
        path_obj = null_mut();
    }
    let mut path = ParsedPath {
        bytes: null_mut(),
        fd: -1,
    };
    if !path_obj.is_null() {
        let Some(converted) = convert_path(path_obj, 1) else {
            return null_mut();
        };
        path = converted;
    }
    let return_str = if path_obj.is_null() || path.fd != -1 {
        1
    } else if alifRustC_bytesCheck(path_obj) == 0 {
        1
    } else {
        0
    };
    let name = if path.bytes.is_null() {
        c".".as_ptr()
    } else {
        alifRustC_bytesAsString(path.bytes)
    };
    let dirp: *mut c_void = alifRustC_opendir(name);
    if dirp.is_null() {
        let res = alifRustC_pathObjectError(path_obj);
        release(&path);
        return res;
    }
    let list = alifRustC_listNew();
    if list.is_null() {
        alifRustC_closedir(dirp);
        release(&path);
        return null_mut();
    }
    loop {
        let mut len: i64 = 0;
        let entry = alifRustC_readdir(dirp, &mut len);
        if entry.is_null() {
            if alifRustC_errno() == 0 {
                break;
            }
            let res = alifRustC_pathObjectError(path_obj);
            alifRustC_closedir(dirp);
            alifRustC_decref(list);
            release(&path);
            return res;
        }
        let first = *entry;
        if first == b'.' as c_char && (len == 1 || (len == 2 && *entry.offset(1) == b'.' as c_char)) {
            continue;
        }
        let name_obj = if return_str != 0 {
            alifRustC_uStrDecodeFSDefaultSize(entry, len)
        } else {
            alifRustC_bytesFromStringAndSize(entry, len)
        };
        if name_obj.is_null() {
            alifRustC_closedir(dirp);
            alifRustC_decref(list);
            release(&path);
            return null_mut();
        }
        if alifRustC_listAppend(list, name_obj) != 0 {
            alifRustC_decref(name_obj);
            alifRustC_closedir(dirp);
            alifRustC_decref(list);
            release(&path);
            return null_mut();
        }
        alifRustC_decref(name_obj);
    }
    alifRustC_closedir(dirp);
    release(&path);
    list
}

/// `os_mkdirImpl`
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_mkdir(
    _module: P,
    args: *const P,
    nargs: i64,
    kwnames: P,
) -> P {
    let keywords: [*const c_char; 4] = [KW_PATH_CAP.as_ptr(), KW_MODE.as_ptr(), KW_DIR_FD.as_ptr(), null()];
    let mut parsed: [P; 3] = [null_mut(); 3];
    if alifRustC_unpackKeywords(
        NAME_MKDIR.as_ptr(),
        keywords.as_ptr(),
        args,
        nargs,
        kwnames,
        parsed.as_mut_ptr(),
        3,
        1,
        1,
        0,
    ) == 0
    {
        return null_mut();
    }
    let mut mode: i32 = 0o777;
    if !parsed[1].is_null() {
        mode = alifRustC_longAsIntChecked(parsed[1]);
        if !alifRustC_errOccurred().is_null() {
            return null_mut();
        }
    }
    let mut dir_fd: i32 = DEFAULT_DIR_FD;
    if !parsed[2].is_null() && alifRustC_dirFdConverter(parsed[2], &mut dir_fd) == 0 {
        return null_mut();
    }
    let Some(path) = convert_path(parsed[0], 1) else {
        return null_mut();
    };
    let narrow = if path.bytes.is_null() {
        null_mut()
    } else {
        alifRustC_bytesAsString(path.bytes) as *mut c_char
    };
    let result = alifRustC_mkdir(narrow, mode, dir_fd);
    if result < 0 {
        let res = alifRustC_pathObjectError(parsed[0]);
        release(&path);
        return res;
    }
    release(&path);
    alifRustC_none()
}


/// مسار Alif كنص C للاستخدام في رسائل الخطأ و`std`.
unsafe fn path_cstring(obj: P) -> Option<(std::ffi::CString, ParsedPath)> {
    let parsed = convert_path(obj, 0)?;
    if parsed.bytes.is_null() {
        release(&parsed);
        return None;
    }
    let raw = alifRustC_bytesAsString(parsed.bytes) as *const c_char;
    let text = std::ffi::CStr::from_ptr(raw).to_bytes().to_vec();
    let c = std::ffi::CString::new(text).ok()?;
    Some((c, parsed))
}

/// `موجود(مسار)` — هل المسار موجود؟ نص صحيح أو ثمانيات.
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_exists(_module: P, args: *const P, nargs: i64, kwnames: P) -> P {
    let keywords: [*const c_char; 2] = [KW_PATH_CAP.as_ptr(), null()];
    let mut parsed: [P; 1] = [null_mut(); 1];
    if alifRustC_unpackKeywords(NAME_EXISTS.as_ptr(), keywords.as_ptr(), args, nargs, kwnames,
        parsed.as_mut_ptr(), 1, 1, 1, 0) == 0 {
        return null_mut();
    }
    let Some((cpath, held)) = path_cstring(parsed[0]) else {
        alifRustC_errSetString(alifRustC_excTypeError(), c"موجود: مسار غير صالح".as_ptr());
        return null_mut();
    };
    let found = std::fs::symlink_metadata(std::path::Path::new(std::ffi::OsStr::from_bytes(cpath.as_bytes()))).is_ok();
    release(&held);
    alifRustC_boolFromLong(if found { 1i32 } else { 0i32 })
}

/// `احذف(مسار)` — يحذف ملفًا أو مجلدًا فارغًا، ورسالة الخطأ عربية وفيها المسار.
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_remove(_module: P, args: *const P, nargs: i64, kwnames: P) -> P {
    let keywords: [*const c_char; 2] = [KW_PATH_CAP.as_ptr(), null()];
    let mut parsed: [P; 1] = [null_mut(); 1];
    if alifRustC_unpackKeywords(NAME_REMOVE.as_ptr(), keywords.as_ptr(), args, nargs, kwnames,
        parsed.as_mut_ptr(), 1, 1, 1, 0) == 0 {
        return null_mut();
    }
    let Some((cpath, held)) = path_cstring(parsed[0]) else {
        alifRustC_errSetString(alifRustC_excTypeError(), c"ازل: مسار غير صالح".as_ptr());
        return null_mut();
    };
    let target = std::path::Path::new(std::ffi::OsStr::from_bytes(cpath.as_bytes()));
    // نحتفظ بـerrno مع الرسالة: النوع المشتق يعتمد عليه، وفقدانه يخلّي
    // `خلل خطأ_ملف_غير_موجود` يفشل بصمت.
    let outcome: Result<(), (i32, &str)> = match std::fs::symlink_metadata(target) {
        Err(e) => Err((e.raw_os_error().unwrap_or(0), "المسار غير موجود")),
        Ok(m) if m.is_dir() => std::fs::remove_dir(target)
            .map_err(|e| (e.raw_os_error().unwrap_or(0), "المجلد غير فارغ أو لا يمكن حذفه")),
        Ok(_) => std::fs::remove_file(target)
            .map_err(|e| (e.raw_os_error().unwrap_or(0), "تعذّر حذف الملف")),
    };
    match outcome {
        Ok(()) => {
            release(&held);
            alifRustC_none()
        }
        Err((code, why)) => {
            let msg = format!("احذف: {}: {}", why, cpath.to_string_lossy());
            let cmsg = std::ffi::CString::new(msg).unwrap_or_default();
            release(&held);
            alifRustC_osErrorArabicErrno(code, cmsg.as_ptr())
        }
    }
}

/// `اسم_المجلد(مسار)` — الجزء الذي قبل آخر `/`، و`.` لو مفيش فاصل.
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_dirname(_module: P, args: *const P, nargs: i64, kwnames: P) -> P {
    let keywords: [*const c_char; 2] = [KW_PATH_CAP.as_ptr(), null()];
    let mut parsed: [P; 1] = [null_mut(); 1];
    if alifRustC_unpackKeywords(NAME_DIRNAME.as_ptr(), keywords.as_ptr(), args, nargs, kwnames,
        parsed.as_mut_ptr(), 1, 1, 1, 0) == 0 {
        return null_mut();
    }
    if alifRustC_uStrCheck(parsed[0]) == 0 {
        alifRustC_errSetString(alifRustC_excTypeError(), c"اسم_المجلد: المسار لازم يكون نصًا".as_ptr());
        return null_mut();
    }
    let raw = alifRustC_uStrData(parsed[0]);
    if raw.is_null() {
        return alifRustC_dirDot();
    }
    // `uStrData` يرجع وحدات التخزين لا UTF-8: الوحدة ١ أو ٢ أو ٤ بايتات حسب
    // `uStrKind`. القراءة كـCStr كانت تقف عند أول صفر داخل وحدة ٤ بايتات،
    // فمسار عربي كان يرجع "/" بدل مجلده.
    let len = alifRustC_uStrLen(parsed[0]);
    if len <= 0 {
        return alifRustC_dirDot();
    }
    let kind = alifRustC_uStrKind(parsed[0]);
    let mut cut: i64 = -1;
    for i in (0..len).rev() {
        let unit: u32 = match kind {
            1 => *(raw as *const u8).offset(i as isize) as u32,
            2 => *(raw as *const u16).offset(i as isize) as u32,
            _ => *(raw as *const u32).offset(i as isize),
        };
        if unit == b'/' as u32 {
            cut = i;
            break;
        }
    }
    if cut < 0 {
        return alifRustC_dirDot();
    }
    let mut stop = cut;
    while stop > 0 {
        let unit: u32 = match kind {
            1 => *(raw as *const u8).offset((stop - 1) as isize) as u32,
            2 => *(raw as *const u16).offset((stop - 1) as isize) as u32,
            _ => *(raw as *const u32).offset((stop - 1) as isize),
        };
        if unit != b'/' as u32 {
            break;
        }
        stop -= 1;
    }
    if stop == 0 {
        return alifRustC_uStrSubString(parsed[0], 0, 1);
    }
    alifRustC_uStrSubString(parsed[0], 0, stop)
}

/// `alifOS_fsPath`: نص أو ثمانيات تُعاد كما هي، وغيرها يكرّر مسار ++C حرفيًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_fsPath(path: P) -> P {
    if alifRustC_uStrCheck(path) != 0 || alifRustC_bytesCheck(path) != 0 {
        return alifRustC_increfRet(path);
    }
    alifRustC_fsPathFallback(path)
}

/// `posixModule_exec`
#[no_mangle]
pub unsafe extern "C" fn alifRustPosix_exec(module: P) -> i32 {
    if std::env::var("POSIX_NOOP_EXEC").is_ok() { return 0; }
    let stat_type = alifRustC_posixStatResultType();
    if stat_type.is_null() {
        return -1;
    }
    alifRustC_posixStateSetStatType(module, stat_type);
    let billion = alifRustC_longFromLong(1_000_000_000);
    if billion.is_null() {
        return -1;
    }
    alifRustC_posixStateSetBillion(module, billion);
    if alifRustC_posixModuleAddConstants(module) != 0 {
        return -1;
    }
    // نوع `نتيجة_الحالة` على الوحدة نفسها. مسار رست كان يضبط حالة الوحدة فقط
    // بلا تسجيل الصفة، فكانت `نظام_التشغيل.نتيجة_الحالة` مفقودة في البورت
    // وموجودة في المرجع. النوع نفسه يُنشأ من الوصف الذي يستخدمه ++C.
    let stat_type2 = alifRustC_posixStatResultType();
    if stat_type2.is_null() {
        return -1;
    }
    alifRustC_posixStateSetStatType(module, stat_type2);
    let cname = std::ffi::CString::new("نتيجة_الحالة").unwrap();
    if alifRustC_moduleAddObjectRef(module, cname.as_ptr(), stat_type2) < 0 {
        return -1;
    }
    // الأنواع البسيطة الثلاثة: أوصافها منقولة إلى posix_def.cpp لأن
    // PosixModule.cpp غير مربوط في بناء وحدات رست.
    const SIMPLE: [(i32, &str); 4] = [
        (0, "حجم_الطرفية"),
        (1, "نتيجة_الوقت"),
        (2, "نتيجة_بدون_اسم"),
        (3, "نتيجة_حالة_ملف_النظام_الافتراضي"),
    ];
    for (which, name) in SIMPLE {
        let t = alifRustC_posixNewSimpleType(which);
        if t.is_null() {
            return -1;
        }
        let cn = std::ffi::CString::new(name).unwrap();
        if alifRustC_moduleAddObjectRef(module, cn.as_ptr(), t) < 0 {
            return -1;
        }
    }
    // `مدخل_مجلد`: صفة موجودة في المرجع وغائبة عن البورت.
    let de = alifRustC_posixDirEntryType(module);
    if de.is_null() {
        return -1;
    }
    let dn = std::ffi::CString::new("مدخل_مجلد").unwrap();
    if alifRustC_moduleAddObjectRef(module, dn.as_ptr(), de) < 0 {
        return -1;
    }
    0
}
