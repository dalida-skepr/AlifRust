//! `DescrObject.cpp`: building a method descriptor - the object that makes `x.upper` a
//! bound method when `upper` is a builtin.
//!
//! `descr_new` and `alifDescr_newMethod` are one slice because the second is a flag switch
//! on top of the first: splitting them would pay the allocator and string bridges twice.

use core::ffi::c_void;

use crate::layout::{AlifDescrMirror, AlifMethodDefMirror, AlifMethodDescrMirror, AlifObjectMirror};

type AlifIntT = i32;

// `METHOD_*` values read from `MethodObject.h:35-124`, not assumed.
const METHOD_VARARGS: i32 = 0x0001;
const METHOD_KEYWORDS: i32 = 0x0002;
const METHOD_NOARGS: i32 = 0x0004;
const METHOD_O: i32 = 0x0008;
const METHOD_FASTCALL: i32 = 0x0080;
const METHOD_METHOD: i32 = 0x0200;

const VC_VARARGS: AlifIntT = 0;
const VC_VARARGS_KEYWORDS: AlifIntT = 1;
const VC_FASTCALL: AlifIntT = 2;
const VC_FASTCALL_KEYWORDS: AlifIntT = 3;
const VC_NOARGS: AlifIntT = 4;
const VC_O: AlifIntT = 5;
const VC_FASTCALL_KEYWORDS_METHOD: AlifIntT = 6;

extern "C" {
    fn alifRustC_descr_genericAlloc(which: AlifIntT) -> *mut c_void;
    fn alifRustC_descr_setDeferredRefcount(o: *mut c_void);
    fn alifRustC_descr_internFromString(s: *const u8) -> *mut c_void;
    fn alifRustC_descr_methodVectorCall(which: AlifIntT) -> *mut c_void;
    fn alifRustC_descr_badFlagsError(name: *const u8);
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_descr_layout(out: *mut usize);
}

/// `ALIF_XNEWREF`: a null type stays null.
#[inline(always)]
unsafe fn xnewref(o: *mut c_void) -> *mut c_void {
    if o.is_null() {
        core::ptr::null_mut()
    } else {
        alifRustC_objects_newref(o)
    }
}

/// `descr_name`: the name only when it really is a string, otherwise nothing.
#[no_mangle]
pub unsafe extern "C" fn alifRustDescr_name(descr: *mut c_void) -> *mut c_void {
    let d = descr as *mut AlifDescrMirror;
    if (*d).name.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustC_descr_isUStr((*d).name) == 0 {
        return core::ptr::null_mut();
    }
    (*d).name
}

extern "C" {
    fn alifRustC_descr_isUStr(o: *mut c_void) -> AlifIntT;
}

/// `descr_new`: one generic allocation, the deferred refcount, the type, and the interned
/// name. When the name cannot be interned the C++ sets the descriptor to null, which is a
/// release of the reference the allocation carried - not a plain null store.
#[no_mangle]
pub unsafe extern "C" fn alifRustDescr_new(
    which: AlifIntT,
    type_: *mut c_void,
    name: *const u8,
) -> *mut c_void {
    let descr = alifRustC_descr_genericAlloc(which);
    if descr.is_null() {
        return core::ptr::null_mut();
    }
    alifRustC_descr_setDeferredRefcount(descr);
    let d = descr as *mut AlifDescrMirror;
    (*d).type_ = xnewref(type_);
    (*d).name = alifRustC_descr_internFromString(name);
    if (*d).name.is_null() {
        alifRustC_descr_release(descr);
        return core::ptr::null_mut();
    }
    (*d).qualname = core::ptr::null_mut();
    descr
}

extern "C" {
    fn alifRustC_descr_release(o: *mut c_void);
}

/// `alifDescr_newMethod`: the flag switch, then the descriptor, then its two fields.
#[no_mangle]
pub unsafe extern "C" fn alifRustDescr_newMethod(
    type_: *mut c_void,
    method: *mut c_void,
) -> *mut c_void {
    let m = method as *mut AlifMethodDefMirror;
    let flags = (*m).flags;
    let vc = match flags & (METHOD_VARARGS | METHOD_FASTCALL | METHOD_NOARGS | METHOD_O
        | METHOD_KEYWORDS | METHOD_METHOD)
    {
        x if x == METHOD_VARARGS => VC_VARARGS,
        x if x == (METHOD_VARARGS | METHOD_KEYWORDS) => VC_VARARGS_KEYWORDS,
        x if x == METHOD_FASTCALL => VC_FASTCALL,
        x if x == (METHOD_FASTCALL | METHOD_KEYWORDS) => VC_FASTCALL_KEYWORDS,
        x if x == METHOD_NOARGS => VC_NOARGS,
        x if x == METHOD_O => VC_O,
        x if x == (METHOD_METHOD | METHOD_FASTCALL | METHOD_KEYWORDS) => {
            VC_FASTCALL_KEYWORDS_METHOD
        }
        _ => {
            alifRustC_descr_badFlagsError((*m).name);
            return core::ptr::null_mut();
        }
    };

    // `_alifMethodDescrType_` is type 1 in the allocator bridge.
    let descr = alifRustDescr_new(1, type_, (*m).name);
    if descr.is_null() {
        return core::ptr::null_mut();
    }
    let d = descr as *mut AlifMethodDescrMirror;
    (*d).method = method;
    (*d).vectorCall = alifRustC_descr_methodVectorCall(vc);
    descr
}

/// The two descriptor mirrors against `offsetof`, in one probe.
pub unsafe fn layoutMismatch() -> AlifIntT {
    let mut got = [0usize; 9];
    alifRustC_descr_layout(got.as_mut_ptr());
    let want = [
        core::mem::size_of::<AlifDescrMirror>(),
        core::mem::offset_of!(AlifDescrMirror, type_),
        core::mem::offset_of!(AlifDescrMirror, name),
        core::mem::offset_of!(AlifDescrMirror, qualname),
        core::mem::size_of::<AlifMethodDescrMirror>(),
        core::mem::offset_of!(AlifMethodDescrMirror, method),
        core::mem::offset_of!(AlifMethodDescrMirror, vectorCall),
        core::mem::size_of::<AlifObjectMirror>(),
        core::mem::offset_of!(AlifObjectMirror, tp),
    ];
    let mut i = 0;
    while i < 9 {
        if got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    0
}
