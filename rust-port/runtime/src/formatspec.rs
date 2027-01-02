//! محلّل مواصفة التنسيق: `parseInternal_renderFormatSpec`.
//!
//! هذه الشريحة الأولى من `FormatterUStr.cpp`: ما تعنيه المواصفة، وما يُقبل
//! منها وما يُرفض. الباقي - التوزيع بحسب النوع، والكتابة - ما زال في ++C،
//! والحدّ بينهما هو هذه الدالة: تدخل نصًّا ومواصفة، وتخرج `InternalFormatSpec`.
//!
//! المنقول كما هو، بما فيه الرفض الصامت: ثلاثة مسارات في ++C ترجع 0 دون ضبط
//! أي خطأ (المحارف المتبقية بعد النوع، وفاصلة ثم شرطة سفلية، وفاصلة ثانية مع
//! نوع لا يقبل الفواصل). رست يفعل الشيء نفسه عمدًا، انظر
//! `defects/d16_format_spec_silent_failure.txt`: الانحراف هنا يجعل كل مقارنة
//! لاحقة بين البناءين تحمل فرقًا معروفًا يخفي ما بعده.

use core::ffi::{c_char, c_void};
use core::sync::atomic::{AtomicU32, Ordering};

pub type P = *mut c_void;

// قيم LocaleType في ++C هي رموز المحارف نفسها لا ترتيبها: ',' ثم '_' ثم التالي.
const LT_NO_LOCALE: i32 = 0;
const LT_DEFAULT_LOCALE: i32 = ',' as i32;
const LT_UNDERSCORE_LOCALE: i32 = '_' as i32;
const LT_UNDER_FOUR_LOCALE: i32 = LT_UNDERSCORE_LOCALE + 1;

/// مرآة `InternalFormatSpec`.
#[repr(C)]
pub struct Spec {
    pub fill_char: u32,
    pub align: u32,
    pub alternate: i32,
    pub no_neg0: i32,
    pub sign: u32,
    pub width: i64,
    pub thousands: i32,
    pub precision: i64,
    pub type_: u32,
}

extern "C" {
    fn alifRustC_fmtSpecLen(spec: P) -> i64;
    fn alifRustC_fmtSpecUnit(spec: P, i: i64) -> u32;
    fn alifRustC_fmtDecimal(c: u32) -> i32;
    fn alifRustC_fmtLayoutOffsets(out: *mut u64, n: i32) -> i32;
    fn alifRustC_excValueError() -> P;
    fn alifRustC_errSetString(exc: P, msg: *const c_char);
}

static LAYOUT_OK: AtomicU32 = AtomicU32::new(0);

unsafe fn ensure_layout() {
    if LAYOUT_OK.load(Ordering::Relaxed) == 1 {
        return;
    }
    let mut c = [0u64; 10];
    if alifRustC_fmtLayoutOffsets(c.as_mut_ptr(), 10) != 0 {
        eprintln!("[formatspec] فشل قراءة تخطيط ++C");
        std::process::abort();
    }
    let mine: [u64; 10] = [
        core::mem::size_of::<Spec>() as u64,
        core::mem::offset_of!(Spec, fill_char) as u64,
        core::mem::offset_of!(Spec, align) as u64,
        core::mem::offset_of!(Spec, alternate) as u64,
        core::mem::offset_of!(Spec, no_neg0) as u64,
        core::mem::offset_of!(Spec, sign) as u64,
        core::mem::offset_of!(Spec, width) as u64,
        core::mem::offset_of!(Spec, thousands) as u64,
        core::mem::offset_of!(Spec, precision) as u64,
        core::mem::offset_of!(Spec, type_) as u64,
    ];
    for i in 0..10 {
        if c[i] != mine[i] {
            eprintln!("[formatspec] تخطيط غير متوقع عند {i}: ++C {} ورست {}", c[i], mine[i]);
            std::process::abort();
        }
    }
    LAYOUT_OK.store(1, Ordering::Relaxed);
}

#[inline]
fn is_alignment_token(c: u32) -> bool {
    matches!(c, 0x3C | 0x3E | 0x3D | 0x5E)
}

#[inline]
fn is_sign_element(c: u32) -> bool {
    matches!(c, 0x20 | 0x2B | 0x2D)
}

/// `get_integer`: الأرقام تُقرأ بـ`ALIF_USTR_TODECIMAL`، فالأرقام الهندية
/// مقبولة في العرض والدقة كما هي في ++C.
unsafe fn get_integer(spec: P, pos: &mut i64, end: i64, result: &mut i64) -> i32 {
    let mut accumulator: i64 = 0;
    let mut num_digits: i32 = 0;
    let mut p = *pos;
    while p < end {
        let digit = alifRustC_fmtDecimal(alifRustC_fmtSpecUnit(spec, p));
        if digit < 0 {
            break;
        }
        if accumulator > (i64::MAX - digit as i64) / 10 {
            alifRustC_errSetString(
                alifRustC_excValueError(),
                c"تم تمرير الكثير من الأرقام في النص المنسق".as_ptr(),
            );
            *pos = p;
            return -1;
        }
        accumulator = accumulator * 10 + digit as i64;
        p += 1;
        num_digits += 1;
    }
    *pos = p;
    *result = accumulator;
    num_digits
}

/// `parseInternal_renderFormatSpec`: 1 نجاح، 0 رفض (وربما بلا خطأ، كما في ++C).
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_parseSpec(
    _obj: P,
    spec: P,
    start: i64,
    end: i64,
    default_type: u32,
    default_align: u32,
    out: *mut Spec,
) -> i32 {
    ensure_layout();

    let _len = alifRustC_fmtSpecLen(spec);
    let read = |i: i64| alifRustC_fmtSpecUnit(spec, i);
    let mut pos = start;
    let mut align_specified = false;
    let mut fill_char_specified = false;

    let f = &mut *out;
    f.fill_char = ' ' as u32;
    f.align = default_align;
    f.alternate = 0;
    f.no_neg0 = 0;
    f.sign = 0;
    f.width = -1;
    f.thousands = LT_NO_LOCALE;
    f.precision = -1;
    f.type_ = default_type;

    if end - pos >= 2 && is_alignment_token(read(pos + 1)) {
        f.align = read(pos + 1);
        f.fill_char = read(pos);
        fill_char_specified = true;
        align_specified = true;
        pos += 2;
    } else if end - pos >= 1 && is_alignment_token(read(pos)) {
        f.align = read(pos);
        align_specified = true;
        pos += 1;
    }

    if end - pos >= 1 && is_sign_element(read(pos)) {
        f.sign = read(pos);
        pos += 1;
    }

    if end - pos >= 1 && read(pos) == 'z' as u32 {
        f.no_neg0 = 1;
        pos += 1;
    }

    if end - pos >= 1 && read(pos) == '#' as u32 {
        f.alternate = 1;
        pos += 1;
    }

    if !fill_char_specified && end - pos >= 1 && read(pos) == '0' as u32 {
        f.fill_char = '0' as u32;
        if !align_specified && default_align == '>' as u32 {
            f.align = '=' as u32;
        }
        pos += 1;
    }

    let mut width: i64 = 0;
    let consumed = get_integer(spec, &mut pos, end, &mut width);
    if consumed == -1 {
        return 0;
    }
    f.width = if consumed == 0 { -1 } else { width };

    if end - pos != 0 && read(pos) == ',' as u32 {
        f.thousands = LT_DEFAULT_LOCALE;
        pos += 1;
    }
    if end - pos != 0 && read(pos) == '_' as u32 {
        if f.thousands != LT_NO_LOCALE {
            // invalid_commaAndUnderscore(): معلَّق في ++C، والرفض بلا خطأ كما هو.
            return 0;
        }
        f.thousands = LT_UNDERSCORE_LOCALE;
        pos += 1;
    }
    if end - pos != 0 && read(pos) == ',' as u32 {
        if f.thousands == LT_UNDERSCORE_LOCALE {
            return 0;
        }
    }

    if end - pos != 0 && read(pos) == '.' as u32 {
        pos += 1;
        let mut precision: i64 = 0;
        let consumed = get_integer(spec, &mut pos, end, &mut precision);
        if consumed == -1 {
            return 0;
        }
        if consumed == 0 {
            alifRustC_errSetString(
                alifRustC_excValueError(),
                c"قيمة معرف التنسيق مفقودة".as_ptr(),
            );
            return 0;
        }
        f.precision = precision;
    }

    if end - pos > 1 {
        // ++C يبني النص هنا ليضعه في رسالة معلَّقة، ثم يحرّره ويرجع 0 بلا خطأ.
        return 0;
    }

    if end - pos == 1 {
        f.type_ = read(pos);
        pos += 1;
    }

    if f.thousands != LT_NO_LOCALE {
        match char::from_u32(f.type_).unwrap_or('\0') {
            'ف' | 'ه' | 'ط' | 'ع' | '%' | '\0' => {}
            'ث' | 'م' | 'س' => {
                if f.thousands == LT_UNDERSCORE_LOCALE {
                    f.thousands = LT_UNDER_FOUR_LOCALE;
                } else {
                    return 0;
                }
            }
            _ => return 0,
        }
    }

    1
}

