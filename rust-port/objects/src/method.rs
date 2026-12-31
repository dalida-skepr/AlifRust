//! `MethodObject.cpp`: `alifCPPMethod_new`, the builder for a builtin function or method.
//!
//! The C++ picks a vector-call entry point from the method's flags, then builds one of two
//! objects - a plain function, or a method that carries its class. Three crossings cover it:
//! the allocation, the five entry points (one bridge, chosen by number, because their
//! addresses must stay in C++), and the two error messages.

use core::ffi::c_void;

use crate::layout::{AlifCPPFunctionMirror, AlifCPPMethodMirror, AlifMethodDefMirror, AlifObjectMirror};

type AlifIntT = i32;

/// `METHOD_*` flags, from `MethodObject.h`.
// Read from `MethodObject.h:35-124`, not assumed: `KEYWORDS` is 0x0002 and `FASTCALL` is
// 0x0080 here, and the first version of this file guessed the Python ordering and sent every
// builtin method into the error arm. A wrong flag value is a silent wrong branch, and the
// only thing that showed it was the standard library failing to compile.
const METHOD_VARARGS: i32 = 0x0001;
const METHOD_KEYWORDS: i32 = 0x0002;
const METHOD_NOARGS: i32 = 0x0004;
const METHOD_O: i32 = 0x0008;
const METHOD_FASTCALL: i32 = 0x0080;
const METHOD_METHOD: i32 = 0x0200;

/// Vector-call entry-point numbers for `alifRustC_meth_vectorCall`.
const VC_NONE: AlifIntT = 0;
const VC_FASTCALL: AlifIntT = 1;
const VC_FASTCALL_KEYWORDS: AlifIntT = 2;
const VC_NOARGS: AlifIntT = 3;
const VC_O: AlifIntT = 4;
const VC_FASTCALL_KEYWORDS_METHOD: AlifIntT = 5;

/// Error-message numbers for `alifRustC_meth_systemError`.
const ERR_BAD_FLAGS: AlifIntT = 0;
const ERR_METHOD_WITHOUT_CLASS: AlifIntT = 1;
const ERR_CLASS_WITHOUT_METHOD: AlifIntT = 2;

extern "C" {
    fn alifRustC_meth_gcNew(isMethod: AlifIntT) -> *mut c_void;
    fn alifRustC_meth_vectorCall(which: AlifIntT) -> *mut c_void;
    fn alifRustC_meth_systemError(which: AlifIntT, name: *const u8);
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_incref(o: *mut c_void);
    fn alifRustC_cell_track(o: *mut c_void);
}

/// `ALIF_XNEWREF`: a null argument stays null instead of being incremented.
#[inline(always)]
unsafe fn xnewref(o: *mut c_void) -> *mut c_void {
    if o.is_null() {
        core::ptr::null_mut()
    } else {
        alifRustC_objects_newref(o)
    }
}

/// `alifCPPMethod_new`: the vector-call choice, the object, and the four fields the C++ sets
/// before it tracks the object.
#[no_mangle]
pub unsafe extern "C" fn alifRustMethod_new(
    ml: *mut c_void,
    self_: *mut c_void,
    module: *mut c_void,
    cls: *mut c_void,
) -> *mut c_void {
    let def = ml as *mut AlifMethodDefMirror;
    let flags = (*def).flags;

    // The C++ switches on the whole flag mask, so an unexpected combination is an error and
    // not a fallback: that is why the default arm reports instead of guessing.
    let vc = match flags & (METHOD_VARARGS | METHOD_FASTCALL | METHOD_NOARGS | METHOD_O
        | METHOD_KEYWORDS | METHOD_METHOD)
    {
        x if x == METHOD_VARARGS || x == (METHOD_VARARGS | METHOD_KEYWORDS) => VC_NONE,
        x if x == METHOD_FASTCALL => VC_FASTCALL,
        x if x == (METHOD_FASTCALL | METHOD_KEYWORDS) => VC_FASTCALL_KEYWORDS,
        x if x == METHOD_NOARGS => VC_NOARGS,
        x if x == METHOD_O => VC_O,
        x if x == (METHOD_METHOD | METHOD_FASTCALL | METHOD_KEYWORDS) => {
            VC_FASTCALL_KEYWORDS_METHOD
        }
        _ => {
            alifRustC_meth_systemError(ERR_BAD_FLAGS, (*def).name);
            return core::ptr::null_mut();
        }
    };

    let isMethod = flags & METHOD_METHOD != 0;
    let op: *mut AlifCPPFunctionMirror = if isMethod {
        if cls.is_null() {
            alifRustC_meth_systemError(ERR_METHOD_WITHOUT_CLASS, (*def).name);
            return core::ptr::null_mut();
        }
        let om = alifRustC_meth_gcNew(1);
        if om.is_null() {
            return core::ptr::null_mut();
        }
        let om = om as *mut AlifCPPMethodMirror;
        // `ALIF_NEWREF(_cls)`, not XNEWREF: the C++ increfs without a null test here, and
        // the null case was rejected above.
        (*om).class_ = alifRustC_objects_newref(cls);
        &mut (*om).func as *mut AlifCPPFunctionMirror
    } else {
        if !cls.is_null() {
            alifRustC_meth_systemError(ERR_CLASS_WITHOUT_METHOD, (*def).name);
            return core::ptr::null_mut();
        }
        let op = alifRustC_meth_gcNew(0);
        if op.is_null() {
            return core::ptr::null_mut();
        }
        op as *mut AlifCPPFunctionMirror
    };

    (*op).weakRefList = core::ptr::null_mut();
    (*op).ml_ = ml;
    (*op).self_ = xnewref(self_);
    (*op).module_ = xnewref(module);
    (*op).vectorCall = alifRustC_meth_vectorCall(vc);
    alifRustC_cell_track(op as *mut c_void);
    op as *mut c_void
}

/// The three mirrors against `offsetof`, in one probe: 0 when equal, else the first index
/// that disagrees, offset by 200 so the message says which struct it was.
pub unsafe fn layoutMismatch() -> AlifIntT {
    let mut got = [0usize; 17];
    alifRustC_meth_layout(got.as_mut_ptr());
    let want = [
        core::mem::size_of::<AlifMethodDefMirror>(),
        core::mem::offset_of!(AlifMethodDefMirror, name),
        core::mem::offset_of!(AlifMethodDefMirror, flags),
        core::mem::size_of::<AlifCPPFunctionMirror>(),
        core::mem::offset_of!(AlifCPPFunctionMirror, ml_),
        core::mem::offset_of!(AlifCPPFunctionMirror, self_),
        core::mem::offset_of!(AlifCPPFunctionMirror, module_),
        core::mem::offset_of!(AlifCPPFunctionMirror, weakRefList),
        core::mem::offset_of!(AlifCPPFunctionMirror, vectorCall),
        core::mem::size_of::<AlifCPPMethodMirror>(),
        core::mem::offset_of!(AlifCPPMethodMirror, func),
        core::mem::offset_of!(AlifCPPMethodMirror, class_),
        core::mem::size_of::<AlifObjectMirror>(),
        core::mem::offset_of!(AlifObjectMirror, tp),
        0,
        0,
        0,
    ];
    let mut i = 0;
    while i < want.len() {
        if want[i] != 0 && got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    0
}

extern "C" {
    fn alifRustC_meth_layout(out: *mut usize);
}
