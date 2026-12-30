//! `Exceptions.cpp`: the accessors over the base-exception struct.
//!
//! These are the smallest live functions in the file and none of them builds an object: each
//! reads one field and takes a new reference on it, or replaces one field and releases the old
//! value. The constructors (`baseException_new`, the `*_init` family) allocate through the
//! type's `alloc` slot and stay in C++ until the allocator slice.
//!
//! The `X` in `ALIF_XNEWREF` / `ALIF_XSETREF` is load-bearing: an exception's `cause` and
//! `context` are null most of the time, so the null-safe form is the behaviour, not a detail.

use crate::layout::AlifBaseExceptionMirror;
use core::ffi::c_void;

extern "C" {
    fn alifRustC_objects_incref(o: *mut c_void);
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_exceptions_layout(out: *mut usize);
    fn alifRustC_excTupleSize(t: *mut c_void) -> i64;
    fn alifRustC_excTupleItem(t: *mut c_void, i: i64) -> *mut c_void;
    fn alifRustC_excEmptyStrConstant() -> u32;
    fn alifRustC_excConstant(c: u32) -> *mut c_void;
    fn alifRustC_excObjectStr(o: *mut c_void) -> *mut c_void;
    fn alifRustC_excObjectRepr(o: *mut c_void) -> *mut c_void;
    fn alifRustC_excImportMsg(o: *mut c_void) -> *mut c_void;
    fn alifRustC_excUStrCheckExact(o: *mut c_void) -> i32;
}

/// `ALIF_XNEWREF`: a null field stays null and is not increfed.
#[inline(always)]
unsafe fn xNewRef(o: *mut c_void) -> *mut c_void {
    if !o.is_null() {
        alifRustC_objects_incref(o);
    }
    o
}

#[inline(always)]
unsafe fn base(self_: *mut c_void) -> *mut AlifBaseExceptionMirror {
    self_ as *mut AlifBaseExceptionMirror
}

/// `alifException_getTraceback`.
#[no_mangle]
pub unsafe extern "C" fn alifRustException_getTraceback(self_: *mut c_void) -> *mut c_void {
    xNewRef((*base(self_)).traceback)
}

/// `alifException_getCause`.
#[no_mangle]
pub unsafe extern "C" fn alifRustException_getCause(self_: *mut c_void) -> *mut c_void {
    xNewRef((*base(self_)).cause)
}

/// `alifException_getContext`.
#[no_mangle]
pub unsafe extern "C" fn alifRustException_getContext(self_: *mut c_void) -> *mut c_void {
    xNewRef((*base(self_)).context)
}

/// `alifException_setCause`: steals a reference to `cause`, and sets the flag that stops the
/// implicit context from being attached to it.
#[no_mangle]
pub unsafe extern "C" fn alifRustException_setCause(self_: *mut c_void, cause: *mut c_void) {
    let b = base(self_);
    (*b).suppressContext = 1;
    let old = (*b).cause;
    (*b).cause = cause;
    if !old.is_null() {
        alifRustC_objects_decref(old);
    }
}

/// `alifException_setContext`: steals a reference to `context`, same shape without the flag.
#[no_mangle]
pub unsafe extern "C" fn alifRustException_setContext(self_: *mut c_void, context: *mut c_void) {
    let b = base(self_);
    let old = (*b).context;
    (*b).context = context;
    if !old.is_null() {
        alifRustC_objects_decref(old);
    }
}

/// The startup half: the eight offsets this module reads, compared against `offsetof` on the
/// real C++ struct. Returns 0 or the 1-based index of the first disagreement (30-37).
/// `ALIF_CONSTANT_EMPTY_STR`: mirrored here only so the C++ value can be checked against it.
const ALIF_CONSTANT_EMPTY_STR: u32 = 7;

/// `baseException_str`: the exception's text. Zero args is the empty string, one arg is that
/// arg's `str`, and more than one is the tuple's `str`. It builds nothing itself.
#[no_mangle]
pub unsafe extern "C" fn alifRustException_str(self_: *mut c_void) -> *mut c_void {
    let args = (*base(self_)).args;
    match alifRustC_excTupleSize(args) {
        0 => alifRustC_excConstant(alifRustC_excEmptyStrConstant()),
        1 => alifRustC_excObjectStr(alifRustC_excTupleItem(args, 0)),
        _ => alifRustC_excObjectStr(args),
    }
}

/// `keyError_str`: a single key prints as its `repr`, not as the args tuple.
#[no_mangle]
pub unsafe extern "C" fn alifRustException_keyErrorStr(self_: *mut c_void) -> *mut c_void {
    let args = (*base(self_)).args;
    if alifRustC_excTupleSize(args) == 1 {
        return alifRustC_excObjectRepr(alifRustC_excTupleItem(args, 0));
    }
    alifRustException_str(self_)
}

/// `importError_str`: the import machinery's own message wins over the args tuple, but only
/// when it is an exact `str`.
#[no_mangle]
pub unsafe extern "C" fn alifRustException_importErrorStr(self_: *mut c_void) -> *mut c_void {
    let msg = alifRustC_excImportMsg(self_);
    if !msg.is_null() && alifRustC_excUStrCheckExact(msg) != 0 {
        return xNewRef(msg);
    }
    alifRustException_str(self_)
}

pub(crate) unsafe fn layoutCheck() -> i32 {
    let mut got = [0usize; 8];
    alifRustC_exceptions_layout(got.as_mut_ptr());
    let want: [usize; 8] = [
        core::mem::size_of::<AlifBaseExceptionMirror>(),
        core::mem::offset_of!(AlifBaseExceptionMirror, dict),
        core::mem::offset_of!(AlifBaseExceptionMirror, args),
        core::mem::offset_of!(AlifBaseExceptionMirror, traceback),
        core::mem::offset_of!(AlifBaseExceptionMirror, context),
        core::mem::offset_of!(AlifBaseExceptionMirror, cause),
        core::mem::offset_of!(AlifBaseExceptionMirror, suppressContext),
        core::mem::size_of::<crate::layout::AlifObjectMirror>(),
    ];
    // اسم الحقل مع الرقم: «أول خانة مختلفة رقم ٤١» رقم لا تشخيص. الطباعة هنا لأن
    // القيمتين موجودتان هنا فقط، والفرق بين تشخيص بخمس دقائق وتشخيص بساعة.
    const NAMES: [&str; 8] = [
        "sizeof(AlifBaseException)",
        "dict",
        "args",
        "traceback",
        "context",
        "cause",
        "suppressContext",
        "sizeof(AlifObject)",
    ];
    let mut i = 0;
    while i < 8 {
        if got[i] != want[i] {
            eprintln!(
                "مرآة الاستثناء: {} (خانة {}) - ++C {} × رست {}",
                NAMES[i], i, got[i], want[i]
            );
            return 1 + i as i32;
        }
        i += 1;
    }
    if alifRustC_excEmptyStrConstant() != ALIF_CONSTANT_EMPTY_STR {
        return 9;
    }
    0
}