// ---- التوزيع، وعرض النص ----
//
// `_alifUStr_formatAdvancedWriter` و`format_stringInternal` و`calc_padding`.
// المخزن `AlifUStrWriter` يبقى في ++C ويُدار بجسور: رست لا يعرف تخطيطه، ولا
// يحتاج أن يعرفه.

extern "C" {
    fn alifRustC_fmtIsExactStr(o: P) -> i32;
    fn alifRustC_fmtWriteStr(writer: P, o: P) -> i32;
    fn alifRustC_fmtFormatObj(o: P, writer: P) -> i32;
    fn alifRustC_fmtUnknownType(t: u32, o: P);
    fn alifRustC_fmtWriterMaxChar(writer: P) -> u32;
    fn alifRustC_fmtWriterPrepare(writer: P, total: i64, maxchar: u32) -> i32;
    fn alifRustC_fmtFillPadding(writer: P, nchars: i64, fill: u32, lpad: i64, rpad: i64) -> i32;
    fn alifRustC_fmtFastCopyChars(writer: P, value: P, len: i64);
    fn alifRustC_fmtWriterAdvance(writer: P, delta: i64);
    fn alifRustC_fmtStrMaxCharValue(o: P) -> u32;
    fn alifRustC_fmtDecodeDigits(o: P) -> P;
    fn alifRustC_fmtFindMaxChar(o: P, start: i64, end: i64) -> u32;
}

/// `calc_padding`: كم حشو على اليسار وعلى اليمين، والطول الكلي.
fn calc_padding(nchars: i64, width: i64, align: u32) -> (i64, i64, i64) {
    let total = if width >= 0 { nchars.max(width) } else { nchars };
    let lpad = match align {
        0x3E => total - nchars,        // '>'
        0x5E => (total - nchars) / 2,  // '^'
        _ => 0,                        // '<' أو '='
    };
    (lpad, total - nchars - lpad, total)
}

unsafe fn set_value_error(msg: &core::ffi::CStr) -> i32 {
    alifRustC_errSetString(alifRustC_excValueError(), msg.as_ptr());
    0
}

/// `format_stringInternal`: الإشارة والبديل و`=` ممنوعة على النص.
unsafe fn format_string_internal(value: P, f: &Spec, writer: P) -> i32 {
    let len0 = alifRustC_fmtSpecLen(value);

    if f.sign != 0 {
        return if f.sign == 0x20 {
            set_value_error(c"المسافة غير مسموح بها في محدد التنسيق النصي") - 1
        } else {
            set_value_error(c"الإشارة غير مسموح بها في محدد التنسيق النصي") - 1
        };
    }
    if f.no_neg0 != 0 {
        return set_value_error(c"الصفر السالب القسري (ز) غير مسموح به في محدد التنسيق النصي") - 1;
    }
    if f.alternate != 0 {
        return set_value_error(c"الشكل البديل (#) غير مسموح به في محدد التنسيق النصي") - 1;
    }
    if f.align == 0x3D {
        return set_value_error(c"'=' المحاذاة باستخدام غير مسموح بها في محدد التنسيق النصي") - 1;
    }

    if (f.width == -1 || f.width <= len0) && (f.precision == -1 || f.precision >= len0) {
        return alifRustC_fmtWriteStr(writer, value);
    }

    let mut len = len0;
    if f.precision >= 0 && len >= f.precision {
        len = f.precision;
    }

    let (lpad, rpad, total) = calc_padding(len, f.width, f.align);

    let mut maxchar = alifRustC_fmtWriterMaxChar(writer);
    if lpad != 0 || rpad != 0 {
        maxchar = maxchar.max(f.fill_char);
    }
    if alifRustC_fmtStrMaxCharValue(value) > maxchar {
        maxchar = maxchar.max(alifRustC_fmtFindMaxChar(value, 0, len));
    }

    if alifRustC_fmtWriterPrepare(writer, total, maxchar) == -1 {
        return -1;
    }

    let mut result = alifRustC_fmtFillPadding(writer, len, f.fill_char, lpad, rpad);
    if result == -1 {
        return result;
    }

    if len != 0 {
        alifRustC_fmtFastCopyChars(writer, value, len);
    }
    alifRustC_fmtWriterAdvance(writer, len + rpad);
    result = 0;
    result
}

/// `_alifUStr_formatAdvancedWriter`: المدخل الذي يناديه `__تنسيق__`.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_stringWriter(
    writer: P,
    obj: P,
    spec: P,
    start: i64,
    end: i64,
) -> i32 {
    ensure_layout();

    // مواصفة فارغة تعني str(obj).
    if start == end {
        if alifRustC_fmtIsExactStr(obj) != 0 {
            return alifRustC_fmtWriteStr(writer, obj);
        }
        return alifRustC_fmtFormatObj(obj, writer);
    }

    let mut f: Spec = core::mem::zeroed();
    if alifRustFormat_parseSpec(obj, spec, start, end, 's' as u32, '<' as u32, &mut f) == 0 {
        return -1;
    }

    match char::from_u32(f.type_).unwrap_or('\0') {
        's' => format_string_internal(obj, &f, writer),
        _ => {
            alifRustC_fmtUnknownType(f.type_, obj);
            -1
        }
    }
}

// ---- مدخل الأعداد الصحيحة ----
//
// `_alifLong_formatAdvancedWriter`: المواصفة الفارغة، ثم المحلّل بقيمتَي 'ع'
// و'>'، ثم خريطة الحروف العربية إلى اللاتينية، ثم التوزيع. الجوهر الرقمي -
// `format_longInternal` و`fill_number` ومعلومات اللغة - ما زال في ++C، ويُنادَى
// بجسر: هذا مدخل الشريحة، لا الشريحة كلها.

extern "C" {
    fn alifRustC_fmtLongExact(o: P) -> i32;
    fn alifRustC_fmtLongWriter(writer: P, o: P, base: i32, alternate: i32) -> i32;
    fn alifRustC_fmtLongInternal(o: P, f: *const Spec, writer: P) -> i32;
}

/// `_alifLong_formatAdvancedWriter`.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_longWriter(
    writer: P,
    obj: P,
    spec: P,
    start: i64,
    end: i64,
) -> i32 {
    ensure_layout();

    if start == end {
        if alifRustC_fmtLongExact(obj) != 0 {
            return alifRustC_fmtLongWriter(writer, obj, 10, 0);
        }
        return alifRustC_fmtFormatObj(obj, writer);
    }

    let mut f: Spec = core::mem::zeroed();
    if alifRustFormat_parseSpec(obj, spec, start, end, 'ع' as u32, '>' as u32, &mut f) == 0 {
        return -1;
    }

    // الحروف العربية إلى اللاتينية، كما في ++C.
    f.type_ = match char::from_u32(f.type_).unwrap_or('\0') {
        'ث' => 'b' as u32,
        'ز' => 'c' as u32,
        'ع' => 'd' as u32,
        'م' => 'o' as u32,
        'س' => 'x' as u32,
        'ر' => 'n' as u32,
        'ه' => 'e' as u32,
        'ف' => 'f' as u32,
        'ط' => 'g' as u32,
        // الحروف اللاتينية مقبولة: المرجع القانوني (7ec2ace6) بيقبل
        // d · o · b · x · e · f · g · % على الصحيح، والقياس على الستّة اللي
        // كانت دَينًا أثبته. التوزيع تحت بيتصرّف فيها.
        other if matches!(other, 'b' | 'c' | 'd' | 'o' | 'x' | 'n' | 'e' | 'f' | 'g' | '%') => {
            other as u32
        }
        other => {
            alifRustC_fmtUnknownType(other as u32, obj);
            return -1;
        }
    };

    match char::from_u32(f.type_).unwrap_or('\0') {
        'b' | 'c' | 'd' | 'o' | 'x' | 'n' => alifRustC_fmtLongInternal(obj, &f, writer),
        'e' | 'f' | 'g' | '%' => alifRustFormat_formatFloatInternalFromObj(obj, &f, writer),
        _ => {
            alifRustC_fmtUnknownType(f.type_, obj);
            -1
        }
    }
}

