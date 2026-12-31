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

// ---- الخاصية (`PropertyObject`) -------------------------------------------
//
// `property_name` (DescrObject.cpp:1645) و`property_descrGet` (1659). الشكل مقروء من
// `DescrObject.h`، والإزاحات تُفحص في `propertyLayoutMismatch` لا تُفترض.

#[repr(C)]
pub struct AlifPropertyMirror {
    pub objBase: AlifObjectMirror,
    pub propGet: *mut c_void,
    pub propSet: *mut c_void,
    pub propDel: *mut c_void,
    pub propDoc: *mut c_void,
    pub propName: *mut c_void,
    pub getterDoc: AlifIntT,
}

extern "C" {
    fn alifRustC_descr_none() -> *mut c_void;
    fn alifRustC_descr_getOptionalName(o: *mut c_void, out: *mut *mut c_void) -> AlifIntT;
    // يأخذ الكائن لا النوع: ALIF_TYPE قراءة حقل، ولا جسر «نوع الكائن» قائم في هذه الحزمة.
    fn alifRustC_descr_qualNameOf(obj: *mut c_void) -> *mut c_void;
    fn alifRustC_descr_propertyNoGetter(name: *mut c_void, qualname: *mut c_void);
    fn alifRustC_descr_callOneArg(func: *mut c_void, arg: *mut c_void) -> *mut c_void;
    fn alifRustC_descr_propertyLayout(out: *mut usize);
}

/// `ALIF_XDECREF`: الفراغ لا يُحرَّر.
#[inline(always)]
unsafe fn xdecref(o: *mut c_void) {
    if !o.is_null() {
        alifRustC_descr_release(o);
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDescr_propertyName(
    prop: *mut c_void,
    name: *mut *mut c_void,
) -> AlifIntT {
    let p = prop as *mut AlifPropertyMirror;
    if !(*p).propName.is_null() {
        *name = alifRustC_objects_newref((*p).propName);
        return 1;
    }
    if (*p).propGet.is_null() {
        *name = core::ptr::null_mut();
        return 0;
    }
    alifRustC_descr_getOptionalName((*p).propGet, name)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDescr_propertyDescrGet(
    self_: *mut c_void,
    obj: *mut c_void,
    _type: *mut c_void,
) -> *mut c_void {
    if obj.is_null() || obj == alifRustC_descr_none() {
        return alifRustC_objects_newref(self_);
    }
    let p = self_ as *mut AlifPropertyMirror;
    if (*p).propGet.is_null() {
        let mut propname: *mut c_void = core::ptr::null_mut();
        if alifRustDescr_propertyName(self_, &mut propname) < 0 {
            return core::ptr::null_mut();
        }
        let qualname = alifRustC_descr_qualNameOf(obj);
        alifRustC_descr_propertyNoGetter(propname, qualname);
        xdecref(propname);
        xdecref(qualname);
        return core::ptr::null_mut();
    }
    alifRustC_descr_callOneArg((*p).propGet, obj)
}

/// سبعة حقول بعد الرأس: أي إزاحة تنزاح ترجع رقمها، لا تُفترض.
pub unsafe fn propertyLayoutMismatch() -> AlifIntT {
    let mut got = [0usize; 8];
    alifRustC_descr_propertyLayout(got.as_mut_ptr());
    let want = [
        core::mem::size_of::<AlifPropertyMirror>(),
        core::mem::offset_of!(AlifPropertyMirror, objBase),
        core::mem::offset_of!(AlifPropertyMirror, propGet),
        core::mem::offset_of!(AlifPropertyMirror, propSet),
        core::mem::offset_of!(AlifPropertyMirror, propDel),
        core::mem::offset_of!(AlifPropertyMirror, propDoc),
        core::mem::offset_of!(AlifPropertyMirror, propName),
        core::mem::offset_of!(AlifPropertyMirror, getterDoc),
    ];
    let mut i = 0;
    while i < 8 {
        if got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    0
}

// ---- `property_initImpl` (DescrObject.cpp:1835) ----------------------------
//
// `xsetref` لا مخزن عادي: التخزين العادي لا يكسر برنامجًا، بل يسرّب كائنًا لكل خاصية
// تُنشأ. الاسم يقول ذلك عمدًا.

extern "C" {
    fn alifRustC_descr_xsetref(slot: *mut *mut c_void, value: *mut c_void);
    fn alifRustC_descr_getOptionalDoc(o: *mut c_void, out: *mut *mut c_void) -> AlifIntT;
    fn alifRustC_descr_isPropertyType(o: *mut c_void) -> AlifIntT;
    fn alifRustC_descr_setAttrDoc(o: *mut c_void, doc: *mut c_void) -> AlifIntT;
    fn alifRustC_descr_errMatchesAttributeError() -> AlifIntT;
    fn alifRustC_descr_errClear();
}

#[no_mangle]
pub unsafe extern "C" fn alifRustDescr_propertyInitImpl(
    self_: *mut c_void,
    fget: *mut c_void,
    fset: *mut c_void,
    fdel: *mut c_void,
    doc: *mut c_void,
) -> AlifIntT {
    let p = self_ as *mut AlifPropertyMirror;
    let none = alifRustC_descr_none();
    let fget = if fget == none { core::ptr::null_mut() } else { fget };
    let fset = if fset == none { core::ptr::null_mut() } else { fset };
    let fdel = if fdel == none { core::ptr::null_mut() } else { fdel };

    alifRustC_descr_xsetref(&mut (*p).propGet, xnewref(fget));
    alifRustC_descr_xsetref(&mut (*p).propSet, xnewref(fset));
    alifRustC_descr_xsetref(&mut (*p).propDel, xnewref(fdel));
    alifRustC_descr_xsetref(&mut (*p).propDoc, core::ptr::null_mut());
    alifRustC_descr_xsetref(&mut (*p).propName, core::ptr::null_mut());

    (*p).getterDoc = 0;
    let mut propDoc: *mut c_void = core::ptr::null_mut();

    if !doc.is_null() && doc != none {
        propDoc = xnewref(doc);
    } else if !fget.is_null() {
        let rc = alifRustC_descr_getOptionalDoc(fget, &mut propDoc);
        if rc < 0 {
            return rc;
        }
        if propDoc == none {
            propDoc = core::ptr::null_mut();
            alifRustC_descr_release(none);
        }
        if !propDoc.is_null() {
            (*p).getterDoc = 1;
        }
    }

    if alifRustC_descr_isPropertyType(self_) != 0 {
        alifRustC_descr_xsetref(&mut (*p).propDoc, propDoc);
    } else {
        if propDoc.is_null() {
            propDoc = alifRustC_objects_newref(none);
        }
        let err = alifRustC_descr_setAttrDoc(self_, propDoc);
        alifRustC_descr_release(propDoc);
        if err < 0 {
            if (*p).getterDoc == 0 && alifRustC_descr_errMatchesAttributeError() != 0 {
                alifRustC_descr_errClear();
                return 0;
            }
            return -1;
        }
    }
    0
}
