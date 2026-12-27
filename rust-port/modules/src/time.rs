//! وحدة الوقت: نقل TimeModule.cpp إلى رست.
//!
//! بنية `struct tm` تبقى في ++C (تخطيط مكتبة النظام)؛ رست تصل إليها بمؤشر
//! وبجسور حقول، وتكتب القاموس والنص المنسق بنفسها.

use crate::rt::*;
use std::ffi::{c_char, c_void, CStr};
use std::ptr::null_mut;

const MSG_YEAR: &CStr = c"السنة المدخلة خارج النطاق";
const MSG_MONTH: &CStr = c"الشهر المدخل خارج النطاق السنوي";
const MSG_DAY: &CStr = c"اليوم المدخل خارج النطاق الشهري";
const MSG_HOUR: &CStr = c"الساعة المدخلة خارج النطاق اليومي";
const MSG_MINUTE: &CStr = c"الدقيقة المدخلة خارج نطاق الساعة";
const MSG_SECOND: &CStr = c"الثانية المدخلة خارج نطاق الدقيقة";
const MSG_WEEKDAY: &CStr = c"اليوم المدخل خارج نطاق الاسبوع";
const MSG_YEARDAY: &CStr = c"اليوم المدخل خارج نطاق السنة";
const MSG_ASCTIME_ARGS: &CStr = c"asctime(): معاملات مترابطة الوقت غير صحيحة";
const NAME_ASCTIME: &CStr = c"منسق";

const WDAY_NAMES: [&str; 7] = [
    "الأحد",
    "الإثنين",
    "الثلاثاء",
    "الإربعاء",
    "الخميس",
    "الجمعة",
    "السبت",
];
const MON_NAMES: [&str; 12] = [
    "يناير",
    "فبراير",
    "مارس",
    "أبريل",
    "مايو",
    "يونيو",
    "يوليو",
    "أغسطس",
    "سبتمبر",
    "أكتوبر",
    "نوفمبر",
    "ديسمبر",
];

/// مخزن بنية `struct tm` (56 بايت على glibc) مع هامش، والجسر يتحقق من الحجم.
#[repr(C, align(8))]
struct TmBuffer {
    bytes: [u8; 512],
}

impl TmBuffer {
    fn new() -> TmBuffer {
        TmBuffer { bytes: [0u8; 512] }
    }
    fn as_ptr(&mut self) -> *mut c_void {
        self.bytes.as_mut_ptr() as *mut c_void
    }
}

unsafe fn set_err(exc: P, message: &CStr) {
    alifRustC_errSetString(exc, message.as_ptr());
}

unsafe fn new_long(v: i64) -> P {
    alifRustC_longFromLong(v)
}

/// حقول البنية كما في tmtodict: تسعة حقول ثم النطاق والإزاحة.
unsafe fn dict_from_tm(module: P, tm: *mut c_void, when: i64) -> P {
    let _ = module;
    let dict = alifRustC_dictNew();
    if dict.is_null() {
        return null_mut();
    }
    let names: [&CStr; 9] = [
        c"السنة",
        c"الشهر",
        c"اليوم",
        c"الساعة",
        c"الدقيقة",
        c"الثانية",
        c"يوم_اسبوع",
        c"يوم_سنة",
        c"هل_صيفي",
    ];
    for (i, name) in names.iter().enumerate() {
        let value = new_long(alifRustC_tmField(tm, i as i32));
        if value.is_null() {
            alifRustC_decref(dict);
            return null_mut();
        }
        let rc = alifRustC_dictSetItemString(dict, name.as_ptr(), value);
        alifRustC_decref(value);
        if rc < 0 {
            alifRustC_decref(dict);
            return null_mut();
        }
    }
    let zone = alifRustC_tmZoneName(tm);
    if zone.is_null() {
        alifRustC_decref(dict);
        return null_mut();
    }
    let rc = alifRustC_dictSetItemString(dict, c"النطاق".as_ptr(), zone);
    alifRustC_decref(zone);
    if rc < 0 {
        alifRustC_decref(dict);
        return null_mut();
    }
    let offset = new_long(alifRustC_tmGmtoffDiff(tm, when));
    if offset.is_null() {
        alifRustC_decref(dict);
        return null_mut();
    }
    let rc = alifRustC_dictSetItemString(dict, c"الإزاحة".as_ptr(), offset);
    alifRustC_decref(offset);
    if rc < 0 {
        alifRustC_decref(dict);
        return null_mut();
    }
    dict
}