// ---- معلومات اللغة: get_localeInfo ----
//
// الجدول كله في رست: النقطة، والفاصلة أو الشرطة السفلية، وسلاسل التجميع "\3"
// و"\4"، وبلا تجميع. المسار الوحيد الذي يقرأ مكتبة النظام هو LT_CURRENT_LOCALE،
// ويبقى في ++C خلف جسر واحد: `localeconv` نداء libc، و`_alif_getLocaleConvNumeric`
// يبدّل LC_CTYPE مؤقتًا لفكّ ترميز الفاصل. `free_localeInfo` يبقى في ++C أيضًا،
// فهو ثلاث عمليات عدّ مراجع على البنية نفسها.
//
// قيمة LT_CURRENT_LOCALE هي 97 لا 5: القيم رموز محارف لا ترتيب.

/// مرآة `LocaleInfo` في ++C. الإزاحات تُقرأ من ++C قبل أول استعمال.
#[repr(C)]
pub struct LocaleInfo {
    pub decimal_point: P,
    pub thousands_sep: P,
    pub grouping: *const u8,
    pub grouping_buffer: *mut c_void,
}

static LOCALE_LAYOUT_OK: AtomicU32 = AtomicU32::new(0);

unsafe fn ensure_locale_layout() {
    if LOCALE_LAYOUT_OK.load(Ordering::Relaxed) == 1 {
        return;
    }
    let mut c = [0u64; 5];
    if alifRustC_fmtLocaleLayoutOffsets(c.as_mut_ptr(), 5) != 0 {
        eprintln!("[formatspec] فشل قراءة تخطيط LocaleInfo من ++C");
        std::process::abort();
    }
    let mine: [u64; 5] = [
        core::mem::size_of::<LocaleInfo>() as u64,
        core::mem::offset_of!(LocaleInfo, decimal_point) as u64,
        core::mem::offset_of!(LocaleInfo, thousands_sep) as u64,
        core::mem::offset_of!(LocaleInfo, grouping) as u64,
        core::mem::offset_of!(LocaleInfo, grouping_buffer) as u64,
    ];
    if c != mine {
        eprintln!("[formatspec] تخطيط LocaleInfo في رست لا يطابق ++C");
        std::process::abort();
    }
    LOCALE_LAYOUT_OK.store(1, Ordering::Relaxed);
}

// سلاسل التجميع كما في ++C: بايتان "\3" و"\4" (العدد ثم صفر ينتهي)، وبلا
// تجميع بايت واحد CHAR_MAX (127) بلا صفر بعده.
static GROUP_THREE: [u8; 2] = [3, 0];
static GROUP_FOUR: [u8; 2] = [4, 0];
static NO_GROUPING: [u8; 1] = [127];

/// `get_localeInfo`. يملأ بنية ++C في مكانها، ويعيد 0 أو -1.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_getLocaleInfo(kind: i32, locale: *mut c_void) -> i32 {
    ensure_locale_layout();
    let li = &mut *(locale as *mut LocaleInfo);
    match kind {
        LT_CURRENT_LOCALE => return alifRustC_fmtLocaleCurrent(locale),
        LT_DEFAULT_LOCALE | LT_UNDERSCORE_LOCALE | LT_UNDER_FOUR_LOCALE => {
            li.decimal_point = alifRustC_fmtFromOrdinal('.' as i64);
            let sep = if kind == LT_DEFAULT_LOCALE { ',' } else { '_' };
            li.thousands_sep = alifRustC_fmtFromOrdinal(sep as i64);
            if li.decimal_point.is_null() || li.thousands_sep.is_null() {
                return -1;
            }
            li.grouping = if kind != LT_UNDER_FOUR_LOCALE {
                GROUP_THREE.as_ptr()
            } else {
                GROUP_FOUR.as_ptr()
            };
        }
        LT_NO_LOCALE => {
            li.decimal_point = alifRustC_fmtFromOrdinal('.' as i64);
            li.thousands_sep = alifRustC_fmtEmptyStr();
            if li.decimal_point.is_null() || li.thousands_sep.is_null() {
                return -1;
            }
            li.grouping = NO_GROUPING.as_ptr();
        }
        // ++C: switch بلا default، فقيمة مجهولة تترك البنية كما هي وتنجح.
        _ => {}
    }
    0
}

// ---- حساب العرض: calc_numberWidths ----
//
// الحساب كله في رست: الأرقام والبادئة والإشارة والحشو والمحاذاة والعرض الأدنى.
// التجميع نفسه (`_alifUStr_insertThousandsGrouping`) ما زال في ++C خلف جسر،
// لأنه يعمل على الكاتب والسلاسل، وهو موضع شريحة التجميع لا هذه.

/// مرآة `NumberFieldWidths` في ++C. الإزاحات تُقرأ من ++C قبل أول استعمال.
#[repr(C)]
pub struct NumberFieldWidths {
    pub n_l_padding: i64,
    pub n_prefix: i64,
    pub n_s_padding: i64,
    pub n_r_padding: i64,
    pub sign: i8,
    pub n_sign: i64,
    pub n_grouped_digits: i64,
    pub n_decimal: i64,
    pub n_remainder: i64,
    pub n_digits: i64,
    pub n_min_width: i64,
}

static NFW_LAYOUT_OK: AtomicU32 = AtomicU32::new(0);

unsafe fn ensure_nfw_layout() {
    if NFW_LAYOUT_OK.load(Ordering::Relaxed) == 1 {
        return;
    }
    let mut c = [0u64; 12];
    if alifRustC_fmtNfwLayoutOffsets(c.as_mut_ptr(), 12) != 0 {
        eprintln!("[formatspec] فشل قراءة تخطيط NumberFieldWidths من ++C");
        std::process::abort();
    }
    let mine: [u64; 12] = [
        core::mem::size_of::<NumberFieldWidths>() as u64,
        core::mem::offset_of!(NumberFieldWidths, n_l_padding) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_prefix) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_s_padding) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_r_padding) as u64,
        core::mem::offset_of!(NumberFieldWidths, sign) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_sign) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_grouped_digits) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_decimal) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_remainder) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_digits) as u64,
        core::mem::offset_of!(NumberFieldWidths, n_min_width) as u64,
    ];
    if c != mine {
        eprintln!("[formatspec] تخطيط NumberFieldWidths في رست لا يطابق ++C");
        std::process::abort();
    }
    NFW_LAYOUT_OK.store(1, Ordering::Relaxed);
}

