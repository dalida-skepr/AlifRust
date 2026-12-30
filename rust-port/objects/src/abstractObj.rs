//! توزيع العمليات الثنائية والثلاثية على خانات النوع.
//!
//! لا قفل ولا تخصيص هنا: قراءة خانة، ثم نداء مؤشر دالة، ثم تحرير عند
//! `NotImplemented`. الإزاحات تُقرأ من `offsetof` عند الإقلاع لا من مرآة تُنسخ،
//! على قاعدة «بنية عريضة باردة → accessors» (AlifTypeObject ~50 حقلًا).

use core::ffi::c_void;

use crate::AlifIntT;

type BinaryFn = unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void;
type TernaryFn = unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void;

extern "C" {
    fn alifRustC_objects_abstractOffsets(out: *mut usize);
    fn alifRustC_objects_xdecref(o: *mut c_void);
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_errOccurred() -> AlifIntT;
    fn alifRustC_objects_notImplementedBorrowed() -> *mut c_void;
    fn alifRustC_objects_none() -> *mut c_void;
    fn alifRustC_objects_isSubType(a: *mut c_void, b: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_typeError2(op: *const u8, t1: *const u8, t2: *const u8);
    fn alifRustC_objects_typeError3(op: *const u8, t1: *const u8, t2: *const u8, t3: *const u8);
    fn alifRustC_objects_nullError() -> *mut c_void;
    fn alifRustC_objects_typeError1(kind: AlifIntT, o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_indexCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_asSizeTIndex(o: *mut c_void) -> crate::AlifSizeT;
    fn alifRustC_objects_isTypeObj(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isTypeType(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_genericAlias(o: *mut c_void, k: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_classGetItem(o: *mut c_void, meth: *mut *mut c_void) -> AlifIntT;
    fn alifRustC_objects_callOneArg(f: *mut c_void, a: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_typeNotAliasError(o: *mut c_void);
}

static mut OBJ_TYPE_OFF: usize = 0;
static mut TYPE_ASNUMBER_OFF: usize = 0;
static mut TYPE_NAME_OFF: usize = 0;
static mut TYPE_ASSEQUENCE_OFF: usize = 0;
static mut TYPE_ASMAPPING_OFF: usize = 0;
static mut SEQ_ITEM_OFF: usize = 0;
static mut SEQ_LENGTH_OFF: usize = 0;
static mut SEQ_ASSITEM_OFF: usize = 0;
static mut MAP_SUBSCRIPT_OFF: usize = 0;
static mut MAP_ASSSUBSCRIPT_OFF: usize = 0;

/// يُنادى مرة عند تهيئة الذاكرة، قبل أي برنامج: إزاحة خاطئة هنا تعني قراءة خانة
/// نوع من مكان خطأ، وهي أسوأ من التوقف.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_abstractInit() -> AlifIntT {
    let mut c = [0usize; 10];
    alifRustC_objects_abstractOffsets(c.as_mut_ptr());
    OBJ_TYPE_OFF = c[0];
    TYPE_ASNUMBER_OFF = c[1];
    TYPE_NAME_OFF = c[2];
    TYPE_ASSEQUENCE_OFF = c[3];
    TYPE_ASMAPPING_OFF = c[4];
    SEQ_ITEM_OFF = c[5];
    SEQ_LENGTH_OFF = c[6];
    SEQ_ASSITEM_OFF = c[7];
    MAP_SUBSCRIPT_OFF = c[8];
    MAP_ASSSUBSCRIPT_OFF = c[9];
    0
}

#[inline(always)]
unsafe fn typeOf(o: *mut c_void) -> *mut u8 {
    *((o as *mut u8).add(OBJ_TYPE_OFF) as *mut *mut u8)
}

#[inline(always)]
unsafe fn numberMethods(t: *mut u8) -> *mut u8 {
    *(t.add(TYPE_ASNUMBER_OFF) as *const *mut u8)
}

#[inline(always)]
unsafe fn typeName(t: *mut u8) -> *const u8 {
    *(t.add(TYPE_NAME_OFF) as *const *const u8)
}

/// `NB_BINOP`: الخانة تأتي **إزاحة بايت** من `NB_SLOT`، لا رقمًا ترتيبيًا.
#[inline(always)]
unsafe fn slot(methods: *mut u8, off: AlifIntT) -> *const c_void {
    *(methods.offset(off as isize) as *const *const c_void)
}

/// `binary_op1`: خانة `v` أولًا، ثم خانة `w` إن اختلف نوعها، مع تفضيل النوع الأخص.
/// ترتيب المحاولات هو الدلالة كلها، فلا يُعاد ترتيبه.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_binaryOp1(
    v: *mut c_void,
    w: *mut c_void,
    op_slot: AlifIntT,
) -> *mut c_void {
    let tv = typeOf(v);
    let tw = typeOf(w);

    let mv = numberMethods(tv);
    let mut slot_v: *const c_void = core::ptr::null();
    if !mv.is_null() {
        slot_v = slot(mv, op_slot);
    }

    let mut slot_w: *const c_void = core::ptr::null();
    if tw != tv {
        let mw = numberMethods(tw);
        if !mw.is_null() {
            slot_w = slot(mw, op_slot);
            if slot_w == slot_v {
                slot_w = core::ptr::null();
            }
        }
    }

    let not_implemented = alifRustC_objects_notImplementedBorrowed();

    if !slot_v.is_null() {
        if !slot_w.is_null() && alifRustC_objects_isSubType(tw as *mut c_void, tv as *mut c_void) != 0 {
            let f: BinaryFn = core::mem::transmute(slot_w);
            let x = f(v, w);
            if x != not_implemented {
                return x;
            }
            alifRustC_objects_xdecref(x);
            slot_w = core::ptr::null();
        }
        let f: BinaryFn = core::mem::transmute(slot_v);
        let x = f(v, w);
        if x != not_implemented {
            return x;
        }
        alifRustC_objects_xdecref(x);
    }

    if !slot_w.is_null() {
        let f: BinaryFn = core::mem::transmute(slot_w);
        let x = f(v, w);
        if x != not_implemented {
            return x;
        }
        alifRustC_objects_xdecref(x);
    }

    not_implemented
}

/// `ternary_op`: نفس ترتيب `binary_op1` ثم خانة الطرف الثالث، ثم خطأ النوع.
/// الرسالتان تختلفان بحسب `z == None`، وهي تفصيلة يقرأها المستخدم.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_ternaryOp(
    v: *mut c_void,
    w: *mut c_void,
    z: *mut c_void,
    op_slot: AlifIntT,
    op_name: *const u8,
) -> *mut c_void {
    let tv = typeOf(v);
    let tw = typeOf(w);

    let mv = numberMethods(tv);
    let mut slot_v: *const c_void = core::ptr::null();
    if !mv.is_null() {
        slot_v = slot(mv, op_slot);
    }

    let mut slot_w: *const c_void = core::ptr::null();
    if tw != tv {
        let mw = numberMethods(tw);
        if !mw.is_null() {
            slot_w = slot(mw, op_slot);
            if slot_w == slot_v {
                slot_w = core::ptr::null();
            }
        }
    }

    let not_implemented = alifRustC_objects_notImplementedBorrowed();

    if !slot_v.is_null() {
        if !slot_w.is_null() && alifRustC_objects_isSubType(tw as *mut c_void, tv as *mut c_void) != 0 {
            let f: TernaryFn = core::mem::transmute(slot_w);
            let x = f(v, w, z);
            if x != not_implemented {
                return x;
            }
            alifRustC_objects_xdecref(x);
            slot_w = core::ptr::null();
        }
        let f: TernaryFn = core::mem::transmute(slot_v);
        let x = f(v, w, z);
        if x != not_implemented {
            return x;
        }
        alifRustC_objects_xdecref(x);
    }

    if !slot_w.is_null() {
        let f: TernaryFn = core::mem::transmute(slot_w);
        let x = f(v, w, z);
        if x != not_implemented {
            return x;
        }
        alifRustC_objects_xdecref(x);
    }

    let tz = typeOf(z);
    let mz = numberMethods(tz);
    if !mz.is_null() {
        let mut slot_z = slot(mz, op_slot);
        if slot_z == slot_v || slot_z == slot_w {
            slot_z = core::ptr::null();
        }
        if !slot_z.is_null() {
            let f: TernaryFn = core::mem::transmute(slot_z);
            let x = f(v, w, z);
            if x != not_implemented {
                return x;
            }
            alifRustC_objects_xdecref(x);
        }
    }

    if z == alifRustC_objects_none() {
        alifRustC_objects_typeError2(op_name, typeName(tv), typeName(tw));
    } else {
        alifRustC_objects_typeError3(op_name, typeName(tv), typeName(tw), typeName(tz));
    }
    core::ptr::null_mut()
}
