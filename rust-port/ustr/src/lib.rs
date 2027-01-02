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

mod fastsearch;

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
    fn alifRustC_ustrLatin1Char(ch: u8) -> P;
    fn alifRustC_ustrSetFirst2Byte(o: P, ch: u32);
    fn alifRustC_ustrSetFirst4Byte(o: P, ch: u32);
    fn alifRustC_ustrReadChar(o: P, i: i64) -> u32;
    fn alifRustC_ustrWriteChar(o: P, i: i64, ch: u32);
    fn alifRustC_ustrAsciiSize() -> u32;
    fn alifRustC_ustrCompactSize() -> u32;
    fn alifRustC_ustrMaxUnicode() -> u32;
    fn alifRustC_ustrAllocCompact(size: i64, char_size: i32, struct_size: u32) -> P;
    fn alifRustC_ustrSetState(o: P, size: i64, kind: i32, ascii: i32);
    fn alifRustC_ustrIsPrintable(ch: u32) -> i32;
    fn alifRustC_ustrReprEscape(src: P, dst: P, quote: u32);
    fn alifRustC_ustrTrue() -> P;
    fn alifRustC_ustrFalse() -> P;
    fn alifRustC_ustrEq(a: P, b: P) -> i32;
    fn alifRustC_ustrCompare(a: P, b: P) -> i32;
    fn alifRustC_ustrRichCompareOps(out: *mut i32) -> i32;
    fn alifRustC_ustrMaxCharValue(o: P) -> u32;
    fn alifRustC_ustrLibFindMaxChar(kind: i32, data: *const c_void, start: i64, end: i64) -> u32;
    fn alifRustC_ustrFillUTF8(o: P) -> i32;
    fn alifRustC_ustrUTF8Length(o: P) -> i64;
    fn alifRustC_ustrUTF8(o: P) -> *const c_char;
    fn alifRustC_ustrData(o: P) -> *const c_void;
    fn alifRustC_ustrDataMut(o: P) -> *mut c_void;
    fn alifRustC_systemError() -> *mut c_void;
    fn alifRustC_decodeUTF8Ref(s: *const c_char, size: i64, consumed: *mut i64) -> *const c_void;
    fn alifRustC_ustrDataKind(o: P, kind: *mut i32) -> *const c_void;
    fn alifRustC_ustrIsAscii(o: P) -> i32;
    fn alifRustC_ustrCheck(o: P) -> i32;
    fn alifRustC_ustrNotImplemented() -> P;
    fn alifRustC_excTypeError() -> P;
    fn alifRustC_typeName(o: P) -> *const c_char;
    fn alifRustC_ustrMaxChar(o: P) -> u32;
    fn alifRustC_none() -> P;
    fn alifRustC_stripArgTypeError(stripType: i32, sep: P);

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
    fn alifRustC_hashSecret(k0: *mut u64, k1: *mut u64, suffix: *mut u64);
    fn alifRustC_hashCutoff() -> i32;
    fn alifRustC_ustrHashField(o: P) -> *mut i64;

    // ---- الأخطاء والثوابت ----
    fn alifRustC_excIndexError() -> P;
    fn alifRustC_excOverflowError() -> P;
    fn alifRustC_errSetString(exc: P, message: *const c_char);
    fn alifRustC_sizeTMax() -> i64;

    // ---- الضم (join) ----
    fn alifRustC_ustrCheckExact(o: P) -> i32;
    fn alifRustC_ustrNewRef(o: P) -> P;
    fn alifRustC_ustrCopy(o: P) -> P;
    fn alifRustC_ustrEncodeFSDefault(o: P) -> P;
    fn alifRustC_bytesSize(o: P) -> i64;
    fn alifRustC_bytesData(o: P) -> *const c_char;
    fn alifRustC_ustrFromOrdinal(ordinal: i32) -> P;
    fn alifRustC_incref(o: P);
    fn alifRustC_xdecref(o: P);
    fn alifRustC_joinBegin(seq: P, len: *mut i64, items: *mut *const P) -> *mut c_void;
    fn alifRustC_joinEnd(token: *mut c_void);
    fn alifRustC_joinSepTypeError(sep: P);
    fn alifRustC_joinItemTypeError(i: i64, item: P);

    // ---- الطرف (startswith/endswith) ----
    fn alifRustC_isTuple(o: P) -> i32;
    fn alifRustC_tupleSize(o: P) -> i64;
    fn alifRustC_tupleItem(o: P, i: i64) -> P;
    fn alifRustC_affixTypeError(o: P, isTuple: i32, isStart: i32);

    // ---- الاستعلام ----
    fn alifRustC_boolFromLong(v: i32) -> P;
    fn alifRustC_ustrIsAlnum(ch: u32) -> i32;

    // ---- التقسيم إلى قائمة (split) ----
    fn alifRustC_listFromSteal(items: *const P, n: i64) -> P;

    // ---- التجريد (strip) ----
    fn alifRustC_ustrIsSpace(ch: u32) -> i32;
    fn alifRustC_asciiIsSpace(ch: u32) -> i32;

    // ---- التقسيم (partition) ----
    fn alifRustC_tuple3Steal(a: P, b: P, c: P) -> P;

    // ---- حرف_صغير ----
    fn alifRustC_ustrToLowerFull(c: u32, mapped: *mut u32) -> i32;
    fn alifRustC_ustrIsCaseIgnorable(c: u32) -> i32;
    fn alifRustC_ustrIsCased(c: u32) -> i32;
    fn alifRustC_bytesLower(dst: *mut c_char, src: *const c_char, len: i64);

    // ---- الحشو (fill) ----
    fn alifRustC_ustrModifiable(o: P) -> i32;
    fn alifRustC_excValueError() -> P;
    fn alifRustC_excUnicodeError() -> P;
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
        // `نص(5) + 5` used to return null here with no exception set, and the
        // interpreter unwound with nothing to raise and died (defects/d19).
        // Raise the same error the mirror case already raises, in the same words:
        // the message, the type name and the exit code come from `5 + "ا"`.
        let msg = format!(
            "عملية غير مدعومة +: '{}' و '{}'\u{0}",
            core::ffi::CStr::from_ptr(alifRustC_typeName(left)).to_string_lossy(),
            core::ffi::CStr::from_ptr(alifRustC_typeName(right)).to_string_lossy(),
        );
        alifRustC_errSetString(alifRustC_excTypeError(), msg.as_ptr() as *const c_char);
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
    let x = rustHashBuffer(data, len);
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

// ---- بصمة المحتوى: نقل حرفي لـ `alif_hashBuffer` و`sipHash_13` ----

static SECRET_READY: AtomicU32 = AtomicU32::new(0);
static mut HASH_K0: u64 = 0;
static mut HASH_K1: u64 = 0;
static mut HASH_SUFFIX: u64 = 0;
static mut HASH_CUTOFF: i32 = 0;

unsafe fn ensure_secret() {
    if SECRET_READY.load(Ordering::Relaxed) == 1 {
        return;
    }
    let mut k0: u64 = 0;
    let mut k1: u64 = 0;
    let mut suffix: u64 = 0;
    alifRustC_hashSecret(&mut k0, &mut k1, &mut suffix);
    HASH_K0 = k0;
    HASH_K1 = k1;
    HASH_SUFFIX = suffix;
    HASH_CUTOFF = alifRustC_hashCutoff();
    SECRET_READY.store(1, Ordering::Relaxed);
}

#[inline(always)]
fn rotl(x: u64, b: u32) -> u64 {
    (x << b) | (x >> (64 - b))
}

#[inline(always)]
fn half_round(a: &mut u64, b: &mut u64, c: &mut u64, d: &mut u64, s: u32, t: u32) {
    *a = a.wrapping_add(*b);
    *c = c.wrapping_add(*d);
    *b = rotl(*b, s) ^ *a;
    *d = rotl(*d, t) ^ *c;
    *a = rotl(*a, 32);
}

#[inline(always)]
fn single_round(v0: &mut u64, v1: &mut u64, v2: &mut u64, v3: &mut u64) {
    half_round(v0, v1, v2, v3, 13, 16);
    half_round(v2, v1, v0, v3, 17, 21);
}

/// `sipHash_13` كما هو: الكلمة الثمانية تُقرأ صغيرة النهاية، والبايت الأخير
/// يحمل الطول في أعلى بايت.
unsafe fn sip_hash13(k0: u64, k1: u64, data: *const u8, mut len: i64) -> u64 {
    let mut b: u64 = (len as u64) << 56;
    let mut input = data;

    let mut v0 = k0 ^ 0x736f6d6570736575u64;
    let mut v1 = k1 ^ 0x646f72616e646f6d;
    let mut v2 = k0 ^ 0x6c7967656e657261;
    let mut v3 = k1 ^ 0x7465646279746573;

    while len >= 8 {
        let mi = u64::from_le_bytes(core::slice::from_raw_parts(input, 8).try_into().unwrap());
        input = input.add(8);
        len -= 8;
        v3 ^= mi;
        single_round(&mut v0, &mut v1, &mut v2, &mut v3);
        v0 ^= mi;
    }

    let mut t: [u8; 8] = [0; 8];
    let mut i = 0;
    while i < len as usize {
        t[i] = *input.add(i);
        i += 1;
    }
    b |= u64::from_le_bytes(t);

    v3 ^= b;
    single_round(&mut v0, &mut v1, &mut v2, &mut v3);
    v0 ^= b;
    v2 ^= 0xff;
    single_round(&mut v0, &mut v1, &mut v2, &mut v3);
    single_round(&mut v0, &mut v1, &mut v2, &mut v3);
    single_round(&mut v0, &mut v1, &mut v2, &mut v3);

    (v0 ^ v1) ^ (v2 ^ v3)
}

/// `alif_hashBuffer`: صفر للنص الفارغ، وdjbx33a للنص القصير، وsipHash_13 لبقية
/// الأطوال، ثم -2 بدل -1.
unsafe fn rustHashBuffer(data: *const u8, len: i64) -> i64 {
    if len == 0 {
        return 0;
    }
    ensure_secret();
    let mut x: u64;
    if HASH_CUTOFF > 0 && len < HASH_CUTOFF as i64 {
        let mut hash: u64 = 5381;
        let mut p = data;
        let mut n = len;
        while n > 0 {
            hash = hash.wrapping_mul(33).wrapping_add(*p as u64);
            p = p.add(1);
            n -= 1;
        }
        hash ^= len as u64;
        hash ^= HASH_SUFFIX;
        x = hash;
    } else {
        x = sip_hash13(HASH_K0, HASH_K1, data, len);
    }
    if x == u64::MAX {
        return -2;
    }
    x as i64
}

// ---- مفكّك UTF-8: نقل مسار النجاح من `unicode_decodeUTF8` ----

/// `alifUStr_decodeUTF8Stateful` مع `errors == nullptr` (المسار الصارم):
/// النص الفارغ يعطي النص الفارغ، وبايت لاتيني واحد يعطي محرفه من الذاكرة،
/// وكل ASCII يُنسخ كما هو، وغير ذلك يُفكّ إلى وحدات ثم يُبنى بأضيق نوع يسعها.
/// أي تسلسل غير صالح يعطي nullptr كما يعطيه المرجع.
static USTR_UTF8_ERR: &[u8] = "لا يمكن فكّ ترميز 'utf-8': بايت غير صالح\0".as_bytes();

/// يرفع `خطأ_ترميز` ويرجّع مؤشرًا فارغًا. الرجوع بلا استثناء كان يخلّي
/// المستدعي في ++C يرفع `خطأ_نظام: قام بالإرجاع بدون ضبط خطأ`.
unsafe fn ustr_decodeError() -> P {
    alifRustC_errSetString(
        alifRustC_excUnicodeError(),
        USTR_UTF8_ERR.as_ptr() as *const c_char,
    );
    null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_decodeUTF8(
    s: *const u8,
    size: i64,
    consumed: *mut i64,
) -> P {
    ensure_layout();

    /* حجم سالب ليس طلب فكّ: المرجع يتعامل معه بأسلوبه، فنمرّره إليه كما هو */
    if size < 0 {
        return alifRustC_decodeUTF8Ref(s as *const c_char, size, consumed) as P;
    }

    if size == 0 {
        if !consumed.is_null() {
            *consumed = 0;
        }
        return alifRustC_ustrEmpty();
    }

    if size == 1 && *s < 128 {
        if !consumed.is_null() {
            *consumed = 1;
        }
        return alifRustC_ustrFromAscii(s as *const c_char, 1);
    }

    let bytes = core::slice::from_raw_parts(s, size as usize);

    /* مسار ASCII السريع: نفس ما يفعله `ascii_decode` في ++C */
    let mut allAscii = true;
    for i in 0..bytes.len() {
        if bytes[i] >= 0x80 {
            allAscii = false;
            break;
        }
    }
    if allAscii {
        if !consumed.is_null() {
            *consumed = size;
        }
        return alifRustC_ustrFromAscii(s as *const c_char, size);
    }

    let mut all: std::vec::Vec<u32> = std::vec::Vec::with_capacity(bytes.len());
    let mut maxChar: u32 = 0;
    let mut j: usize = 0;
    while j < bytes.len() {
        let b0 = bytes[j] as u32;
        let (ch, n) = if b0 < 0x80 {
            (b0, 1usize)
        } else if b0 >= 0xC2 && b0 <= 0xDF {
            if j + 1 >= bytes.len() || (bytes[j + 1] & 0xC0) != 0x80 {
                return ustr_decodeError();
            }
            (((b0 & 0x1F) << 6) | (bytes[j + 1] as u32 & 0x3F), 2)
        } else if b0 >= 0xE0 && b0 <= 0xEF {
            if j + 2 >= bytes.len()
                || (bytes[j + 1] & 0xC0) != 0x80
                || (bytes[j + 2] & 0xC0) != 0x80
            {
                return ustr_decodeError();
            }
            (
                ((b0 & 0x0F) << 12)
                    | ((bytes[j + 1] as u32 & 0x3F) << 6)
                    | (bytes[j + 2] as u32 & 0x3F),
                3,
            )
        } else if b0 >= 0xF0 && b0 <= 0xF4 {
            if j + 3 >= bytes.len()
                || (bytes[j + 1] & 0xC0) != 0x80
                || (bytes[j + 2] & 0xC0) != 0x80
                || (bytes[j + 3] & 0xC0) != 0x80
            {
                return ustr_decodeError();
            }
            (
                ((b0 & 0x07) << 18)
                    | ((bytes[j + 1] as u32 & 0x3F) << 12)
                    | ((bytes[j + 2] as u32 & 0x3F) << 6)
                    | (bytes[j + 3] as u32 & 0x3F),
                4,
            )
        } else {
            return ustr_decodeError();
        };
        if ch > maxChar {
            maxChar = ch;
        }
        all.push(ch);
        j += n;
    }

    if !consumed.is_null() {
        *consumed = size;
    }

    /* ++C ينشئ دائمًا بحد أدنى 127 ثم يوسّع عند الحاجة، فنمرّر الحد نفسه:
       صفر يعني النص الفارغ المدموج في ++C، وتمريره هنا يكتب خارج المخزن. */
    let maxCharArg = if maxChar < 127 { 127 } else { maxChar };
    let out = alifRustC_ustrNew(all.len() as i64, maxCharArg);
    if out.is_null() {
        return ustr_decodeError();
    }
    let kind = alifRustC_ustrKind(out);
    let data = alifRustC_ustrDataMut(out);
    match kind {
        1 => {
            let p = data as *mut u8;
            for (k, ch) in all.iter().enumerate() {
                *p.add(k) = *ch as u8;
            }
        }
        2 => {
            let p = data as *mut u16;
            for (k, ch) in all.iter().enumerate() {
                *p.add(k) = *ch as u16;
            }
        }
        _ => {
            let p = data as *mut u32;
            for (k, ch) in all.iter().enumerate() {
                *p.add(k) = *ch;
            }
        }
    }

    out
}

// ---- مدخلا إنشاء النص من C: `fromString` و`fromStringAndSize` ----

/// `alifUStr_fromStringAndSize`: الحجم السالب خطأ نظام، و`nullptr` مع حجم موجب
/// خطأ نظام آخر، و`nullptr` مع صفر هو النص الفارغ، وما عدا ذلك فكّ UTF-8.
/// حرف واحد كنص: أقل من ٢٥٦ يأتي من كاش latin-1 في C (بدائية تمثيل)، وما فوقه
/// يُبنى بطول ١ ثم تُكتب أول خانة بحسب نوع التمثيل. المنطق هنا لا في C.
/// حدّ النوع الذي يُنهي حساب أكبر محرف: نفس `kind_maxCharLimit` في ++C.
fn kind_max_char_limit(kind: i32) -> u32 {
    match kind {
        1 => 0x80,
        2 => 0x100,
        _ => 0x10000,
    }
}

/// الحالة العامة لشريحة النص: خطوة لا تساوي ١. الحلقة هنا لا في ++C، ومعه
/// اختيار أكبر محرف (الذي يحدّد نوع تمثيل الناتج) والكتابة بموضعها.
/// الدليل: تخريب `cur += step` ← `cur += 1` أسقط ١٦ برنامجًا قبل النقل.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_sliceStep(
    self_: P,
    start: i64,
    slicelength: i64,
    step: i64,
) -> P {
    let mut max_char: u32 = 0;
    if alifRustC_ustrIsAscii(self_) == 0 {
        let kind_limit = kind_max_char_limit(alifRustC_ustrKind(self_));
        let mut cur = start;
        let mut i: i64 = 0;
        while i < slicelength {
            let ch = alifRustC_ustrReadChar(self_, cur);
            if ch > max_char {
                max_char = ch;
                if max_char >= kind_limit {
                    break;
                }
            }
            cur += step;
            i += 1;
        }
    } else {
        max_char = 127;
    }
    let result = alifRustC_ustrNew(slicelength, max_char);
    if result.is_null() {
        return null_mut();
    }
    let mut cur = start;
    let mut i: i64 = 0;
    while i < slicelength {
        let ch = alifRustC_ustrReadChar(self_, cur);
        alifRustC_ustrWriteChar(result, i, ch);
        cur += step;
        i += 1;
    }
    result
}

/// `alifUStr_new`: اختيار النوع وحجم الرأس، وفحص الفائض، ثم كتابة النهاية.
///
/// القرار كله هنا؛ ما يبقى في ++C تخطيط الكائن وحده (`alifRustC_ustrAllocCompact`،
/// `alifRustC_ustrSetState`) وكتابة خانة واحدة (`alifRustC_ustrWriteChar`).
/// الإثبات: تخريب بايت النهاية (نوع ٢) يُسقط الإقلاع في `builtinsInit` قبل النقل
/// وبعده - مسار مُثبت بالإقلاع، بلا رقم.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_new(size: i64, max_char: u32) -> P {
    if size == 0 {
        return alifRustC_ustrEmpty();
    }
    let (kind, char_size, is_ascii, struct_size): (i32, i64, i32, u32) = if max_char < 128 {
        (1, 1, 1, alifRustC_ustrAsciiSize())
    } else if max_char < 256 {
        (1, 1, 0, alifRustC_ustrCompactSize())
    } else if max_char < 65536 {
        (2, 2, 0, alifRustC_ustrCompactSize())
    } else {
        if max_char > alifRustC_ustrMaxUnicode() {
            return null_mut();
        }
        (4, 4, 0, alifRustC_ustrCompactSize())
    };
    if size < 0 {
        return null_mut();
    }
    if size > ((alifRustC_sizeTMax() - struct_size as i64) / char_size - 1) {
        return null_mut();
    }
    let obj = alifRustC_ustrAllocCompact(size, char_size as i32, struct_size);
    if obj.is_null() {
        return null_mut();
    }
    alifRustC_ustrSetState(obj, size, kind, is_ascii);
    alifRustC_ustrWriteChar(obj, size, 0);
    obj
}

/// `uStr_repr`: عدّ الإخراج، واختيار علامة التنصيص، وقرار الهروب.
///
/// الهروب نفسه (ucs1/2/4Lib_repr) ونسخ المحارف في ++C عبر جسرين؛ القرار هنا.
/// الإثبات: تخريب موضع علامة الإغلاق (نوع ١) أسقط ١٠٠ برنامج قبل النقل.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_repr(s: P) -> P {
    let isize = alifRustC_ustrLen(s);
    let ikind = alifRustC_ustrKind(s);
    let mut osize: i64 = 0;
    let mut maxch: u32 = 127;
    let mut squote: i64 = 0;
    let mut dquote: i64 = 0;
    let mut i: i64 = 0;
    while i < isize {
        let ch = alifRustC_ustrReadChar(s, i);
        let mut incr: i64 = 1;
        match ch {
            0x27 => squote += 1,
            0x22 => dquote += 1,
            0x5c | 0x09 | 0x0d | 0x0a => incr = 2,
            _ => {
                if ch < 0x20 || ch == 0x7f {
                    incr = 4;
                } else if ch < 0x7f {
                } else if alifRustC_ustrIsPrintable(ch) != 0 {
                    if ch > maxch {
                        maxch = ch;
                    }
                } else if ch < 0x100 {
                    incr = 4;
                } else if ch < 0x10000 {
                    incr = 6;
                } else {
                    incr = 10;
                }
            }
        }
        let _ = ikind;
        if osize > alifRustC_sizeTMax() - incr {
            alifRustC_errSetString(
                alifRustC_excOverflowError(),
                c"النص طويل جداً ولا يمكن طباعته او إنشاء عرض له".as_ptr(),
            );
            return null_mut();
        }
        osize += incr;
        i += 1;
    }

    let mut quote: u32 = 0x27;
    let mut changed: i32 = if osize != isize { 1 } else { 0 };
    if squote != 0 {
        changed = 1;
        if dquote != 0 {
            osize += squote;
        } else {
            quote = 0x22;
        }
    }
    osize += 2;

    let repr = alifRustC_ustrNew(osize, maxch);
    if repr.is_null() {
        return null_mut();
    }

    if changed == 0 {
        alifRustC_ustrWriteChar(repr, 0, quote);
        alifRustC_ustrFastCopy(repr, 1, s, 0, isize);
        alifRustC_ustrWriteChar(repr, osize - 1, quote);
    } else {
        alifRustC_ustrReprEscape(s, repr, quote);
    }

    repr
}

/// `alifUStr_richCompare`: حالة النص يساوي نفسه، و`==`/`!=`، وتحويل نتيجة المقارنة.
///
/// ثوابت `ALIF_LT..ALIF_GE` تُقرأ من الجسر لا تُنسخ هنا: نسخها يعني ثابتين يفترقان.
/// الإثبات: تخريب فرع «النص يساوي نفسه» (نوع ١) أسقط ٧ برامج قبل النقل بتوزيع ١/٣/٢/١.

/// `alifUStr_fromObject`: النص التام يُعاد بمرجع جديد، والنص الفرعي يُنسخ نصًا تامًا،
/// وغيرهما `عدم` بلا استثناء (العيب d19: النداء في `+` لا يفحص `عدم`).
///
/// الإثبات: تخريب فرع النص التام (إرجاع `عدم`) أسقط ١٨ برنامجًا قبل النقل،
/// بتوزيع ٣/٦/٥/٤ على الشرائح الأربع.

/// `alifUStr_fsConverter`: محوّل المسار إلى بايتات لنوع `تبادل.ملف`.
///
/// القرار هنا: رفض المحوّل الفارغ، ورفض المسار الذي يحتوي بايت صفر مضمَّنًا.
/// **لا استثناء عند الرفض** - هذا سلوك المرجع بالحرف: رسالة الخطأ معلَّقة في ++C،
/// والمفسّر يخترع «قام بالإرجاع بدون ضبط خطأ». التكافؤ أولى من إصلاح العيب هنا.
///
/// الإثبات: تخريب فرع الفشل أسقط `fsconv01_null_path` بالاسم (شريحة ٣) قبل النقل.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_fsConverter(arg: P, addr: *mut *mut c_void) -> i32 {
    let slot = addr as *mut P;
    if arg.is_null() {
        let old = *slot;
        if !old.is_null() {
            alifRustC_ustrDecRef(old);
        }
        *slot = null_mut();
        return 1;
    }
    let output = alifRustC_ustrEncodeFSDefault(arg);
    if output.is_null() {
        return 0;
    }
    let size = alifRustC_bytesSize(output);
    let data = alifRustC_bytesData(output);
    let len = core::ffi::CStr::from_ptr(data).to_bytes().len() as i64;
    if size != len {
        /* بايت صفر مضمَّن: رسالة ++C معلَّقة، فتُترك هنا أيضًا - تكافؤ لا إصلاح. */
        alifRustC_ustrDecRef(output);
        return 0;
    }
    *slot = output;
    0x20000
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_fromObject(o: P) -> P {
    if alifRustC_ustrCheckExact(o) != 0 {
        return alifRustC_ustrNewRef(o);
    }
    if alifRustC_ustrCheck(o) != 0 {
        return alifRustC_ustrCopy(o);
    }
    null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_richCompare(left: P, right: P, op: i32) -> P {
    let mut ops = [0i32; 6];
    alifRustC_ustrRichCompareOps(ops.as_mut_ptr());
    let (lt, le, eq, ne, gt, ge) = (ops[0], ops[1], ops[2], ops[3], ops[4], ops[5]);

    if alifRustC_ustrCheck(left) == 0 || alifRustC_ustrCheck(right) == 0 {
        return alifRustC_ustrNotImplemented();
    }

    if left == right {
        if op == eq || op == le || op == ge {
            return alifRustC_ustrTrue();
        }
        if op == ne || op == lt || op == gt {
            return alifRustC_ustrFalse();
        }
        return null_mut();
    }

    if op == eq || op == ne {
        let mut result = alifRustC_ustrEq(left, right);
        result ^= (op == ne) as i32;
        return alifRustC_boolFromLong(result);
    }

    let result = alifRustC_ustrCompare(left, right);
    let verdict = if op == eq {
        result == 0
    } else if op == ne {
        result != 0
    } else if op == lt {
        result < 0
    } else if op == gt {
        result > 0
    } else if op == le {
        result <= 0
    } else if op == ge {
        result >= 0
    } else {
        return null_mut();
    };
    if verdict {
        alifRustC_ustrTrue()
    } else {
        alifRustC_ustrFalse()
    }
}

/// `_alifUStr_findMaxChar`: النطاق الكامل، ثم الفارغ، ثم ASCII، ثم المكتبة بحسب النوع.
///
/// الإثبات: تخريب فرع النطاق الكامل (نوع ١) أسقط ٨ برامج قبل النقل (٤/٢/٠/٢)،
/// وفرع النطاق الفارغ لم يُسقط شيئًا - فالحكم للفرع لا للدالة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_findMaxChar(u: P, start: i64, end: i64) -> u32 {
    if start == 0 && end == alifRustC_ustrLen(u) {
        return alifRustC_ustrMaxCharValue(u);
    }
    if start == end {
        return 127;
    }
    if alifRustC_ustrIsAscii(u) != 0 {
        return 127;
    }
    let kind = alifRustC_ustrKind(u);
    let data = alifRustC_ustrData(u);
    alifRustC_ustrLibFindMaxChar(kind, data, start, end)
}