/// `calc_numberWidths`.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_calcNumberWidths(
    spec: *mut c_void,
    n_prefix: i64,
    sign_char: u32,
    n_start: i64,
    n_end: i64,
    n_remainder: i64,
    has_decimal: i32,
    locale: *mut c_void,
    format: *const Spec,
    maxchar: *mut u32,
) -> i64 {
    ensure_nfw_layout();
    let s = &mut *(spec as *mut NumberFieldWidths);
    let f = &*format;
    let li = &*(locale as *const LocaleInfo);

    s.n_digits = n_end - n_start - n_remainder - if has_decimal != 0 { 1 } else { 0 };
    s.n_l_padding = 0;
    s.n_prefix = n_prefix;
    s.n_decimal = if has_decimal != 0 { alifRustC_fmtLen(li.decimal_point) } else { 0 };
    s.n_remainder = n_remainder;
    s.n_s_padding = 0;
    s.n_r_padding = 0;
    s.sign = 0;
    s.n_sign = 0;

    match char::from_u32(f.sign).unwrap_or('\0') {
        '+' => {
            s.n_sign = 1;
            s.sign = if sign_char == '-' as u32 { b'-' as i8 } else { b'+' as i8 };
        }
        ' ' => {
            s.n_sign = 1;
            s.sign = if sign_char == '-' as u32 { b'-' as i8 } else { b' ' as i8 };
        }
        _ => {
            if sign_char == '-' as u32 {
                s.n_sign = 1;
                s.sign = b'-' as i8;
            }
        }
    }

    let n_non_digit_non_padding = s.n_sign + s.n_prefix + s.n_decimal + s.n_remainder;

    if f.fill_char == '0' as u32 && f.align == '=' as u32 {
        s.n_min_width = f.width - n_non_digit_non_padding;
    } else {
        s.n_min_width = 0;
    }

    if s.n_digits == 0 {
        s.n_grouped_digits = 0;
    } else {
        let mut grouping_maxchar: u32 = 0;
        s.n_grouped_digits = alifRustFormat_insertGrouping(
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
            0,
            s.n_digits,
            s.n_min_width,
            li.grouping,
            li.thousands_sep,
            &mut grouping_maxchar,
        );
        if s.n_grouped_digits == -1 {
            return -1;
        }
        if grouping_maxchar > *maxchar {
            *maxchar = grouping_maxchar;
        }
    }

    let n_padding = f.width - (n_non_digit_non_padding + s.n_grouped_digits);
    if n_padding > 0 {
        match char::from_u32(f.align).unwrap_or('\0') {
            '<' => s.n_r_padding = n_padding,
            '^' => {
                s.n_l_padding = n_padding / 2;
                s.n_r_padding = n_padding - s.n_l_padding;
            }
            '=' => s.n_s_padding = n_padding,
            '>' => s.n_l_padding = n_padding,
            // ++C: ALIF_UNREACHABLE هنا، فالمحاذاة تُقرأ قبلها دائمًا.
            _ => {}
        }
    }

    if s.n_l_padding != 0 || s.n_s_padding != 0 || s.n_r_padding != 0 {
        if f.fill_char > *maxchar {
            *maxchar = f.fill_char;
        }
    }

    if s.n_decimal != 0 {
        let dm = alifRustC_fmtMaxCharOf(li.decimal_point);
        if dm > *maxchar {
            *maxchar = dm;
        }
    }

    s.n_l_padding + s.n_sign + s.n_prefix + s.n_s_padding + s.n_grouped_digits
        + s.n_decimal + s.n_remainder + s.n_r_padding
}

// ---- التجميع: insertThousandsGrouping ----
//
// الخوارزمية كاملة في رست: مولّد عروض التجميع (`GroupGenerator`)، وملء الأصفار
// والفاصل والأرقام، وحساب الطول النهائي. الكتابة الأولية تبقى في ++C خلف
// الجسور نفسها التي يستعملها `fill_number`. ودالة ++C
// `_alifUStr_insertThousandsGrouping` تبقى كما هي للمرجع: هذه الشريحة لا تلمس
// UStrObject.cpp، فمسار ++C لم يتغيّر.

struct GroupGenerator {
    grouping: *const u8,
    previous: i64,
    i: i64,
}

/// `groupGenerator_next`: العرض التالي، أو 0 عند النهاية.
unsafe fn group_generator_next(g: &mut GroupGenerator) -> i64 {
    let ch = *g.grouping.offset(g.i as isize) as i8 as i64;
    if ch == 0 {
        return g.previous;
    }
    if ch == 127 {
        return 0;
    }
    g.previous = ch;
    g.i += 1;
    ch
}

unsafe fn grouping_fill(writer: P, buffer_pos: &mut i64, digits: P, digits_pos: &mut i64,
                        n_chars: i64, n_zeros: i64, sep: P, sep_len: i64, maxchar: *mut u32) {
    if writer.is_null() {
        if *maxchar == 127 && !sep.is_null() {
            let m = alifRustC_fmtMaxCharOf(sep);
            if m > *maxchar {
                *maxchar = m;
            }
        }
        return;
    }
    if !sep.is_null() {
        *buffer_pos -= sep_len;
        alifRustC_fmtCopyAt(writer, *buffer_pos, sep, 0, sep_len);
    }
    *buffer_pos -= n_chars;
    *digits_pos -= n_chars;
    alifRustC_fmtCopyAt(writer, *buffer_pos, digits, *digits_pos, n_chars);
    if n_zeros != 0 {
        *buffer_pos -= n_zeros;
        alifRustC_fmtFillAt(writer, *buffer_pos, n_zeros, '0' as u32);
    }
}

/// `_alifUStr_insertThousandsGrouping`.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_insertGrouping(
    writer: P,
    n_buffer: i64,
    digits: P,
    d_pos: i64,
    n_digits: i64,
    min_width: i64,
    grouping: *const u8,
    thousands_sep: P,
    maxchar: *mut u32,
) -> i64 {
    let mut min_width = if min_width < 0 { 0 } else { min_width };
    let mut count: i64 = 0;
    let mut use_separator = false;
    let mut remaining = n_digits;
    let mut g = GroupGenerator { grouping, previous: 0, i: 0 };
    let sep_len = if thousands_sep.is_null() { 0 } else { alifRustC_fmtLen(thousands_sep) };
    let mut digits_pos = d_pos + n_digits;
    let mut buffer_pos = if writer.is_null() {
        n_buffer
    } else {
        alifRustC_fmtWriterPos(writer) + n_buffer
    };

    if writer.is_null() {
        *maxchar = 127;
    }

    let mut loop_broken = false;
    loop {
        let raw = group_generator_next(&mut g);
        if raw <= 0 {
            break;
        }
        let cap = if remaining > min_width { remaining } else { min_width };
        let cap = if cap > 1 { cap } else { 1 };
        let len = if raw < cap { raw } else { cap };
        let n_zeros = if len - remaining > 0 { len - remaining } else { 0 };
        let n_chars = {
            let m = if remaining < len { remaining } else { len };
            if m > 0 { m } else { 0 }
        };

        count += (if use_separator { sep_len } else { 0 }) + n_zeros + n_chars;

        let sep = if use_separator { thousands_sep } else { core::ptr::null_mut() };
        grouping_fill(writer, &mut buffer_pos, digits, &mut digits_pos, n_chars, n_zeros, sep,
                      sep_len, maxchar);

        use_separator = true;
        remaining -= n_chars;
        min_width -= len;

        if remaining <= 0 && min_width <= 0 {
            loop_broken = true;
            break;
        }
        min_width -= sep_len;
    }

    if !loop_broken {
        let cap = if remaining > min_width { remaining } else { min_width };
        let len = if cap > 1 { cap } else { 1 };
        let n_zeros = if len - remaining > 0 { len - remaining } else { 0 };
        let n_chars = {
            let m = if remaining < len { remaining } else { len };
            if m > 0 { m } else { 0 }
        };
        count += (if use_separator { sep_len } else { 0 }) + n_zeros + n_chars;
        let sep = if use_separator { thousands_sep } else { core::ptr::null_mut() };
        grouping_fill(writer, &mut buffer_pos, digits, &mut digits_pos, n_chars, n_zeros, sep,
                      sep_len, maxchar);
    }

    count
}

// ---- الكتابة: fill_number ----
//
// الترتيب كله في رست: الحشو الأيسر، الإشارة، البادئة (ورفعها إلى كبير إن طُلب)،
// حشو الإشارة، الأرقام مع التجميع، ثم الفاصلة والباقي والحشو الأيمن. الكتابة
// نفسها - `fastFill` و`fastCopyCharacters` وقراءة وحدة وكتابتها - تبقى في ++C
// خلف جسور، لأنها تعمل على بنية الكاتب ومخزنه لا على حساب التنسيق.

extern "C" {
    fn alifRustC_fmtFillAt(writer: P, pos: i64, n: i64, fill: u32);
    fn alifRustC_fmtCopyAt(writer: P, pos: i64, src: P, srcStart: i64, n: i64);
    fn alifRustC_fmtWriteAt(writer: P, pos: i64, c: u32);
    fn alifRustUStr_writerWriteBytesAt(writer: P, pos: i64, bytes: *const u8, len: i64);
    fn alifRustC_fmtReadAt(writer: P, pos: i64) -> u32;
    fn alifRustC_fmtToUpperChar(c: u32) -> u32;
    fn alifRustC_fmtWriterPos(writer: P) -> i64;
    fn alifRustC_fmtSetWriterPos(writer: P, pos: i64);
    fn alifRustC_fmtSetSystemError(msg: *const c_char);
}