unsafe fn check_tm(tm: *mut c_void) -> bool {
    let mut month = alifRustC_tmRawField(tm, 1);
    if month == -1 {
        alifRustC_tmSet(tm, 1, 0);
    } else if month < 0 || month > 11 {
        set_err(alifRustC_excValueError(), MSG_MONTH);
        return false;
    }
    month = alifRustC_tmRawField(tm, 2);
    if month == 0 {
        alifRustC_tmSet(tm, 2, 1);
    } else if month < 0 || month > 31 {
        set_err(alifRustC_excValueError(), MSG_DAY);
        return false;
    }
    let hour = alifRustC_tmRawField(tm, 3);
    if hour < 0 || hour > 23 {
        set_err(alifRustC_excValueError(), MSG_HOUR);
        return false;
    }
    let minute = alifRustC_tmRawField(tm, 4);
    if minute < 0 || minute > 59 {
        set_err(alifRustC_excValueError(), MSG_MINUTE);
        return false;
    }
    let second = alifRustC_tmRawField(tm, 5);
    if second < 0 || second > 61 {
        set_err(alifRustC_excValueError(), MSG_SECOND);
        return false;
    }
    let wday = alifRustC_tmRawField(tm, 6);
    if wday < 0 {
        set_err(alifRustC_excValueError(), MSG_WEEKDAY);
        return false;
    }
    let yday = alifRustC_tmRawField(tm, 7);
    if yday == -1 {
        alifRustC_tmSet(tm, 7, 0);
    } else if yday < 0 || yday > 365 {
        set_err(alifRustC_excValueError(), MSG_YEARDAY);
        return false;
    }
    true
}

/// نفس `get_tmArg`: فك تسعة أعداد صحيحة ثم التعديلات التي تتوقعها مكتبة النظام.
unsafe fn get_tm_arg(args: P, tm: *mut c_void) -> bool {
    alifRustC_tmZero(tm);
    if alifRustC_tupleCheck(args) == 0 {
        return false;
    }
    let mut fields = [0i32; 9];
    if alifRustC_unpackTmFields(args, fields.as_mut_ptr(), 1) == 0 {
        return false;
    }
    let year = fields[0];
    if year < i32::MIN + 1900 {
        set_err(alifRustC_excOverflowError(), MSG_YEAR);
        return false;
    }
    alifRustC_tmSetRaw(tm, 0, (year - 1900) as i64);
    alifRustC_tmSetRaw(tm, 1, (fields[1] - 1) as i64);
    alifRustC_tmSetRaw(tm, 2, fields[2] as i64);
    alifRustC_tmSetRaw(tm, 3, fields[3] as i64);
    alifRustC_tmSetRaw(tm, 4, fields[4] as i64);
    alifRustC_tmSetRaw(tm, 5, fields[5] as i64);
    alifRustC_tmSetRaw(tm, 6, ((fields[6] + 1) % 7) as i64);
    alifRustC_tmSetRaw(tm, 7, (fields[7] - 1) as i64);
    alifRustC_tmSetRaw(tm, 8, fields[8] as i64);
    if alifRustC_hasTmZone() != 0 && alifRustC_isStructTime(args) != 0 {
        let zone = alifRustC_structSeqItem(args, 9);
        if zone != alifRustC_none() && alifRustC_tmSetZone(tm, zone) == 0 {
            return false;
        }
        let offset = alifRustC_structSeqItem(args, 10);
        if offset != alifRustC_none() && alifRustC_tmSetGmtoff(tm, offset) == 0 {
            return false;
        }
    }
    true
}

