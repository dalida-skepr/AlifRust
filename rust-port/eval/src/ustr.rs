//! النص: نقل المسارات الساخنة من `UStrObject.cpp` إلى رست.
//!
//! هذا الملف مستقل عن بقية المنفذ: لا يعدّل `object.rs` ولا `evalLoop.rs` ولا
//! `lib.rs`. الدوال هنا تُعرَّف بأسماء `alifRustUStr_*`، ويوصَل بها في ++C
//! بإعادة تسمية الرمز (objcopy) كما يفعل `eval/switch_prep.sh`، فتبقى نسخة ++C
//! مرجعًا للمقارنة.
//!
//! ما نُقل: `alifUStr_subString`، `alifUStr_concat`، و`uStr_hash`. هذه الثلاث
//! على مسار b2 وb5: القصّ والضمّ وحساب بصمة مفاتيح القواميس.
//!
//! التخطيط: قراءة الطول والنوع والبيانات تمر بجسور في `ustr_bridges.cpp`، لأن
//! `kind` حقل بتّي داخل `state` لا يمكن أخذ عنوانه. الجسور نفسها تتحقق من
//! الإزاحات التي يعرفها رست قبل أول استعمال، فإن اختلفت توقّفت loudly بدل أن
//! تقرأ ذاكرة خاطئة.

use core::ffi::{c_char, c_void};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicI64, AtomicU32, Ordering};

/// كائن ألف مبهم.
pub type P = *mut c_void;

extern "C" {
    // ---- التخطيط والقراءة ----
    fn alifRustC_ustrLengthOffset() -> u32;
    fn alifRustC_ustrHashOffset() -> u32;
    fn alifRustC_ustrLen(o: P) -> i64;
    fn alifRustC_ustrKind(o: P) -> i32;
    fn alifRustC_ustrData(o: P) -> *const c_void;
    fn alifRustC_ustrDataKind(o: P, kind: *mut i32) -> *const c_void;
    fn alifRustC_ustrIsAscii(o: P) -> i32;
    fn alifRustC_ustrCheck(o: P) -> i32;
    fn alifRustC_ustrMaxChar(o: P) -> u32;

    // ---- الإنشاء ----
    fn alifRustC_ustrNew(len: i64, maxChar: u32) -> P;
    fn alifRustC_ustrFromAscii(s: *const c_char, len: i64) -> P;
    fn alifRustC_ustrFromKindAndData(kind: i32, data: *const c_void, len: i64) -> P;
    fn alifRustC_ustrFromObject(o: P) -> P;
    fn alifRustC_ustrEmpty() -> P;
    fn alifRustC_ustrResultUnchanged(o: P) -> P;
    fn alifRustC_ustrEnsure(o: P) -> i32;
    fn alifRustC_ustrFastCopy(dst: P, dstStart: i64, src: P, srcStart: i64, len: i64);

    // ---- البصمة ----
    fn alifRustC_hashBuffer(data: *const c_void, len: i64) -> u64;
    fn alifRustC_ustrHashField(o: P) -> *mut i64;

    // ---- الأخطاء والثوابت ----
    fn alifRustC_excIndexError() -> P;
    fn alifRustC_excOverflowError() -> P;
    fn alifRustC_errSetString(exc: P, message: *const c_char);
    fn alifRustC_sizeTMax() -> i64;
}

/// الإزاحتان التي يعرفهما رست للطول والبصمة. تُقارنان بإزاحتي ++C قبل أول استعمال.
const RUST_LENGTH_OFFSET: u32 = 32;
const RUST_HASH_OFFSET: usize = 40;
static LAYOUT_CHECKED: AtomicU32 = AtomicU32::new(0);

/// التحقق من التخطيط مرة واحدة: إن اختلف ما يعرفه رست عن ++C نتوقف بصراحة.
unsafe fn ensure_layout() {
    if LAYOUT_CHECKED.load(Ordering::Relaxed) == 1 {
        return;
    }
    let cpp = alifRustC_ustrLengthOffset();
    if cpp != RUST_LENGTH_OFFSET {
        eprintln!(
            "[ustr] تخطيط غير متوقع: إزاحة الطول في ++C {cpp} وفي رست {RUST_LENGTH_OFFSET}"
        );
        std::process::abort();
    }
    let cppHash = alifRustC_ustrHashOffset();
    if cppHash != RUST_HASH_OFFSET as u32 {
        eprintln!("[ustr] تخطيط غير متوقع: إزاحة البصمة في ++C {cppHash} وفي رست {RUST_HASH_OFFSET}");
        std::process::abort();
    }
    LAYOUT_CHECKED.store(1, Ordering::Relaxed);
}

/// قراءة الطول من الحقل مباشرة: الإزاحة متحقَّق منها مرة واحدة في `ensure_layout`،
/// والحلقة الساخنة لا يجوز أن تعبر الجسر لقراءة حقل.
#[inline]
unsafe fn directLen(_o: P) -> i64 {
    ((_o as *const u8).add(RUST_LENGTH_OFFSET as usize) as *const i64).read()
}

/// المؤشر والنوع بنداء جسر واحد.
#[inline]
unsafe fn shape(_o: P) -> (*const u8, i32) {
    let mut kind: i32 = 0;
    let data = alifRustC_ustrDataKind(_o, &mut kind) as *const u8;
    (data, kind)
}