/// `fill_number`.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_fillNumber(
    writer: P,
    spec: *const c_void,
    digits: P,
    d_start: i64,
    prefix: P,
    p_start: i64,
    fill_char: u32,
    locale: *mut c_void,
    toupper: i32,
) -> i32 {
    let s = &*(spec as *const NumberFieldWidths);
    let li = &*(locale as *const LocaleInfo);
    let mut d_pos = d_start;
    let mut pos = alifRustC_fmtWriterPos(writer);

    if s.n_l_padding != 0 {
        alifRustC_fmtFillAt(writer, pos, s.n_l_padding, fill_char);
        pos += s.n_l_padding;
    }
    if s.n_sign == 1 {
        alifRustC_fmtWriteAt(writer, pos, s.sign as u8 as u32);
        pos += 1;
    }
    if s.n_prefix != 0 {
        alifRustC_fmtCopyAt(writer, pos, prefix, p_start, s.n_prefix);
        if toupper != 0 {
            let mut t = 0;
            while t < s.n_prefix {
                let c = alifRustC_fmtToUpperChar(alifRustC_fmtReadAt(writer, pos + t));
                alifRustC_fmtWriteAt(writer, pos + t, c);
                t += 1;
            }
        }
        pos += s.n_prefix;
    }
    if s.n_s_padding != 0 {
        alifRustC_fmtFillAt(writer, pos, s.n_s_padding, fill_char);
        pos += s.n_s_padding;
    }

    if s.n_digits != 0 {
        // التجميع يكتب عند موضع الكاتب لا عند موضع محلي، وهو يتقدّم بنفسه.
        alifRustC_fmtSetWriterPos(writer, pos);
        let r = alifRustFormat_insertGrouping(writer, s.n_grouped_digits, digits, d_pos, s.n_digits,
                                              s.n_min_width, li.grouping, li.thousands_sep,
                                              core::ptr::null_mut());
        if r == -1 {
            return -1;
        }
        pos = alifRustC_fmtWriterPos(writer);
        d_pos += s.n_digits;
    }
    if toupper != 0 {
        let mut t = 0;
        while t < s.n_grouped_digits {
            let c = alifRustC_fmtToUpperChar(alifRustC_fmtReadAt(writer, pos + t));
            if c > 127 {
                alifRustC_fmtSetSystemError(c"non-ascii grouped digit".as_ptr());
                return -1;
            }
            alifRustC_fmtWriteAt(writer, pos + t, c);
            t += 1;
        }
    }
    pos += s.n_grouped_digits;

    if s.n_decimal != 0 {
        alifRustC_fmtCopyAt(writer, pos, li.decimal_point, 0, s.n_decimal);
        pos += s.n_decimal;
        d_pos += 1;
    }
    if s.n_remainder != 0 {
        alifRustC_fmtCopyAt(writer, pos, digits, d_pos, s.n_remainder);
        pos += s.n_remainder;
    }
    if s.n_r_padding != 0 {
        alifRustC_fmtFillAt(writer, pos, s.n_r_padding, fill_char);
        pos += s.n_r_padding;
    }
    alifRustC_fmtSetWriterPos(writer, pos);
    0
}

// ---- المسار الصحيح: format_longInternal ----
//
// الدالة كلها في رست، وما تحتها يبقى في ++C ويُنادَى بجسر: معلومات اللغة
// (`get_localeInfo`)، وحساب العرض (`calc_numberWidths`)، والكتابة (`fill_number`)،
// والتحويل إلى نص (`_alifLong_format`). البنيتان `NumberFieldWidths` و`LocaleInfo`
// مبهمتان هنا: رست يحجز لهما ذاكرة بمحاذاة ثمانية ويقرأ حجميهما من ++C.

extern "C" {
    fn alifRustC_fmtNfwSize() -> i64;
    fn alifRustC_fmtLocaleSize() -> i64;
    fn alifRustC_fmtLocaleInit(locale: *mut c_void);
    fn alifRustC_fmtLocaleCurrent(locale: *mut c_void) -> i32;
    fn alifRustC_fmtEmptyStr() -> P;
    fn alifRustC_fmtLocaleLayoutOffsets(out: *mut u64, n: i32) -> i32;
    fn alifRustC_fmtFreeLocale(locale: *mut c_void);
    fn alifRustC_fmtMaxCharOf(o: P) -> u32;
    fn alifRustC_fmtNfwLayoutOffsets(out: *mut u64, n: i32) -> i32;
    fn alifRustC_fmtLongToBase(o: P, base: i32) -> P;
    fn alifRustC_fmtLongAsLong(o: P) -> i64;
    fn alifRustC_fmtErrOccurred() -> i32;
    fn alifRustC_fmtFromOrdinal(x: i64) -> P;
    fn alifRustC_fmtDecref(o: P);
    fn alifRustC_excOverflowError() -> P;
    fn alifRustC_fmtUnit(o: P, i: i64) -> u32;
    fn alifRustC_fmtLen(o: P) -> i64;
}

// قيمة LT_CURRENT_LOCALE هي 97 لا 4: القيم رموز محارف لا ترتيب (نفس فخ
// LT_DEFAULT_LOCALE أعلاه).
const LT_CURRENT_LOCALE: i32 = 97;

unsafe fn value_error(msg: &core::ffi::CStr) -> i32 {
    alifRustC_errSetString(alifRustC_excValueError(), msg.as_ptr());
    -1
}