/// `alifUStr_asUTF8AndSize`: فحص النوع، ثم ملء UTF-8 عند غيابه، ثم الحجم والمؤشر.
///
/// الإثبات: تخريب الحجم (-١) أسقط كل برامج الشريحة قبل النقل وبعده.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_asUTF8AndSize(u: P, size: *mut i64) -> *const c_char {
    if alifRustC_ustrCheck(u) == 0 {
        if !size.is_null() {
            *size = -1;
        }
        return null_mut();
    }
    if alifRustC_ustrUTF8(u).is_null() && alifRustC_ustrFillUTF8(u) == -1 {
        if !size.is_null() {
            *size = -1;
        }
        return null_mut();
    }
    if !size.is_null() {
        *size = alifRustC_ustrUTF8Length(u);
    }
    alifRustC_ustrUTF8(u)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_char(ch: u32) -> P {
    if ch < 256 {
        return alifRustC_ustrLatin1Char(ch as u8);
    }
    let u = alifRustC_ustrNew(1, ch);
    if u.is_null() {
        return null_mut();
    }
    if alifRustC_ustrKind(u) == 2 {
        alifRustC_ustrSetFirst2Byte(u, ch);
    } else {
        alifRustC_ustrSetFirst4Byte(u, ch);
    }
    u
}

/// `alifUStr_fromOrdinal`: مدى chr والرسالة نفسها، ثم `uStr_char`.
/// `_alif_normalizeEncoding`: الاسم إلى حروف صغيرة، والعلامات إلى `_` واحدة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_normalizeEncoding(
    encoding: *const c_char,
    lower: *mut c_char,
    lower_len: u64,
) -> i32 {
    let l_end = (lower_len as usize).wrapping_sub(1);
    let mut e: usize = 0;
    let mut l: usize = 0;
    let mut punct = false;
    loop {
        let c = *encoding.add(e) as u8;
        if c == 0 {
            break;
        }
        // نفس شرط ++C: حرف أو رقم لاتيني، أو حرف عربي في الثمانية الثانية، أو '.'
        let arabic = (128..=138).contains(&c) || (161..=191).contains(&c);
        if c.is_ascii_alphanumeric() || arabic || c == b'.' {
            if punct && l != 0 {
                if l == l_end {
                    return 0;
                }
                *lower.add(l) = b'_' as c_char;
                l += 1;
            }
            punct = false;
            if l == l_end {
                return 0;
            }
            *lower.add(l) = c.to_ascii_lowercase() as c_char;
            l += 1;
        } else {
            punct = true;
        }
        e += 1;
    }
    *lower.add(l) = 0;
    1
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_fromOrdinal(ordinal: i32) -> P {
    if ordinal < 0 || ordinal > 0x10FFFF {
        alifRustC_errSetString(
            alifRustC_excValueError() as P,
            c"معامل chr() ليس في مدى(0x110000)".as_ptr(),
        );
        return null_mut();
    }
    alifRustUStr_char(ordinal as u32)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_fromStringAndSize(u: *const c_char, size: i64) -> P {
    if size < 0 {
        alifRustC_errSetString(
            alifRustC_systemError() as P,
            c"تم تمرير قيمة سالبة لـ alifUStr_fromStringAndSize".as_ptr(),
        );
        return null_mut();
    }
    if !u.is_null() {
        return alifRustUStr_decodeUTF8(u as *const u8, size, null_mut());
    }
    if size > 0 {
        alifRustC_errSetString(
            alifRustC_systemError() as P,
            c"تم تمرير نص فارغ مع قيمة موجبة مع عدم لـ alifUStr_fromStringAndSize".as_ptr(),
        );
        return null_mut();
    }
    alifRustC_ustrEmpty()
}

/// `alifUStr_fromString`: الطول من النص المنتهي بصفر، ثم نفس الفكّ.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_fromString(u: *const c_char) -> P {
    let mut size: i64 = 0;
    while *u.offset(size as isize) != 0 {
        size += 1;
    }
    if size > alifRustC_sizeTMax() {
        return null_mut();
    }
    alifRustUStr_decodeUTF8(u as *const u8, size, null_mut())
}

// ---- محرّك التنسيق: التحويل بعد أن يقرأ ++C المواصفة والوسيط ----

/// أعلام ++C في `uStr_fromFormatArg`. القيم من `AlifCore_Format.h` حرفيًّا:
/// العقد يمرّر حقل `flags` كما هو، فأي اختلاف هنا يعني حشوًا خاطئًا في المسار
/// الحيّ (وقع فعلًا: F_ZERO هنا كان 2، وهو عند ++C F_SIGN، فضاع `%05d`).
/// `alifRustC_formatFlags` يصدّرها ليُقارنها الجسر بالترويسة قبل الاستعمال.
pub const F_LJUST: i32 = 1 << 0;
pub const F_SIGN: i32 = 1 << 1;
pub const F_BLANK: i32 = 1 << 2;
pub const F_ALT: i32 = 1 << 3;
pub const F_ZERO: i32 = 1 << 4;

/// بصمة الأعلام: تُقارن بـ`AlifCore_Format.h` في الجسر.
#[no_mangle]
pub extern "C" fn alifRustC_formatFlags() -> i32 {
    F_LJUST | (F_SIGN << 4) | (F_BLANK << 8) | (F_ALT << 12) | (F_ZERO << 16)
}

/// أنواع الوسائط في العقد (انظر NOTES.md).
pub const ALIF_FMT_INT: i32 = 1;
pub const ALIF_FMT_LONG: i32 = 2;
pub const ALIF_FMT_LONGLONG: i32 = 3;
pub const ALIF_FMT_SIZE: i32 = 4;
pub const ALIF_FMT_PTRDIFF: i32 = 5;
pub const ALIF_FMT_INTMAX: i32 = 6;
pub const ALIF_FMT_WSTR: i32 = 9;

#[repr(C)]
pub struct AlifFormatSpec {
    pub conversion: i32,
    pub flags: i32,
    pub width: i64,
    pub precision: i64,
}

#[repr(C)]
pub struct AlifFormatValue {
    pub type_: i32,
    pub i: i64,
    pub u: u64,
    pub d: f64,
    pub p: *const c_void,
    pub o: *mut c_void,
}

extern "C" {
    fn alifRustC_objectStr(obj: *mut c_void) -> *mut c_void;
    fn alifRustC_objectRepr(obj: *mut c_void) -> *mut c_void;
}

/// أرقام صحيحة فقط في هذه الشريحة: d i u o x X.
#[inline]
fn isSigned(conv: i32) -> bool {
    conv == b'd' as i32 || conv == b'i' as i32
}

#[inline]
fn baseOf(conv: i32) -> u32 {
    match conv as u8 {
        b'o' => 8,
        b'x' | b'X' => 16,
        _ => 10,
    }
}

#[inline]
fn digitOf(v: u32, upper: bool) -> u32 {
    if v < 10 {
        b'0' as u32 + v
    } else if upper {
        b'A' as u32 + (v - 10)
    } else {
        b'a' as u32 + (v - 10)
    }
}

/// `alifRustUStr_formatOne`: يستقبل ما قرأه ++C، ويعيد 0 أو -1.
/// الكتابة كلها في مخزن رست ثم نداء جسر واحد، لا نداء لكل محرف.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_formatOne(
    writer: *mut c_void,
    spec: *const AlifFormatSpec,
    value: *const AlifFormatValue,
) -> i32 {
    let mut buf: [u32; 256] = [0; 256];
    let n = alifRustUStr_formatTo(buf.as_mut_ptr(), 256, spec, value);
    if n < 0 {
        return -1;
    }
    let maxChar = if (*spec).conversion == b'X' as i32 { 0x5A } else { 0x7A };
    writer_write_units(writer, &buf[..n as usize], maxChar)
}

/// نفس المحرّك، لكنه يكتب في مخزن يستدعيه ++C ويعيد الطول: عبور جسر واحد
/// لكل تحويل في المسار الحيّ بدل عبورين.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_formatTo(
    out: *mut u32,
    cap: i64,
    spec: *const AlifFormatSpec,
    value: *const AlifFormatValue,
) -> i64 {
    let spec = &*spec;
    let value = &*value;

    if spec.conversion == b'V' as i32 {
        /* وسيطان: كائن (قد يكون فارغًا) ونص C؛ ++C يفضّل الكائن إن وُجد */
        if !value.o.is_null() {
            return formatStr(out, cap, spec, core::ptr::null(), value.o as P);
        }
        return formatStr(out, cap, spec, value.p as *const u8, null_mut());
    }
    if spec.conversion == b'p' as i32 {
        /* ++C: sprintf("%p") ثم يضمن البادئة 0x، ويكتب بلا عرض ولا حشو */
        let v = value.p as usize;
        if v == 0 {
            /* glibc يطبع (nil) للعنوان الصفري، و++C يمرّر ما يطبعه */
            /* glibc يطبع (nil) ثم ++C يضيف 0x أمامها لأن الحرف الثاني ليس x */
            let nil: [u32; 7] = [
                b'0' as u32, b'x' as u32, b'(' as u32, b'n' as u32, b'i' as u32, b'l' as u32,
                b')' as u32,
            ];
            if cap < 7 {
                return -1;
            }
            core::ptr::copy_nonoverlapping(nil.as_ptr(), out, 7);
            return 7;
        }
        let mut hexBuf: [u32; 18] = [0; 18];
        let mut hn: usize = 0;
        if v == 0 {
            hexBuf[hn] = b'0' as u32;
            hn += 1;
        } else {
            let mut shift = (core::mem::size_of::<usize>() * 8) as i32 - 4;
            let mut started = false;
            while shift >= 0 {
                let nib = ((v >> shift) & 0xF) as u32;
                if nib != 0 || started {
                    started = true;
                    hexBuf[hn] = digitOf(nib, false);
                    hn += 1;
                }
                shift -= 4;
            }
        }
        let total = 2 + hn;
        if (total as i64) > cap {
            return -1;
        }
        *out = b'0' as u32;
        *out.add(1) = b'x' as u32;
        let mut k: usize = 0;
        while k < hn {
            *out.add(2 + k) = hexBuf[k];
            k += 1;
        }
        return total as i64;
    }
    if spec.conversion == b'S' as i32 {
        let strObj = alifRustC_objectStr(value.o);
        if strObj.is_null() {
            return -1;
        }
        return formatStr(out, cap, spec, core::ptr::null(), strObj as P);
    }
    if spec.conversion == b's' as i32 {
        if value.type_ == ALIF_FMT_WSTR {
            return formatWideStr(out, cap, spec, value.p as *const WChar);
        }
        return formatStr(out, cap, spec, value.p as *const u8, null_mut());
    }
    if spec.conversion == b'U' as i32 {
        return formatStr(out, cap, spec, core::ptr::null(), value.o as P);
    }
    if spec.conversion == b'c' as i32 {
        /* ++C يرفض العرض والدقة مع الحرف (ويُنهار مع العرض: عيب ١٥) */
        if spec.width >= 0 || spec.precision >= 0 {
            return -1;
        }
        let ch = value.i as u32;
        if ch > 0x10FFFF {
            return -1;
        }
        if cap < 1 {
            return -1;
        }
        *out = ch;
        return 1;
    }

    if !isSigned(spec.conversion)
        && spec.conversion != b'u' as i32
        && spec.conversion != b'o' as i32
        && spec.conversion != b'x' as i32
        && spec.conversion != b'X' as i32
    {
        return -1;
    }

    let signed = isSigned(spec.conversion);
    let negative = signed && value.i < 0;
    let mut magnitude: u64 = if signed {
        if negative {
            (value.i as i128).unsigned_abs() as u64
        } else {
            value.i as u64
        }
    } else {
        value.u
    };

    let base = baseOf(spec.conversion);
    let upper = spec.conversion == b'X' as i32;

    /* الأرقام بلا عرض ولا دقة، كما يفعل libc داخل ++C */
    let mut digits: [u32; 72] = [0; 72];
    let mut n: usize = 0;
    if magnitude == 0 {
        /* ++C يطبع الصفر دائمًا ولو كانت الدقة صفرًا (خلافًا للمعيار) */
        digits[n] = b'0' as u32;
        n += 1;
    } else {
        while magnitude > 0 {
            digits[n] = digitOf((magnitude % base as u64) as u32, upper);
            n += 1;
            magnitude /= base as u64;
        }
    }

    /* الدقة: أقل عدد أرقام، بأصفار بادئة */
    let mut zeros: usize = 0;
    if spec.precision > 0 && (spec.precision as usize) > n {
        zeros = spec.precision as usize - n;
    }

    /* ++C لا يطبّق العلم # في هذا المسار: %#x يعطي ff لا 0xff. نُكرّره حرفيًا. */
    let prefix: [u32; 2] = [0; 2];
    let prefixLen: usize = 0;
    let _ = F_ALT;

    let signLen: usize = if negative { 1 } else { 0 };
    let padWithZero = spec.flags & F_ZERO != 0 && spec.flags & F_LJUST == 0;
    /* ++C: مع F_ZERO تُلغى الدقة ويصير الحشو أصفارًا حتى العرض */
    let zeros = if padWithZero { 0 } else { zeros };
    let bodyLen = signLen + prefixLen + zeros + n;
    let mut pad: usize = 0;
    if spec.width > 0 && (spec.width as usize) > bodyLen {
        pad = spec.width as usize - bodyLen;
    }

    let mut outBuf: [u32; 256] = [0; 256];
    let mut outLen: usize = 0;

    if !padWithZero && spec.flags & F_LJUST == 0 {
        for _ in 0..pad {
            put(&mut outBuf, &mut outLen, b' ' as u32);
        }
    }
    if negative {
        put(&mut outBuf, &mut outLen, b'-' as u32);
    }
    for i in 0..prefixLen {
        put(&mut outBuf, &mut outLen, prefix[i]);
    }
    if padWithZero {
        for _ in 0..pad {
            put(&mut outBuf, &mut outLen, b'0' as u32);
        }
    }
    for _ in 0..zeros {
        put(&mut outBuf, &mut outLen, b'0' as u32);
    }
    let mut k = n;
    while k > 0 {
        k -= 1;
        put(&mut outBuf, &mut outLen, digits[k]);
    }
    if spec.flags & F_LJUST != 0 {
        for _ in 0..pad {
            put(&mut outBuf, &mut outLen, b' ' as u32);
        }
    }

    let _ = upper;
    if (outLen as i64) > cap {
        return -1;
    }
    core::ptr::copy_nonoverlapping(outBuf.as_ptr(), out, outLen);
    outLen as i64
}

#[inline]
fn put(buf: &mut [u32; 256], len: &mut usize, v: u32) {
    if *len < 256 {
        buf[*len] = v;
        *len += 1;
    }
}

/// عرض `wchar_t` في ++C: ٤ بايت على لينكس، ٢ على ويندوز (UTF-16).
/// `%ls` يقرأ المؤشر بوحدات هذا العرض، فالقراءة بـi32 على ويندوز تقرأ
/// ضعف النص وتخلط الوحدات.
#[cfg(windows)]
type WChar = u16;
#[cfg(not(windows))]
type WChar = u32;

/// `%ls`: نص عريض بنفس قواعد ++C: الدقة تحدّ عدد **الوحدات** (كما يفعل
/// `wcslen` ثم العدّ)، والعرض يحشو بعدد **نقاط الكود** بعد التحويل، لأن ++C
/// يحوّل أولًا إلى نص ألف ثم يحشو.
unsafe fn formatWideStr(
    out: *mut u32,
    cap: i64,
    spec: &AlifFormatSpec,
    w: *const WChar,
) -> i64 {
    if w.is_null() {
        return -1;
    }

    // وحدات الإدخال حتى النهاية أو حدّ الدقة، مع دمج الأزواج البديلة:
    // على لينكس كل وحدة نقطة كود، وعلى ويندوز الوحدة نصف نقطة.
    let mut points: std::vec::Vec<u32> = std::vec::Vec::new();
    let mut i: usize = 0;
    loop {
        let unit = *w.add(i) as u32;
        if unit == 0 {
            break;
        }
        if spec.precision >= 0 && i >= spec.precision as usize {
            break;
        }
        i += 1;
        if core::mem::size_of::<WChar>() == 2 && (0xD800..0xDC00).contains(&unit) {
            let next = *w.add(i) as u32;
            if (0xDC00..0xE000).contains(&next) {
                if spec.precision >= 0 && i >= spec.precision as usize {
                    break; /* الزوج مقطوع بالدقة: يُسقط كما يُسقط بايت مقطوع في %s */
                }
                i += 1;
                points.push(0x10000 + ((unit - 0xD800) << 10) + (next - 0xDC00));
                continue;
            }
        }
        points.push(unit);
    }

    let len = points.len();
    let mut pad: usize = 0;
    if spec.width > 0 && (spec.width as usize) > len {
        pad = spec.width as usize - len;
    }
    if ((len + pad) as i64) > cap {
        return -1;
    }
    let mut k: usize = 0;
    if spec.flags & F_LJUST == 0 {
        while k < pad {
            *out.add(k) = b' ' as u32;
            k += 1;
        }
    }
    for p in points.iter() {
        *out.add(k) = *p;
        k += 1;
    }
    if spec.flags & F_LJUST != 0 {
        while k < pad + len {
            *out.add(k) = b' ' as u32;
            k += 1;
        }
    }
    (len + pad) as i64
}

/// `%s` (نص C ب UTF-8) و`%U` (كائن نص): الدقة تحدّ عدد المحارف، والعرض حشو
/// مسافات، والضبط يسارًا مع `-`. نفس ترتيب `uStr_fromFormatWriteStr` في ++C.
unsafe fn formatStr(
    out: *mut u32,
    cap: i64,
    spec: &AlifFormatSpec,
    cStr: *const u8,
    obj: P,
) -> i64 {
    /* الحالة الشائعة (%U بلا عرض ولا دقة): ننسخ وحدات الكائن كما هي */
    if !obj.is_null() && spec.width < 0 && spec.precision < 0 && spec.flags & F_LJUST == 0 {
        let len = alifRustC_ustrLen(obj);
        if len > cap {
            return -1;
        }
        let (data, kind) = shape(obj);
        let mut i: i64 = 0;
        while i < len {
            *out.offset(i as isize) = readUnit(data, kind, i);
            i += 1;
        }
        return len;
    }

    let mut units: std::vec::Vec<u32> = std::vec::Vec::new();

    if !obj.is_null() {
        let len = alifRustC_ustrLen(obj);
        let (data, kind) = shape(obj);
        let mut i: i64 = 0;
        while i < len {
            units.push(readUnit(data, kind, i));
            i += 1;
        }
    } else {
        if cStr.is_null() {
            return -1;
        }
        let mut n: usize = 0;
        while *cStr.add(n) != 0 {
            n += 1;
        }
        /* ++C يحدّ الدقة على النص ب UTF-8 بعدد البايتات لا المحارف.
           ودقة سالبة عبر `*` تصل -2 لا -1، و++C لا يعدّها «بلا دقة»:
           شرطه `precision == -1` وحده، وما عداه يبدأ العدّ من صفر فيخرج نصًا
           فارغًا. نُكرّره حرفيًّا وإلا اختلف `%.*s` بين المحرّكين. */
        if spec.precision != -1 {
            let p = if spec.precision < 0 { 0usize } else { spec.precision as usize };
            if p < n {
                n = p;
            }
        }
        let bytes = core::slice::from_raw_parts(cStr, n);
        let mut i: usize = 0;
        while i < bytes.len() {
            let b0 = bytes[i] as u32;
            if b0 < 0x80 {
                units.push(b0);
                i += 1;
            } else if b0 >= 0xC2 && b0 <= 0xDF {
                if i + 1 >= bytes.len() {
                    break; /* ذيل مقطوع بسبب الدقة: ++C يُسقطه ويكمل */
                }
                units.push(((b0 & 0x1F) << 6) | (bytes[i + 1] as u32 & 0x3F));
                i += 2;
            } else if b0 >= 0xE0 && b0 <= 0xEF {
                if i + 2 >= bytes.len() {
                    break;
                }
                units.push(
                    ((b0 & 0x0F) << 12)
                        | ((bytes[i + 1] as u32 & 0x3F) << 6)
                        | (bytes[i + 2] as u32 & 0x3F),
                );
                i += 3;
            } else if b0 >= 0xF0 && b0 <= 0xF4 {
                if i + 3 >= bytes.len() {
                    break;
                }
                units.push(
                    ((b0 & 0x07) << 18)
                        | ((bytes[i + 1] as u32 & 0x3F) << 12)
                        | ((bytes[i + 2] as u32 & 0x3F) << 6)
                        | (bytes[i + 3] as u32 & 0x3F),
                );
                i += 4;
            } else {
                return -1;
            }
        }
    }

    if !obj.is_null() && spec.precision >= 0 && (spec.precision as usize) < units.len() {
        /* الكائن النصي: الدقة بعدد المحارف */
        units.truncate(spec.precision as usize);
    }

    let mut maxChar: u32 = 0;
    for u in units.iter() {
        if *u > maxChar {
            maxChar = *u;
        }
    }

    let mut pad: usize = 0;
    if spec.width > 0 && (spec.width as usize) > units.len() {
        pad = spec.width as usize - units.len();
    }

    let mut outBuf: [u32; 256] = [0; 256];
    let mut outLen: usize = 0;
    if spec.flags & F_LJUST == 0 {
        for _ in 0..pad {
            put(&mut outBuf, &mut outLen, b' ' as u32);
        }
    }
    for u in units.iter() {
        put(&mut outBuf, &mut outLen, *u);
    }
    if spec.flags & F_LJUST != 0 {
        for _ in 0..pad {
            put(&mut outBuf, &mut outLen, b' ' as u32);
        }
    }

    let _ = maxChar;
    if (outLen as i64) > cap {
        return -1;
    }
    core::ptr::copy_nonoverlapping(outBuf.as_ptr(), out, outLen);
    outLen as i64
}

