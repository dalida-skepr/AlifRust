//! مكرِّر المتتاليات: إنشاؤه، خطوته التالية، وتحريره.
//!
//! الإزاحات من `offsetof` عند الإقلاع، والتخصيص يبقى على جانب ++C عبر جسر واحد
//! (`seqIterAlloc`) — الموزِّع لا يُلمس من هنا، والكائن يُسجَّل في GC كما في ++C.

use core::ffi::c_void;

use crate::AlifIntT;

extern "C" {
    fn alifRustC_objects_seqIterOffsets(out: *mut usize);
    fn alifRustC_objects_seqIterAlloc() -> *mut c_void;
    fn alifRustC_objects_gcOp(kind: AlifIntT, o: *mut c_void);
    fn alifRustC_objects_sequenceOp(kind: AlifIntT, seq: *mut c_void, index: crate::AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_exceptionMatchesKind(kind: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_errSetString(kind: AlifIntT, msg: *const u8);
    fn alifRustC_objects_errClear();
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_xdecref(o: *mut c_void);
}

static mut IT_INDEX_OFF: usize = 0;
static mut IT_SEQ_OFF: usize = 0;

const ITER_MAX_MSG: &[u8] = "مؤشر التكرار كبير جداً\0".as_bytes();

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_seqIterInit() -> AlifIntT {
    let mut c = [0usize; 2];
    alifRustC_objects_seqIterOffsets(c.as_mut_ptr());
    IT_INDEX_OFF = c[0];
    IT_SEQ_OFF = c[1];
    0
}

#[inline]
unsafe fn seqField(it: *mut c_void) -> *mut *mut c_void {
    (it as *mut u8).add(IT_SEQ_OFF) as *mut *mut c_void
}

#[inline]
unsafe fn indexField(it: *mut c_void) -> *mut crate::AlifSizeT {
    (it as *mut u8).add(IT_INDEX_OFF) as *mut crate::AlifSizeT
}

/// مكرِّر على متتالية: يرفض ما ليس متتالية، ويُسجّل الكائن في GC.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_seqIterNew(seq: *mut c_void) -> *mut c_void {
    if alifRustC_objects_sequenceOp(0, seq, 0).is_null() {
        return core::ptr::null_mut();
    }
    let it = alifRustC_objects_seqIterAlloc();
    if it.is_null() {
        return core::ptr::null_mut();
    }
    *indexField(it) = 0;
    *seqField(it) = alifRustC_objects_newref(seq);
    alifRustC_objects_gcOp(0, it);
    it
}

/// الخطوة التالية: عنصر جديد، أو nullptr مع إغلاق المكرِّر عند نهاية المتتالية.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_iterNext(iterator: *mut c_void) -> *mut c_void {
    let seq = *seqField(iterator);
    if seq.is_null() {
        return core::ptr::null_mut();
    }
    let index = *indexField(iterator);
    if index == crate::AlifSizeT::MAX {
        alifRustC_objects_errSetString(0, ITER_MAX_MSG.as_ptr());
        return core::ptr::null_mut();
    }

    let result = alifRustC_objects_sequenceOp(1, seq, index);
    if !result.is_null() {
        *indexField(iterator) = index + 1;
        return result;
    }
    if alifRustC_objects_exceptionMatchesKind(0) != 0 || alifRustC_objects_exceptionMatchesKind(1) != 0 {
        alifRustC_objects_errClear();
        *seqField(iterator) = core::ptr::null_mut();
        alifRustC_objects_decref(seq);
    }
    core::ptr::null_mut()
}

/// التحرير: إخراج من GC، تحرير المتتالية، ثم حذف الكائن.
#[no_mangle]
pub unsafe extern "C" fn alifRustAbstract_iterDealloc(it: *mut c_void) {
    alifRustC_objects_gcOp(1, it);
    alifRustC_objects_xdecref(*seqField(it));
    alifRustC_objects_gcOp(2, it);
}