/// `format_longInternal`.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_longInternal(
    value: P,
    format: *const Spec,
    writer: P,
) -> i32 {
    let f = &*format;
    let mut maxchar: u32 = 127;
    let mut tmp: P = core::ptr::null_mut();
    let mut inumeric_chars: i64 = 0;
    let mut sign_char: u32 = 0;
    let mut n_digits: i64 = 0;
    let mut n_remainder: i64 = 0;
    let mut n_prefix: i64 = 0;
    let mut prefix: i64 = 0;

    let mut nfw = vec![0u64; ((alifRustC_fmtNfwSize() + 7) / 8) as usize];
    let nfw_ptr = nfw.as_mut_ptr() as *mut c_void;
    let mut locale = vec![0u64; ((alifRustC_fmtLocaleSize() + 7) / 8) as usize];
    let locale_ptr = locale.as_mut_ptr() as *mut c_void;
    alifRustC_fmtLocaleInit(locale_ptr);

    let mut result: i32 = -1;

    if f.precision != -1 {
        return value_error(c"الفاصلة غير مسموح بها في تركيب تنسيق العدد الصحيح");
    }
    if f.no_neg0 != 0 {
        return value_error(c"لا يُسمح بالتحويل القسري للصفر السالب (ص) في تركيب تنسيق الأعداد الصحيحة");
    }

    if f.type_ == 'c' as u32 {
        if f.sign != 0 {
            return value_error(c"لا يسمح للإشارة مع العدد الصحيح للمركب التنسيقي 'ر'");
        }
        if f.alternate != 0 {
            return value_error(c"البديل من (#) غير مسموح مع العدد الصحيح للمركب التنسيقي 'ر'");
        }
        let x = alifRustC_fmtLongAsLong(value);
        if x == -1 && alifRustC_fmtErrOccurred() != 0 {
            return -1;
        }
        if x < 0 || x > 0x10FFFF {
            alifRustC_errSetString(alifRustC_excOverflowError(),
                                   c"المعامل %c ليس في مدى(0x110000)".as_ptr());
            return -1;
        }
        tmp = alifRustC_fmtFromOrdinal(x);
        inumeric_chars = 0;
        n_digits = 1;
        maxchar = maxchar.max(x as u32);
        n_remainder = 1;
    } else {
        let (base, mut leading_chars_to_skip): (i32, i64) = match char::from_u32(f.type_).unwrap_or('\0') {
            'b' => (2, 2),
            'o' => (8, 2),
            'x' | 'X' => (16, 2),
            _ => (10, 0),
        };

        let t = char::from_u32(f.type_).unwrap_or('\0');
        if f.sign != '+' as u32 && f.sign != ' ' as u32 && f.width == -1
            && t != 'X' && t != 'n' && f.thousands == LT_NO_LOCALE
            && alifRustC_fmtLongExact(value) != 0
        {
            return alifRustC_fmtLongWriter(writer, value, base, f.alternate);
        }

        if f.alternate != 0 {
            n_prefix = leading_chars_to_skip;
        }

        tmp = alifRustC_fmtLongToBase(value, base);
        if tmp.is_null() {
            return -1;
        }
        // النص العائد بايتي (kind = 1) يحمل UTF-8، فطوله عدد بايتات لا محارف:
        // بلا فكّه إلى محارف يُقطع محرف عربي عند تخطّي البادئة فيبقى ذيله وحده.
        // ورفع maxchar بأرقامه نصف الإصلاح الثاني: بلا رفعه يُحضّر المخزن بمحرف
        // واحد للبايت فتُقصّ ح (0x62d) إلى '-' (0x2d).
        let wide = alifRustC_fmtDecodeDigits(tmp);
        if wide.is_null() {
            alifRustC_fmtDecref(tmp);
            return -1;
        }
        if wide != tmp {
            alifRustC_fmtDecref(tmp);
            tmp = wide;
        }
        maxchar = maxchar.max(alifRustC_fmtStrMaxCharValue(tmp));
        inumeric_chars = 0;
        n_digits = alifRustC_fmtLen(tmp);

        prefix = inumeric_chars;

        if alifRustC_fmtUnit(tmp, inumeric_chars) == '-' as u32 {
            sign_char = '-' as u32;
            prefix += 1;
            leading_chars_to_skip += 1;
        }

        n_digits -= leading_chars_to_skip;
        inumeric_chars += leading_chars_to_skip;
    }

    let locale_kind = if char::from_u32(f.type_) == Some('n') {
        LT_CURRENT_LOCALE
    } else {
        f.thousands
    };
    if alifRustFormat_getLocaleInfo(locale_kind, locale_ptr) == -1 {
        result = -1;
    } else {
        let n_total = alifRustFormat_calcNumberWidths(nfw_ptr, n_prefix, sign_char, inumeric_chars,
                                                      inumeric_chars + n_digits, n_remainder, 0,
                                                      locale_ptr, format, &mut maxchar);
        if n_total != -1 {
            if alifRustC_fmtWriterPrepare(writer, n_total, maxchar) != -1 {
                result = alifRustFormat_fillNumber(writer, nfw_ptr, tmp, inumeric_chars, tmp, prefix,
                                                   f.fill_char, locale_ptr,
                                                   (char::from_u32(f.type_) == Some('X')) as i32);
            }
        }
    }

    alifRustC_fmtFreeLocale(locale_ptr);
    if !tmp.is_null() {
        alifRustC_fmtDecref(tmp);
    }
    result
}

// ---- long_formatBinary ----
//
// المساران معاً: النصّ (`_alifLong_format`) والكاتب (`_alifLong_formatWriter`)،
// وكلاهما يبني البايتات بالدالة نفسها. مسار البايتات (_bytesWriter) يبقى في ++C
// ولا منادي له في اللغة.
//
// الحساب كما هو في ++C بلا إصلاح: الطول `sz` يُحسب بعدّ محارف والكتابة بعدد
// بايتات، و`count_arabicDigits` هي التي تجعلهما يتفقان. والكتابة تبدأ من
// `data + sz` وتمشي إلى الخلف، فما زاد على `sz` يقع قبل بداية المخزن ويضيع،
// ويبقى المقروء آخر `sz` بايتاً.

extern "C" {
    fn alifRustC_fmtLongSizeA(o: P) -> i64;
    fn alifRustC_fmtLongIsNegative(o: P) -> i32;
    fn alifRustC_fmtLongDigitAt(o: P, i: i64) -> u32;
    fn alifRustC_fmtLongShift() -> i32;
    fn alifRustC_fmtUStrFromBytes(p: *const u8, n: i64) -> P;
}

/// بايتات الأرقام 10..15 بعد البايت 216، كما في `arabicLowSurrogates`.
const ARABIC_LOW: [u8; 6] = [167, 168, 170, 171, 172, 173];

unsafe fn count_arabic_digits(digits: &[u32], size_a: i64, ndigits: i64, shift: u32) -> i64 {
    let mut count = 0i64;
    for i in 0..ndigits {
        let bit = i * 4;
        let di = (bit / shift as i64) as usize;
        let off = (bit % shift as i64) as u32;
        let dv: u32 = if di >= size_a as usize {
            // ++C يقرأ `digits[internalIndex]` خارج المصفوفة حين يزيد عدد
            // الأنصاف على ما يحمله العدد. اليوم يقرأ صفراً فيأتي الطول صحيحاً؛
            // القراءة تقع في حشو كتلة الكائن نفسه فلا تُرى من اللغة (defects/d19).
            0
        } else if off <= shift - 4 {
            (digits[di] >> off) & 0xF
        } else {
            let low = digits[di] >> off;
            let high = if di + 1 < size_a as usize { digits[di + 1] } else { 0 };
            (low | (high << (shift - off))) & 0xF
        };
        if dv >= 10 {
            count += 1;
        }
    }
    count
}

/// يبني بايتات النصّ وطوله `sz` كما يحسبهما ++C. `None` لأساس غير 16 و8 و2.
unsafe fn binary_bytes(o: P, base: i32, alternate: i32, is_ascii: i32) -> Option<(Vec<u8>, i64)> {
    let bits: i32 = match base {
        16 => 4,
        8 => 3,
        2 => 1,
        _ => return None,
    };
    // قرار: الهكس ASCII دايمًا — `ff` مش `حح`. المرجع بيحوّل الأرقام ١٠–١٥ إلى
    // حرف عربي واحد (كلهم `ح`)، والبادئة إلى `س` بدل `0x`، فالخرج غلط مش قرار
    // ترميز. الباقي (عشري · ثماني · ثنائي) زي ما هو. مسجَّل `deliberate` في
    // scripts/conformance_known_diffs.txt.
    let is_ascii = if base == 16 { 1 } else { is_ascii };
    let shift = alifRustC_fmtLongShift() as u32;
    let size_a = alifRustC_fmtLongSizeA(o);
    let negative = alifRustC_fmtLongIsNegative(o) != 0;

    let mut digits: Vec<u32> = Vec::with_capacity(if size_a > 0 { size_a as usize } else { 0 });
    for i in 0..size_a {
        digits.push(alifRustC_fmtLongDigitAt(o, i));
    }

    let mut sz: i64 = 1;
    if size_a != 0 {
        let top = digits[(size_a - 1) as usize];
        let bl = (32 - top.leading_zeros()) as i64;
        let sib = (size_a - 1) * shift as i64 + bl;
        sz = (if negative { 1 } else { 0 }) + (sib + bits as i64 - 1) / bits as i64;
        if is_ascii == 0 && bits == 4 {
            sz += count_arabic_digits(&digits, size_a, sz, shift);
        }
    }
    if alternate != 0 {
        sz += 2;
        if is_ascii == 0 {
            sz += 1;
        }
    }

    // الأرقام من الأقل دلالة إلى الأعلى، كما يقرأها ++C من المصفوفة.
    let mut raw: Vec<u8> = Vec::new();
    if size_a == 0 {
        // قيمة الرقم لا محرفه: التحويل إلى محرف في الحلقة الأخيرة.
        raw.push(0);
    } else {
        let mut accum: u64 = 0;
        let mut accumbits: i32 = 0;
        for i in 0..size_a {
            accum |= (digits[i as usize] as u64) << accumbits;
            accumbits += shift as i32;
            loop {
                raw.push((accum & (base as u64 - 1)) as u8);
                accumbits -= bits;
                accum >>= bits;
                let more = if i < size_a - 1 { accumbits >= bits } else { accum > 0 };
                if !more {
                    break;
                }
            }
        }
    }

    // ترتيب الذاكرة: الإشارة، ثم '0'، ثم حرف الأساس، ثم الأرقام.
    let mut out: Vec<u8> = Vec::new();
    if negative {
        out.push(b'-');
    }
    if alternate != 0 {
        out.push(b'0');
        if is_ascii != 0 {
            out.push(match base {
                16 => b'x',
                8 => b'o',
                _ => b'b',
            });
        } else {
            match base {
                16 => {
                    out.push(216);
                    out.push(179);
                }
                8 => {
                    out.push(217);
                    out.push(133);
                }
                _ => {
                    out.push(216);
                    out.push(171);
                }
            }
        }
    }
    for d in raw.iter().rev() {
        if *d < 10 {
            out.push(b'0' + d);
        } else if is_ascii != 0 {
            out.push(b'a' + (d - 10));
        } else {
            out.push(216);
            out.push(ARABIC_LOW[(*d - 10) as usize]);
        }
    }
    Some((out, sz))
}