/// اقتطاع بعدد البايتات كما تفعل `%.18s` في ++C (الحد بالبايت لا بالمحرف).
fn truncate_bytes(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// نفس تنسيق `_asctime` في ++C: `%.18s %.14s%3d %.2d:%.2d:%.2d %d`
unsafe fn asctime_string(tm: *mut c_void) -> P {
    let wday = alifRustC_tmRawField(tm, 6) as usize;
    let mon = alifRustC_tmRawField(tm, 1) as usize;
    if wday >= WDAY_NAMES.len() || mon >= MON_NAMES.len() {
        return null_mut();
    }
    let text = format!(
        "{} {}{:>3} {:02}:{:02}:{:02} {}",
        truncate_bytes(WDAY_NAMES[wday], 18),
        truncate_bytes(MON_NAMES[mon], 14),
        alifRustC_tmRawField(tm, 2),
        alifRustC_tmRawField(tm, 3),
        alifRustC_tmRawField(tm, 4),
        alifRustC_tmRawField(tm, 5),
        1900 + alifRustC_tmRawField(tm, 0),
    );
    alifRustC_uStrFromRustStr(text.as_ptr() as *const c_char, text.len() as i64)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustTime_time(_module: P, _unused: P) -> P {
    let mut now: i64 = 0;
    if alifRustC_timeNow(&mut now) < 0 {
        return null_mut();
    }
    alifRustC_floatFromDouble(alifRustC_secondsDouble(now))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustTime_sleep(_module: P, timeout_obj: P) -> P {
    let mut timeout: i64 = 0;
    if alifRustC_fromSecondsObject(timeout_obj, &mut timeout) != 0 {
        return null_mut();
    }
    if timeout < 0 {
        return null_mut();
    }
    let mut monotonic: i64 = 0;
    if alifRustC_monotonic(&mut monotonic) < 0 {
        return null_mut();
    }
    let deadline = monotonic + timeout;
    loop {
        let mut sec: i64 = 0;
        let mut nsec: i64 = 0;
        if alifRustC_asTimeSpec(deadline, &mut sec, &mut nsec) < 0 {
            return null_mut();
        }
        let err = alifRustC_clockNanosleepAbs(sec, nsec);
        if err == 0 {
            break;
        }
        if err != alifRustC_eintr() {
            return null_mut();
        }
    }
    alifRustC_none()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustTime_localtime(module: P, args: P) -> P {
    let mut when: i64 = 0;
    if alifRustC_parseTimeTArg(args, &mut when) == 0 {
        return null_mut();
    }
    let mut buf = TmBuffer::new();
    if alifRustC_localtime(when, buf.as_ptr()) != 0 {
        return null_mut();
    }
    dict_from_tm(module, buf.as_ptr(), when)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustTime_asctime(_module: P, args: P) -> P {
    let mut tup: P = null_mut();
    if alifRustC_unpackOneArg(args, NAME_ASCTIME.as_ptr(), &mut tup) == 0 {
        return null_mut();
    }
    let mut buf = TmBuffer::new();
    if tup.is_null() {
        let mut now: i64 = 0;
        if alifRustC_timeNow(&mut now) < 0 {
            return null_mut();
        }
        if alifRustC_localtime(now, buf.as_ptr()) != 0 {
            return null_mut();
        }
    } else {
        if !get_tm_arg(tup, buf.as_ptr()) {
            return null_mut();
        }
        if !check_tm(buf.as_ptr()) {
            return null_mut();
        }
    }
    asctime_string(buf.as_ptr())
}

#[no_mangle]
pub unsafe extern "C" fn alifRustTime_exec(module: P) -> i32 {
    let state = alifRustC_moduleState(module) as *mut P;
    if state.is_null() {
        return -1;
    }
    let type_object = alifRustC_timeStructTimeType();
    if type_object.is_null() {
        return -1;
    }
    *state = type_object;
    if alifRustC_moduleAddType(module, type_object) < 0 {
        return -1;
    }
    0
}