/// `alifUStr_joinArray`: ضمّ مصفوفة نصوص بفاصل واحد.
///
/// المسار الساخن هنا هو نسخ وحدات متجاورة: إن كانت كل العناصر والفاصل من النوع
/// نفسه (كلها بايت واحد مثلًا) تُنسخ الذاكرة دفعةً لكل عنصر بلا عبور الجسر لكل
/// محرف، وإلا يُنسخ محرفًا محرفًا عبر `_alifUStr_fastCopyCharacters`.
///
/// السلوك المنقول حرفيًا من ++C: الطول صفر يرد النص الفارغ، وعنصر واحد نصّي
/// بالضبط يرد نفسه بمرجع جديد بلا نسخ، والفاصل الغائب (nullptr) يعني مسافة.
/// الرسالتان اللتان كانتا معلَّقتين في ++C (فاصل غير نصي، عنصر غير نصي) أُعيدتا
/// هنا: كانتا ترد nullptr بلا استثناء، وهو نفس صنف بقية عيوب الشجرة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_joinArray(sep_: P, items: *const P, seqLen: i64) -> P {
    ensure_layout();

    if seqLen == 0 {
        return alifRustC_ustrResultUnchanged(alifRustC_ustrEmpty());
    }

    // الفاصل الذي نملكه (ونحرّره في النهاية)، والفاصل المقترض من المستدعي.
    let mut sep: P = null_mut();
    let mut sep_len: i64 = 0;
    let mut max_char: u32 = 0;

    if seqLen == 1 {
        let item = *items;
        if alifRustC_ustrCheckExact(item) != 0 {
            return alifRustC_ustrResultUnchanged(item);
        }
        sep_len = 0;
        max_char = 0;
    } else if sep_.is_null() {
        sep = alifRustC_ustrFromOrdinal(0x20);
        if sep.is_null() {
            return null_mut();
        }
        sep_len = 1;
        max_char = 0x20;
    } else {
        if alifRustC_ustrCheck(sep_) == 0 {
            alifRustC_joinSepTypeError(sep_);
            return null_mut();
        }
        sep = sep_;
        sep_len = alifRustC_ustrLen(sep_);
        max_char = alifRustC_ustrMaxChar(sep_);
        alifRustC_incref(sep_);
    }

    // آخر ما كُتب: الفاصل أولًا، ثم العنصر السابق، لمعرفة إن كان النوع واحدًا.
    let mut last: P = if seqLen > 1 { sep } else { null_mut() };
    let mut total: i64 = 0;
    let mut use_memcpy = true;

    for i in 0..seqLen {
        let item = *items.offset(i as isize);
        if alifRustC_ustrCheck(item) == 0 {
            alifRustC_joinItemTypeError(i, item);
            alifRustC_xdecref(sep);
            return null_mut();
        }
        let mut add = alifRustC_ustrLen(item) as u64;
        max_char = core::cmp::max(max_char, alifRustC_ustrMaxChar(item));
        if i != 0 {
            add += sep_len as u64;
        }
        if add > (alifRustC_sizeTMax() as u64 - total as u64) {
            set_err(
                alifRustC_excOverflowError(),
                c"نتائج ضم() طويلة جداً ولا يمكن تخزينها في نوع نصوص ألف",
            );
            alifRustC_xdecref(sep);
            return null_mut();
        }
        total += add as i64;
        if use_memcpy && !last.is_null() {
            if alifRustC_ustrKind(last) != alifRustC_ustrKind(item) {
                use_memcpy = false;
            }
        }
        last = item;
    }

    let res = alifRustC_ustrNew(total, max_char);
    if res.is_null() {
        alifRustC_xdecref(sep);
        return null_mut();
    }

    if use_memcpy {
        let kind = alifRustC_ustrKind(res) as isize;
        let mut dst = alifRustC_ustrDataMut(res) as *mut u8;
        let sep_data = if sep_len != 0 {
            alifRustC_ustrData(sep) as *const u8
        } else {
            core::ptr::null()
        };
        for i in 0..seqLen {
            let item = *items.offset(i as isize);
            if i != 0 && sep_len != 0 {
                let n = (kind * sep_len as isize) as usize;
                core::ptr::copy_nonoverlapping(sep_data, dst, n);
                dst = dst.add(n);
            }
            let item_len = alifRustC_ustrLen(item);
            if item_len != 0 {
                let n = (kind * item_len as isize) as usize;
                core::ptr::copy_nonoverlapping(alifRustC_ustrData(item) as *const u8, dst, n);
                dst = dst.add(n);
            }
        }
    } else {
        let mut off: i64 = 0;
        for i in 0..seqLen {
            let item = *items.offset(i as isize);
            if i != 0 && sep_len != 0 {
                alifRustC_ustrFastCopy(res, off, sep, 0, sep_len);
                off += sep_len;
            }
            let item_len = alifRustC_ustrLen(item);
            if item_len != 0 {
                alifRustC_ustrFastCopy(res, off, item, 0, item_len);
                off += item_len;
            }
        }
    }

    alifRustC_xdecref(sep);
    res
}

/// `alifUStr_join`: نفس الضمّ، لكن المتسلسلة تُقرأ بـalifSequence_fast في الجسر
/// (ومعه القسم الحرج للقائمة)، والمنطق هنا كما هو.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_join(separator: P, seq: P) -> P {
    ensure_layout();

    let mut len: i64 = 0;
    let mut items: *const P = core::ptr::null();
    let token = alifRustC_joinBegin(seq, &mut len, &mut items);
    if token.is_null() {
        return null_mut();
    }
    let res = alifRustUStr_joinArray(separator, items, len);
    alifRustC_joinEnd(token);
    res
}

/// `alifUStr_compareWithASCIIString`: مقارنة نصّ بمقطع آسكي (بايتات + نهاية صفرية).
///
/// المسار السريع للنص ذي البايت الواحد هو memcmp ثم مقارنة الطولين؛ وغيره يقرأ
/// وحدة وحدة ويقارنها بالبايت. المقارنة هنا تُستدعى في البحث عن الكلمات
/// المفتاحية والصفات، فالمسار الأول هو الذي يقع فعلًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_compareWithASCIIString(uni: P, s: *const c_char) -> i32 {
    ensure_layout();

    let bytes = core::ffi::CStr::from_ptr(s).to_bytes();
    let len2 = bytes.len() as i64;
    let len1 = directLen(uni);
    let (data, kind) = shape(uni);

    if kind == 1 {
        let len = core::cmp::min(len1, len2) as usize;
        let a = core::slice::from_raw_parts(data, len);
        let b = &bytes[..len];
        return match a.cmp(b) {
            core::cmp::Ordering::Less => -1,
            core::cmp::Ordering::Greater => 1,
            core::cmp::Ordering::Equal => {
                if len1 > len2 {
                    1
                } else if len1 < len2 {
                    -1
                } else {
                    0
                }
            }
        };
    }

    // أنواع أعرض: تُقرأ وحدة وحدة حتى نهاية النص أو نهاية المقطع.
    let mut i: i64 = 0;
    while i < len1 && i < len2 {
        let chr = readUnit(data, kind, i);
        let byte = bytes[i as usize] as u32;
        if chr == 0 || byte == 0 {
            break;
        }
        if chr != byte {
            return if chr < byte { -1 } else { 1 };
        }
        i += 1;
    }
    let chr = if i < len1 { readUnit(data, kind, i) } else { 0 };
    if len1 != i || chr != 0 {
        return 1;
    }
    if i < len2 {
        return -1;
    }
    0
}

/// `_alifUStr_equalToASCIIString`: تساوٍ تامّ مع مقطع آسكي، للنص الآسكي وحده.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_equalToASCIIString(uni: P, s: *const c_char) -> i32 {
    ensure_layout();

    if alifRustC_ustrIsAscii(uni) == 0 {
        return 0;
    }
    let bytes = core::ffi::CStr::from_ptr(s).to_bytes();
    let len = directLen(uni);
    if bytes.len() as i64 != len {
        return 0;
    }
    let data = alifRustC_ustrData(uni) as *const u8;
    let mine = core::slice::from_raw_parts(data, len as usize);
    if mine == bytes {
        1
    } else {
        0
    }
}

/// `_alifUStr_fastFill`: حشو مدى داخل نص قائم، بلا تحقق.
///
/// الكتابة هنا لا تعبر الجسر: النوع والبيانات يُقرآن بنداء واحد، ثم تُكتب
/// الوحدات مباشرة - memset للبايت الواحد، وحلقة للأنواع الأعرض.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_fastFill(o: P, start: i64, len: i64, ch: u32) {
    ensure_layout();

    if len <= 0 {
        return;
    }
    let mut kind: i32 = 0;
    let data = alifRustC_ustrDataKind(o, &mut kind) as *mut u8;
    match kind {
        1 => core::ptr::write_bytes(data.offset(start as isize), ch as u8, len as usize),
        2 => {
            let to = (data as *mut u16).offset(start as isize);
            let value = ch as u16;
            for i in 0..len {
                *to.offset(i as isize) = value;
            }
        }
        _ => {
            let to = (data as *mut u32).offset(start as isize);
            for i in 0..len {
                *to.offset(i as isize) = ch;
            }
        }
    }
}

/// `alifUStr_fill`: التحقق ثم الحشو. السلوك منقول كما هو: البداية السالبة
/// خطأ_فهرس، والحرف الأكبر من أقصى حرف في النص خطأ_قيمة، والطول يُقصّ عند
/// نهاية النص، والصفر أو السالب يعني لا شيء (ويرد صفرًا).
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_fill(o: P, start: i64, mut len: i64, ch: u32) -> i64 {
    ensure_layout();

    if alifRustC_ustrCheck(o) == 0 {
        return -1;
    }
    if alifRustC_ustrModifiable(o) == 0 {
        set_err(
            alifRustC_systemError(),
            c"لا يمكن التعديل على النص المستخدم في الوقت الحالي",
        );
        return -1;
    }
    if start < 0 {
        set_err(alifRustC_excIndexError(), c"مؤشر النص خارج النطاق");
        return -1;
    }
    if ch > alifRustC_ustrMaxChar(o) {
        set_err(
            alifRustC_excValueError(),
            c"الحروف المحشورة اكبر من الحد الأقصى لعدد حروف النص",
        );
        return -1;
    }

    let max_len = alifRustC_ustrLen(o) - start;
    if len > max_len {
        len = max_len;
    }
    if len <= 0 {
        return 0;
    }
    alifRustUStr_fastFill(o, start, len, ch);
    len
}

/// التقسيم: `str.partition` و`str.rpartition` معًا.
///
/// ++C يمرّر إلى نسخة مبنية من قالب لكل نوع (ascii/ucs1/ucs2/ucs4) ثم ينسخ
/// الفاصل إلى نوع النص عند اختلافهما. هنا تُقرأ الوحدات من الطرفين وتُقارن
/// قيمًا، فلا نسخ ولا وسيط: دالة واحدة تعمل على الأنواع الثلاثة.
///
/// السلوك منقول: فاصل فارغ خطأ_قيمة؛ ولا مطابقة تعني (النص، فارغ، فارغ)
/// للأمام و(فارغ، فارغ، النص) للعكس، مع نفس الكائن لا نسخة منه.
unsafe fn partition_impl(s: P, sep: P, reverse: bool) -> P {
    ensure_layout();

    if alifRustC_ustrEnsure(s) < 0 || alifRustC_ustrEnsure(sep) < 0 {
        return null_mut();
    }
    let len1 = directLen(s);
    let len2 = directLen(sep);
    if len2 == 0 {
        set_err(alifRustC_excValueError(), c"لا يوجد فاصل");
        return null_mut();
    }

    let (data1, kind1) = shape(s);
    let (data2, kind2) = shape(sep);

    let mut found: i64 = -1;
    if len2 <= len1 {
        let mut i: i64 = if reverse { len1 - len2 } else { 0 };
        loop {
            let mut j: i64 = 0;
            while j < len2 && readUnit(data1, kind1, i + j) == readUnit(data2, kind2, j) {
                j += 1;
            }
            if j == len2 {
                found = i;
                break;
            }
            if reverse {
                if i == 0 {
                    break;
                }
                i -= 1;
            } else {
                i += 1;
                if i + len2 > len1 {
                    break;
                }
            }
        }
    }

    let empty = {
        let e = alifRustC_ustrEmpty();
        alifRustC_incref(e);
        e
    };

    if found < 0 {
        if reverse {
            alifRustC_incref(s);
            return alifRustC_tuple3Steal(empty, empty, s);
        }
        alifRustC_incref(s);
        return alifRustC_tuple3Steal(s, empty, empty);
    }

    let head = alifRustUStr_subString(s, 0, found);
    if head.is_null() {
        alifRustC_xdecref(empty);
        return null_mut();
    }
    alifRustC_incref(sep);
    let tail = alifRustUStr_subString(s, found + len2, len1);
    if tail.is_null() {
        alifRustC_xdecref(head);
        alifRustC_xdecref(sep);
        alifRustC_xdecref(empty);
        return null_mut();
    }
    // الفارغ المحجوز لا يُستعمل في هذا المسار.
    alifRustC_xdecref(empty);
    alifRustC_tuple3Steal(head, sep, tail)
}

/// `alifUStr_partition`: أول مطابقة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_partition(s: P, sep: P) -> P {
    partition_impl(s, sep, false)
}

/// `alifUStr_rpartition`: آخر مطابقة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_rpartition(s: P, sep: P) -> P {
    partition_impl(s, sep, true)
}

/// كتابة `len` وحدة من مصدر بنوع `sk` إلى مخزن بنوع `dk` بدءًا من `dOff`.
#[inline]
unsafe fn copy_units(dst: *mut u8, dk: i32, mut dOff: i64, src: *const u8, sk: i32,
    mut sOff: i64, len: i64) {
    if dk == sk {
        let w = dk as usize;
        core::ptr::copy_nonoverlapping(src.offset((sOff * w as i64) as isize), dst.offset((dOff * w as i64) as isize), (len as usize) * w);
        return;
    }
    for _ in 0..len {
        let v = readUnit(src, sk, sOff);
        match dk {
            1 => *dst.offset(dOff as isize) = v as u8,
            2 => *(dst as *mut u16).offset(dOff as isize) = v as u16,
            _ => *(dst as *mut u32).offset(dOff as isize) = v,
        }
        sOff += 1;
        dOff += 1;
    }
}

/// `alifUStr_replace`: استبدال كل مطابقة (أو أول `maxCount` مطابقة).
///
/// ++C يكتب لكل تركيبة أنواع مسارًا خاصًا: نوع واحد فيُنسخ بالذاكرة، ونوع
/// الفاصل أوسع فيُوسَّع النص أولًا، وأطوال متساوية فمسار سريع آخر. هنا مسار
/// واحد يقرأ الوحدات ويكتبها بالتحويل عند الحاجة؛ النتيجة نفسها والفرق في
/// الشكل لا في السلوك.
///
/// الحالات الخاصة كما في ++C: لا مطابقة أو العدد صفر أو الفاصل هو البديل نفسه
/// أو الفاصل أوسع من أي حرف في النص - كلها ترد النص نفسه بمرجع جديد.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_replace(s: P, old: P, new: P, maxCount: i64) -> P {
    ensure_layout();

    if alifRustC_ustrEnsure(s) < 0 || alifRustC_ustrEnsure(old) < 0 || alifRustC_ustrEnsure(new) < 0 {
        return null_mut();
    }

    let slen = directLen(s);
    let len1 = directLen(old);
    let len2 = directLen(new);
    let mut limit = maxCount;

    if slen < len1 || limit == 0 || old == new {
        return alifRustC_ustrResultUnchanged(s);
    }
    if limit < 0 {
        limit = i64::MAX;
    }
    let maxchar = alifRustC_ustrMaxChar(s);
    if maxchar < alifRustC_ustrMaxChar(old) {
        return alifRustC_ustrResultUnchanged(s);
    }
    let maxchar_new = alifRustC_ustrMaxChar(new);
    let result_maxchar = core::cmp::max(maxchar, maxchar_new);

    let (ds, ks) = shape(s);
    let (d1, k1) = shape(old);
    let (d2, k2) = shape(new);

    // عدّ المطابقات (غير متداخلة) حتى الحد.
    let mut count: i64 = 0;
    {
        let mut i: i64 = 0;
        loop {
            if count >= limit {
                break;
            }
            let mut pos: i64 = -1;
            if len1 == 0 {
                if i <= slen {
                    pos = i;
                }
            } else {
                let mut k = i;
                while k + len1 <= slen {
                    let mut j: i64 = 0;
                    while j < len1 && readUnit(ds, ks, k + j) == readUnit(d1, k1, j) {
                        j += 1;
                    }
                    if j == len1 {
                        pos = k;
                        break;
                    }
                    k += 1;
                }
            }
            if pos < 0 {
                break;
            }
            count += 1;
            i = pos + len1;
            if len1 == 0 {
                i = pos + 1;
            }
            if len1 == 0 && i > slen {
                break;
            }
        }
    }
    if count == 0 {
        return alifRustC_ustrResultUnchanged(s);
    }

    if len2 > len1 {
        let grow = len2 - len1;
        let room = alifRustC_sizeTMax() - slen;
        if grow > room / count {
            set_err(alifRustC_excOverflowError(), c"إستبدال نص طويل جداً");
            return null_mut();
        }
    }
    let new_size = slen + count * (len2 - len1);
    if new_size == 0 {
        return alifRustC_ustrResultUnchanged(alifRustC_ustrEmpty());
    }

    let res = alifRustC_ustrNew(new_size, result_maxchar);
    if res.is_null() {
        return null_mut();
    }
    let (dres, kres) = shape(res);

    let mut out: i64 = 0;
    // `src` حيث يبدأ النسخ، و`searchFrom` حيث يبدأ البحث عن المطابقة التالية.
    // يفترقان حين يكون الفاصل فارغًا: الإدراج لا يستهلك محرفًا، فيبقى `src`
    // عند موضع الإدراج حتى يُنسخ المحرف في الدورة التالية.
    let mut src: i64 = 0;
    let mut searchFrom: i64 = 0;
    let mut done: i64 = 0;
    loop {
        if done >= count {
            break;
        }
        let mut pos: i64 = -1;
        if len1 == 0 {
            if searchFrom <= slen {
                pos = searchFrom;
            }
        } else {
            let mut k = searchFrom;
            while k + len1 <= slen {
                let mut j: i64 = 0;
                while j < len1 && readUnit(ds, ks, k + j) == readUnit(d1, k1, j) {
                    j += 1;
                }
                if j == len1 {
                    pos = k;
                    break;
                }
                k += 1;
            }
        }
        if pos < 0 {
            break;
        }
        if pos > src {
            copy_units(dres as *mut u8, kres, out, ds, ks, src, pos - src);
            out += pos - src;
        }
        if len2 > 0 {
            copy_units(dres as *mut u8, kres, out, d2, k2, 0, len2);
            out += len2;
        }
        if len1 == 0 {
            searchFrom = pos + 1;
            src = pos;
        } else {
            src = pos + len1;
            searchFrom = src;
        }
        done += 1;
        if len1 == 0 && searchFrom > slen {
            break;
        }
    }
    if src < slen {
        copy_units(dres as *mut u8, kres, out, ds, ks, src, slen - src);
    }
    res
}

/// `do_strip`: تجريد الفراغ من الطرفين (أو طرف واحد).
///
/// ++C يقرأ جدول مسافات آسكي للنص الآسكي و`alifUStr_isSpace` لغيره؛ كلاهما
/// يبقى في ++C ويُسأل عبر الجسر، فلا تُنسخ قائمة الفراغات إلى رست وتنحرف.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_doStrip(s: P, stripType: i32) -> P {
    ensure_layout();

    let len = directLen(s);
    let (data, kind) = shape(s);
    let isAscii = alifRustC_ustrIsAscii(s) != 0;
    let is_space = |ch: u32| -> bool {
        if isAscii {
            alifRustC_asciiIsSpace(ch) != 0
        } else {
            alifRustC_ustrIsSpace(ch) != 0
        }
    };

    let mut i: i64 = 0;
    if stripType != 1 {
        while i < len {
            if !is_space(readUnit(data, kind, i)) {
                break;
            }
            i += 1;
        }
    }

    let mut j: i64 = len;
    if stripType != 0 {
        j -= 1;
        while j >= i {
            if !is_space(readUnit(data, kind, j)) {
                break;
            }
            j -= 1;
        }
        j += 1;
    }

    alifRustUStr_subString(s, i, j)
}

/// `_alifUStr_xStrip`: تجريد مجموعة محارف معطاة.
///
/// ++C يبني قناع bloom لتخطي سريع ثم يؤكد بالبحث في الفاصل. القناع تحسين لا
/// سلوك: هنا يُسأل الفاصل مباشرة لكل محرف طرفي، والنتيجة واحدة. إن صار هذا
/// مسارًا ساخنًا يُعاد القناع، لكن لا يُنقل قبل أن يُقاس.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_xStrip(s: P, stripType: i32, sep: P) -> P {
    ensure_layout();

    let len = directLen(s);
    let seplen = directLen(sep);
    let (data, kind) = shape(s);
    let (sepData, sepKind) = shape(sep);

    let in_sep = |ch: u32| -> bool {
        let mut k: i64 = 0;
        while k < seplen {
            if readUnit(sepData, sepKind, k) == ch {
                return true;
            }
            k += 1;
        }
        false
    };

    let mut i: i64 = 0;
    if stripType != 1 {
        while i < len {
            if !in_sep(readUnit(data, kind, i)) {
                break;
            }
            i += 1;
        }
    }

    let mut j: i64 = len;
    if stripType != 0 {
        j -= 1;
        while j >= i {
            if !in_sep(readUnit(data, kind, j)) {
                break;
            }
            j -= 1;
        }
        j += 1;
    }

    alifRustUStr_subString(s, i, j)
}

/// تقسيم النص إلى قائمة: بالفاصل أو بالفراغ، من اليسار أو من اليمين.
///
/// القالب ++C (Split.h) له أربع نسخ: split/rsplit بالفاصل وsplit/rsplit
/// بالفراغ، ومسار سريع حين يكون الفاصل محرفًا واحدًا. هنا مسار واحد: البحث عن
/// الفاصل مقارنة وحدات، والفراغ عبر `alifUStr_isSpace` نفسه الذي تسأله ++C،
/// والاتجاه علم. المسار السريع للمحرف الواحد لم يُنقل لأنه تحسين لا سلوك.
unsafe fn split_impl(s: P, sep: P, maxCount: i64, reverse: bool) -> P {
    ensure_layout();

    if alifRustC_ustrEnsure(s) < 0 {
        return null_mut();
    }
    let len1 = directLen(s);
    let (d1, k1) = shape(s);
    let exact = alifRustC_ustrCheckExact(s) != 0;
    let mut parts: Vec<P> = Vec::new();

    // ---- بالفراغ ----
    if sep.is_null() {
        let mut limit = maxCount;
        if limit < 0 {
            limit = (len1 - 1) / 2 + 1;
        }
        if limit < 0 {
            limit = 0;
        }
        let is_space = |i: i64| alifRustC_ustrIsSpace(readUnit(d1, k1, i)) != 0;
        let mut count: i64 = 0;

        if !reverse {
            let mut i: i64 = 0;
            while count < limit {
                while i < len1 && is_space(i) {
                    i += 1;
                }
                if i == len1 {
                    break;
                }
                let j0 = i;
                i += 1;
                while i < len1 && !is_space(i) {
                    i += 1;
                }
                if j0 == 0 && i == len1 && exact {
                    alifRustC_incref(s);
                    parts.push(s);
                    count += 1;
                    break;
                }
                let piece = alifRustUStr_subString(s, j0, i);
                if piece.is_null() {
                    return free_parts(parts);
                }
                parts.push(piece);
                count += 1;
            }
            if i < len1 {
                while i < len1 && is_space(i) {
                    i += 1;
                }
                if i != len1 {
                    let piece = alifRustUStr_subString(s, i, len1);
                    if piece.is_null() {
                        return free_parts(parts);
                    }
                    parts.push(piece);
                }
            }
        } else {
            let mut i: i64 = len1 - 1;
            while count < limit {
                while i >= 0 && is_space(i) {
                    i -= 1;
                }
                if i < 0 {
                    break;
                }
                let j = i;
                i -= 1;
                while i >= 0 && !is_space(i) {
                    i -= 1;
                }
                if j == len1 - 1 && i < 0 && exact {
                    alifRustC_incref(s);
                    parts.push(s);
                    count += 1;
                    break;
                }
                let piece = alifRustUStr_subString(s, i + 1, j + 1);
                if piece.is_null() {
                    return free_parts(parts);
                }
                parts.push(piece);
                count += 1;
            }
            if i >= 0 {
                while i >= 0 && is_space(i) {
                    i -= 1;
                }
                if i >= 0 {
                    let piece = alifRustUStr_subString(s, 0, i + 1);
                    if piece.is_null() {
                        return free_parts(parts);
                    }
                    parts.push(piece);
                }
            }
            parts.reverse();
        }
        return list_from(parts);
    }

    // ---- بالفاصل ----
    if alifRustC_ustrEnsure(sep) < 0 {
        return null_mut();
    }
    let len2 = directLen(sep);
    let (d2, k2) = shape(sep);

    let mut limit = maxCount;
    if limit < 0 {
        limit = if len2 == 0 { 0 } else { (len1 / len2) + 1 };
        if limit < 0 {
            limit = len1;
        }
    }
    if k1 < k2 || len1 < len2 {
        alifRustC_incref(s);
        parts.push(s);
        return list_from(parts);
    }
    if len2 == 0 {
        set_err(alifRustC_excValueError(), c"لا يوجد فاصل");
        return null_mut();
    }

    let matches_at = |start: i64| -> bool {
        let mut j: i64 = 0;
        while j < len2 {
            if readUnit(d1, k1, start + j) != readUnit(d2, k2, j) {
                return false;
            }
            j += 1;
        }
        true
    };

    let mut count: i64 = 0;
    if !reverse {
        let mut i: i64 = 0;
        let mut j: i64 = 0;
        while count < limit {
            let mut pos: i64 = -1;
            let mut k = i;
            while k + len2 <= len1 {
                if matches_at(k) {
                    pos = k;
                    break;
                }
                k += 1;
            }
            if pos < 0 {
                break;
            }
            j = pos;
            let piece = alifRustUStr_subString(s, i, j);
            if piece.is_null() {
                return free_parts(parts);
            }
            parts.push(piece);
            count += 1;
            i = j + len2;
        }
        if count == 0 && exact {
            alifRustC_incref(s);
            parts.push(s);
        } else {
            let piece = alifRustUStr_subString(s, i, len1);
            if piece.is_null() {
                return free_parts(parts);
            }
            parts.push(piece);
        }
    } else {
        let mut j: i64 = len1;
        while count < limit {
            let mut pos: i64 = -1;
            let mut k = j - len2;
            while k >= 0 {
                if matches_at(k) {
                    pos = k;
                    break;
                }
                k -= 1;
            }
            if pos < 0 {
                break;
            }
            let piece = alifRustUStr_subString(s, pos + len2, j);
            if piece.is_null() {
                return free_parts(parts);
            }
            parts.push(piece);
            count += 1;
            j = pos;
        }
        if count == 0 && exact {
            alifRustC_incref(s);
            parts.push(s);
        } else {
            let piece = alifRustUStr_subString(s, 0, j);
            if piece.is_null() {
                return free_parts(parts);
            }
            parts.push(piece);
        }
        parts.reverse();
    }
    list_from(parts)
}