/// مسار النصّ: نص بايتي (kind = 1) يحمل UTF-8، كما يفعل `alifUStr_new(sz, 'x')`.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_longFormatBinary(o: P, base: i32, alternate: i32, is_ascii: i32) -> P {
    let (mut out, sz) = match binary_bytes(o, base, alternate, is_ascii) {
        Some(v) => v,
        None => return core::ptr::null_mut(),
    };
    let n = if sz > 0 { sz as usize } else { 0 };
    if out.len() > n {
        // الفائض يقع قبل بداية المخزن في ++C، فالمقروء آخر `sz` بايتاً.
        let cut = out.len() - n;
        out.drain(0..cut);
    }
    // إن كان `sz` أكبر من المكتوب يترك ++C وحدات غير مهيّأة في المقدمة، ولا
    // يمكن محاكاتها؛ لم يظهر هذا الحال في 426 حالة قِيست (defects/d19).
    alifRustC_fmtUStrFromBytes(out.as_ptr(), out.len() as i64)
}

/// مسار الكاتب: يحضّر `sz` محرفاً بحد أقصى 'x'، ثم يكتب كل بايت وحدةً عند
/// موضعه من نهاية المدى، ثم يقدّم الموضع `sz` كما يفعل ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_longFormatBinaryWriter(
    w: P, o: P, base: i32, alternate: i32,
) -> i32 {
    let (out, sz) = match binary_bytes(o, base, alternate, 0) {
        Some(v) => v,
        None => return -1,
    };
    if alifRustC_fmtWriterPrepare(w, sz, b'x' as u32) == -1 {
        return -1;
    }
    let n = if sz > 0 { sz as usize } else { 0 };
    let start = alifRustC_fmtWriterPos(w);
    let bytes: &[u8] = if out.len() > n { &out[out.len() - n..] } else { &out[..] };
    alifRustUStr_writerWriteBytesAt(w, start, bytes.as_ptr(), bytes.len() as i64);
    alifRustC_fmtSetWriterPos(w, start + sz);
    0
}

// ---- long_toDecimalStringInternal ----
//
// المسار العشري: تحويل الأرقام الثنائية إلى شرائح 10^DECIMAL_SHIFT ثم كتابتها
// من الخلف إلى الأمام، كما في ++C. الفرع الكبير (`sizeA > 1000`) غير موجود في
// هذا البناء أصلاً: `WITH_ALIFLONG_MODULE` غير معرّف و`alifLong_intToDecimalString`
// غير مصرَّح بها في أي رأس، فلا فرع يُحاكى ولا جسر يُترك.

extern "C" {
    fn alifRustC_fmtLongMaxStrDigits() -> i32;
    fn alifRustC_fmtLongDecimalShift() -> i32;
    fn alifRustC_fmtLongDecimalBase() -> u32;
    fn alifRustC_fmtLongStrDigitsError(max: i32) -> i32;
}

const LONG_MAX_STR_DIGITS_THRESHOLD: i64 = 640;