#[inline]
unsafe fn set_err(exc: P, message: &core::ffi::CStr) {
    alifRustC_errSetString(exc, message.as_ptr());
}

/// `alifUStr_subString`: نسخة من [start, end)، أو الذات نفسها إن كان المدى كاملًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_subString(self_: P, start: i64, mut end: i64) -> P {
    ensure_layout();

    let length = alifRustC_ustrLen(self_);
    if end > length {
        end = length;
    }

    if start == 0 && end == length {
        return alifRustC_ustrResultUnchanged(self_);
    }
    if start < 0 || end < 0 {
        set_err(alifRustC_excIndexError(), c"مؤشر النص تجاوز الحد");
        return null_mut();
    }
    if start >= length || end < start {
        return alifRustC_ustrEmpty();
    }

    let len = end - start;
    if alifRustC_ustrIsAscii(self_) != 0 {
        let data = alifRustC_ustrData(self_) as *const u8;
        return alifRustC_ustrFromAscii(data.add(start as usize) as *const c_char, len);
    }
    let kind = alifRustC_ustrKind(self_);
    let data = alifRustC_ustrData(self_) as *const u8;
    alifRustC_ustrFromKindAndData(kind, data.add(kind as usize * start as usize) as *const c_void, len)
}

/// `alifUStr_concat`: ضمّ نصين بأضيق تمثيل يسعهما.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_concat(left: P, right: P) -> P {
    ensure_layout();

    if alifRustC_ustrEnsure(left) < 0 {
        return null_mut();
    }
    if alifRustC_ustrCheck(right) == 0 {
        return null_mut();
    }

    let empty = alifRustC_ustrEmpty();
    if left == empty {
        return alifRustC_ustrFromObject(right);
    }
    if right == empty {
        return alifRustC_ustrFromObject(left);
    }

    let left_len = alifRustC_ustrLen(left);
    let right_len = alifRustC_ustrLen(right);
    if left_len > alifRustC_sizeTMax() - right_len {
        set_err(alifRustC_excOverflowError(), c"النص طويل جداً ولا يمكن ضمه مع بعضه");
        return null_mut();
    }
    let new_len = left_len + right_len;

    let max_char = core::cmp::max(alifRustC_ustrMaxChar(left), alifRustC_ustrMaxChar(right));

    let result = alifRustC_ustrNew(new_len, max_char);
    if result.is_null() {
        return null_mut();
    }
    alifRustC_ustrFastCopy(result, 0, left, 0, left_len);
    alifRustC_ustrFastCopy(result, left_len, right, 0, right_len);
    result
}

/// `uStr_hash`: بصمة مخزَّنة في الكائن، تُحسب مرة واحدة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_hash(self_: P) -> i64 {
    ensure_layout();

    let slot = ((self_ as *const u8).add(RUST_HASH_OFFSET)) as *const AtomicI64;
    let cached = (*slot).load(Ordering::Relaxed);
    if cached != -1 {
        return cached;
    }

    let (data, kind) = shape(self_);
    let len = directLen(self_) * kind as i64;
    let x = alifRustC_hashBuffer(data as *const core::ffi::c_void, len) as i64;
    (*slot).store(x, Ordering::Relaxed);
    x
}

/// قراءة وحدة واحدة من البيانات حسب عرض النوع.
#[inline]
unsafe fn readUnit(data: *const u8, kind: i32, i: i64) -> u32 {
    match kind {
        1 => *data.offset(i as isize) as u32,
        2 => *(data as *const u16).offset(i as isize) as u32,
        _ => *(data as *const u32).offset(i as isize),
    }
}

/// `uStr_compare`: ترتيب نقاط الترميز، والطول عند تساوي البادئة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_compare(left: P, right: P) -> i32 {
    ensure_layout();

    let len1 = directLen(left);
    let len2 = directLen(right);
    let len = if len1 < len2 { len1 } else { len2 };
    let (data1, kind1) = shape(left);
    let (data2, kind2) = shape(right);

    if kind1 == 1 && kind2 == 1 {
        let mut i = 0;
        while i < len {
            let c1 = *data1.offset(i as isize);
            let c2 = *data2.offset(i as isize);
            if c1 != c2 {
                return if c1 < c2 { -1 } else { 1 };
            }
            i += 1;
        }
    } else {
        let mut i = 0;
        while i < len {
            let c1 = readUnit(data1, kind1, i);
            let c2 = readUnit(data2, kind2, i);
            if c1 != c2 {
                return if c1 < c2 { -1 } else { 1 };
            }
            i += 1;
        }
    }

    if len1 == len2 {
        0
    } else if len1 < len2 {
        -1
    } else {
        1
    }
}

/// `uStr_eq`: نفس الكائن، أو نفس الطول ونفس النوع ونفس البايتات.
/// مطابقة حرفية لـ `Equal.h`: النوعان المختلفان ليسا متساويين ولو تساوى المحتوى.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_eq(left: P, right: P) -> i32 {
    if left == right {
        return 1;
    }
    let len1 = directLen(left);
    if directLen(right) != len1 {
        return 0;
    }
    let (data1, kind) = shape(left);
    let (data2, kind2) = shape(right);
    if kind2 != kind {
        return 0;
    }
    let bytes = (len1 * kind as i64) as usize;
    let left_slice = core::slice::from_raw_parts(data1, bytes);
    let right_slice = core::slice::from_raw_parts(data2, bytes);
    if left_slice == right_slice {
        1
    } else {
        0
    }
}