/// تحرير ما جُمع عند الفشل: لا قائمة بعد، فالمراجع تُحرَّر واحدة واحدة.
unsafe fn free_parts(parts: Vec<P>) -> P {
    for p in parts {
        alifRustC_xdecref(p);
    }
    null_mut()
}

unsafe fn list_from(parts: Vec<P>) -> P {
    let list = alifRustC_listFromSteal(parts.as_ptr(), parts.len() as i64);
    if list.is_null() {
        return free_parts(parts);
    }
    core::mem::forget(parts);
    list
}

/// `split`: تقسيم من اليسار.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_split(s: P, sep: P, maxCount: i64) -> P {
    split_impl(s, sep, maxCount, false)
}

/// `rsplit`: تقسيم من اليمين.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_rsplit(s: P, sep: P, maxCount: i64) -> P {
    split_impl(s, sep, maxCount, true)
}

/// `isascii`: هل كل وحدات النص آسكي.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_isAscii(s: P) -> P {
    ensure_layout();
    alifRustC_boolFromLong(alifRustC_ustrIsAscii(s))
}

/// `isalnum`: كل المحارف حروف أو أرقام، والنص الفارغ ليس كذلك.
///
/// ++C يختصر النص ذا المحرف الواحد؛ الاختصار تحسين لا سلوك، والحلقة هنا
/// تغطي الحالتين بنفس النتيجة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_isAlnum(s: P) -> P {
    ensure_layout();

    let len = directLen(s);
    if len == 0 {
        return alifRustC_boolFromLong(0);
    }
    let (data, kind) = shape(s);
    let mut i: i64 = 0;
    while i < len {
        if alifRustC_ustrIsAlnum(readUnit(data, kind, i)) == 0 {
            return alifRustC_boolFromLong(0);
        }
        i += 1;
    }
    alifRustC_boolFromLong(1)
}

/// `removeprefix` و`removesuffix` معًا: مقارنة الطرف ثم قصّه.
unsafe fn remove_affix(s: P, affix: P, suffix: bool) -> P {
    ensure_layout();

    if alifRustC_ustrEnsure(s) < 0 || alifRustC_ustrEnsure(affix) < 0 {
        return null_mut();
    }
    let len1 = directLen(s);
    let len2 = directLen(affix);
    if len2 > len1 {
        return alifRustC_ustrResultUnchanged(s);
    }
    let (d1, k1) = shape(s);
    let (d2, k2) = shape(affix);
    let offset = if suffix { len1 - len2 } else { 0 };
    let mut j: i64 = 0;
    while j < len2 {
        if readUnit(d1, k1, offset + j) != readUnit(d2, k2, j) {
            return alifRustC_ustrResultUnchanged(s);
        }
        j += 1;
    }
    if suffix {
        alifRustUStr_subString(s, 0, len1 - len2)
    } else {
        alifRustUStr_subString(s, len2, len1)
    }
}

/// `removeprefix`: يحذف البادئة إن طابقت.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_removePrefix(s: P, prefix: P) -> P {
    remove_affix(s, prefix, false)
}

/// `removesuffix`: يحذف اللاحقة إن طابقت.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_removeSuffix(s: P, suffix: P) -> P {
    remove_affix(s, suffix, true)
}

/// `tail_match`: هل يطابق الطرفُ المدى [start, end) بعد ضبط الفهارس السالبة.
///
/// ++C يضبط الفهرسين ثم يقارن وحدة وحدة من الطرف المطلوب. البادئة/اللاحقة
/// الفارغة تطابق دائمًا، والمدى الأقصر من الطرف لا يطابق.
unsafe fn tail_match(s: P, sub: P, start: i64, end: i64, suffix: bool) -> i32 {
    let len1 = directLen(s);
    let len2 = directLen(sub);
    // ADJUST_INDICES
    let mut st = start;
    let mut en = end;
    if st < 0 {
        st += len1;
        if st < 0 {
            st = 0;
        }
    }
    if en < 0 {
        en += len1;
        if en < 0 {
            en = 0;
        }
    }
    if en > len1 {
        en = len1;
    }
    en -= len2;
    if en < st {
        return 0;
    }
    if len2 == 0 {
        return 1;
    }
    let (d1, k1) = shape(s);
    let (d2, k2) = shape(sub);
    let offset = if suffix { en } else { st };
    let mut i: i64 = 0;
    while i < len2 {
        if readUnit(d1, k1, offset + i) != readUnit(d2, k2, i) {
            return 0;
        }
        i += 1;
    }
    1
}

/// `startswith`/`endswith`: طرف واحد أو مترابطة أطراف، مع بداية ونهاية.
unsafe fn affix_impl(s: P, sub: P, start: i64, end: i64, suffix: bool) -> P {
    ensure_layout();

    if alifRustC_isTuple(sub) != 0 {
        let n = alifRustC_tupleSize(sub);
        let mut i: i64 = 0;
        while i < n {
            let item = alifRustC_tupleItem(sub, i);
            if alifRustC_ustrCheck(item) == 0 {
                alifRustC_affixTypeError(item, 1, if suffix { 0 } else { 1 });
                return null_mut();
            }
            let r = tail_match(s, item, start, end, suffix);
            if r < 0 {
                return null_mut();
            }
            if r != 0 {
                return alifRustC_boolFromLong(1);
            }
            i += 1;
        }
        return alifRustC_boolFromLong(0);
    }
    if alifRustC_ustrCheck(sub) == 0 {
        alifRustC_affixTypeError(sub, 0, if suffix { 0 } else { 1 });
        return null_mut();
    }
    let r = tail_match(s, sub, start, end, suffix);
    if r < 0 {
        return null_mut();
    }
    alifRustC_boolFromLong(r)
}

/// `startswith`: يبدا_ب.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_startsWith(s: P, sub: P, start: i64, end: i64) -> P {
    affix_impl(s, sub, start, end, false)
}

/// `endswith`: ينتهي_ب.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_endsWith(s: P, sub: P, start: i64, end: i64) -> P {
    affix_impl(s, sub, start, end, true)
}

// ---- اوجد و كم ----
//
// المدخلان يتبعان `any_findSlice` و`uStr_countImpl` خطوة بخطوة: النوع، ثم
// الحدود، ثم مسار المحرف الواحد في الأول، ثم الاختيار بحسب نوع النص. الفرق
// الوحيد أن ++C يوسّع الإبرة إلى نوع النص بتخصيص وفك، وهنا تُقرأ قيمًا في
// `Vec<u32>`، والقيمة بعد التوسيع هي القيمة نفسها، فلا فرق في أي مقارنة.

/// `ADJUST_INDICES`.
#[inline]
fn adjust_indices(start: &mut i64, end: &mut i64, len: i64) {
    if *end > len {
        *end = len;
    } else if *end < 0 {
        *end += len;
        if *end < 0 {
            *end = 0;
        }
    }
    if *start < 0 {
        *start += len;
        if *start < 0 {
            *start = 0;
        }
    }
}

/// إبرة النص قيمًا.
#[inline]
unsafe fn needle_values(data: *const u8, kind: i32, len: i64) -> Vec<u32> {
    let mut out = Vec::with_capacity(len as usize);
    let mut i = 0;
    while i < len {
        out.push(readUnit(data, kind, i));
        i += 1;
    }
    out
}

/// `uStr_findImpl`: `اوجد`.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_findImpl(s: P, sub: P, mut start: i64, mut end: i64) -> i64 {
    ensure_layout();

    let kind1 = alifRustC_ustrKind(s);
    let kind2 = alifRustC_ustrKind(sub);
    if kind1 < kind2 {
        return -1;
    }

    let len1 = directLen(s);
    let len2 = directLen(sub);
    adjust_indices(&mut start, &mut end, len1);
    if end - start < len2 {
        return -1;
    }

    let data1 = alifRustC_ustrData(s) as *const u8;
    let data2 = alifRustC_ustrData(sub) as *const u8;

    if len2 == 1 {
        // ++C يرفض المحرف الذي لا يسعه نوع النص قبل البحث.
        let ch = readUnit(data2, kind2, 0);
        let fits = match kind1 {
            1 => ch <= 0xFF,
            2 => ch <= 0xFFFF,
            _ => true,
        };
        if !fits {
            return -1;
        }
        return match kind1 {
            1 => fastsearch::find_char_slice::<fastsearch::K1>(data1, start, end, ch),
            2 => fastsearch::find_char_slice::<fastsearch::K2>(data1, start, end, ch),
            _ => fastsearch::find_char_slice::<fastsearch::K4>(data1, start, end, ch),
        };
    }

    let needle = needle_values(data2, kind2, len2);
    match kind1 {
        1 => fastsearch::find_slice::<fastsearch::K1>(data1, &needle, start, end),
        2 => fastsearch::find_slice::<fastsearch::K2>(data1, &needle, start, end),
        _ => fastsearch::find_slice::<fastsearch::K4>(data1, &needle, start, end),
    }
}

/// `uStr_countImpl`: `كم`.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_countImpl(s: P, sub: P, mut start: i64, mut end: i64) -> i64 {
    ensure_layout();

    let kind1 = alifRustC_ustrKind(s);
    let kind2 = alifRustC_ustrKind(sub);
    if kind1 < kind2 {
        return 0;
    }

    let len1 = directLen(s);
    let len2 = directLen(sub);
    adjust_indices(&mut start, &mut end, len1);
    if end - start < len2 {
        return 0;
    }

    let data1 = alifRustC_ustrData(s) as *const u8;
    let needle = needle_values(alifRustC_ustrData(sub) as *const u8, kind2, len2);
    let n = end - start;
    let maxcount = i64::MAX;
    match kind1 {
        1 => fastsearch::count::<fastsearch::K1>(fastsearch::elem::<fastsearch::K1>(data1, start), n, &needle, maxcount),
        2 => fastsearch::count::<fastsearch::K2>(fastsearch::elem::<fastsearch::K2>(data1, start), n, &needle, maxcount),
        _ => fastsearch::count::<fastsearch::K4>(fastsearch::elem::<fastsearch::K4>(data1, start), n, &needle, maxcount),
    }
}

// ---- حرف_صغير ----

/// سيجما كبيرة: `handle_capitalSigma` في ++C. في آخر الكلمة تصير ς، وإلا σ.
unsafe fn capital_sigma(data: *const u8, kind: i32, len: i64, i: i64) -> u32 {
    let mut c: u32 = 0;
    let mut j = i - 1;
    while j >= 0 {
        c = readUnit(data, kind, j);
        if alifRustC_ustrIsCaseIgnorable(c) == 0 {
            break;
        }
        j -= 1;
    }
    let mut final_sigma = j >= 0 && alifRustC_ustrIsCased(c) != 0;
    if final_sigma {
        let mut k = i + 1;
        while k < len {
            c = readUnit(data, kind, k);
            if alifRustC_ustrIsCaseIgnorable(c) == 0 {
                break;
            }
            k += 1;
        }
        final_sigma = k == len || alifRustC_ustrIsCased(c) == 0;
    }
    if final_sigma { 0x3C2 } else { 0x3C3 }
}

/// `uStr_lowerImpl`: مسار أسكي بايتًا بايتًا، ومسار كامل للمحارف الأخرى.
///
/// ++C يبني مصفوفة `AlifUCS4` بثلاثة أضعاف الطول ثم يحوّلها إلى نوع النتيجة؛
/// هنا المتجه نفسه، والتحويل بالدالة نفسها التي يستعملها ++C (`copy_units`).
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_lower(self_: P) -> P {
    ensure_layout();

    let len = directLen(self_);

    if alifRustC_ustrIsAscii(self_) != 0 {
        let res = alifRustC_ustrNew(len, 127);
        if res.is_null() {
            return null_mut();
        }
        alifRustC_bytesLower(alifRustC_ustrDataMut(res) as *mut c_char,
                             alifRustC_ustrData(self_) as *const c_char, len);
        return res;
    }

    // ++C: (size_t)length > ALIF_SIZET_MAX / (3 * sizeof(AlifUCS4))
    if len > i64::MAX / 12 {
        set_err(alifRustC_excOverflowError(), c"النص طويل جداً");
        return null_mut();
    }

    let (data, kind) = shape(self_);
    let mut out: Vec<u32> = Vec::with_capacity((len * 3) as usize);
    let mut maxchar: u32 = 0;
    let mut i = 0;
    while i < len {
        let c = readUnit(data, kind, i);
        let mut mapped = [0u32; 3];
        let n = if c == 0x3A3 {
            mapped[0] = capital_sigma(data, kind, len, i);
            1i32
        } else {
            alifRustC_ustrToLowerFull(c, mapped.as_mut_ptr())
        };
        let mut j = 0;
        while j < n {
            let m = mapped[j as usize];
            if m > maxchar {
                maxchar = m;
            }
            out.push(m);
            j += 1;
        }
        i += 1;
    }

    let res = alifRustC_ustrNew(out.len() as i64, maxchar);
    if res.is_null() {
        return null_mut();
    }
    let mut outkind: i32 = 0;
    let dst = alifRustC_ustrDataKind(res, &mut outkind) as *mut u8;
    copy_units(dst, outkind, 0, out.as_ptr() as *const u8, 4, 0, out.len() as i64);
    res
}

// --- عائلة الجرد: معالج المعامل الاختياري ------------------------------------
//
// `do_argStrip` في ++C كان يقرر فقط: بلا معامل ⇒ جرد الفراغات، ومع معامل نصي ⇒
// جرد المحارف، ومع معامل غير نصي ⇒ خطأ. القرار هنا، ورفع الخطأ يبقى في ++C كي
// تبقى الرسالة في مكان واحد.

const STRIP_LEFT: i32 = 0;
const STRIP_RIGHT: i32 = 1;
const STRIP_BOTH: i32 = 2;

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_argStrip(self_: P, stripType: i32, sep: P) -> P {
    if sep != alifRustC_none() {
        if alifRustC_ustrCheck(sep) != 0 {
            return alifRustUStr_xStrip(self_, stripType, sep);
        }
        alifRustC_stripArgTypeError(stripType, sep);
        return std::ptr::null_mut();
    }
    alifRustUStr_doStrip(self_, stripType)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_strip(self_: P, sep: P) -> P {
    alifRustUStr_argStrip(self_, STRIP_BOTH, sep)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_lStrip(self_: P, sep: P) -> P {
    alifRustUStr_argStrip(self_, STRIP_LEFT, sep)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_rStrip(self_: P, sep: P) -> P {
    alifRustUStr_argStrip(self_, STRIP_RIGHT, sep)
}

// ---- copy_characters ----
//
// النسخ فوق التخطيط: النوع والبيانات تأتي من الجسور، والوحدات تُقرأ وتُكتب
// بالحجم الذي يحدده النوع. لا حقل بنية يُلمس هنا.

extern "C" {
    fn alifRustC_ustrWriteAt(o: P, pos: i64, c: u32);
}

unsafe fn read_unit(data: *const u8, kind: i32, index: i64) -> u32 {
    match kind {
        1 => *(data.add(index as usize)) as u32,
        2 => *((data as *const u16).add(index as usize)) as u32,
        _ => *((data as *const u32).add(index as usize)),
    }
}

unsafe fn write_unit(data: *mut u8, kind: i32, index: i64, c: u32) {
    match kind {
        1 => *(data.add(index as usize)) = c as u8,
        2 => *((data as *mut u16).add(index as usize)) = c as u16,
        _ => *((data as *mut u32).add(index as usize)) = c,
    }
}

/// نسخ `how_many` وحدة من `from` إلى `to`، مع تحويل النوع عند اختلافه.
/// `check_max_char` يمنع النزول إلى نوع أضيق إذا لم يتسع المحرف، ويرفض
/// أيضاً نسخ محرف غير ASCII إلى نص ASCII.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_copyCharactersRaw(
    to: P,
    to_start: i64,
    from: P,
    from_start: i64,
    how_many: i64,
    check_max_char: i32,
) -> i32 {
    if how_many == 0 {
        return 0;
    }
    ensure_layout();

    let from_kind = alifRustC_ustrKind(from);
    let to_kind = alifRustC_ustrKind(to);
    let from_data = alifRustC_ustrData(from) as *const u8;
    let to_data = alifRustC_ustrDataMut(to) as *mut u8;

    if from_kind == to_kind {
        if check_max_char != 0
            && alifRustC_ustrIsAscii(from) == 0
            && alifRustC_ustrIsAscii(to) != 0
        {
            // ++C يفحص من أول النص لا من `fromStart`، وهذا ما يُحاكى.
            for i in 0..how_many {
                if read_unit(from_data, from_kind, i) >= 128 {
                    return -1;
                }
            }
        }
        core::ptr::copy_nonoverlapping(
            from_data.add((from_kind as usize) * (from_start as usize)),
            to_data.add((to_kind as usize) * (to_start as usize)),
            (to_kind as usize) * (how_many as usize),
        );
        return 0;
    }

    if check_max_char != 0 {
        let to_max = alifRustC_ustrMaxChar(to);
        for i in 0..how_many {
            let c = read_unit(from_data, from_kind, from_start + i);
            if c > to_max {
                return -1;
            }
            write_unit(to_data, to_kind, to_start + i, c);
        }
    } else {
        for i in 0..how_many {
            let c = read_unit(from_data, from_kind, from_start + i);
            write_unit(to_data, to_kind, to_start + i, c);
        }
    }
    0
}

// ---- كاتب النص ----
//
// بنية الكاتب تُقرأ وتُكتب بالإزاحات التي يرسلها ++C، كما في LocaleInfo: لا
// حقل بنية يُنمذج هنا. تُتحقَّق الإزاحات مرة واحدة قبل أول استعمال.

extern "C" {
    fn alifRustC_ustrWriterLayout(out: *mut u64, n: i32) -> i32;
    fn alifRustC_ustrWriterPrepare(w: *mut c_void, len: i64, max_char: u32) -> i32;
}

struct WriterOffsets {
    buffer: u64,
    data: u64,
    kind: u64,
    max_char: u64,
    size: u64,
    pos: u64,
    min_length: u64,
    min_char: u64,
    overalloc: u64,
    readonly: u64,
    sizeof: u64,
}

static mut WRITER_OFFSETS: Option<WriterOffsets> = None;

unsafe fn writer_offsets() -> &'static WriterOffsets {
    if WRITER_OFFSETS.is_none() {
        let mut a = [0u64; 11];
        assert!(alifRustC_ustrWriterLayout(a.as_mut_ptr(), 11) == 0);
        WRITER_OFFSETS = Some(WriterOffsets {
            buffer: a[0], data: a[1], kind: a[2], max_char: a[3], size: a[4],
            pos: a[5], min_length: a[6], min_char: a[7], overalloc: a[8],
            readonly: a[9], sizeof: a[10],
        });
    }
    WRITER_OFFSETS.as_ref().unwrap()
}

#[inline]
unsafe fn wp<T>(w: *mut u8, off: u64) -> *mut T { w.add(off as usize) as *mut T }

/// `alifUStrWriter_writeCharInline`: تحضير وحدة واحدة ثم كتابتها وتقديم الموضع.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerWriteChar(w: *mut c_void, ch: u32) -> i32 {
    let o = writer_offsets();
    let p = w as *mut u8;
    if alifRustC_ustrWriterPrepare(w, 1, ch) < 0 {
        return -1;
    }
    let kind = *wp::<i32>(p, o.kind);
    let data = *wp::<*mut u8>(p, o.data);
    let pos = *wp::<i64>(p, o.pos);
    write_unit(data, kind, pos, ch);
    *wp::<i64>(p, o.pos) = pos + 1;
    0
}

/// `alifUStrWriter_writeASCIIString`: حين لا مخزن بعد وغير مرشَّح، يأخذ النص
/// جاهزاً للقراءة فقط؛ وإلا يُحضَّر ثم تُنسخ البايتات وحدةً وحدة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerWriteAsciiString(w: *mut c_void, s: *const c_char, len: i64) -> i32 {
    let o = writer_offsets();
    let p = w as *mut u8;
    let mut n = len;
    if n == -1 {
        n = core::ffi::CStr::from_ptr(s).to_bytes().len() as i64;
    }
    let buffer = *wp::<P>(p, o.buffer);
    let overalloc = *wp::<u8>(p, o.overalloc);
    if buffer.is_null() && overalloc == 0 {
        let str_ = alifRustC_ustrFromAscii(s, n);
        if str_.is_null() {
            return -1;
        }
        *wp::<u8>(p, o.readonly) = 1;
        *wp::<P>(p, o.buffer) = str_;
        writer_update(p, o);
        *wp::<i64>(p, o.pos) += n;
        return 0;
    }
    if alifRustC_ustrWriterPrepare(w, n, 127) < 0 {
        return -1;
    }
    let kind = *wp::<i32>(p, o.kind);
    let data = *wp::<*mut u8>(p, o.data);
    let mut pos = *wp::<i64>(p, o.pos);
    let bytes = core::slice::from_raw_parts(s as *const u8, n as usize);
    for b in bytes {
        write_unit(data, kind, pos, *b as u32);
        pos += 1;
    }
    *wp::<i64>(p, o.pos) = pos;
    0
}

/// `alifUStrWriter_update` الداخلية: الحقول تُشتق من المخزن.
unsafe fn writer_update(w: *mut u8, o: &WriterOffsets) {
    let buffer = *wp::<P>(w, o.buffer);
    *wp::<u32>(w, o.max_char) = alifRustC_ustrMaxChar(buffer);
    *wp::<*mut u8>(w, o.data) = alifRustC_ustrData(buffer) as *mut u8;
    if *wp::<u8>(w, o.readonly) == 0 {
        *wp::<i32>(w, o.kind) = alifRustC_ustrKind(buffer);
        *wp::<i64>(w, o.size) = alifRustC_ustrLen(buffer);
    }
}

// ---- كتابة نص كامل: نداء واحد لكل نص، والحلقة في رست ----
//
// الشريحة السابقة حوّلت `writeCharInline` إلى دالة حقيقية، فصار كل محرف يكتبه
// ++C يعبر إلى رست. هذه الشريحة تنقل الكاتبين الكاملين نفسيهما، فيعبر النص
// كله مرة واحدة ويبقى الدوران في رست. البنية كما في ++C حرفًا بحرف، بما فيها
// الموضع الذي يُقدَّم بعدد البايتات لا بعدد الوحدات المكتوبة.

/// `_alifUStrWriter_writeStr`: الطول، ثم أقصى محرف، ثم مسار المخزن المؤجَّل
/// حين لا مخزن بعد ولا ترشيح، ثم التحضير، ثم نسخ، ثم تقديم الموضع بالطول.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerWriteStr(w: *mut c_void, s: P) -> i32 {
    let o = writer_offsets();
    let p = w as *mut u8;
    let len = alifRustC_ustrLen(s);
    if len == 0 {
        return 0;
    }
    let max_char = alifRustC_ustrMaxChar(s);
    let pos = *wp::<i64>(p, o.pos);
    if max_char > *wp::<u32>(p, o.max_char) || len > *wp::<i64>(p, o.size) - pos {
        let buffer = *wp::<P>(p, o.buffer);
        if buffer.is_null() && *wp::<u8>(p, o.overalloc) == 0 {
            *wp::<u8>(p, o.readonly) = 1;
            alifRustC_incref(s);
            *wp::<P>(p, o.buffer) = s;
            writer_update(p, o);
            *wp::<i64>(p, o.pos) = pos + len;
            return 0;
        }
        if alifRustC_ustrWriterPrepare(w, len, max_char) < 0 {
            return -1;
        }
    }
    let buffer = *wp::<P>(p, o.buffer);
    let pos = *wp::<i64>(p, o.pos);
    alifRustUStr_copyCharactersRaw(buffer, pos, s, 0, len, 0);
    *wp::<i64>(p, o.pos) = pos + len;
    0
}

/// `alifUStrWriter_writeString`: بايتات UTF-8 إلى الكاتب.
/// مسار المخزن المؤجَّل ينادي `alifUStr_fromString` الذي يقرأ حتى الصفر ولا
/// يعرف `_len` - وهذا فرق عن `writeASCIIString` لا يُصلَح في نقل.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerWriteString(
    w: *mut c_void,
    s: *const c_char,
    len: i64,
) -> i32 {
    let o = writer_offsets();
    let p = w as *mut u8;
    let mut n = len;
    if n == -1 {
        n = core::ffi::CStr::from_ptr(s).to_bytes().len() as i64;
    }
    let buffer = *wp::<P>(p, o.buffer);
    if buffer.is_null() && *wp::<u8>(p, o.overalloc) == 0 {
        let str_ = alifRustUStr_fromString(s);
        if str_.is_null() {
            return -1;
        }
        *wp::<u8>(p, o.readonly) = 1;
        *wp::<P>(p, o.buffer) = str_;
        writer_update(p, o);
        *wp::<i64>(p, o.pos) += n;
        return 0;
    }
    if alifRustC_ustrWriterPrepare(w, n, 256) < 0 {
        return -1;
    }
    let kind = *wp::<i32>(p, o.kind);
    let data = *wp::<*mut u8>(p, o.data);
    let pos = *wp::<i64>(p, o.pos);
    let bytes = core::slice::from_raw_parts(s as *const u8, n as usize);
    /* ++C يمرّر `_len` نفسها إلى `_ALIFUSTR_CONVERT_BYTES` كوسيط `_written`،
       فيستبدلها الماكرو بعدد الوحدات المكتوبة، ثم يقدّم الموضع بها. فالتقدّم
       بالوحدات لا بالبايتات - وبالبايتات يبقى فراغ أصفار بعد كل نص عربي. */
    let written = write_utf8_units(data, kind, pos, bytes);
    *wp::<i64>(p, o.pos) = pos + written;
    0
}

