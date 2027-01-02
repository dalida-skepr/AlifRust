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
    fn alifRustC_objects_nullOperandGuard() -> AlifIntT;
    fn alifRustC_objects_nullStackRefBits() -> usize;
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
    fn alifRustC_objects_tupleCheckExact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_listCheckExact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_listAsTuple(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_getIter(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_lengthHint(o: *mut c_void, d: crate::AlifSizeT) -> crate::AlifSizeT;
    fn alifRustC_objects_tupleNew(n: crate::AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleResize(res: *mut *mut c_void, n: crate::AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_tupleSetItem(t: *mut c_void, i: crate::AlifSizeT, v: *mut c_void);
    fn alifRustC_objects_iterNext(it: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_seqContainsSlot(seq: *mut c_void, ob: *mut c_void, out: *mut AlifIntT) -> AlifIntT;
    fn alifRustC_objects_richCompareBool(a: *mut c_void, b: *mut c_void, op: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_exceptionMatchesTypeError() -> AlifIntT;
    fn alifRustC_objects_errSetString(kind: AlifIntT, msg: *const u8);
    fn alifRustC_objects_eqOp() -> AlifIntT;
    fn alifRustC_objects_longCheckKind(o: *mut c_void, kind: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_numberIndexSlot(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_longCopy(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_longAsSizeT(o: *mut c_void) -> crate::AlifSizeT;
    fn alifRustC_objects_threadErrObj() -> *mut c_void;
    fn alifRustC_objects_givenExceptionMatchesOverflow(e: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_errClear();
    fn alifRustC_objects_longIsNegative(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_indexErr(kind: AlifIntT, exc: *mut c_void, o: *mut c_void);
    fn alifRustC_objects_lenSlot(o: *mut c_void, out: *mut crate::AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_typeErrorMatchesAndClear() -> AlifIntT;
    fn alifRustC_objects_lengthHintMethod(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_callNoArgs(f: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_lengthHintErr(kind: AlifIntT, o: *mut c_void);
    fn alifRustC_objects_bufferOffsets(out: *mut usize);
    fn alifRustC_objects_bufConsts(out: *mut u64);
    fn alifRustC_objects_bufferReleaseProcs(obj: *mut c_void, view: *mut c_void);
    fn alifRustC_objects_callOneArg(f: *mut c_void, a: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_typeNotAliasError(o: *mut c_void);
}


static mut BUF_BUF_OFF: usize = 0;
static mut BUF_OBJ_OFF: usize = 0;
static mut BUF_LEN_OFF: usize = 0;
static mut BUF_ITEMSIZE_OFF: usize = 0;
static mut BUF_READONLY_OFF: usize = 0;
static mut BUF_NDIM_OFF: usize = 0;
static mut BUF_FORMAT_OFF: usize = 0;
static mut BUF_SHAPE_OFF: usize = 0;
static mut BUF_STRIDES_OFF: usize = 0;
static mut BUF_SUBOFF_OFF: usize = 0;
static mut BUF_INTERNAL_OFF: usize = 0;
static mut BUF_SIMPLE: AlifIntT = 0;
static mut BUF_READ: AlifIntT = 0;
static mut BUF_WRITE: AlifIntT = 0;
static mut BUF_WRITABLE: AlifIntT = 0;
static mut BUF_FORMAT: AlifIntT = 0;
static mut BUF_ND: AlifIntT = 0;
static mut BUF_STRIDES: AlifIntT = 0;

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
    {
        let mut b = [0usize; 11];
        alifRustC_objects_bufferOffsets(b.as_mut_ptr());
        BUF_BUF_OFF = b[0];
        BUF_OBJ_OFF = b[1];
        BUF_LEN_OFF = b[2];
        BUF_ITEMSIZE_OFF = b[3];
        BUF_READONLY_OFF = b[4];
        BUF_NDIM_OFF = b[5];
        BUF_FORMAT_OFF = b[6];
        BUF_SHAPE_OFF = b[7];
        BUF_STRIDES_OFF = b[8];
        BUF_SUBOFF_OFF = b[9];
        BUF_INTERNAL_OFF = b[10];
        let mut k = [0u64; 7];
        alifRustC_objects_bufConsts(k.as_mut_ptr());
        BUF_SIMPLE = k[0] as AlifIntT;
        BUF_READ = k[1] as AlifIntT;
        BUF_WRITE = k[2] as AlifIntT;
        BUF_WRITABLE = k[3] as AlifIntT;
        BUF_FORMAT = k[4] as AlifIntT;
        BUF_ND = k[5] as AlifIntT;
        BUF_STRIDES = k[6] as AlifIntT;
    }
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
    // قيمة «غير مرتبطة» مش كائن: `typeOf` عليها بتفكّ وسمها وتقرا عند 0x18.
    // الحارس هنا بيمسك الفئة كلها — أي مسار بيوصّل قيمة غير مرتبطة لعملية.
    let nullBits = alifRustC_objects_nullStackRefBits();
    if v.is_null() || v as usize == nullBits || w.is_null() || w as usize == nullBits {
        alifRustC_objects_nullOperandGuard();
        return core::ptr::null_mut();
    }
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

// ---- المتتاليات: قراءة وإسناد وحذف عنصر ---------------------------------------

type SeqItemFn = unsafe extern "C" fn(*mut c_void, crate::AlifSizeT) -> *mut c_void;
type SeqLenFn = unsafe extern "C" fn(*mut c_void) -> crate::AlifSizeT;
type SeqAssItemFn = unsafe extern "C" fn(*mut c_void, crate::AlifSizeT, *mut c_void) -> AlifIntT;

#[inline(always)]
unsafe fn asSequence(t: *mut u8) -> *mut u8 {
    *(t.add(TYPE_ASSEQUENCE_OFF) as *const *mut u8)
}

#[inline(always)]
unsafe fn asMapping(t: *mut u8) -> *mut u8 {
    *(t.add(TYPE_ASMAPPING_OFF) as *const *mut u8)
}

#[inline(always)]
unsafe fn ptrAt(base: *mut u8, off: usize) -> *const c_void {
    *(base.add(off) as *const *const c_void)
}

/// المؤشر السالب يُحوَّل بإضافة الطول **قبل** النداء، والطول السالب خطأ يُمرَّر كما هو.
#[inline(always)]
unsafe fn adjustIndex(m: *mut u8, s: *mut c_void, i: crate::AlifSizeT) -> Option<crate::AlifSizeT> {
    if i >= 0 {
        return Some(i);
    }
    let len_slot = ptrAt(m, SEQ_LENGTH_OFF);
    if len_slot.is_null() {
        return Some(i);
    }
    let f: SeqLenFn = core::mem::transmute(len_slot);
    let l = f(s);
    if l < 0 {
        return None;
    }
    Some(i + l)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_sequenceGetItem(
    s: *mut c_void,
    i: crate::AlifSizeT,
) -> *mut c_void {
    if s.is_null() {
        return alifRustC_objects_nullError();
    }
    let t = typeOf(s);
    let m = asSequence(t);
    if !m.is_null() {
        let item = ptrAt(m, SEQ_ITEM_OFF);
        if !item.is_null() {
            let idx = match adjustIndex(m, s, i) {
                Some(v) => v,
                None => return core::ptr::null_mut(),
            };
            let f: SeqItemFn = core::mem::transmute(item);
            return f(s, idx);
        }
    }
    let mm = asMapping(t);
    if !mm.is_null() && !ptrAt(mm, MAP_SUBSCRIPT_OFF).is_null() {
        return alifRustC_objects_typeError1(0, s);
    }
    alifRustC_objects_typeError1(1, s)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_sequenceSetItem(
    s: *mut c_void,
    i: crate::AlifSizeT,
    o: *mut c_void,
) -> AlifIntT {
    if s.is_null() {
        alifRustC_objects_nullError();
        return -1;
    }
    let t = typeOf(s);
    let m = asSequence(t);
    if !m.is_null() {
        let ass = ptrAt(m, SEQ_ASSITEM_OFF);
        if !ass.is_null() {
            let idx = match adjustIndex(m, s, i) {
                Some(v) => v,
                None => return -1,
            };
            let f: SeqAssItemFn = core::mem::transmute(ass);
            return f(s, idx, o);
        }
    }
    let mm = asMapping(t);
    if !mm.is_null() && !ptrAt(mm, MAP_ASSSUBSCRIPT_OFF).is_null() {
        alifRustC_objects_typeError1(2, s);
        return -1;
    }
    alifRustC_objects_typeError1(3, s);
    -1
}

/// الحذف هو الإسناد بقيمة فارغة: `assItem(s, i, null)`، وهي نفس دلالة ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_sequenceDelItem(
    s: *mut c_void,
    i: crate::AlifSizeT,
) -> AlifIntT {
    if s.is_null() {
        alifRustC_objects_nullError();
        return -1;
    }
    let t = typeOf(s);
    let m = asSequence(t);
    if !m.is_null() {
        let ass = ptrAt(m, SEQ_ASSITEM_OFF);
        if !ass.is_null() {
            let idx = match adjustIndex(m, s, i) {
                Some(v) => v,
                None => return -1,
            };
            let f: SeqAssItemFn = core::mem::transmute(ass);
            return f(s, idx, core::ptr::null_mut());
        }
    }
    let mm = asMapping(t);
    if !mm.is_null() && !ptrAt(mm, MAP_ASSSUBSCRIPT_OFF).is_null() {
        alifRustC_objects_typeError1(2, s);
        return -1;
    }
    alifRustC_objects_typeError1(4, s);
    -1
}

// ---- الفهرس: `alifObject_getItem` و`alifObject_delItem` ----------------------
//
// ترتيب المحاولات هو الدلالة: خريطة، ثم متتالية بفهرس صحيح، ثم نوع (`[]` على
// صنف)، ثم خطأ. أي إعادة ترتيب تغيّر سلوكًا يقرأه المستخدم.

type MapSubscriptFn = unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void;
type MapAssSubscriptFn =
    unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> AlifIntT;

#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_objectGetItem(
    o: *mut c_void,
    key: *mut c_void,
) -> *mut c_void {
    if o.is_null() || key.is_null() {
        return alifRustC_objects_nullError();
    }
    let t = typeOf(o);

    let mm = asMapping(t);
    if !mm.is_null() {
        let sub = ptrAt(mm, MAP_SUBSCRIPT_OFF);
        if !sub.is_null() {
            let f: MapSubscriptFn = core::mem::transmute(sub);
            return f(o, key);
        }
    }

    let ms = asSequence(t);
    if !ms.is_null() && !ptrAt(ms, SEQ_ITEM_OFF).is_null() {
        if alifRustC_objects_indexCheck(key) != 0 {
            let kv = alifRustC_objects_asSizeTIndex(key);
            return alifRustAbstract_sequenceGetItem(o, kv);
        }
        return alifRustC_objects_typeError1(5, key);
    }

    if alifRustC_objects_isTypeObj(o) != 0 {
        if alifRustC_objects_isTypeType(o) != 0 {
            return alifRustC_objects_genericAlias(o, key);
        }
        let mut meth: *mut c_void = core::ptr::null_mut();
        if alifRustC_objects_classGetItem(o, &mut meth) < 0 {
            return core::ptr::null_mut();
        }
        if !meth.is_null() && meth != alifRustC_objects_none() {
            let res = alifRustC_objects_callOneArg(meth, key);
            alifRustC_objects_decref(meth);
            return res;
        }
        alifRustC_objects_xdecref(meth);
        alifRustC_objects_typeNotAliasError(o);
        return core::ptr::null_mut();
    }

    alifRustC_objects_typeError1(6, o)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_objectDelItem(
    o: *mut c_void,
    key: *mut c_void,
) -> AlifIntT {
    if o.is_null() || key.is_null() {
        alifRustC_objects_nullError();
        return -1;
    }
    let t = typeOf(o);

    let mm = asMapping(t);
    if !mm.is_null() {
        let ass = ptrAt(mm, MAP_ASSSUBSCRIPT_OFF);
        if !ass.is_null() {
            let f: MapAssSubscriptFn = core::mem::transmute(ass);
            return f(o, key, core::ptr::null_mut());
        }
    }

    let ms = asSequence(t);
    if !ms.is_null() {
        if alifRustC_objects_indexCheck(key) != 0 {
            let kv = alifRustC_objects_asSizeTIndex(key);
            if kv == -1 && alifRustC_objects_errOccurred() != 0 {
                return -1;
            }
            return alifRustAbstract_sequenceDelItem(o, kv);
        }
        if !ptrAt(ms, SEQ_ASSITEM_OFF).is_null() {
            alifRustC_objects_typeError1(5, key);
            return -1;
        }
    }

    alifRustC_objects_typeError1(4, o);
    -1
}


/// `alifObject_setItem`: نفس ترتيب `getItem` - خريطة، ثم متتالية بفهرس صحيح، ثم خطأ.
/// لا جسر جديد هنا: كل ما تحتاجه موجود من الشريحتين السابقتين.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_objectSetItem(
    o: *mut c_void,
    key: *mut c_void,
    value: *mut c_void,
) -> AlifIntT {
    if o.is_null() || key.is_null() || value.is_null() {
        alifRustC_objects_nullError();
        return -1;
    }
    let t = typeOf(o);

    let mm = asMapping(t);
    if !mm.is_null() {
        let ass = ptrAt(mm, MAP_ASSSUBSCRIPT_OFF);
        if !ass.is_null() {
            let f: MapAssSubscriptFn = core::mem::transmute(ass);
            return f(o, key, value);
        }
    }

    let ms = asSequence(t);
    if !ms.is_null() {
        if alifRustC_objects_indexCheck(key) != 0 {
            let kv = alifRustC_objects_asSizeTIndex(key);
            if kv == -1 && alifRustC_objects_errOccurred() != 0 {
                return -1;
            }
            return alifRustAbstract_sequenceSetItem(o, kv, value);
        }
        if !ptrAt(ms, SEQ_ASSITEM_OFF).is_null() {
            alifRustC_objects_typeError1(5, key);
            return -1;
        }
    }

    alifRustC_objects_typeError1(3, o);
    -1
}

// ---- توريث الأصناف: `abstract_isSubclass` وتوأمها -----------------------------
//
// التوأمان متطابقان إلا في نص رسالة التكرار (إنجليزي وعربي)، وهو نص يظهر في تتبّع
// الخطأ فيقرأه المستخدم، فلا يُوحَّد. الحلقة تختصر سلسلة الوراثة المفردة بلا نداء
// متكرر، ثم تنادي متكررة عند التفرّع - وهو الفرق بين سلسلة طويلة تعمل وانهيار.
extern "C" {
    fn alifRustC_objects_tupleSize(t: *mut c_void) -> crate::AlifSizeT;
    fn alifRustC_objects_tupleItems(t: *mut c_void, low: crate::AlifSizeT) -> *const *mut c_void;
    fn alifRustC_objects_abstractGetBases(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_enterRecursiveCall(name: *const u8) -> AlifIntT;
    fn alifRustC_objects_leaveRecursiveCall();
}

#[inline(always)]
unsafe fn baseAt(bases: *mut c_void, i: crate::AlifSizeT) -> *mut c_void {
    *alifRustC_objects_tupleItems(bases, 0).add(i as usize)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_isSubclass(
    derived_in: *mut c_void,
    cls: *mut c_void,
) -> AlifIntT {
    let mut derived = derived_in;
    let mut bases: *mut c_void = core::ptr::null_mut();
    loop {
        if derived == cls {
            alifRustC_objects_xdecref(bases);
            return 1;
        }
        alifRustC_objects_xdecref(bases);
        bases = alifRustC_objects_abstractGetBases(derived);
        if bases.is_null() {
            if alifRustC_objects_errOccurred() != 0 {
                return -1;
            }
            return 0;
        }
        let n = alifRustC_objects_tupleSize(bases);
        if n == 0 {
            alifRustC_objects_decref(bases);
            return 0;
        }
        if n == 1 {
            derived = baseAt(bases, 0);
            continue;
        }
        if alifRustC_objects_enterRecursiveCall(b" in __isSubclass__\0".as_ptr()) != 0 {
            alifRustC_objects_decref(bases);
            return -1;
        }
        let mut r: AlifIntT = 0;
        let mut i: crate::AlifSizeT = 0;
        while i < n {
            r = alifRustAbstract_isSubclass(baseAt(bases, i), cls);
            if r != 0 {
                break;
            }
            i += 1;
        }
        alifRustC_objects_leaveRecursiveCall();
        alifRustC_objects_decref(bases);
        return r;
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_isSubClass(
    derived_in: *mut c_void,
    cls: *mut c_void,
) -> AlifIntT {
    let mut derived = derived_in;
    let mut bases: *mut c_void = core::ptr::null_mut();
    loop {
        if derived == cls {
            alifRustC_objects_xdecref(bases);
            return 1;
        }
        alifRustC_objects_xdecref(bases);
        bases = alifRustC_objects_abstractGetBases(derived);
        if bases.is_null() {
            if alifRustC_objects_errOccurred() != 0 {
                return -1;
            }
            return 0;
        }
        let n = alifRustC_objects_tupleSize(bases);
        if n == 0 {
            alifRustC_objects_decref(bases);
            return 0;
        }
        if n == 1 {
            derived = baseAt(bases, 0);
            continue;
        }
        if alifRustC_objects_enterRecursiveCall(" في __isSubClass__\0".as_bytes().as_ptr()) != 0 {
            alifRustC_objects_decref(bases);
            return -1;
        }
        let mut r: AlifIntT = 0;
        let mut i: crate::AlifSizeT = 0;
        while i < n {
            r = alifRustAbstract_isSubClass(baseAt(bases, i), cls);
            if r != 0 {
                break;
            }
            i += 1;
        }
        alifRustC_objects_leaveRecursiveCall();
        alifRustC_objects_decref(bases);
        return r;
    }
}

/// `tuple(v)`: نسخ دقيق، أو تحويل قائمة، أو سحب من مكرِّر مع تقدير حجم ثم قصّه.
/// التخمين يُقصّ في النهاية، فالسعة الزائدة لا تبقى في الكائن.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_sequenceTuple(v: *mut c_void) -> *mut c_void {
    use crate::AlifSizeT;

    if v.is_null() {
        return alifRustC_objects_nullError();
    }
    if alifRustC_objects_tupleCheckExact(v) != 0 {
        return alifRustC_objects_newref(v);
    }
    if alifRustC_objects_listCheckExact(v) != 0 {
        return alifRustC_objects_listAsTuple(v);
    }

    let it = alifRustC_objects_getIter(v);
    if it.is_null() {
        return core::ptr::null_mut();
    }

    let mut n = alifRustC_objects_lengthHint(v, 10);
    if n == -1 {
        alifRustC_objects_decref(it);
        return core::ptr::null_mut();
    }
    let mut result = alifRustC_objects_tupleNew(n);
    if result.is_null() {
        alifRustC_objects_decref(it);
        return core::ptr::null_mut();
    }

    let mut j: AlifSizeT = 0;
    loop {
        let item = alifRustC_objects_iterNext(it);
        if item.is_null() {
            if alifRustC_objects_errOccurred() != 0 {
                alifRustC_objects_xdecref(result);
                alifRustC_objects_decref(it);
                return core::ptr::null_mut();
            }
            break;
        }
        if j >= n {
            // النمو أسرع قليلًا من القائمة لأن الزيادة تُسترد قبل نهاية الدالة.
            let mut newn: usize = n as usize;
            newn += 10;
            newn += newn >> 2;
            if newn > (AlifSizeT::MAX as usize) {
                alifRustC_objects_decref(item);
                alifRustC_objects_xdecref(result);
                alifRustC_objects_decref(it);
                return core::ptr::null_mut();
            }
            n = newn as AlifSizeT;
            if alifRustC_objects_tupleResize(&mut result, n) != 0 {
                alifRustC_objects_decref(item);
                alifRustC_objects_xdecref(result);
                alifRustC_objects_decref(it);
                return core::ptr::null_mut();
            }
        }
        alifRustC_objects_tupleSetItem(result, j, item);
        j += 1;
    }

    if j < n && alifRustC_objects_tupleResize(&mut result, j) != 0 {
        alifRustC_objects_xdecref(result);
        alifRustC_objects_decref(it);
        return core::ptr::null_mut();
    }

    alifRustC_objects_decref(it);
    result
}

const ITERSEARCH_COUNT: AlifIntT = 1;
const ITERSEARCH_INDEX: AlifIntT = 2;
const ITERSEARCH_CONTAINS: AlifIntT = 3;

const OVERFLOW_MSG: &[u8] = "العد تجاوز حجم الرقم الصحيح في c++\0".as_bytes();
const NOT_FOUND_MSG: &[u8] = "سلسلة.مؤشر(س): س ليست في السلسلة\0".as_bytes();

/// بحث في متتالية: عدّ، فهرس أول تطابق، أو «موجود». يعيد -1 عند خطأ مرفوع.
/// مسار `س في ص` لما لا يكون للنوع خانة `contains`.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_iterSearch(
    seq: *mut c_void,
    obj: *mut c_void,
    operation: AlifIntT,
) -> crate::AlifSizeT {
    use crate::AlifSizeT;

    if seq.is_null() || obj.is_null() {
        alifRustC_objects_nullError();
        return -1;
    }

    let it = alifRustC_objects_getIter(seq);
    if it.is_null() {
        if alifRustC_objects_exceptionMatchesTypeError() != 0 {
            if operation == ITERSEARCH_CONTAINS {
                alifRustC_objects_typeError1(8, seq);
            } else {
                alifRustC_objects_typeError1(9, seq);
            }
        }
        return -1;
    }

    let eq = alifRustC_objects_eqOp();
    let mut n: AlifSizeT = 0;
    let mut wrapped: AlifIntT = 0;
    let mut done = false;
    let mut failed = false;

    loop {
        let item = alifRustC_objects_iterNext(it);
        if item.is_null() {
            if alifRustC_objects_errOccurred() != 0 {
                failed = true;
            }
            break;
        }

        let cmp = alifRustC_objects_richCompareBool(item, obj, eq);
        alifRustC_objects_decref(item);
        if cmp < 0 {
            failed = true;
            break;
        }
        if cmp > 0 {
            if operation == ITERSEARCH_COUNT {
                if n == AlifSizeT::MAX {
                    alifRustC_objects_errSetString(0, OVERFLOW_MSG.as_ptr().cast());
                    failed = true;
                    break;
                }
                n += 1;
            } else if operation == ITERSEARCH_INDEX {
                if wrapped != 0 {
                    alifRustC_objects_errSetString(0, OVERFLOW_MSG.as_ptr().cast());
                    failed = true;
                    break;
                }
                done = true;
                break;
            } else {
                // ALIF_ITERSEARCH_CONTAINS
                n = 1;
                done = true;
                break;
            }
        }

        if operation == ITERSEARCH_INDEX {
            if n == AlifSizeT::MAX {
                wrapped = 1;
            }
            n += 1;
        }
    }

    if !done && !failed && operation == ITERSEARCH_INDEX {
        alifRustC_objects_errSetString(1, NOT_FOUND_MSG.as_ptr().cast());
        failed = true;
    }
    if failed {
        n = -1;
    }

    alifRustC_objects_decref(it);
    n
}

/// `س في ص`: خانة `contains` للنوع أولًا، ثم بحث بالمكرِّر.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_sequenceContains(
    seq: *mut c_void,
    obj: *mut c_void,
) -> AlifIntT {
    let mut res: AlifIntT = 0;
    if alifRustC_objects_seqContainsSlot(seq, obj, &mut res) != 0 {
        return res;
    }
    alifRustAbstract_iterSearch(seq, obj, ITERSEARCH_CONTAINS) as AlifIntT
}

/// `__مؤشر__` على كائن: عدد صحيح كما هو، أو خانة النوع، أو خطأ نوع.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_numberIndex(item: *mut c_void) -> *mut c_void {
    if item.is_null() {
        return alifRustC_objects_nullError();
    }
    if alifRustC_objects_longCheckKind(item, 0) != 0 {
        return alifRustC_objects_newref(item);
    }
    if alifRustC_objects_indexCheck(item) == 0 {
        alifRustC_objects_indexErr(0, core::ptr::null_mut(), item);
        return core::ptr::null_mut();
    }

    let result = alifRustC_objects_numberIndexSlot(item);
    if result.is_null() || alifRustC_objects_longCheckKind(result, 1) != 0 {
        return result;
    }
    if alifRustC_objects_longCheckKind(result, 0) == 0 {
        alifRustC_objects_indexErr(1, core::ptr::null_mut(), result);
        alifRustC_objects_decref(result);
        return core::ptr::null_mut();
    }
    result
}

/// `__مؤشر__` مع ضمان النوع الدقيق: يُنسخ النوع الفرعي إلى عدد صحيح تام.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_numberIndexExact(item: *mut c_void) -> *mut c_void {
    let mut result = alifRustAbstract_numberIndex(item);
    if !result.is_null() && alifRustC_objects_longCheckKind(result, 1) == 0 {
        let copy = alifRustC_objects_longCopy(result);
        alifRustC_objects_decref(result);
        result = copy;
    }
    result
}

/// فهرس بحجم مؤشر: يعيد -1 عند خطأ، ويستخدم `err` لرسالة «لا يتسع» إن أُعطي.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_numberAsSizeT(
    item: *mut c_void,
    err: *mut c_void,
) -> crate::AlifSizeT {
    use crate::AlifSizeT;

    let value = alifRustAbstract_numberIndex(item);
    if value.is_null() {
        return -1;
    }

    let mut result = alifRustC_objects_longAsSizeT(value);
    if result == -1 {
        let run_err = alifRustC_objects_threadErrObj();
        if !run_err.is_null() && alifRustC_objects_givenExceptionMatchesOverflow(run_err) != 0 {
            alifRustC_objects_errClear();
            if err.is_null() {
                result = if alifRustC_objects_longIsNegative(value) != 0 {
                    AlifSizeT::MIN
                } else {
                    AlifSizeT::MAX
                };
            } else {
                alifRustC_objects_indexErr(2, err, item);
            }
        }
    }

    alifRustC_objects_decref(value);
    result
}

/// تقدير الحجم: `طول()` إن وُجد، ثم `__lengthHint__`، وإلا القيمة الافتراضية.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_lengthHint(
    o: *mut c_void,
    defaultValue: crate::AlifSizeT,
) -> crate::AlifSizeT {
    use crate::AlifSizeT;

    let mut res: AlifSizeT = 0;
    if alifRustC_objects_lenSlot(o, &mut res) != 0 {
        if res < 0 {
            if alifRustC_objects_typeErrorMatchesAndClear() == 0 {
                return -1;
            }
        } else {
            return res;
        }
    }

    let hint = alifRustC_objects_lengthHintMethod(o);
    if hint.is_null() {
        if alifRustC_objects_errOccurred() != 0 {
            return -1;
        }
        return defaultValue;
    }

    let result = alifRustC_objects_callNoArgs(hint);
    alifRustC_objects_decref(hint);
    if result.is_null() {
        if alifRustC_objects_typeErrorMatchesAndClear() != 0 {
            return defaultValue;
        }
        return -1;
    }
    if result == alifRustC_objects_notImplementedBorrowed() {
        alifRustC_objects_decref(result);
        return defaultValue;
    }
    if alifRustC_objects_longCheckKind(result, 0) == 0 {
        alifRustC_objects_lengthHintErr(0, result);
        alifRustC_objects_decref(result);
        return -1;
    }

    let res = alifRustC_objects_longAsSizeT(result);
    alifRustC_objects_decref(result);
    if res < 0 && alifRustC_objects_errOccurred() != 0 {
        return -1;
    }
    if res < 0 {
        alifRustC_objects_lengthHintErr(1, core::ptr::null_mut());
        return -1;
    }
    res
}

#[inline]
unsafe fn bufField(view: *mut c_void, off: usize) -> *mut *mut c_void {
    (view as *mut u8).add(off) as *mut *mut c_void
}

/// تعبئة `AlifBuffer` من مخزن خام: كل الخانات تُكتب كما في ++C، والكتابة على
/// القارئ فقط مرفوضة.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_bufferFillInfo(
    view: *mut c_void,
    obj: *mut c_void,
    buf: *mut c_void,
    len: crate::AlifSizeT,
    readonly: AlifIntT,
    flags: AlifIntT,
) -> AlifIntT {
    use crate::AlifSizeT;

    if view.is_null() {
        return -1;
    }

    if flags != BUF_SIMPLE {
        if flags == BUF_READ || flags == BUF_WRITE {
            return -1;
        }
        if (flags & BUF_WRITABLE) == BUF_WRITABLE && readonly == 1 {
            return -1;
        }
    }

    *bufField(view, BUF_OBJ_OFF) = if obj.is_null() {
        core::ptr::null_mut()
    } else {
        alifRustC_objects_newref(obj)
    };
    *bufField(view, BUF_BUF_OFF) = buf;
    *((view as *mut u8).add(BUF_LEN_OFF) as *mut AlifSizeT) = len;
    *((view as *mut u8).add(BUF_READONLY_OFF) as *mut AlifIntT) = readonly;
    *((view as *mut u8).add(BUF_ITEMSIZE_OFF) as *mut AlifSizeT) = 1;
    *bufField(view, BUF_FORMAT_OFF) = core::ptr::null_mut();
    if (flags & BUF_FORMAT) == BUF_FORMAT {
        *bufField(view, BUF_FORMAT_OFF) = b"B\0".as_ptr() as *mut c_void;
    }
    *((view as *mut u8).add(BUF_NDIM_OFF) as *mut AlifIntT) = 1;
    *bufField(view, BUF_SHAPE_OFF) = core::ptr::null_mut();
    if (flags & BUF_ND) == BUF_ND {
        *bufField(view, BUF_SHAPE_OFF) = (view as *mut u8).add(BUF_LEN_OFF) as *mut c_void;
    }
    *bufField(view, BUF_STRIDES_OFF) = core::ptr::null_mut();
    if (flags & BUF_STRIDES) == BUF_STRIDES {
        *bufField(view, BUF_STRIDES_OFF) = (view as *mut u8).add(BUF_ITEMSIZE_OFF) as *mut c_void;
    }
    *bufField(view, BUF_SUBOFF_OFF) = core::ptr::null_mut();
    *bufField(view, BUF_INTERNAL_OFF) = core::ptr::null_mut();
    0
}

/// إطلاق المخزن: يمنح النوع فرصته (`releaseBuffer`) ثم يُحرّر الكائن.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_bufferRelease(view: *mut c_void) {
    let obj = *bufField(view, BUF_OBJ_OFF);
    if obj.is_null() {
        return;
    }
    alifRustC_objects_bufferReleaseProcs(obj, view);
    *bufField(view, BUF_OBJ_OFF) = core::ptr::null_mut();
    alifRustC_objects_decref(obj);
}
