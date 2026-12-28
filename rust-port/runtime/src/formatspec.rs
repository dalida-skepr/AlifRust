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