/// `_ALIFUSTR_CONVERT_BYTES` كما هي: تفكّ UTF-8 في الأنواع الثلاثة (النوع
/// أحادي البايت يستقبل نقاط الشيفرة مقصوصةً، لا البايتات)، والبايت الشارد
/// يصير 0xFFFD، والرباعي يصير زوج بدائل. الحدّ `src + k < end` يُحاكى كما هو.
unsafe fn write_utf8_units(data: *mut u8, kind: i32, pos: i64, bytes: &[u8]) -> i64 {
    let end = bytes.len();
    let mut src = 0usize;
    let mut dst = pos;
    while src < end {
        let c = bytes[src];
        if c < 0x80 {
            write_unit(data, kind, dst, c as u32);
            dst += 1;
            src += 1;
        } else if (c & 0xE0) == 0xC0 && src + 1 < end {
            let v = (((c & 0x1F) as u32) << 6) | ((bytes[src + 1] & 0x3F) as u32);
            write_unit(data, kind, dst, v);
            dst += 1;
            src += 2;
        } else if (c & 0xF0) == 0xE0 && src + 2 < end {
            let v = (((c & 0x0F) as u32) << 12)
                | (((bytes[src + 1] & 0x3F) as u32) << 6)
                | ((bytes[src + 2] & 0x3F) as u32);
            write_unit(data, kind, dst, v);
            dst += 1;
            src += 3;
        } else if (c & 0xF8) == 0xF0 && src + 3 < end {
            let mut cp = (((c & 0x07) as u32) << 18)
                | (((bytes[src + 1] & 0x3F) as u32) << 12)
                | (((bytes[src + 2] & 0x3F) as u32) << 6)
                | ((bytes[src + 3] & 0x3F) as u32);
            cp -= 0x10000;
            write_unit(data, kind, dst, 0xD800 | (cp >> 10));
            dst += 1;
            write_unit(data, kind, dst, 0xDC00 | (cp & 0x3FF));
            dst += 1;
            src += 4;
        } else {
            write_unit(data, kind, dst, 0xFFFD);
            dst += 1;
            src += 1;
        }
    }
    dst - pos
}

/// كتابة شريحة وحدات في الكاتب: تحضير واحد ثم حلقة هنا.
/// كانت جسرًا في ++C ينادي `alifUStrWriter_writeChar` لكل وحدة، فكان كل محرف
/// يعبر رست ثم ++C ثم رست. الحلقة الآن في رست والجسر محذوف.
unsafe fn writer_write_units(w: *mut c_void, units: &[u32], max_char: u32) -> i32 {
    let o = writer_offsets();
    let p = w as *mut u8;
    if alifRustC_ustrWriterPrepare(w, units.len() as i64, max_char) < 0 {
        return -1;
    }
    let kind = *wp::<i32>(p, o.kind);
    let data = *wp::<*mut u8>(p, o.data);
    let mut pos = *wp::<i64>(p, o.pos);
    for u in units {
        write_unit(data, kind, pos, *u);
        pos += 1;
    }
    *wp::<i64>(p, o.pos) = pos;
    0
}

/// كتابة بايتات آسكي في الكاتب عند موضع معيَّن، بنداء واحد لشريحة كاملة.
/// كانت حلقتان في حزمة runtime تنادي `alifRustC_fmtWriteAt` لكل محرف: كتابة
/// الثنائي وكتابة العشري. التحضير وتقديم الموضع يبقى على المنادي، كما في ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerWriteBytesAt(
    w: *mut c_void,
    pos: i64,
    bytes: *const u8,
    len: i64,
) {
    let o = writer_offsets();
    let p = w as *mut u8;
    let kind = *wp::<i32>(p, o.kind);
    let data = *wp::<*mut u8>(p, o.data);
    let src = core::slice::from_raw_parts(bytes, len as usize);
    let mut at = pos;
    for b in src {
        write_unit(data, kind, at, *b as u32);
        at += 1;
    }
}

/// `alifUStrWriter_writeRepr`: مسار التمثيل وحده. حالة `AlifLong` الخاصة تبقى
/// في ++C، لأن كاتب الأعداد الصحيحة يعيش في حزمة runtime، ونداؤها من هنا يعبر
/// بين حزمتين لا بين طبقتين. التمثيل يُبنى ثم يُكتب ثم يُخفَّض - كما في ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerWriteReprStr(w: *mut c_void, obj: P) -> i32 {
    let repr = alifRustC_objectRepr(obj);
    if repr.is_null() {
        return -1;
    }
    let res = alifRustUStr_writerWriteStr(w, repr);
    alifRustC_xdecref(repr);
    res
}

/// `alifUStrWriter_writeStr` (نسخة الكائن): `str(obj)` ثم الكتابة ثم التخفيض.
/// حالة `AlifLong` تبقى في ++C للسبب نفسه المذكور في writeRepr: كاتب الأعداد
/// في حزمة runtime.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerWriteObjStr(w: *mut c_void, obj: P) -> i32 {
    let s = alifRustC_objectStr(obj);
    if s.is_null() {
        return -1;
    }
    let res = alifRustUStr_writerWriteStr(w, s);
    alifRustC_xdecref(s);
    res
}

extern "C" {
    fn alifRustC_ustrResizeCompact(o: P, n: i64) -> P;
    fn alifRustC_ustrResult(o: P) -> P;
    fn alifRustC_ustrDecRef(o: P);
}

/// `_alifUStrWriter_finish`: إنهاء الكاتب وإرجاع النص المبني.
///
/// الحالات كما في ++C: موضع صفر يعني نصًا فارغًا (مع تحرير المخزن)، والكاتب
/// للقراءة فقط يُرجع مخزنه كما هو، والنص الأطول من الموضع يُقصّ بـresize_compact
/// قبل `uStr_result` (التي قد تُرجع النص نفسه إن كان مناسبًا).
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerFinish(w: *mut c_void) -> P {
    let o = writer_offsets();
    let p = w as *mut u8;
    let pos = *wp::<i64>(p, o.pos);
    if pos == 0 {
        *wp::<P>(p, o.buffer) = std::ptr::null_mut();
        return alifRustC_ustrEmpty();
    }
    let mut s = *wp::<P>(p, o.buffer);
    *wp::<P>(p, o.buffer) = std::ptr::null_mut();
    if *wp::<u8>(p, o.readonly) != 0 {
        return s;
    }
    // الطول من الحقل مباشرة: الإزاحة متحقَّق منها في ensure_layout، فلا عبور جسر
    // لقراءة حقل في مسار يُنفَّذ لكل عملية تنسيق.
    ensure_layout();
    if directLen(s) != pos {
        let s2 = alifRustC_ustrResizeCompact(s, pos);
        if s2.is_null() {
            alifRustC_ustrDecRef(s);
            return std::ptr::null_mut();
        }
        s = s2;
    }
    // `uStr_result` تعيد النص نفسه حين يكون طوله > 1، فلا داعي لعبور الجسر في
    // الحالة الشائعة؛ ولا تُنادى إلا لطول 0 أو 1 (طيّ النص الفارغ أو حرف لاتيني).
    if directLen(s) > 1 {
        return s;
    }
    alifRustC_ustrResult(s)
}

extern "C" {
    fn alifRustC_ustrDataAlloc(n: u64) -> *mut c_void;
    fn alifRustC_ustrWriterBadLength() -> *mut c_void;
    fn alifRustC_ustrWriterDiscard(w: *mut c_void);
}

/// `alifUStrWriter_create`: التحقق، ثم صفر البنية مع `minChar = 127`، ثم تحضير
/// أولي، ثم `overAllocate = 1`. كل الحقول من إزاحات ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_writerCreate(length: i64) -> *mut c_void {
    if length < 0 {
        return alifRustC_ustrWriterBadLength();
    }
    let o = writer_offsets();
    let w = alifRustC_ustrDataAlloc(o.sizeof);
    if w.is_null() {
        return std::ptr::null_mut();
    }
    // `_alifUStrWriter_init`: صفر كل شيء، والحد الأدنى 127 (أسكي).
    let p = w as *mut u8;
    std::ptr::write_bytes(p, 0, o.sizeof as usize);
    *wp::<u32>(p, o.min_char) = 127;
    if alifRustC_ustrWriterPrepare(w, length, 127) < 0 {
        alifRustC_ustrWriterDiscard(w);
        return std::ptr::null_mut();
    }
    *wp::<u8>(p, o.overalloc) = 1;
    w
}

extern "C" {
    fn alifRustC_ustrFastFill(o: P, pos: i64, n: i64, ch: u32);
}

/// `fill_padding`: الحشو يمينًا ويسارًا حول المحتوى.
///
/// المواضع: اليسار عند `pos` الحالي، واليمين عند `pos + nchars + nLPadding`
/// (أي بعد المحتوى وبعد الحشو الأيسر)، ثم يُقدَّم `pos` بمقدار الحشو الأيسر
/// فقط - لأن المحتوى نفسه يُكتب بعد ذلك.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_fillPadding(
    w: *mut c_void,
    nchars: i64,
    fill_char: u32,
    n_l: i64,
    n_r: i64,
) -> i32 {
    let o = writer_offsets();
    let p = w as *mut u8;
    let buffer = *wp::<P>(p, o.buffer);
    if n_l != 0 {
        let pos = *wp::<i64>(p, o.pos);
        alifRustC_ustrFastFill(buffer, pos, n_l, fill_char);
    }
    if n_r != 0 {
        let pos = *wp::<i64>(p, o.pos) + nchars + n_l;
        alifRustC_ustrFastFill(buffer, pos, n_r, fill_char);
    }
    let pos = *wp::<i64>(p, o.pos);
    *wp::<i64>(p, o.pos) = pos + n_l;
    0
}

// ---- مفكّك UTF-8 إلى وحدات 32 بت، بأنماط الخطأ الثلاثة ----
//
// نقل عن `STRINGLIB(utf8Decode)` في
// `source/AlifCore/Include/Main/StringLib/Codecs.h`، وهو ما تستدعيه
// `alif_decodeUTF8Ex` (`UStrObject.cpp:3227`) التي يبلغها موزِّع اللغة في
// FileUtils. الفرق الوحيد: المخرج `Vec<u32>` بدل `wchar_t*`، والحجز ملك رست.
//
// رموز السبب مطابقة للأصل: 0 نهاية غير متوقعة، 1 بايت بداية غير صالح،
// 2/3/4 بايت استمرار غير صالح عند الموضع الأول/الثاني/الثالث.

/// نمط معالجة الخطأ، كما في `AlifErrorHandler_`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DecodeErrors {
    Strict,
    SurrogateEscape,
    SurrogatePass,
}

/// نتيجة الفكّ: الوحدات، أو (موضع الخطأ، رمز السبب).
pub type DecodeResult = Result<Vec<u32>, (usize, u32)>;

fn is_cont(b: u8) -> bool {
    (0x80..0xC0).contains(&b)
}

/// `utf8Decode`: يفكّ `bytes` كاملة، ويعيد موضع **بداية** التسلسل السيئ ورمزه
/// عند الفشل. المؤشّر في ++C لا يتقدّم عند الخطأ، فالموضع هو أول بايت في
/// التسلسل لا ما بعده - وهذا ما يعتمده `surrogateescape` في ++C.
pub fn utf8_decode_ex(bytes: &[u8], errors: DecodeErrors) -> DecodeResult {
    let end = bytes.len();
    let mut out: Vec<u32> = Vec::with_capacity(end);
    let mut i = 0usize;

    while i < end {
        let ch = bytes[i] as u32;

        if ch < 0x80 {
            out.push(ch);
            i += 1;
            continue;
        }

        // surrogatepass: تسلسل ثلاثة بايتات يمثّل بديلًا منفردًا يُقبل كما هو
        // (نفس ما يفعله ++C بعد فشل المفكّك، وبنفس الشرط).
        if errors == DecodeErrors::SurrogatePass
            && end - i >= 3
            && (bytes[i] & 0xF0) == 0xE0
            && (bytes[i + 1] & 0xC0) == 0x80
            && (bytes[i + 2] & 0xC0) == 0x80
            && (0xD800..0xE000)
                .contains(&((((bytes[i] as u32) & 0x0F) << 12)
                    | (((bytes[i + 1] as u32) & 0x3F) << 6)
                    | ((bytes[i + 2] as u32) & 0x3F)))
        {
            let cp = (((bytes[i] as u32) & 0x0F) << 12)
                | (((bytes[i + 1] as u32) & 0x3F) << 6)
                | ((bytes[i + 2] as u32) & 0x3F);
            out.push(cp);
            i += 3;
            continue;
        }

        if ch < 0xE0 {
            if ch < 0xC2 {
                return Err((i, 1));
            }
            if end - i < 2 {
                return Err((i, 0));
            }
            let ch2 = bytes[i + 1] as u32;
            if !is_cont(ch2 as u8) {
                return Err((i, 2));
            }
            out.push(((ch & 0x1F) << 6) | (ch2 & 0x3F));
            i += 2;
            continue;
        }

        if ch < 0xF0 {
            if end - i < 3 {
                if end - i < 2 {
                    return Err((i, 0));
                }
                let ch2 = bytes[i + 1] as u32;
                if !is_cont(ch2 as u8) || (if ch2 < 0xA0 { ch == 0xE0 } else { ch == 0xED }) {
                    return Err((i, 2));
                }
                return Err((i, 0));
            }
            let ch2 = bytes[i + 1] as u32;
            let ch3 = bytes[i + 2] as u32;
            if !is_cont(ch2 as u8) {
                return Err((i, 2));
            }
            if ch == 0xE0 {
                if ch2 < 0xA0 {
                    return Err((i, 2));
                }
            } else if ch == 0xED && ch2 >= 0xA0 {
                return Err((i, 2));
            }
            if !is_cont(ch3 as u8) {
                return Err((i, 3));
            }
            let cp = ((ch & 0x0F) << 12) | ((ch2 & 0x3F) << 6) | (ch3 & 0x3F);
            out.push(cp);
            i += 3;
            continue;
        }

        if ch < 0xF5 {
            if end - i < 4 {
                if end - i < 2 {
                    return Err((i, 0));
                }
                let ch2 = bytes[i + 1] as u32;
                if !is_cont(ch2 as u8) || (if ch2 < 0x90 { ch == 0xF0 } else { ch == 0xF4 }) {
                    return Err((i, 2));
                }
                if end - i < 3 {
                    return Err((i, 0));
                }
                let ch3 = bytes[i + 2] as u32;
                if !is_cont(ch3 as u8) {
                    return Err((i, 3));
                }
                return Err((i, 0));
            }
            let ch2 = bytes[i + 1] as u32;
            let ch3 = bytes[i + 2] as u32;
            let ch4 = bytes[i + 3] as u32;
            if !is_cont(ch2 as u8) {
                return Err((i, 2));
            }
            if ch == 0xF0 {
                if ch2 < 0x90 {
                    return Err((i, 2));
                }
            } else if ch == 0xF4 && ch2 >= 0x90 {
                return Err((i, 2));
            }
            if !is_cont(ch3 as u8) {
                return Err((i, 3));
            }
            if !is_cont(ch4 as u8) {
                return Err((i, 4));
            }
            let cp = ((ch & 0x07) << 18) | ((ch2 & 0x3F) << 12) | ((ch3 & 0x3F) << 6) | (ch4 & 0x3F);
            out.push(cp);
            i += 4;
            continue;
        }
        return Err((i, 1));
    }
    Ok(out)
}

/// نفس الفكّ لكن بنمط `surrogateescape`: كل بايت غير صالح يصير وحدة
/// `0xDC00 + البايت` ويُستهلك بايت واحد، كما في `alif_decodeUTF8Ex`.
pub fn utf8_decode_ex_surrogateescape(bytes: &[u8]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        match utf8_decode_ex(&bytes[i..], DecodeErrors::Strict) {
            Ok(units) => {
                out.extend_from_slice(&units);
                break;
            }
            Err((pos, _)) => {
                // كل ما قبل موضع الخطأ فُكّ بنجاح: يُعاد فكّه مرة واحدة بدقة
                let good = utf8_decode_ex(&bytes[i..i + pos], DecodeErrors::Strict)
                    .unwrap_or_default();
                out.extend_from_slice(&good);
                out.push(0xDC00 + bytes[i + pos] as u32);
                i += pos + 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod utf8_ex_tests {
    use super::*;

    #[test]
    fn ascii_and_multibyte() {
        assert_eq!(utf8_decode_ex(b"abc", DecodeErrors::Strict).unwrap(), vec![97, 98, 99]);
        // ع (U+0639) = D8 B9
        assert_eq!(utf8_decode_ex(&[0xD8, 0xB9], DecodeErrors::Strict).unwrap(), vec![0x639]);
        // € (U+20AC) = E2 82 AC
        assert_eq!(
            utf8_decode_ex(&[0xE2, 0x82, 0xAC], DecodeErrors::Strict).unwrap(),
            vec![0x20AC]
        );
        // 😀 (U+1F600) = F0 9F 98 80
        assert_eq!(
            utf8_decode_ex(&[0xF0, 0x9F, 0x98, 0x80], DecodeErrors::Strict).unwrap(),
            vec![0x1F600]
        );
    }

    #[test]
    fn truncated_and_invalid() {
        // ++C لا يتقدّم عند الخطأ: الموضع هو أول بايت في التسلسل السيئ.
        // نهاية غير متوقعة
        assert_eq!(utf8_decode_ex(&[0xE2, 0x82], DecodeErrors::Strict), Err((0, 0)));
        // بايت بداية غير صالح
        assert_eq!(utf8_decode_ex(&[0x80], DecodeErrors::Strict), Err((0, 1)));
        // استمرار غير صالح
        assert_eq!(utf8_decode_ex(&[0xE2, 0x41], DecodeErrors::Strict), Err((0, 2)));
        // overlong
        assert_eq!(utf8_decode_ex(&[0xE0, 0x80, 0x80], DecodeErrors::Strict), Err((0, 2)));
        // بديل منفرد: ED A0 80
        assert_eq!(utf8_decode_ex(&[0xED, 0xA0, 0x80], DecodeErrors::Strict), Err((0, 2)));
        // وsurrogatepass يقبلها
        assert_eq!(
            utf8_decode_ex(&[0xED, 0xA0, 0x80], DecodeErrors::SurrogatePass).unwrap(),
            vec![0xD800]
        );
    }

    #[test]
    fn surrogateescape_replaces_bad_bytes() {
        // بايت واحد غير صالح بين حرفين صالحين
        assert_eq!(
            utf8_decode_ex_surrogateescape(&[0x61, 0x80, 0x62]),
            vec![0x61, 0xDC00 + 0x80, 0x62]
        );
    }
}

/// فكّ محرف واحد من `bytes[i..]`، بإعادة (المحرف، الموضع التالي) أو
/// (بداية التسلسل السيئ، رمز السبب). هذا هو المفكّك الحقيقي؛ ما فوقه حلقات عليه.
fn decode_one(bytes: &[u8], i: usize, errors: DecodeErrors) -> Result<(u32, usize), (usize, u32)> {
    let end = bytes.len();
    let ch = bytes[i] as u32;
    if ch < 0x80 {
        return Ok((ch, i + 1));
    }
    if errors == DecodeErrors::SurrogatePass
        && end - i >= 3
        && (bytes[i] & 0xF0) == 0xE0
        && (bytes[i + 1] & 0xC0) == 0x80
        && (bytes[i + 2] & 0xC0) == 0x80
    {
        let cp = (((bytes[i] as u32) & 0x0F) << 12)
            | (((bytes[i + 1] as u32) & 0x3F) << 6)
            | ((bytes[i + 2] as u32) & 0x3F);
        if (0xD800..0xE000).contains(&cp) {
            return Ok((cp, i + 3));
        }
    }
    if ch < 0xE0 {
        if ch < 0xC2 {
            return Err((i, 1));
        }
        if end - i < 2 {
            return Err((i, 0));
        }
        let ch2 = bytes[i + 1] as u32;
        if !is_cont(ch2 as u8) {
            return Err((i, 2));
        }
        return Ok((((ch & 0x1F) << 6) | (ch2 & 0x3F), i + 2));
    }
    if ch < 0xF0 {
        if end - i < 3 {
            if end - i < 2 {
                return Err((i, 0));
            }
            let ch2 = bytes[i + 1] as u32;
            if !is_cont(ch2 as u8) || (if ch2 < 0xA0 { ch == 0xE0 } else { ch == 0xED }) {
                return Err((i, 2));
            }
            return Err((i, 0));
        }
        let ch2 = bytes[i + 1] as u32;
        let ch3 = bytes[i + 2] as u32;
        if !is_cont(ch2 as u8) {
            return Err((i, 2));
        }
        if ch == 0xE0 {
            if ch2 < 0xA0 {
                return Err((i, 2));
            }
        } else if ch == 0xED && ch2 >= 0xA0 {
            return Err((i, 2));
        }
        if !is_cont(ch3 as u8) {
            return Err((i, 3));
        }
        let cp = ((ch & 0x0F) << 12) | ((ch2 & 0x3F) << 6) | (ch3 & 0x3F);
        return Ok((cp, i + 3));
    }
    if ch < 0xF5 {
        if end - i < 4 {
            if end - i < 2 {
                return Err((i, 0));
            }
            let ch2 = bytes[i + 1] as u32;
            if !is_cont(ch2 as u8) || (if ch2 < 0x90 { ch == 0xF0 } else { ch == 0xF4 }) {
                return Err((i, 2));
            }
            if end - i < 3 {
                return Err((i, 0));
            }
            let ch3 = bytes[i + 2] as u32;
            if !is_cont(ch3 as u8) {
                return Err((i, 3));
            }
            return Err((i, 0));
        }
        let ch2 = bytes[i + 1] as u32;
        let ch3 = bytes[i + 2] as u32;
        let ch4 = bytes[i + 3] as u32;
        if !is_cont(ch2 as u8) {
            return Err((i, 2));
        }
        if ch == 0xF0 {
            if ch2 < 0x90 {
                return Err((i, 2));
            }
        } else if ch == 0xF4 && ch2 >= 0x90 {
            return Err((i, 2));
        }
        if !is_cont(ch3 as u8) {
            return Err((i, 3));
        }
        if !is_cont(ch4 as u8) {
            return Err((i, 4));
        }
        let cp = ((ch & 0x07) << 18) | ((ch2 & 0x3F) << 12) | ((ch3 & 0x3F) << 6) | (ch4 & 0x3F);
        return Ok((cp, i + 4));
    }
    Err((i, 1))
}

/// `surrogateescape` بمرور واحد: كل بايت غير صالح يصير `0xDC00 + البايت`.
pub fn utf8_decode_ex_surrogateescape_fast(bytes: &[u8]) -> Vec<u32> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        match decode_one(bytes, i, DecodeErrors::Strict) {
            Ok((cp, next)) => {
                out.push(cp);
                i = next;
            }
            Err((pos, _)) => {
                out.push(0xDC00 + bytes[pos] as u32);
                i = pos + 1;
            }
        }
    }
    out
}

/// السطح الخارجي: يُملأ مخزون يستدعيه ++C بـ`alifMem_dataAlloc`.
/// `dest` فارغ: يُعاد العدد المطلوب من الوحدات. غير فارغ: تُكتب الوحدات ويُعاد عددها.
/// الأخطاء: -1 حجم غير صالح، -2 فكّ فاشل (errpos وreason مضبوطان)، -3 نمط غير معروف.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_decodeUTF8Ex(
    s: *const u8,
    size: i64,
    dest: *mut u32,
    errors: i32,
    errpos: *mut i64,
    reason: *mut i32,
) -> i64 {
    if size < 0 {
        return -1;
    }
    let mode = match errors {
        0 => DecodeErrors::Strict,
        1 => DecodeErrors::SurrogateEscape,
        2 => DecodeErrors::SurrogatePass,
        _ => return -3,
    };
    let bytes = core::slice::from_raw_parts(s, size as usize);

    // مرور أوّل بلا تخصيص: عدّ الوحدات فقط (أو الخطأ)، ثم يُحجز في ++C مرة واحدة.
    if dest.is_null() {
        let mut i = 0usize;
        let mut n = 0i64;
        while i < bytes.len() {
            match mode {
                DecodeErrors::SurrogateEscape => match decode_one(bytes, i, DecodeErrors::Strict) {
                    Ok((_, next)) => {
                        n += 1;
                        i = next;
                    }
                    Err((pos, _)) => {
                        n += 1;
                        i = pos + 1;
                    }
                },
                _ => match decode_one(bytes, i, mode) {
                    Ok((_, next)) => {
                        n += 1;
                        i = next;
                    }
                    Err((pos, r)) => {
                        if !errpos.is_null() {
                            *errpos = pos as i64;
                        }
                        if !reason.is_null() {
                            *reason = r as i32;
                        }
                        return -2;
                    }
                },
            }
        }
        // ثابت لا يُخالف: كل وحدة تستهلك بايتًا واحدًا على الأقل، فالعدد لا
        // يتجاوز طول المدخل. عدّاد يكسر هذا معطوب، وفشله هنا سطر يسمّي الدالة
        // بدل تخصيص ضخم يقتل العملية عند التجميد.
        if n > size {
            return -4;
        }
        return n;
    }

    let units: Vec<u32> = match mode {
        DecodeErrors::SurrogateEscape => utf8_decode_ex_surrogateescape_fast(bytes),
        _ => match utf8_decode_ex(bytes, mode) {
            Ok(u) => u,
            Err((pos, r)) => {
                if !errpos.is_null() {
                    *errpos = pos as i64;
                }
                if !reason.is_null() {
                    *reason = r as i32;
                }
                return -2;
            }
        },
    };

    core::ptr::copy_nonoverlapping(units.as_ptr(), dest, units.len());
    units.len() as i64
}