/// شرائح العشرية من الأقل دلالة، والطول `strLen`، كما يحسبهما ++C.
/// `None` يعني أن حارساً رفع خطأً (أو أن الأساس غير متوقع).
unsafe fn decimal_bytes(o: P) -> Option<(Vec<u8>, i64)> {
    let shift = alifRustC_fmtLongShift() as i64;
    let dshift = alifRustC_fmtLongDecimalShift() as i64;
    let dbase = alifRustC_fmtLongDecimalBase() as u64;
    let size_a = alifRustC_fmtLongSizeA(o);
    let negative = alifRustC_fmtLongIsNegative(o) != 0;
    let max_str = alifRustC_fmtLongMaxStrDigits() as i64;

    // الحارس الأول: عدد الأرقام الداخلية مقابل حدّ النصّ.
    if size_a >= 10 * LONG_MAX_STR_DIGITS_THRESHOLD / (3 * shift) + 2
        && max_str > 0
        && max_str / (3 * shift) <= (size_a - 11) / 10
    {
        alifRustC_fmtLongStrDigitsError(max_str as i32);
        return None;
    }

    let mut digits: Vec<u32> = Vec::with_capacity(if size_a > 0 { size_a as usize } else { 0 });
    for i in 0..size_a {
        digits.push(alifRustC_fmtLongDigitAt(o, i));
    }

    let d = (33 * dshift) / (10 * shift - 33 * dshift);
    let mut chunks: Vec<u32> = Vec::with_capacity((1 + size_a + size_a / d) as usize);
    for i in (0..size_a).rev() {
        let mut hi = digits[i as usize] as u64;
        for j in 0..chunks.len() {
            let z = ((chunks[j] as u64) << shift) | hi;
            hi = z / dbase;
            chunks[j] = (z - hi * dbase) as u32;
        }
        while hi != 0 {
            chunks.push((hi % dbase) as u32);
            hi /= dbase;
        }
    }
    if chunks.is_empty() {
        chunks.push(0);
    }
    let size = chunks.len() as i64;

    let mut str_len = (if negative { 1 } else { 0 }) + 1 + (size - 1) * dshift;
    let mut ten_pow: u64 = 10;
    let mut rem = chunks[(size - 1) as usize] as u64;
    while rem >= ten_pow {
        ten_pow *= 10;
        str_len += 1;
    }
    // الحارس الثاني: طول النصّ مقابل الحدّ نفسه.
    if str_len > LONG_MAX_STR_DIGITS_THRESHOLD {
        let no_sign = str_len - (if negative { 1 } else { 0 });
        if max_str > 0 && no_sign > max_str {
            alifRustC_fmtLongStrDigitsError(max_str as i32);
            return None;
        }
    }

    let mut out: Vec<u8> = Vec::with_capacity(str_len as usize);
    if negative {
        out.push(b'-');
    }
    let mut top = chunks[(size - 1) as usize] as u64;
    let mut top_digits: Vec<u8> = Vec::new();
    loop {
        top_digits.push(b'0' + (top % 10) as u8);
        top /= 10;
        if top == 0 {
            break;
        }
    }
    for b in top_digits.iter().rev() {
        out.push(*b);
    }
    for i in (0..(size - 1)).rev() {
        let mut r = chunks[i as usize] as u64;
        let mut buf = [0u8; 16];
        for j in 0..dshift as usize {
            buf[j] = b'0' + (r % 10) as u8;
            r /= 10;
        }
        for j in (0..dshift as usize).rev() {
            out.push(buf[j]);
        }
    }
    Some((out, str_len))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_longToDecimalString(o: P) -> P {
    match decimal_bytes(o) {
        Some((out, _)) => alifRustC_fmtUStrFromBytes(out.as_ptr(), out.len() as i64),
        None => core::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_longToDecimalStringWriter(w: P, o: P) -> i32 {
    let (out, str_len) = match decimal_bytes(o) {
        Some(v) => v,
        None => return -1,
    };
    if alifRustC_fmtWriterPrepare(w, str_len, b'9' as u32) == -1 {
        return -1;
    }
    let start = alifRustC_fmtWriterPos(w);
    alifRustUStr_writerWriteBytesAt(w, start, out.as_ptr(), out.len() as i64);
    alifRustC_fmtSetWriterPos(w, start + str_len);
    0
}

// ---- format_floatInternal ----
//
// العائم: التطبيع (فارغ ← 'r' بدقة 0، 'n' ← 'g'، '%' ← 'f' ×100)، ثم الأعلام
// الثلاثة، ثم alifOS_doubleToString وهي المؤجَّلة الوحيدة الباقية في ++C، ثم
// المسار السريع أو parse_number ومعلومات اللغة وcalc_numberWidths وfill_number
// (وكلها في رست).
//
// مخارج الدالة وما يحرّره كل مخرج:
//   1. الدقة > INT_MAX            → خطأ مضبوط، لا شيء محجوز (المحلي في المكدس)
//   2. alifFloat_asDouble فشل     → لا شيء
//   3. doubleToString أعاد NULL   → لا شيء
//   4. المسار السريع              → يُحرَّر buf وحده، ويعود قبل حجز المحلي
//   5. uStrTmp == NULL            → لا شيء
//   6. get_localeInfo فشل         → uStrTmp
//   7. calc_numberWidths == -1    → uStrTmp
//   8. PREPARE == -1              → uStrTmp
//   9. النجاح                     → uStrTmp (والمحلي يُفرَّغ دائماً)
// لا مخرج يحرّر buf مرتين: المسار السريع يعود قبل أي حجز آخر، وبقية المخارج
// تأتي بعده فلا buf فيها.

extern "C" {
    fn alifRustC_fmtNumberFloat(o: P) -> P;
    fn alifRustC_fmtFloatAsDouble(o: P) -> f64;
    fn alifRustC_fmtDoubleToString(v: f64, type_: i32, precision: i32, flags: i32,
                                    float_type: *mut i32) -> *mut c_char;
    fn alifRustC_fmtDataFree(p: *mut c_void);
    fn alifRustC_fmtWriteAsciiString(w: P, s: *const c_char, n: i64) -> i32;
    fn alifRustC_fmtUStrFromAscii(s: *const c_char, n: i64) -> P;
    fn alifRustC_fmtGetLocale(locale: *mut c_void, which: i32) -> i32;
}

const DTSF_ADD_DOT_0: i32 = 0x02;
const DTSF_ALT: i32 = 0x04;
const DTSF_NO_NEG_0: i32 = 0x08;

/// يبدأ من `pos`، يعدّ الأرقام، ويقول هل التالي نقطة عشرية، وكم بقي بعدها.
unsafe fn parse_number(s: P, mut pos: i64, end: i64) -> (i64, i32) {
    while pos < end {
        let c = alifRustC_fmtUnit(s, pos);
        if !(c >= '0' as u32 && c <= '9' as u32) {
            break;
        }
        pos += 1;
    }
    let remainder = pos;
    let has_decimal = (pos < end && alifRustC_fmtUnit(s, remainder) == '.' as u32) as i32;
    let mut rem = remainder;
    if has_decimal != 0 {
        rem += 1;
    }
    (end - rem, has_decimal)
}

unsafe fn format_float_glue(value: P, f: &Spec, writer: P) -> i32 {
    let mut maxchar: u32 = 127;
    let mut sign_char: u32 = 0;
    let mut result: i32 = -1;
    let mut ustr_tmp: P = core::ptr::null_mut();

    let mut nfw = vec![0u64; ((alifRustC_fmtNfwSize() + 7) / 8) as usize];
    let nfw_ptr = nfw.as_mut_ptr() as *mut c_void;
    let mut locale = vec![0u64; ((alifRustC_fmtLocaleSize() + 7) / 8) as usize];
    let locale_ptr = locale.as_mut_ptr() as *mut c_void;
    alifRustC_fmtLocaleInit(locale_ptr);

    // 1
    if f.precision > i32::MAX as i64 {
        alifRustC_errSetString(alifRustC_excValueError(), c"العدد كبير جداً".as_ptr());
        alifRustC_fmtFreeLocale(locale_ptr);
        return -1;
    }
    let mut precision: i32 = f.precision as i32;
    let mut flags: i32 = 0;
    if f.alternate != 0 {
        flags |= DTSF_ALT;
    }
    if f.no_neg0 != 0 {
        flags |= DTSF_NO_NEG_0;
    }
    let mut t: char = char::from_u32(f.type_).unwrap_or('\0');
    let mut default_precision: i32 = 6;
    if t == '\0' {
        flags |= DTSF_ADD_DOT_0;
        t = 'r';
        default_precision = 0;
    }
    if t == 'n' {
        t = 'g';
    }
    // 2
    let mut val = alifRustC_fmtFloatAsDouble(value);
    if val == -1.0 && alifRustC_fmtErrOccurred() != 0 {
        alifRustC_fmtFreeLocale(locale_ptr);
        return -1;
    }
    let mut add_pct = 0;
    if t == '%' {
        t = 'f';
        val *= 100.0;
        add_pct = 1;
    }
    if precision < 0 {
        precision = default_precision;
    } else if t == 'r' {
        t = 'g';
    }
    let mut float_type: i32 = 0;
    let buf = alifRustC_fmtDoubleToString(val, t as u8 as i32, precision, flags,
                                          &mut float_type);
    // 3
    if buf.is_null() {
        alifRustC_fmtFreeLocale(locale_ptr);
        return -1;
    }
    let mut n_digits = core::ffi::CStr::from_ptr(buf).to_bytes().len() as i64;
    // ++C يكتب '%' في المخزن نفسه؛ هنا يُبنى النص كاملاً قبل أي استعمال.
    let text: Vec<u8> = if add_pct != 0 {
        n_digits += 1;
        let mut v = core::ffi::CStr::from_ptr(buf).to_bytes().to_vec();
        v.push(b'%');
        v
    } else {
        core::ffi::CStr::from_ptr(buf).to_bytes().to_vec()
    };

    if f.sign != '+' as u32 && f.sign != ' ' as u32 && f.width == -1
        && f.type_ != 'n' as u32 && f.thousands == 0
    {
        // 4
        result = alifRustC_fmtWriteAsciiString(writer, text.as_ptr() as *const c_char,
                                               n_digits);
        alifRustC_fmtDataFree(buf as *mut c_void);
        return result;
    }

    ustr_tmp = alifRustC_fmtUStrFromAscii(text.as_ptr() as *const c_char, n_digits);
    alifRustC_fmtDataFree(buf as *mut c_void);
    // 5
    if ustr_tmp.is_null() {
        alifRustC_fmtFreeLocale(locale_ptr);
        return -1;
    }

    let mut index: i64 = 0;
    if alifRustC_fmtUnit(ustr_tmp, 0) == '-' as u32 {
        sign_char = '-' as u32;
        index = 1;
        n_digits -= 1;
    }

    let (n_remainder, has_decimal) = parse_number(ustr_tmp, index, index + n_digits);

    let which = if f.type_ == 'n' as u32 { LT_CURRENT_LOCALE } else { f.thousands };
    // 6
    if alifRustC_fmtGetLocale(locale_ptr, which) == -1 {
        alifRustC_fmtDecref(ustr_tmp);
        alifRustC_fmtFreeLocale(locale_ptr);
        return -1;
    }

    let n_total = alifRustFormat_calcNumberWidths(nfw_ptr, 0, sign_char, index,
                                                  index + n_digits, n_remainder,
                                                  has_decimal, locale_ptr, f as *const Spec,
                                                  &mut maxchar);
    // 7
    if n_total == -1 {
        alifRustC_fmtDecref(ustr_tmp);
        alifRustC_fmtFreeLocale(locale_ptr);
        return -1;
    }
    // 8
    if alifRustC_fmtWriterPrepare(writer, n_total, maxchar) == -1 {
        alifRustC_fmtDecref(ustr_tmp);
        alifRustC_fmtFreeLocale(locale_ptr);
        return -1;
    }

    result = alifRustFormat_fillNumber(writer, nfw_ptr, ustr_tmp, index,
                                       core::ptr::null_mut(), 0, f.fill_char,
                                       locale_ptr, 0);
    // 9
    alifRustC_fmtDecref(ustr_tmp);
    alifRustC_fmtFreeLocale(locale_ptr);
    result
}

/// الكائن عائم أصلاً: `_alifFloat_formatAdvancedWriter` ينادي هذه.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_formatFloatInternal(
    o: P, format: *const Spec, writer: P,
) -> i32 {
    format_float_glue(o, &*format, writer)
}

/// كائن قد يكون صحيحاً: يُحوَّل أولاً كما يفعل جسر ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustFormat_formatFloatInternalFromObj(
    o: P, format: *const Spec, writer: P,
) -> i32 {
    let tmp = alifRustC_fmtNumberFloat(o);
    if tmp.is_null() {
        return -1;
    }
    let r = format_float_glue(tmp, &*format, writer);
    alifRustC_fmtDecref(tmp);
    r
}
