//! تصريحات جسور وحدة التبادل، ومساعدات صغيرة حولها.
//!
//! الجسور نفسها معرَّفة في modules/io_bridges.cpp. أسماء السمات الثابتة
//! (ALIF_ID/ALIF_STR) لا تُرى من رست، فتُطلَب بالاسم مرة واحدة وتُحفَظ:
//! النداء عليها في مسار ساخن (قراءة/كتابة مبطَّنة) لا يحتمل strcmp في كل مرة.

use crate::rt::P;
use std::ffi::{c_char, c_void, CStr};
use std::sync::OnceLock;

extern "C" {
    // ---- الأسماء ----
    pub fn alifRustC_ioId(name: *const c_char) -> P;
    pub fn alifRustC_ioLit(name: *const c_char) -> P;

    // ---- الكائنات ----
    pub fn alifRustC_hasAttrWithError(o: P, name: P) -> i32;
    pub fn alifRustC_getOptionalAttr(o: P, name: P, result: *mut P) -> i32;
    pub fn alifRustC_getAttr(o: P, name: P) -> P;
    pub fn alifRustC_setAttr(o: P, name: P, value: P) -> i32;
    pub fn alifRustC_getAttrString(o: P, name: *const c_char) -> P;
    pub fn alifRustC_setAttrString(o: P, name: *const c_char, value: P) -> i32;

    // ---- النداء ----
    pub fn alifRustC_callMethodNoArgs(o: P, name: P) -> P;
    pub fn alifRustC_callMethodOneArg(o: P, name: P, arg: P) -> P;
    pub fn alifRustC_callMethodSizeT(o: P, name: P, arg: i64) -> P;
    pub fn alifRustC_callFunction0(callable: P) -> P;

    // ---- الأخطاء ----
    pub fn alifRustC_errGetRaisedException() -> P;
    pub fn alifRustC_chainExceptions1(exc: P);
    pub fn alifRustC_excOSError() -> P;

    // ---- الأعداد والثمانيات ----
    pub fn alifRustC_longAsLong(o: P) -> i64;
    pub fn alifRustC_longGetOne() -> P;
    pub fn alifRustC_byteArrayFromStringAndSize(s: *const c_char, n: i64) -> P;
    pub fn alifRustC_byteArrayResize(o: P, n: i64) -> i32;
    pub fn alifRustC_byteArrayAsString(o: P) -> *mut c_char;
    pub fn alifRustC_byteArraySize(o: P) -> i64;
    pub fn alifRustC_bytesCheck(o: P) -> i32;
    pub fn alifRustC_bytesSize(o: P) -> i64;
    pub fn alifRustC_bytesAsString(o: P) -> *const c_char;
    pub fn alifRustC_bytesFromStringAndSize(s: *const c_char, n: i64) -> P;

    // ---- النوع والمراجع ----
    pub fn alifRustC_typeName(o: P) -> *const c_char;
    pub fn alifRustC_newref(o: P) -> P;
    pub fn alifRustC_true() -> P;
    pub fn alifRustC_false() -> P;
    pub fn alifRustC_isTrue(o: P) -> i32;
    pub fn alifRustC_isNone(o: P) -> i32;
    pub fn alifRustC_clear(op: *mut P);
    pub fn alifRustC_ioTrapEintr() -> i32;

    // من جسور الوحدات القائمة (math/random/time) — نستعملها كما هي.
    pub fn alifRustC_errSetString(exc: P, message: *const c_char);
    pub fn alifRustC_errOccurred() -> P;
    pub fn alifRustC_errClear();
    pub fn alifRustC_incref(o: P);
    pub fn alifRustC_decref(o: P);
    pub fn alifRustC_none() -> P;
    pub fn alifRustC_excValueError() -> P;
    pub fn alifRustC_excTypeError() -> P;
    pub fn alifRustC_callOneArg(func: P, arg: P) -> P;
}

/// مؤشر جاهز لعنصر `c_void` لمقارنة النوع؛ لا يُستعمل إلا في التحويلات.
pub type VoidP = *mut c_void;

/// يعيد اسم سمة ثابتة (ALIF_ID) ويدفع ثمن البحث مرة واحدة فقط.
#[inline]
pub unsafe fn id(slot: &OnceLock<usize>, name: &CStr) -> P {
    match slot.get() {
        Some(v) => *v as P,
        None => {
            let p = alifRustC_ioId(name.as_ptr());
            let _ = slot.set(p as usize);
            p
        }
    }
}

/// يعيد نصًا ثابتًا (ALIF_STR) ويدفع ثمن البحث مرة واحدة فقط.
#[inline]
pub unsafe fn lit(slot: &OnceLock<usize>, name: &CStr) -> P {
    match slot.get() {
        Some(v) => *v as P,
        None => {
            let p = alifRustC_ioLit(name.as_ptr());
            let _ = slot.set(p as usize);
            p
        }
    }
}