// ---- المُرمِّز: من وحدات 32 بت إلى UTF-8 ----
//
// نقل عن `_alif_encodeUTF8Ex` (`UStrObject.cpp:3392`) على لينكس، حيث
// ALIF_UNICODE_SIZE = 4 فلا وصل لأزواج البدائل. القواعد كما هي هناك:
// أقل من 0x80 بايت واحد، أقل من 0x800 بايتان، البديل المنفرد خطأ إلا في
// surrogatepass، وأقل من 0x10000 ثلاثة بايتات، وما فوقها أربعة.
// وفي surrogateescape: الوحدة في [0xDC80, 0xDCFF] تُكتب بايتًا واحدًا.

fn encode_one(ch: u32, out: &mut Vec<u8>, errors: DecodeErrors) -> Result<(), ()> {
    if ch < 0x80 {
        out.push(ch as u8);
    } else if ch < 0x0800 {
        out.push(0xc0 | (ch >> 6) as u8);
        out.push(0x80 | (ch & 0x3f) as u8);
    } else if (0xD800..0xE000).contains(&ch) && errors != DecodeErrors::SurrogatePass {
        if errors != DecodeErrors::SurrogateEscape || !(0xDC80..=0xDCFF).contains(&ch) {
            return Err(());
        }
        out.push((ch & 0xff) as u8);
    } else if ch < 0x10000 {
        out.push(0xe0 | (ch >> 12) as u8);
        out.push(0x80 | ((ch >> 6) & 0x3f) as u8);
        out.push(0x80 | (ch & 0x3f) as u8);
    } else {
        out.push(0xf0 | (ch >> 18) as u8);
        out.push(0x80 | ((ch >> 12) & 0x3f) as u8);
        out.push(0x80 | ((ch >> 6) & 0x3f) as u8);
        out.push(0x80 | (ch & 0x3f) as u8);
    }
    Ok(())
}

/// `_alif_encodeUTF8Ex`: النتيجة بايتات بلا صفر نهائي؛ ++C يضيفه.
pub fn utf8_encode_ex(text: &[u32], errors: DecodeErrors) -> Result<Vec<u8>, (usize, u32)> {
    let mut out = Vec::with_capacity(text.len() + 1);
    for (i, &ch) in text.iter().enumerate() {
        if encode_one(ch, &mut out, errors).is_err() {
            return Err((i, 0));
        }
    }
    Ok(out)
}

/// السطح الخارجي للمُرمِّز. `dest` فارغ: عدد البايتات المطلوبة.
/// غير فارغ: تُكتب البايتات ويُعاد عددها. الأخطاء: -1، -2 (errpos)، -3.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_encodeUTF8Ex(
    text: *const u32,
    len: i64,
    dest: *mut u8,
    errors: i32,
    errpos: *mut i64,
) -> i64 {
    if len < 0 {
        return -1;
    }
    let mode = match errors {
        0 => DecodeErrors::Strict,
        1 => DecodeErrors::SurrogateEscape,
        2 => DecodeErrors::SurrogatePass,
        _ => return -3,
    };
    let units = core::slice::from_raw_parts(text, len as usize);

    if dest.is_null() {
        // عدّ بلا تخصيص، مع نفس الثابت: كل وحدة تعطي بايتًا واحدًا على الأقل
        // وأربعة على الأكثر، فعدد البايتات لا يتجاوز 4 * الطول.
        let mut n = 0i64;
        let mut tmp: Vec<u8> = Vec::with_capacity(4);
        for (i, &ch) in units.iter().enumerate() {
            tmp.clear();
            if encode_one(ch, &mut tmp, mode).is_err() {
                if !errpos.is_null() {
                    *errpos = i as i64;
                }
                return -2;
            }
            n += tmp.len() as i64;
        }
        if n > 4 * len {
            return -4;
        }
        return n;
    }

    let bytes = match utf8_encode_ex(units, mode) {
        Ok(b) => b,
        Err((pos, _)) => {
            if !errpos.is_null() {
                *errpos = pos as i64;
            }
            return -2;
        }
    };
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), dest, bytes.len());
    bytes.len() as i64
}

#[cfg(test)]
mod utf8_encode_tests {
    use super::*;

    #[test]
    fn encodes_known_sequences() {
        assert_eq!(utf8_encode_ex(&[0x61], DecodeErrors::Strict).unwrap(), b"a");
        assert_eq!(
            utf8_encode_ex(&[0x639], DecodeErrors::Strict).unwrap(),
            vec![0xD8, 0xB9]
        );
        assert_eq!(
            utf8_encode_ex(&[0x20AC], DecodeErrors::Strict).unwrap(),
            vec![0xE2, 0x82, 0xAC]
        );
        assert_eq!(
            utf8_encode_ex(&[0x1F600], DecodeErrors::Strict).unwrap(),
            vec![0xF0, 0x9F, 0x98, 0x80]
        );
    }

    #[test]
    fn round_trips_through_the_decoder() {
        let text: Vec<u32> = "مرحبا بالعالم 123".chars().map(|c| c as u32).collect();
        let bytes = utf8_encode_ex(&text, DecodeErrors::Strict).unwrap();
        assert_eq!(utf8_decode_ex(&bytes, DecodeErrors::Strict).unwrap(), text);
    }

    #[test]
    fn lone_surrogate_is_an_error_unless_allowed() {
        assert_eq!(
            utf8_encode_ex(&[0xD800], DecodeErrors::Strict),
            Err((0, 0))
        );
        assert!(utf8_encode_ex(&[0xD800], DecodeErrors::SurrogatePass).is_ok());
        // surrogateescape يكتب [0xDC80,0xDCFF] بايتًا واحدًا فقط
        assert_eq!(
            utf8_encode_ex(&[0xDC80], DecodeErrors::SurrogateEscape).unwrap(),
            vec![0x80]
        );
    }
}

// ---- مسار ويندوز: wchar_t عرضه 2 بايت ----
//
// على ويندوز `SIZEOF_WCHAR_T == 2`، فالجسم الأصلي في UStrObject.cpp يكتب أزواج
// بدائل وما فوق U+FFFF يخرج بوحدتين. هذه نظيرات الدالتين أعلاه بمخرج/مدخل u16،
// لتكون جاهزة حين يصير للمسار الويندوزي بناء يقيسه.

const HIGH_SURROGATE: u32 = 0xD800;
const LOW_SURROGATE: u32 = 0xDC00;

fn to_u16_units(cp: u32, out: &mut Vec<u16>) {
    if cp > 0xFFFF {
        let c = cp - 0x10000;
        out.push((HIGH_SURROGATE as u16) + ((c >> 10) as u16));
        out.push((LOW_SURROGATE as u16) + ((c & 0x3FF) as u16));
    } else {
        out.push(cp as u16);
    }
}

/// نظير `alif_decodeUTF8Ex` على ويندوز: نفس المفكّك، والمخرج وحدات 16 بت.
pub fn utf8_decode_to_u16(bytes: &[u8], errors: DecodeErrors) -> Result<Vec<u16>, (usize, u32)> {
    let mut out: Vec<u16> = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        match decode_one(bytes, i, errors) {
            Ok((cp, next)) => {
                to_u16_units(cp, &mut out);
                i = next;
            }
            Err((pos, r)) => {
                if errors == DecodeErrors::SurrogateEscape {
                    out.push((0xDC00 + bytes[pos] as u32) as u16);
                    i = pos + 1;
                } else {
                    return Err((pos, r));
                }
            }
        }
    }
    Ok(out)
}

/// نظير `_alif_encodeUTF8Ex` على ويندوز: الوحدات 16 بت، ووصل أزواج البدائل
/// قبل الترميز كما في `ALIF_UNICODE_SIZE == 2` هناك.
pub fn utf8_encode_from_u16(units: &[u16], errors: DecodeErrors) -> Result<Vec<u8>, (usize, u32)> {
    let mut out = Vec::with_capacity(units.len() + 1);
    let mut i = 0usize;
    while i < units.len() {
        let mut ch = units[i] as u32;
        let pos = i;
        i += 1;
        if (0xD800..0xDC00).contains(&ch) && i < units.len() {
            let lo = units[i] as u32;
            if (0xDC00..0xE000).contains(&lo) {
                ch = 0x10000 + ((ch - 0xD800) << 10) + (lo - 0xDC00);
                i += 1;
            }
        }
        if encode_one(ch, &mut out, errors).is_err() {
            return Err((pos, 0));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod utf16_tests {
    use super::*;

    #[test]
    fn decodes_astral_to_surrogate_pair() {
        // 😀 = F0 9F 98 80 = U+1F600 = D83D DE00
        let units = utf8_decode_to_u16(&[0xF0, 0x9F, 0x98, 0x80], DecodeErrors::Strict).unwrap();
        assert_eq!(units, vec![0xD83D, 0xDE00]);
    }

    #[test]
    fn bmp_stays_one_unit() {
        let units = utf8_decode_to_u16(&[0xD8, 0xB9], DecodeErrors::Strict).unwrap();
        assert_eq!(units, vec![0x639]);
    }

    #[test]
    fn round_trips_through_utf16() {
        let text = "مرحبا 😀 123";
        let bytes = text.as_bytes();
        let units = utf8_decode_to_u16(bytes, DecodeErrors::Strict).unwrap();
        let back = utf8_encode_from_u16(&units, DecodeErrors::Strict).unwrap();
        assert_eq!(back, bytes);
    }

    #[test]
    fn surrogateescape_round_trips_on_utf16() {
        // بايت غير صالح يصير وحدة DC80..، ويعود بايتًا واحدًا
        let units = utf8_decode_to_u16(&[0x61, 0x80, 0x62], DecodeErrors::SurrogateEscape).unwrap();
        assert_eq!(units, vec![0x61, 0xDC80, 0x62]);
        let back = utf8_encode_from_u16(&units, DecodeErrors::SurrogateEscape).unwrap();
        assert_eq!(back, vec![0x61, 0x80, 0x62]);
    }

    #[test]
    fn lone_high_surrogate_is_an_error_in_strict() {
        assert!(utf8_encode_from_u16(&[0xD83D], DecodeErrors::Strict).is_err());
        assert!(utf8_encode_from_u16(&[0xD83D], DecodeErrors::SurrogatePass).is_ok());
    }
}

/// `UStrIter_next` (`UStrObject.cpp:6705`): الحدّ، وقراءة الحرف، وزيادة الفهرس.
/// إنشاء الحرف (`uStr_char`) وتحرير المرجع عند النهاية يبقيان في ++C (ملكية).
/// الإثبات: تخريب `it->itIndex++` في ++C إلى `+= 2` أسقط
/// `tests/conformance/objgen03_arguments.alif`.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_iterNext(seq: P, index: *mut i64) -> i64 {
    if seq.is_null() {
        return -1;
    }
    let i = *index;
    if i < directLen(seq) {
        let (data, kind) = shape(seq);
        let ch = readUnit(data, kind, i);
        *index = i + 1;
        return ch as i64;
    }
    -1
}

/// `uStr_subScript` (`UStrObject.cpp:6324`): قرار الشريحة بعد ضبط المؤشرات.
/// يعيد 0 = نص فارغ، 1 = النص نفسه بلا تغيير، 2 = `subString(start, start+len)`،
/// 3 = الحالة العامة (`sliceStep`). التنفيذ والكتابة في ++C.
/// الإثبات: تخريب ضبط الفهرس السالب في ++C أسقط `tests/conformance/74_unicode_slice.alif`.
#[no_mangle]
pub extern "C" fn alifRustUStr_slicePlan(len: i64, start: i64, slicelength: i64, step: i64) -> i32 {
    if slicelength <= 0 {
        return 0;
    }
    if start == 0 && step == 1 && slicelength == len {
        return 1;
    }
    if step == 1 {
        return 2;
    }
    3
}

extern "C" {
    fn alifRustC_ustrIndexCheck(o: P) -> i32;
    fn alifRustC_ustrIdxAsSizeT(o: P) -> i64;
    fn alifRustC_ustrSliceCheck(o: P) -> i32;
    fn alifRustC_ustrSliceUnpack(o: P, s: *mut i64, e: *mut i64, st: *mut i64) -> i32;
    fn alifRustC_ustrSliceAdjust(len: i64, s: *mut i64, e: *mut i64, st: i64) -> i64;
    fn alifRustC_ustrIndexOutOfRange();
    fn alifRustC_ustrSubString(o: P, a: i64, b: i64) -> P;
    fn alifRustC_ustrErrHappened() -> i32;
    fn alifRustC_ustrBadSubScriptType(o: P);
}

/// `uStr_subScript` (`UStrObject.cpp:6324`) — **البورت الكامل**: التوزيع والحالات
/// الأربع هنا، وجسم ++C اختفى (الجدول `_uStrAsMapping_` يشاور على هذا الرمز).
/// الشواهد: `74_unicode_slice`، `objslic15_types`، `objslic23_concatenated`.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_subScript(s: P, item: P) -> P {
    if alifRustC_ustrIndexCheck(item) != 0 {
        let mut i = alifRustC_ustrIdxAsSizeT(item);
        if i == -1 && alifRustC_ustrErrHappened() != 0 {
            return core::ptr::null_mut();
        }
        if i < 0 {
            i += directLen(s);
        }
        let len = directLen(s);
        if i < 0 || i >= len {
            alifRustC_ustrIndexOutOfRange();
            return core::ptr::null_mut();
        }
        let (data, kind) = shape(s);
        return alifRustUStr_char(readUnit(data, kind, i));
    }
    if alifRustC_ustrSliceCheck(item) != 0 {
        let mut start: i64 = 0;
        let mut stop: i64 = 0;
        let mut step: i64 = 0;
        if alifRustC_ustrSliceUnpack(item, &mut start, &mut stop, &mut step) < 0 {
            return core::ptr::null_mut();
        }
        let len = directLen(s);
        let slicelength = alifRustC_ustrSliceAdjust(len, &mut start, &mut stop, step);
        return match alifRustUStr_slicePlan(len, start, slicelength, step) {
            0 => alifRustC_ustrEmpty(),
            1 => alifRustC_ustrResultUnchanged(s),
            2 => alifRustC_ustrSubString(s, start, start + slicelength),
            _ => alifRustUStr_sliceStep(s, start, slicelength, step),
        };
    }
    alifRustC_ustrBadSubScriptType(item);
    core::ptr::null_mut()
}

extern "C" {
    fn alifRustC_ustrMemAlloc(n: usize) -> *mut core::ffi::c_void;
}

const KIND_1BYTE: i32 = 1;
const KIND_2BYTE: i32 = 2;
const KIND_4BYTE: i32 = 4;

/// `uStr_asKind` (`UStrObject.cpp:2463`): تحويل بيانات نص من نوع إلى آخر.
/// التخصيص بنفس مخصص ++C (`alifMem_dataAlloc`) فالتحرير يفضل متطابقًا.
#[export_name = "_Z11uStr_asKindiPKvli"]
pub unsafe extern "C" fn alif_ustr_as_kind(
    skind: i32,
    data: *const core::ffi::c_void,
    len: i64,
    kind: i32,
) -> *mut core::ffi::c_void {
    match kind {
        KIND_2BYTE => {
            let result = alifRustC_ustrMemAlloc(len as usize * 2);
            if result.is_null() {
                return core::ptr::null_mut();
            }
            let src = data as *const u8;
            let dst = result as *mut u16;
            let mut i: i64 = 0;
            while i < len {
                *dst.offset(i as isize) = *src.offset(i as isize) as u16;
                i += 1;
            }
            result
        }
        KIND_4BYTE => {
            let result = alifRustC_ustrMemAlloc(len as usize * 4);
            if result.is_null() {
                return core::ptr::null_mut();
            }
            let dst = result as *mut u32;
            let mut i: i64 = 0;
            if skind == KIND_2BYTE {
                let src = data as *const u16;
                while i < len {
                    *dst.offset(i as isize) = *src.offset(i as isize) as u32;
                    i += 1;
                }
            } else {
                let src = data as *const u8;
                while i < len {
                    *dst.offset(i as isize) = *src.offset(i as isize) as u32;
                    i += 1;
                }
            }
            result
        }
        _ => core::ptr::null_mut(),
    }
}

extern "C" {
    fn alifRustC_ustrChar(ch: u32) -> P;
}

/// `UStrIter_next` (`UStrObject.cpp:6675`): القرار كله هنا — قراءة الحرف وتقديم الفهرس،
/// وعند النهاية تصفير `itSeq` **وطلب تحرير المرجع** من ++C. الحقول تُقرأ وتُكتب عبر
/// مؤشرات إلى بنية ++C (وصول لا نسخة)، فما فيش نسخة ظل للملكية في رست.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_iterNextOwned(seqField: *mut P, indexField: *mut i64) -> P {
    let seq = *seqField;
    let c = alifRustUStr_iterNext(seq, indexField);
    if c < 0 {
        *seqField = core::ptr::null_mut();
        alifRustC_ustrDecRef(seq);
        return core::ptr::null_mut();
    }
    alifRustC_ustrChar(c as u32)
}

/// `ascii_decode` (`UStrObject.cpp:2739`): ينسخ البادئة الآسكية من `start` إلى `dest`
/// ويرجّع عدد البايتات المنسوخة. مسار سريع بكلمة (٨ بايت) عند محاذاة المؤشرين،
/// وإلا مسح بايتًا بايتًا مع تخطٍّ كلميّ عندما تصبح `p` محاذاة، ثم `memcpy` للبادئة.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_asciiDecode(
    start: *const u8,
    end: *const u8,
    dest: *mut u8,
) -> i64 {
    const MASK: u64 = 0x8080_8080_8080_8080;
    const W: usize = 8;
    let mut p = start;
    if (p as usize) % W == 0 && (dest as usize) % W == 0 {
        let mut q = dest;
        let mut pp = p;
        while (pp as usize) + W <= end as usize {
            let value = core::ptr::read_unaligned(pp as *const u64);
            if value & MASK != 0 {
                break;
            }
            core::ptr::write_unaligned(q as *mut u64, value);
            pp = pp.add(W);
            q = q.add(W);
        }
        p = pp;
        while (p as usize) < end as usize {
            if *p & 0x80 != 0 {
                break;
            }
            *q = *p;
            q = q.add(1);
            p = p.add(1);
        }
        return (p as i64) - (start as i64);
    }
    while (p as usize) < end as usize {
        if (p as usize) % W == 0 {
            let mut pp = p;
            while (pp as usize) + W <= end as usize {
                let value = core::ptr::read_unaligned(pp as *const u64);
                if value & MASK != 0 {
                    break;
                }
                pp = pp.add(W);
            }
            p = pp;
            if pp as usize == end as usize {
                break;
            }
        }
        if *p & 0x80 != 0 {
            break;
        }
        p = p.add(1);
    }
    let n = (p as i64) - (start as i64);
    core::ptr::copy_nonoverlapping(start, dest, n as usize);
    n
}

extern "C" {
    fn alifRustC_bytesWriterInit(w: *mut c_void);
    fn alifRustC_bytesWriterAlloc(w: *mut c_void, n: i64) -> *mut u8;
}

/// `STRINGLIB(utf8Encoder)` (`StringLib/Codecs.h:248`) — نسخة واحدة parameterized على حجم
/// المحرف بدل أربع نسخ (1byte/2byte/4byte/ascii). المسارات المرئية من اللغة: آسكي،
/// محرف عربي (٢ بايت)، محرف فوق `FFFF` (٤ بايت).
///
/// **انحراف متعمّد**: المرجع في فرع `surrogate` بيدخل دورانًا أبديًا (`newpos` بيفضل صفر،
/// `Codecs.h:296`/`:118`/`:158`)؛ هنا بنرفع `خطأ_ترميز` بدلًا منه — مسجّل في
/// `documents/known-limits.md`، والفرع غير قابل للوصول من اللغة اليوم.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_utf8Encode(
    writer: *mut c_void,
    ustr: P,
    data: *const c_void,
    size: i64,
    char_size: i32,
    _error_handler: i32,
    _errors: *const c_char,
    surrogate_at: *mut i64,
) -> *mut u8 {
    let max_char_size: i64 = match char_size {
        1 => 2,
        2 => 3,
        _ => 4,
    };
    if size < 0 || (size as u64) > (i64::MAX as u64) / (max_char_size as u64) {
        return null_mut();
    }
    alifRustC_bytesWriterInit(writer);
    let mut p = alifRustC_bytesWriterAlloc(writer, size * max_char_size);
    if p.is_null() {
        return null_mut();
    }
    let mut i: i64 = 0;
    while i < size {
        let ch: u32 = match char_size {
            1 => *(data as *const u8).offset(i as isize) as u32,
            2 => *(data as *const u16).offset(i as isize) as u32,
            _ => *(data as *const u32).offset(i as isize),
        };
        i += 1;
        if ch < 0x80 {
            *p = ch as u8;
            p = p.add(1);
        } else if ch < 0x0800 {
            *p = (0xc0 | (ch >> 6)) as u8;
            *p.add(1) = (0x80 | (ch & 0x3f)) as u8;
            p = p.add(2);
        } else if (0xD800..=0xDFFF).contains(&ch) {
            /* انحراف متعمّد: ++C بيرفع الخطأ بعد الرجوع بدل الدوران الأبدي في المرجع */
            if !surrogate_at.is_null() {
                *surrogate_at = i - 1;
            }
            let _ = ustr;
            return null_mut();
        } else if ch < 0x10000 {
            *p = (0xe0 | (ch >> 12)) as u8;
            *p.add(1) = (0x80 | ((ch >> 6) & 0x3f)) as u8;
            *p.add(2) = (0x80 | (ch & 0x3f)) as u8;
            p = p.add(3);
        } else {
            *p = (0xf0 | (ch >> 18)) as u8;
            *p.add(1) = (0x80 | ((ch >> 12) & 0x3f)) as u8;
            *p.add(2) = (0x80 | ((ch >> 6) & 0x3f)) as u8;
            *p.add(3) = (0x80 | (ch & 0x3f)) as u8;
            p = p.add(4);
        }
    }
    p
}

// ---- نقل `unicode_decodeUTF8Impl` (`UStrObject.cpp:2748`) ----
//
// حلقة الفكّ بقت في رست. `STRINGLIB(utf8Decode)` نفسه لسه ++C عبر الجسر
// `alifRustC_utf8DecodeOne`، والكتابة في الكاتب عبر `alifRustUStr_writerWriteChar`
// (المنقولة أصلًا)، وملكية كائنات معالج الأخطاء بتتحرر بـ`alifRustC_xdecref`.

extern "C" {
    fn alifRustC_ustrGetErrorHandler(errors: *const c_char) -> i32;
    fn alifRustC_ustrWriterPrepareKind(w: *mut c_void, kind: i32) -> i32;
    fn alifRustC_ustrDecodeCallErrorHandlerWriter(
        errors: *const c_char,
        error_handler_obj: *mut *mut c_void,
        encoding: *const c_char,
        reason: *const c_char,
        input: *mut *const c_char,
        inend: *mut *const c_char,
        start_in_pos: *mut i64,
        end_in_pos: *mut i64,
        exception_object: *mut *mut c_void,
        in_ptr: *mut *const c_char,
        writer: *mut c_void,
    ) -> i32;
}

/// نتيجة خطوة فكّ واحدة: إما (المحرف، الموضع التالي) أو رمز سبب الخطأ
/// (`0` نهاية بيانات، `1` بايت بداية، `2/3/4` بايت استمرار عند الموضع ١/٢/٣).
/// **الموضع لا يتقدّم عند الخطأ** — نفس ما يفعله ++C.
unsafe fn decode_one_seq(s: *const u8, end: *const u8) -> Result<(u32, *const u8), u32> {
    let ch = *s as u32;
    let rem = end as usize - s as usize;
    if ch < 0x80 {
        return Ok((ch, s.add(1)));
    }
    if ch < 0xE0 {
        if ch < 0xC2 {
            return Err(1);
        }
        if rem < 2 {
            return Err(0);
        }
        let c2 = *s.add(1) as u32;
        if !is_cont(c2 as u8) {
            return Err(2);
        }
        return Ok((((ch & 0x1F) << 6) | (c2 & 0x3F), s.add(2)));
    }
    if ch < 0xF0 {
        if rem < 3 {
            if rem < 2 {
                return Err(0);
            }
            let c2 = *s.add(1) as u32;
            if !is_cont(c2 as u8) || (if c2 < 0xA0 { ch == 0xE0 } else { ch == 0xED }) {
                return Err(2);
            }
            return Err(0);
        }
        let c2 = *s.add(1) as u32;
        let c3 = *s.add(2) as u32;
        if !is_cont(c2 as u8) {
            return Err(2);
        }
        if ch == 0xE0 {
            if c2 < 0xA0 {
                return Err(2);
            }
        } else if ch == 0xED && c2 >= 0xA0 {
            return Err(2);
        }
        if !is_cont(c3 as u8) {
            return Err(3);
        }
        return Ok((((ch & 0x0F) << 12) | ((c2 & 0x3F) << 6) | (c3 & 0x3F), s.add(3)));
    }
    if ch < 0xF5 {
        if rem < 4 {
            if rem < 2 {
                return Err(0);
            }
            let c2 = *s.add(1) as u32;
            if !is_cont(c2 as u8) || (if c2 < 0x90 { ch == 0xF0 } else { ch == 0xF4 }) {
                return Err(2);
            }
            if rem < 3 {
                return Err(0);
            }
            let c3 = *s.add(2) as u32;
            if !is_cont(c3 as u8) {
                return Err(3);
            }
            return Err(0);
        }
        let c2 = *s.add(1) as u32;
        let c3 = *s.add(2) as u32;
        let c4 = *s.add(3) as u32;
        if !is_cont(c2 as u8) {
            return Err(2);
        }
        if ch == 0xF0 {
            if c2 < 0x90 {
                return Err(2);
            }
        } else if ch == 0xF4 && c2 >= 0x90 {
            return Err(2);
        }
        if !is_cont(c3 as u8) {
            return Err(3);
        }
        if !is_cont(c4 as u8) {
            return Err(4);
        }
        return Ok((
            ((ch & 0x07) << 18) | ((c2 & 0x3F) << 12) | ((c3 & 0x3F) << 6) | (c4 & 0x3F),
            s.add(4),
        ));
    }
    Err(1)
}

const DEC_MSG_END: &[u8] = "نهاية بيانات غير صحيحة\0".as_bytes();
const DEC_MSG_START: &[u8] = "خطأ في ثمانية البداية\0".as_bytes();
const DEC_MSG_CONT: &[u8] = "امتداد ثمانيات غير صحيح\0".as_bytes();
const DEC_ENCODING: &[u8] = "utf-8\0".as_bytes();

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_utf8DecodeImpl(
    writer: *mut c_void,
    starts: *const c_char,
    s_in: *const c_char,
    end: *const c_char,
    error_handler: i32,
    errors: *const c_char,
    consumed: *mut i64,
) -> i32 {
    let mut s = s_in;
    let mut start_in_pos: i64 = 0;
    let mut end_in_pos: i64 = 0;
    let mut err_msg: *const c_char = DEC_MSG_END.as_ptr() as *const c_char;
    let mut error_handler_obj: *mut c_void = null_mut();
    let mut exc: *mut c_void = null_mut();
    let mut eh = error_handler;
    let mut rc: i32 = 0;

    'outer: while (s as usize) < (end as usize) {
        match decode_one_seq(s as *const u8, end as *const u8) {
            Ok((ch, next)) => {
                if alifRustUStr_writerWriteChar(writer, ch) < 0 {
                    rc = -1;
                    break 'outer;
                }
                s = next as *const c_char;
                continue;
            }
            Err(code) => match code {
                0 => {
                    if s == end || !consumed.is_null() {
                        break 'outer;
                    }
                    err_msg = DEC_MSG_END.as_ptr() as *const c_char;
                    start_in_pos = s as i64 - starts as i64;
                    end_in_pos = end as i64 - starts as i64;
                }
                1 => {
                    err_msg = DEC_MSG_START.as_ptr() as *const c_char;
                    start_in_pos = s as i64 - starts as i64;
                    end_in_pos = start_in_pos + 1;
                }
                2 => {
                    let b0 = *(s as *const u8);
                    if !consumed.is_null()
                        && b0 == 0xED
                        && (end as i64 - s as i64) == 2
                        && *(s as *const u8).add(1) >= 0xA0
                        && *(s as *const u8).add(1) <= 0xBF
                    {
                        /* بديل مبتور D800-DFFF في آخر المخزن: نهاية صامتة */
                        break 'outer;
                    }
                    err_msg = DEC_MSG_CONT.as_ptr() as *const c_char;
                    start_in_pos = s as i64 - starts as i64;
                    end_in_pos = start_in_pos + 1;
                }
                3 | 4 => {
                    err_msg = DEC_MSG_CONT.as_ptr() as *const c_char;
                    start_in_pos = s as i64 - starts as i64;
                    end_in_pos = start_in_pos + code as i64 - 1;
                }
                _ => {
                    rc = -1;
                    break 'outer;
                }
            },
        }

        if eh == 0 {
            eh = alifRustC_ustrGetErrorHandler(errors);
        }

        match eh {
            /* Alif_Error_Ignore */
            4 => {
                s = (s as i64 + (end_in_pos - start_in_pos)) as *const c_char;
            }
            /* Alif_Error_Replace */
            3 => {
                if alifRustUStr_writerWriteChar(writer, 0xfffd) < 0 {
                    rc = -1;
                    break 'outer;
                }
                s = (s as i64 + (end_in_pos - start_in_pos)) as *const c_char;
            }
            /* Alif_Error_SurrogateEscape */
            2 => {
                if alifRustC_ustrWriterPrepareKind(writer, 2) < 0 {
                    rc = -1;
                    break 'outer;
                }
                let mut i = start_in_pos;
                while i < end_in_pos {
                    let b = *(starts.add(i as usize) as *const u8) as u32;
                    if alifRustUStr_writerWriteChar(writer, b + 0xdc00) < 0 {
                        rc = -1;
                        break 'outer;
                    }
                    i += 1;
                }
                s = (s as i64 + (end_in_pos - start_in_pos)) as *const c_char;
            }
            _ => {
                let mut starts_v = starts;
                let mut end_v = end;
                if alifRustC_ustrDecodeCallErrorHandlerWriter(
                    errors,
                    &mut error_handler_obj,
                    DEC_ENCODING.as_ptr() as *const c_char,
                    err_msg,
                    &mut starts_v,
                    &mut end_v,
                    &mut start_in_pos,
                    &mut end_in_pos,
                    &mut exc,
                    &mut s,
                    writer,
                ) != 0
                {
                    rc = -1;
                    break 'outer;
                }
                if alifRustC_ustrWriterPrepare(writer, end as i64 - s as i64, 127) < 0 {
                    return -1;
                }
            }
        }
    }

    if !consumed.is_null() {
        *consumed = s as i64 - starts as i64;
    }
    alifRustC_xdecref(error_handler_obj as P);
    alifRustC_xdecref(exc as P);
    rc
}

// ---- نقل `unicode_decodeUTF8` (`UStrObject.cpp:2761`) ----
//
// مدخل فكّ UTF-8: حالات صغيرة سريعة، ثم `alifUStr_new` + `ascii_decode`،
// ثم الكاتب على المخزن والحلقة المنقولة. `_alifUStrWriter_initWithBuffer` عبر جسر
// (بلا نسخ منطق: نسختان من منطق الترميز بتفترقان).

extern "C" {
    fn alifRustC_ustrWriterInitWithBuffer(w: *mut c_void, o: P);
    fn alifRustC_ustrWriterFinish(w: *mut c_void) -> *mut c_void;
    fn alifRustC_ustrWriterDealloc(w: *mut c_void);
    fn alifRustC_ustr1ByteData(o: P) -> *mut c_void;
}

const WRITER_BUF_QWORDS: usize = 16;

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_decodeUTF8Entry(
    str_in: *const c_char,
    size: i64,
    error_handler: i32,
    errors: *const c_char,
    consumed: *mut i64,
) -> P {
    if size == 0 {
        if !consumed.is_null() {
            *consumed = 0;
        }
        return alifRustC_ustrEmpty();
    }

    if size == 1 && *(str_in as *const u8) < 128 {
        if !consumed.is_null() {
            *consumed = 1;
        }
        return alifRustC_ustrLatin1Char(*(str_in as *const u8));
    }

    let starts = str_in;
    let end = str_in.add(size as usize);
    let u = alifRustC_ustrNew(size, 127);
    if u.is_null() {
        return null_mut();
    }
    let decoded = alifRustUStr_asciiDecode(
        str_in as *const u8,
        end as *const u8,
        alifRustC_ustr1ByteData(u) as *mut u8,
    );
    if decoded == size {
        if !consumed.is_null() {
            *consumed = size;
        }
        return u;
    }
    let s = str_in.add(decoded as usize);

    let mut wbuf = [0u64; WRITER_BUF_QWORDS];
    let w = wbuf.as_mut_ptr() as *mut u8;
    let o = writer_offsets();
    alifRustC_ustrWriterInitWithBuffer(w as *mut c_void, u);
    *wp::<i64>(w, o.pos) = decoded;

    if alifRustUStr_utf8DecodeImpl(w as *mut c_void, starts, s, end, error_handler, errors, consumed)
        < 0
    {
        alifRustC_ustrWriterDealloc(w as *mut c_void);
        return null_mut();
    }
    alifRustC_ustrWriterFinish(w as *mut c_void) as P
}

// ---- نقل `_alifUStr_asLatin1String` (`UStrObject.cpp:4374`) ----
//
// مسار سريع للنص ذي البايت الواحد (نسخ مباشر إلى ثمانيات)، وإلا المُرمِّز
// العام `uStr_encodeUcs1` بحد 256 عبر جسر.
extern "C" {
    fn alifRustC_ustrEncodeUcs1(o: P, errors: *const c_char, max_char: u32) -> P;
}



// ---- نقل `_alifUStr_encodeUTF32` (`UStrObject.cpp:3252`) ----
//
// الكتابة بعرض ٣٢ بت، وترتيب البايت حسب `byteorder` (0 = BOM أصلي، ١ = -le،
// -1 = -be)، والمحارف البديلة مرفوضة في العروض ٢ و٤. المعالج عبر جسر.

extern "C" {
    fn alifRustCUStr_bytesDataMut(o: P) -> *mut u8;
    fn alifRustCUStr_bytesResize(o: *mut P, n: i64) -> i32;
    fn alifRustCUStr_bytesCheck(o: P) -> i32;
    fn alifRustCUStr_byteArrayCheck(o: P) -> i32;
    fn alifRustCUStr_byteArrayData(o: P) -> *mut u8;
    fn alifRustCUStr_byteArraySize(o: P) -> i64;
}

#[inline]
unsafe fn utf32_read_unit(data: *const u8, kind: i32, i: i64) -> u32 {
    match kind {
        1 => *data.offset(i as isize) as u32,
        2 => *(data as *const u16).offset(i as isize) as u32,
        _ => *(data as *const u32).offset(i as isize),
    }
}

/// `STRINGLIB(utf32Encode)`: يرجّع عدد الوحدات المستهلكة، ويقدّم `out`.
unsafe fn utf32_encode_units(
    data: *const u8,
    kind: i32,
    len: i64,
    out: &mut *mut u32,
    native_ordering: bool,
) -> i64 {
    let mut i: i64 = 0;
    while i < len {
        let ch = utf32_read_unit(data, kind, i);
        if kind > 1 && (0xd800..=0xdfff).contains(&ch) {
            // محرف بديل: نرجع المستهلَك حتى قبله، والنداء بيرفع المعالج.
            return len - (len - i + 1);
        }
        let v = if native_ordering { ch } else { ch.swap_bytes() };
        **out = v;
        *out = (*out).add(1);
        i += 1;
    }
    len
}

/// `_alifUStr_encodeUTF32`: `byteorder` 0 يعني BOM أصلي، ١ يعني -le، -1 يعني -be.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_encodeUTF32(str: P, errors: *const c_char, byteorder: i32) -> P {
    // ALIF_LITTLE_ENDIAN: الترتيب الأصلي هو <= 0
    let native_ordering = byteorder <= 0;
    let kind = alifRustC_ustrKind(str);
    let data = alifRustC_ustrData(str) as *const u8;
    let len = alifRustC_ustrLen(str);

    let nsize = len + if byteorder == 0 { 1 } else { 0 };
    let mut v = alifRustCUStr_bytesFromStringAndSize(core::ptr::null(), nsize * 4);
    if v.is_null() {
        return null_mut();
    }
    let mut out = alifRustCUStr_bytesDataMut(v) as *mut u32;
    if byteorder == 0 {
        *out = 0xFEFF;
        out = out.add(1);
    }
    if len == 0 {
        return v;
    }

    let encoding: *const c_char = if byteorder == -1 {
        c"utf-32-le".as_ptr()
    } else if byteorder == 1 {
        c"utf-32-be".as_ptr()
    } else {
        c"utf-32".as_ptr()
    };

    if kind == 1 {
        utf32_encode_units(data, kind, len, &mut out, native_ordering);
        return v;
    }

    let mut error_handler_obj: *mut c_void = null_mut();
    let mut exc: *mut c_void = null_mut();
    let mut pos: i64 = 0;
    while pos < len {
        pos += utf32_encode_units(
            data.add((pos * kind as i64) as usize),
            kind,
            len - pos,
            &mut out,
            native_ordering,
        );
        if pos == len {
            break;
        }

        let mut newpos: i64 = 0;
        let rep = alifRustCUStr_encodeCallErrorhandler(
            errors,
            &mut error_handler_obj,
            encoding,
            c"surrogates not allowed".as_ptr(),
            str,
            &mut exc,
            pos,
            pos + 1,
            &mut newpos,
        );
        if rep.is_null() {
            return encode32_error(v, rep, error_handler_obj, exc);
        }

        let mut repsize: i64;
        let mut moreunits: i64;
        if alifRustCUStr_bytesCheck(rep) != 0 {
            repsize = alifRustC_bytesSize(rep);
            if repsize & 3 != 0 {
                return encode32_error(v, rep, error_handler_obj, exc);
            }
            moreunits = repsize / 4;
        } else {
            repsize = alifRustC_ustrLen(rep);
            moreunits = repsize;
            if alifRustC_ustrIsAscii(rep) == 0 {
                return encode32_error(v, rep, error_handler_obj, exc);
            }
        }
        moreunits += pos - newpos;
        pos = newpos;

        if moreunits > 0 {
            let base = alifRustCUStr_bytesDataMut(v) as *mut u32;
            let outpos = out.offset_from(base) as i64;
            let size = alifRustC_bytesSize(v);
            if alifRustCUStr_bytesResize(&mut v, size + 4 * moreunits) < 0 {
                return encode32_error(v, rep, error_handler_obj, exc);
            }
            out = (alifRustCUStr_bytesDataMut(v) as *mut u32).offset(outpos as isize);
        }

        if alifRustCUStr_bytesCheck(rep) != 0 {
            core::ptr::copy_nonoverlapping(
                alifRustC_bytesData(rep) as *const u8,
                out as *mut u8,
                repsize as usize,
            );
            out = (out as *mut u8).add(repsize as usize) as *mut u32;
        } else {
            utf32_encode_units(
                alifRustC_ustrData(rep) as *const u8,
                1,
                repsize,
                &mut out,
                native_ordering,
            );
        }
        alifRustC_xdecref(rep);
    }

    let base = alifRustCUStr_bytesDataMut(v);
    let nsize_bytes = (out as *mut u8).offset_from(base) as i64;
    if nsize_bytes != alifRustC_bytesSize(v) {
        alifRustCUStr_bytesResize(&mut v, nsize_bytes);
    }
    if !error_handler_obj.is_null() {
        alifRustC_xdecref(error_handler_obj as P);
    }
    if !exc.is_null() {
        alifRustC_xdecref(exc as P);
    }
    v
}

/// مسار الخطأ: تحرير البديل والمعالج والاستثناء والنتيجة، ثم `nullptr`.
unsafe fn encode32_error(
    v: P,
    rep: P,
    error_handler_obj: *mut c_void,
    exc: *mut c_void,
) -> P {
    if !rep.is_null() {
        alifRustC_xdecref(rep);
    }
    if !error_handler_obj.is_null() {
        alifRustC_xdecref(error_handler_obj as P);
    }
    if !exc.is_null() {
        alifRustC_xdecref(exc as P);
    }
    if !v.is_null() {
        alifRustC_xdecref(v);
    }
    null_mut()
}


// ---- نقل `_alifUStr_encodeUTF16` (`UStrObject.cpp:3551`) ----
//
// الكتابة بعرض ١٦ بت: بايت واحد ⇒ وحدة، و٢/٤ بت ⇒ رفض المحارف البديلة، وما فوق
// `0x10000` ⇒ زوج بديلين. الترتيب حسب `byteorder` (0 = BOM أصلي، سالب = -le،
// موجب = -be).

/// `STRINGLIB(utf16Encode)`: يرجّع عدد الوحدات المستهلكة، ويقدّم `out`.
unsafe fn utf16_encode_units(
    data: *const u8,
    kind: i32,
    len: i64,
    out: &mut *mut u16,
    native_ordering: bool,
) -> i64 {
    let mut i: i64 = 0;
    while i < len {
        let ch = utf32_read_unit(data, kind, i);
        if kind > 1 && (0xd800..=0xdfff).contains(&ch) {
            return len - (len - i + 1);
        }
        if kind == 4 && ch >= 0x10000 {
            let v = ch - 0x10000;
            let hi = (0xd800 + (v >> 10)) as u16;
            let lo = (0xdc00 + (v & 0x3ff)) as u16;
            let (hi, lo) = if native_ordering {
                (hi, lo)
            } else {
                (hi.swap_bytes(), lo.swap_bytes())
            };
            **out = hi;
            *out = (*out).add(1);
            **out = lo;
            *out = (*out).add(1);
        } else {
            let v = if native_ordering {
                ch as u16
            } else {
                (ch as u16).swap_bytes()
            };
            **out = v;
            *out = (*out).add(1);
        }
        i += 1;
    }
    len
}

/// `_alifUStr_encodeUTF16`: `byteorder` 0 يعني BOM أصلي، سالب يعني -le، موجب يعني -be.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_encodeUTF16(str: P, errors: *const c_char, byteorder: i32) -> P {
    // ALIF_LITTLE_ENDIAN: الترتيب الأصلي هو <= 0
    let native_ordering = byteorder <= 0;
    let kind = alifRustC_ustrKind(str);
    let data = alifRustC_ustrData(str) as *const u8;
    let len = alifRustC_ustrLen(str);

    let mut pairs: i64 = 0;
    if kind == 4 {
        let mut i: i64 = 0;
        while i < len {
            if utf32_read_unit(data, kind, i) >= 0x10000 {
                pairs += 1;
            }
            i += 1;
        }
    }
    let nsize = len + pairs + if byteorder == 0 { 1 } else { 0 };
    let mut v = alifRustCUStr_bytesFromStringAndSize(core::ptr::null(), nsize * 2);
    if v.is_null() {
        return null_mut();
    }
    let mut out = alifRustCUStr_bytesDataMut(v) as *mut u16;
    if byteorder == 0 {
        *out = 0xFEFF;
        out = out.add(1);
    }
    if len == 0 {
        return v;
    }

    if kind == 1 {
        utf16_encode_units(data, kind, len, &mut out, native_ordering);
        return v;
    }

    let encoding: *const c_char = if byteorder < 0 {
        c"utf-16-le".as_ptr()
    } else if byteorder > 0 {
        c"utf-16-be".as_ptr()
    } else {
        c"utf-16".as_ptr()
    };

    let mut error_handler_obj: *mut c_void = null_mut();
    let mut exc: *mut c_void = null_mut();
    let mut pos: i64 = 0;
    while pos < len {
        pos += utf16_encode_units(
            data.add((pos * kind as i64) as usize),
            kind,
            len - pos,
            &mut out,
            native_ordering,
        );
        if pos == len {
            break;
        }

        let mut newpos: i64 = 0;
        let rep = alifRustCUStr_encodeCallErrorhandler(
            errors,
            &mut error_handler_obj,
            encoding,
            c"surrogates not allowed".as_ptr(),
            str,
            &mut exc,
            pos,
            pos + 1,
            &mut newpos,
        );
        if rep.is_null() {
            return encode32_error(v, rep, error_handler_obj, exc);
        }

        let mut repsize: i64;
        let mut moreunits: i64;
        if alifRustCUStr_bytesCheck(rep) != 0 {
            repsize = alifRustC_bytesSize(rep);
            if repsize & 1 != 0 {
                return encode32_error(v, rep, error_handler_obj, exc);
            }
            moreunits = repsize / 2;
        } else {
            repsize = alifRustC_ustrLen(rep);
            moreunits = repsize;
            if alifRustC_ustrIsAscii(rep) == 0 {
                return encode32_error(v, rep, error_handler_obj, exc);
            }
        }
        moreunits += pos - newpos;
        pos = newpos;

        if moreunits > 0 {
            let base = alifRustCUStr_bytesDataMut(v) as *mut u16;
            let outpos = out.offset_from(base) as i64;
            let size = alifRustC_bytesSize(v);
            if alifRustCUStr_bytesResize(&mut v, size + 2 * moreunits) < 0 {
                return encode32_error(v, rep, error_handler_obj, exc);
            }
            out = (alifRustCUStr_bytesDataMut(v) as *mut u16).offset(outpos as isize);
        }

        if alifRustCUStr_bytesCheck(rep) != 0 {
            core::ptr::copy_nonoverlapping(
                alifRustC_bytesData(rep) as *const u8,
                out as *mut u8,
                repsize as usize,
            );
            out = (out as *mut u8).add(repsize as usize) as *mut u16;
        } else {
            utf16_encode_units(
                alifRustC_ustrData(rep) as *const u8,
                1,
                repsize,
                &mut out,
                native_ordering,
            );
        }
        alifRustC_xdecref(rep);
    }

    let base = alifRustCUStr_bytesDataMut(v);
    let nsize_bytes = (out as *mut u8).offset_from(base) as i64;
    if nsize_bytes != alifRustC_bytesSize(v) {
        alifRustCUStr_bytesResize(&mut v, nsize_bytes);
    }
    if !error_handler_obj.is_null() {
        alifRustC_xdecref(error_handler_obj as P);
    }
    if !exc.is_null() {
        alifRustC_xdecref(exc as P);
    }
    v
}


// ---- نقل `alifUStr_decodeUStrEscapeInternal` (`UStrObject.cpp:3563`) ----
//
// فكّ هروب النص: \xXX · \uXXXX · \UXXXXXXXX · \OOO الثماني · \N{name} (معطّل) ·
// وثلاث سلوكيات خاصة بألف: `\\` بيضبط راية، و`\س` سطر جديد، و`\ر` نقل-رجعي.

#[repr(C, align(8))]
struct UStrWriterRaw([u8; 96]);

extern "C" {
    fn alifRustCUStr_writerInit(w: *mut c_void);
    fn alifRustCUStr_writerPrepare(w: *mut c_void, length: i64, maxChar: u32) -> i32;
    fn alifRustCUStr_writerSetMinLength(w: *mut c_void, n: i64);
    fn alifRustCUStr_writerPos(w: *mut c_void) -> i64;
    fn alifRustCUStr_writerSetPos(w: *mut c_void, pos: i64);
    fn alifRustCUStr_writerMaxChar(w: *mut c_void) -> u32;
    fn alifRustCUStr_writerWriteUnit(w: *mut c_void, pos: i64, ch: u32);
    fn alifRustCUStr_writerWriteCharInline(w: *mut c_void, ch: u32) -> i32;
    fn alifRustCUStr_writerFinish(w: *mut c_void) -> P;
    fn alifRustCUStr_writerDealloc(w: *mut c_void);
}

/// كتابة محرف مع توسيع الكاتب لو خرج عن سعته.
unsafe fn esc_write_char(w: *mut c_void, ch: u32) -> i32 {
    let pos = alifRustCUStr_writerPos(w);
    if ch <= alifRustCUStr_writerMaxChar(w) {
        alifRustCUStr_writerWriteUnit(w, pos, ch);
        alifRustCUStr_writerSetPos(w, pos + 1);
        0
    } else {
        alifRustCUStr_writerWriteCharInline(w, ch)
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_decodeUStrEscapeInternal(
    str_in: *const c_char,
    size: i64,
    errors: *const c_char,
    consumed: *mut i64,
    first_invalid_escape: *mut *const c_char,
) -> P {
    let mut starts = str_in;
    let mut s = str_in;
    let mut error_handler: *mut c_void = null_mut();
    let mut exc: *mut c_void = null_mut();
    let mut escape = false;

    if !first_invalid_escape.is_null() {
        *first_invalid_escape = core::ptr::null();
    }

    if size == 0 {
        if !consumed.is_null() {
            *consumed = 0;
        }
        return alifRustC_ustrEmpty();
    }

    let mut writer: UStrWriterRaw = core::mem::zeroed();
    let w: *mut c_void = &mut writer as *mut UStrWriterRaw as *mut c_void;
    alifRustCUStr_writerInit(w);
    alifRustCUStr_writerSetMinLength(w, size);
    if alifRustCUStr_writerPrepare(w, size, 127) < 0 {
        return esc_error_path(w, &mut error_handler, &mut exc, true);
    }

    let mut end = str_in.add(size as usize);
    let mut message: *const c_char = core::ptr::null();

    'outer: while s < end {
        let mut c = *s as u8;
        s = s.add(1);
        let mut ch: u32;
        let count: i32;

        if c != b'\\' {
            if esc_write_char(w, c as u32) < 0 {
                return esc_error_path(w, &mut error_handler, &mut exc, true);
            }
            continue;
        }

        let startinpos = s.offset_from(starts) as i64 - 1;
        if s >= end {
            message = c"\\ at end of string".as_ptr();
            // incomplete بلا consumed ⇒ مسار الخطأ
            if !consumed.is_null() {
                *consumed = startinpos;
                break;
            }
            let endinpos0 = s.offset_from(starts) as i64;
            if esc_call_handler(w, errors, &mut error_handler, &mut exc, &mut starts, &mut end,
                                startinpos, endinpos0, message, &mut s) < 0 {
                return esc_error_path(w, &mut error_handler, &mut exc, true);
            }
            continue;
        }
        c = *s as u8;
        s = s.add(1);

        match c {
            b'\n' => continue,
            b'\\' => { if esc_write_char(w, b'\\' as u32) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'\'' => { if esc_write_char(w, b'\'' as u32) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'"' => { if esc_write_char(w, b'"' as u32) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'b' => { if esc_write_char(w, 8) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'f' => { if esc_write_char(w, 12) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b't' => { if esc_write_char(w, 9) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'n' => { if esc_write_char(w, 10) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'r' => { if esc_write_char(w, 13) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'v' => { if esc_write_char(w, 11) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'a' => { if esc_write_char(w, 7) < 0 { return esc_error_path(w, &mut error_handler, &mut exc, true); } }
            b'0'..=b'7' => {
                ch = (c - b'0') as u32;
                if s < end && (b'0'..=b'7').contains(&(*s as u8)) {
                    ch = (ch << 3) + (*s as u8 - b'0') as u32;
                    s = s.add(1);
                    if s < end && (b'0'..=b'7').contains(&(*s as u8)) {
                        ch = (ch << 3) + (*s as u8 - b'0') as u32;
                        s = s.add(1);
                    }
                }
                if ch > 0o377 {
                    if !first_invalid_escape.is_null() && (*first_invalid_escape).is_null() {
                        *first_invalid_escape = s.sub(3);
                    }
                }
                if esc_write_char(w, ch) < 0 {
                    return esc_error_path(w, &mut error_handler, &mut exc, true);
                }
            }
            b'x' | b'u' | b'U' => {
                let (n, msg) = match c {
                    b'x' => (2, c"truncated \\xXX escape".as_ptr()),
                    b'u' => (4, c"truncated \\uXXXX escape".as_ptr()),
                    _ => (8, c"truncated \\UXXXXXXXX escape".as_ptr()),
                };
                message = msg;
                ch = 0;
                let mut left = n;
                while left > 0 {
                    if s >= end {
                        if !consumed.is_null() {
                            *consumed = startinpos;
                            break 'outer;
                        }
                        let endinpos = s.offset_from(starts) as i64;
                        if esc_call_handler(w, errors, &mut error_handler, &mut exc, &mut starts,
                                            &mut end, startinpos, endinpos,
                                            message, &mut s) < 0 {
                            return esc_error_path(w, &mut error_handler, &mut exc, true);
                        }
                        continue 'outer;
                    }
                    let d = *s as u8;
                    ch <<= 4;
                    if d.is_ascii_digit() {
                        ch += (d - b'0') as u32;
                    } else if (b'a'..=b'f').contains(&d) {
                        ch += (d - b'a' + 10) as u32;
                    } else if (b'A'..=b'F').contains(&d) {
                        ch += (d - b'A' + 10) as u32;
                    } else {
                        let endinpos = s.offset_from(starts) as i64;
                        if esc_call_handler(w, errors, &mut error_handler, &mut exc, &mut starts,
                                            &mut end, startinpos, endinpos,
                                            message, &mut s) < 0 {
                            return esc_error_path(w, &mut error_handler, &mut exc, true);
                        }
                        continue 'outer;
                    }
                    s = s.add(1);
                    left -= 1;
                }
                if ch > 0x10FFFF {
                    message = c"illegal Unicode character".as_ptr();
                    let endinpos = s.offset_from(starts) as i64;
                    if esc_call_handler(w, errors, &mut error_handler, &mut exc, &mut starts,
                                        &mut end, startinpos, endinpos,
                                        message, &mut s) < 0 {
                        return esc_error_path(w, &mut error_handler, &mut exc, true);
                    }
                    continue 'outer;
                }
                if ch == 92 {
                    escape = true;
                    continue;
                }
                if ch == 1587 && escape {
                    escape = false;
                    if esc_write_char(w, 10) < 0 {
                        return esc_error_path(w, &mut error_handler, &mut exc, true);
                    }
                    continue;
                }
                if ch == 1585 && escape {
                    escape = false;
                    if esc_write_char(w, 13) < 0 {
                        return esc_error_path(w, &mut error_handler, &mut exc, true);
                    }
                    continue;
                }
                if esc_write_char(w, ch) < 0 {
                    return esc_error_path(w, &mut error_handler, &mut exc, true);
                }
            }
            b'N' => {
                message = c"malformed \\N character escape".as_ptr();
                if s >= end {
                    if !consumed.is_null() {
                        *consumed = startinpos;
                        break 'outer;
                    }
                }
                if *s as u8 == b'{' {
                    s = s.add(1);
                    let start = s;
                    while s < end && *s as u8 != b'}' {
                        s = s.add(1);
                    }
                    if s >= end {
                        if !consumed.is_null() {
                            *consumed = startinpos;
                            break 'outer;
                        }
                    }
                    let namelen = s.offset_from(start) as i64;
                    if namelen > 0 {
                        s = s.add(1);
                        // مسار الأسماء معطّل في ++C (ucnhash غير متاح): يكتب 0xffffffff عبر الكاتب،
                        // فيفشل الكاتب نفسه. نقل المسار كما هو، لا استبداله بخطأ جديد.
                        if namelen <= i32::MAX as i64 {
                            if esc_write_char(w, 0xffff_ffff) < 0 {
                                return esc_error_path(w, &mut error_handler, &mut exc, true);
                            }
                            continue 'outer;
                        }
                        message = c"unknown Unicode character name".as_ptr();
                    }
                }
                let endinpos = s.offset_from(starts) as i64;
                if esc_call_handler(w, errors, &mut error_handler, &mut exc, &mut starts,
                                    &mut end, startinpos, endinpos,
                                    message, &mut s) < 0 {
                    return esc_error_path(w, &mut error_handler, &mut exc, true);
                }
                continue 'outer;
            }
            _ => {
                if !first_invalid_escape.is_null() && (*first_invalid_escape).is_null() {
                    *first_invalid_escape = s.sub(1);
                }
                if esc_write_char(w, b'\\' as u32) < 0 {
                    return esc_error_path(w, &mut error_handler, &mut exc, true);
                }
                if esc_write_char(w, c as u32) < 0 {
                    return esc_error_path(w, &mut error_handler, &mut exc, true);
                }
            }
        }
    }

    if !error_handler.is_null() {
        alifRustC_xdecref(error_handler as P);
    }
    if !exc.is_null() {
        alifRustC_xdecref(exc as P);
    }
    alifRustCUStr_writerFinish(w)
}

/// نداء معالج الأخطاء على الكاتب؛ يرجّع 0 للنجاح و-1 للفشل.
unsafe fn esc_call_handler(
    w: *mut c_void,
    errors: *const c_char,
    error_handler: &mut *mut c_void,
    exc: &mut *mut c_void,
    starts: &mut *const c_char,
    end: &mut *const c_char,
    startinpos: i64,
    endinpos: i64,
    message: *const c_char,
    s: &mut *const c_char,
) -> i32 {
    let mut sp = startinpos;
    let mut ep = endinpos;
    let rc = alifRustC_ustrDecodeCallErrorHandlerWriter(
        errors, error_handler, c"unicodeescape".as_ptr(), message,
        starts, end, &mut sp, &mut ep, exc, s, w,
    );
    if rc != 0 { -1 } else { 0 }
}

/// مسار `onError`: تفريغ الكاتب والمراجع.
unsafe fn esc_error_path(
    w: *mut c_void,
    error_handler: &mut *mut c_void,
    exc: &mut *mut c_void,
    dealloc: bool,
) -> P {
    if dealloc {
        alifRustCUStr_writerDealloc(w);
    }
    if !(*error_handler).is_null() {
        alifRustC_xdecref(*error_handler as P);
    }
    if !(*exc).is_null() {
        alifRustC_xdecref(*exc as P);
    }
    null_mut()
}

// ---- نقل `uStr_encodeUcs1` (`UStrObject.cpp:4207`) ----
//
// المُرمِّز العام: يكتب ما دون `limit` مباشرة، وعلى أول رمز خارج المدى يشغّل
// معالج الخطأ نفسه الذي يشغّله ++C (صيغة `errors`). المساعدات الأربع في ++C
// (`uStr_encodeCallErrorhandler` · `backSlash_replace` · `xmlCharRef_replace` ·
// `raise_encodeException`) تُنادَى عبر جسور، و`AlifBytesWriter` كتلة غير شفّافة.

#[repr(C, align(8))]
struct BytesWriterRaw([u8; 576]);

extern "C" {
    fn alifRustCUStr_encodeCallErrorhandler(
        errors: *const c_char,
        errorHandler: *mut *mut c_void,
        encoding: *const c_char,
        reason: *const c_char,
        unicode: P,
        exc: *mut *mut c_void,
        start: i64,
        end: i64,
        newpos: *mut i64,
    ) -> P;
    fn alifRustCUStr_backslashReplace(
        writer: *mut c_void,
        s: *mut u8,
        unicode: P,
        start: i64,
        end: i64,
    ) -> *mut u8;
    fn alifRustCUStr_xmlCharRefReplace(
        writer: *mut c_void,
        s: *mut u8,
        unicode: P,
        start: i64,
        end: i64,
    ) -> *mut u8;
    fn alifRustCUStr_raiseEncodeException(
        exc: *mut *mut c_void,
        encoding: *const c_char,
        unicode: P,
        start: i64,
        end: i64,
        reason: *const c_char,
    );
    fn alifRustCUStr_bytesWriterPrepare(writer: *mut c_void, s: *mut u8, n: i64) -> *mut u8;
    fn alifRustCUStr_bytesWriterWriteBytes(
        writer: *mut c_void,
        ptr: *mut u8,
        data: *const c_char,
        n: i64,
    ) -> *mut u8;
    fn alifRustCUStr_bytesWriterFinish(writer: *mut c_void, s: *mut u8) -> P;
    fn alifRustCUStr_bytesWriterDealloc(writer: *mut c_void);
    fn alifRustCUStr_bytesWriterSetOverallocate(writer: *mut c_void, v: i32);
    fn alifRustCUStr_bytesWriterAddMinSize(writer: *mut c_void, delta: i64);
    fn alifRustCUStr_bytesFromStringAndSize(s: *const c_char, n: i64) -> P;
}

const EH_UNKNOWN: i32 = 0;
const EH_STRICT: i32 = 1;
const EH_SURROGATE_ESCAPE: i32 = 2;
const EH_REPLACE: i32 = 3;
const EH_IGNORE: i32 = 4;
const EH_BACKSLASH: i32 = 5;
const EH_XML: i32 = 7;
const EH_OTHER: i32 = 8;

/// مسار الخطأ: تفريغ الكاتب والمراجع، ثم `nullptr` — نفس ترتيب `onError` في ++C.
unsafe fn encodeUcs1_error(
    w: *mut c_void,
    rep: *mut c_void,
    error_handler_obj: *mut c_void,
    exc: *mut c_void,
) -> P {
    if !rep.is_null() {
        alifRustC_xdecref(rep as P);
    }
    alifRustCUStr_bytesWriterDealloc(w);
    if !error_handler_obj.is_null() {
        alifRustC_xdecref(error_handler_obj as P);
    }
    if !exc.is_null() {
        alifRustC_xdecref(exc as P);
    }
    null_mut()
}

/// فرع `default` (ومن عنده ينزل `surrogateescape`): نداء المعالج ثم كتابة البديل.
unsafe fn encodeUcs1_call_handler(
    w: *mut c_void,
    s: *mut u8,
    unicode: P,
    errors: *const c_char,
    encoding: *const c_char,
    reason: *const c_char,
    limit: u32,
    size: i64,
    collstart: i64,
    collend: i64,
    error_handler_obj: *mut *mut c_void,
    exc: *mut *mut c_void,
    pos: &mut i64,
    rep_out: *mut P,
) -> *mut u8 {
    let mut newpos: i64 = 0;
    let rep = alifRustCUStr_encodeCallErrorhandler(
        errors,
        error_handler_obj,
        encoding,
        reason,
        unicode,
        exc,
        collstart,
        collend,
        &mut newpos,
    );
    *rep_out = rep;
    if rep.is_null() {
        return null_mut();
    }
    let mut s = s;
    if newpos < collstart {
        alifRustCUStr_bytesWriterSetOverallocate(w, 1);
        s = alifRustCUStr_bytesWriterPrepare(w, s, collstart - newpos);
        if s.is_null() {
            return null_mut();
        }
    } else {
        alifRustCUStr_bytesWriterAddMinSize(w, -(newpos - collstart));
        alifRustCUStr_bytesWriterSetOverallocate(w, if newpos < size { 1 } else { 0 });
    }
    if alifRustC_bytesSize(rep) >= 0 && alifRustC_bytesData(rep).is_null() == false {
        // فرع `ALIFBYTES_CHECK(rep)`: نسخ بايتات النتيجة كما هي.
        let n = alifRustC_bytesSize(rep);
        s = alifRustCUStr_bytesWriterWriteBytes(w, s, alifRustC_bytesData(rep), n);
    } else {
        let ok = if limit == 256 {
            alifRustC_ustrKind(rep) == 1
        } else {
            alifRustC_ustrIsAscii(rep) != 0
        };
        if !ok {
            return null_mut();
        }
        s = alifRustCUStr_bytesWriterWriteBytes(
            w,
            s,
            alifRustC_ustrData(rep) as *const c_char,
            alifRustC_ustrLen(rep),
        );
    }
    if s.is_null() {
        return null_mut();
    }
    *pos = newpos;
    alifRustC_xdecref(rep);
    *rep_out = null_mut();
    s
}

/// `uStr_encodeUcs1`: `limit` 256 يعني latin-1، و128 يعني ascii.
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_encodeUcs1(
    unicode: P,
    errors: *const c_char,
    limit: u32,
) -> P {
    let encoding: *const c_char = if limit == 256 {
        c"latin-1".as_ptr()
    } else {
        c"ascii".as_ptr()
    };
    let reason: *const c_char = if limit == 256 {
        c"الرمز ليس ضمن المدى(256)".as_ptr()
    } else {
        c"الرمز ليس ضمن المدى(128)".as_ptr()
    };

    let size = alifRustC_ustrLen(unicode);
    if size == 0 {
        return alifRustCUStr_bytesFromStringAndSize(core::ptr::null(), 0);
    }

    let mut writer: BytesWriterRaw = core::mem::zeroed();
    let w: *mut c_void = &mut writer as *mut BytesWriterRaw as *mut c_void;
    alifRustC_bytesWriterInit(w);
    let mut s = alifRustC_bytesWriterAlloc(w, size);
    if s.is_null() {
        return null_mut();
    }

    let mut pos: i64 = 0;
    let mut error_handler: i32 = EH_UNKNOWN;
    let mut error_handler_obj: *mut c_void = null_mut();
    let mut exc: *mut c_void = null_mut();
    let mut rep: P = null_mut();

    while pos < size {
        let mut ch = alifRustC_ustrReadChar(unicode, pos);
        if ch < limit {
            *s = ch as u8;
            s = s.add(1);
            pos += 1;
            continue;
        }

        let collstart = pos;
        let mut collend = collstart + 1;
        while collend < size && alifRustC_ustrReadChar(unicode, collend) >= limit {
            collend += 1;
        }
        alifRustCUStr_bytesWriterSetOverallocate(w, if collend < size { 1 } else { 0 });
        if error_handler == EH_UNKNOWN {
            error_handler = alifRustC_ustrGetErrorHandler(errors);
        }
        if error_handler == EH_OTHER {
            // المرجع بيرمي «قام بالإرجاع بدون ضبط خطأ» هنا، وهي رسالة مبتقولش
            // للكاتب إن الحل اسمه `replace`. الرسالة دي بتسمّي المقبول، وبتتبني
            // في مخزن ثابت (لا تخصيص في مسار الخطأ).
            let mut buf = [0u8; 320];
            let mut n = 0usize;
            let push = |buf: &mut [u8; 320], n: &mut usize, bytes: &[u8]| {
                for b in bytes {
                    if *n + 1 < buf.len() {
                        buf[*n] = *b;
                        *n += 1;
                    }
                }
            };
            push(&mut buf, &mut n, "معالج أخطاء غير معروف: '".as_bytes());
            if !errors.is_null() {
                let mut i = 0isize;
                loop {
                    let c = *errors.offset(i) as u8;
                    if c == 0 {
                        break;
                    }
                    if n + 1 < buf.len() {
                        buf[n] = c;
                        n += 1;
                    }
                    i += 1;
                }
            }
            push(&mut buf, &mut n, "' — الأسماء المقبولة: strict · replace · ignore · backslashreplace · surrogatepass · surrogateescape · xmlcharrefreplace".as_bytes());
            buf[n] = 0;
            alifRustC_errSetString(alifRustC_excValueError(), buf.as_ptr() as *const c_char);
            return encodeUcs1_error(w, rep, error_handler_obj, exc);
        }

        match error_handler {
            EH_STRICT => {
                alifRustCUStr_raiseEncodeException(&mut exc, encoding, unicode, collstart, collend, reason);
                return encodeUcs1_error(w, rep, error_handler_obj, exc);
            }
            EH_REPLACE => {
                let mut i = collstart;
                while i < collend {
                    *s = b'?';
                    s = s.add(1);
                    i += 1;
                }
                pos = collend;
            }
            EH_IGNORE => {
                pos = collend;
            }
            EH_BACKSLASH => {
                alifRustCUStr_bytesWriterAddMinSize(w, -(collend - collstart));
                s = alifRustCUStr_backslashReplace(w, s, unicode, collstart, collend);
                if s.is_null() {
                    return encodeUcs1_error(w, rep, error_handler_obj, exc);
                }
                pos = collend;
            }
            EH_XML => {
                alifRustCUStr_bytesWriterAddMinSize(w, -(collend - collstart));
                s = alifRustCUStr_xmlCharRefReplace(w, s, unicode, collstart, collend);
                if s.is_null() {
                    return encodeUcs1_error(w, rep, error_handler_obj, exc);
                }
                pos = collend;
            }
            EH_SURROGATE_ESCAPE => {
                let mut i = collstart;
                while i < collend {
                    ch = alifRustC_ustrReadChar(unicode, i);
                    if ch < 0xdc80 || ch > 0xdcff {
                        break;
                    }
                    *s = (ch - 0xdc00) as u8;
                    s = s.add(1);
                    pos += 1;
                    i += 1;
                }
                if i >= collend {
                    continue;
                }
                // ++C بينزل من هنا على `default` بنفس `collstart` المحدَّث.
                let collstart = pos;
                s = encodeUcs1_call_handler(
                    w, s, unicode, errors, encoding, reason, limit, size, collstart, collend,
                    &mut error_handler_obj, &mut exc, &mut pos, &mut rep,
                );
                if s.is_null() {
                    return encodeUcs1_error(w, rep, error_handler_obj, exc);
                }
            }
            _ => {
                s = encodeUcs1_call_handler(
                    w, s, unicode, errors, encoding, reason, limit, size, collstart, collend,
                    &mut error_handler_obj, &mut exc, &mut pos, &mut rep,
                );
                if s.is_null() {
                    return encodeUcs1_error(w, rep, error_handler_obj, exc);
                }
            }
        }
    }

    if !error_handler_obj.is_null() {
        alifRustC_xdecref(error_handler_obj as P);
    }
    if !exc.is_null() {
        alifRustC_xdecref(exc as P);
    }
    alifRustCUStr_bytesWriterFinish(w, s)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_asLatin1String(unicode: P, errors: *const c_char) -> P {
    if alifRustC_ustrCheck(unicode) == 0 {
        return null_mut();
    }
    if alifRustC_ustrKind(unicode) == 1 {
        return alifRustCUStr_bytesFromStringAndSize(
            alifRustC_ustrData(unicode) as *const c_char,
            alifRustC_ustrLen(unicode),
        );
    }
    alifRustC_ustrEncodeUcs1(unicode, errors, 256)
}

// ---- نقل `alifUStr_decodeASCII` (`UStrObject.cpp:4384`) ----
//
// بايتات ASCII → نص. مسار سريع `ascii_decode`، ثم حلقة على البايتات غير الآسكية
// بأنماط الخطأ الثلاثة (replace / surrogateescape / ignore) ومعالج المستخدم.
const ASCII_MSG: &[u8] = "الرمز ليس في المدى(128)\0".as_bytes();
const ASCII_ENC: &[u8] = "ascii\0".as_bytes();

#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_decodeASCIIEntry(
    s_in: *const c_char,
    size: i64,
    errors: *const c_char,
) -> P {
    if size == 0 {
        return alifRustC_ustrEmpty();
    }
    if size == 1 && *(s_in as *const u8) < 128 {
        return alifRustC_ustrLatin1Char(*(s_in as *const u8));
    }
    let starts = s_in;
    let end = s_in.add(size as usize);
    let u = alifRustC_ustrNew(size, 127);
    if u.is_null() {
        return null_mut();
    }
    let outpos = alifRustUStr_asciiDecode(
        s_in as *const u8,
        end as *const u8,
        alifRustC_ustr1ByteData(u) as *mut u8,
    );
    if outpos == size {
        return u;
    }

    let mut wbuf = [0u64; WRITER_BUF_QWORDS];
    let w = wbuf.as_mut_ptr() as *mut u8;
    let o = writer_offsets();
    alifRustC_ustrWriterInitWithBuffer(w as *mut c_void, u);
    *wp::<i64>(w, o.pos) = outpos;

    let mut p = s_in.add(outpos as usize);
    let mut eh: i32 = 0;
    let mut error_handler_obj: *mut c_void = null_mut();
    let mut exc: *mut c_void = null_mut();
    let mut failed = false;

    while (p as usize) < (end as usize) {
        let c = *(p as *const u8) as u32;
        if c < 128 {
            if alifRustUStr_writerWriteChar(w as *mut c_void, c) < 0 {
                failed = true;
                break;
            }
            p = p.add(1);
            continue;
        }
        if eh == 0 {
            eh = alifRustC_ustrGetErrorHandler(errors);
        }
        match eh {
            /* Replace | SurrogateEscape */
            3 | 2 => {
                if alifRustC_ustrWriterPrepareKind(w as *mut c_void, 2) < 0 {
                    failed = true;
                    break;
                }
                let out = if eh == 3 { 0xfffd } else { c + 0xdc00 };
                if alifRustUStr_writerWriteChar(w as *mut c_void, out) < 0 {
                    failed = true;
                    break;
                }
                p = p.add(1);
            }
            /* Ignore */
            4 => {
                p = p.add(1);
            }
            _ => {
                let mut starts_v = starts;
                let mut end_v = end;
                let mut start_in_pos: i64 = p as i64 - starts as i64;
                let mut end_in_pos: i64 = start_in_pos + 1;
                if alifRustC_ustrDecodeCallErrorHandlerWriter(
                    errors,
                    &mut error_handler_obj,
                    ASCII_ENC.as_ptr() as *const c_char,
                    ASCII_MSG.as_ptr() as *const c_char,
                    &mut starts_v,
                    &mut end_v,
                    &mut start_in_pos,
                    &mut end_in_pos,
                    &mut exc,
                    &mut p,
                    w as *mut c_void,
                ) != 0
                {
                    failed = true;
                    break;
                }
            }
        }
    }

    if failed {
        alifRustC_ustrWriterDealloc(w as *mut c_void);
        alifRustC_xdecref(error_handler_obj as P);
        alifRustC_xdecref(exc as P);
        return null_mut();
    }
    alifRustC_xdecref(error_handler_obj as P);
    alifRustC_xdecref(exc as P);
    alifRustC_ustrWriterFinish(w as *mut c_void) as P
}

// ---- نقل `_alifUStr_asASCIIString` (`UStrObject.cpp:4485`) ----
//
// نص آسكي بالكامل ⇒ ثمانيات مباشرة، وإلا `uStr_encodeUcs1` بحد 128 (يرفع
// `خطأ_ترميز` عبر معالج الخطأ).
#[no_mangle]
pub unsafe extern "C" fn alifRustUStr_asASCIIString(unicode: P, errors: *const c_char) -> P {
    if alifRustC_ustrCheck(unicode) == 0 {
        return null_mut();
    }
    if alifRustC_ustrIsAscii(unicode) != 0 {
        return alifRustCUStr_bytesFromStringAndSize(
            alifRustC_ustrData(unicode) as *const c_char,
            alifRustC_ustrLen(unicode),
        );
    }
    alifRustC_ustrEncodeUcs1(unicode, errors, 128)
}
