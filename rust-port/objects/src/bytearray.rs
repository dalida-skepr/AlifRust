//! ByteArray: the constructor, the resize engine, and the append that uses both.
//!
//! The logical size of a bytearray is not its buffer length. `مصفوفة_ثمانية([1,2,3])`
//! builds a three-byte buffer and leaves `ALIF_SIZE` at 0, so iterating it yields
//! nothing; after `م.اضف(4)` the size becomes 1 and the loop yields only `4`. That is
//! the reference's behaviour, proved by `tests/conformance/cont08_bytearray_size_defect`,
//! and the port reproduces it deliberately. Do not "fix" the size here.
//!
//! `long` in the C++ is `c_long` here on purpose: 64-bit on Linux, 32-bit under MSVC.

use core::ffi::{c_char, c_void};

type AlifIntT = i32;
type AlifSizeT = i64;

const SIZET_MAX: AlifSizeT = AlifSizeT::MAX;

extern "C" {
    fn alifRustC_objects_baNew() -> *mut c_void;
    fn alifRustC_objects_baBytes(o: *mut c_void) -> *mut c_char;
    fn alifRustC_objects_baStart(o: *mut c_void) -> *mut c_char;
    fn alifRustC_objects_baAlloc(o: *mut c_void) -> usize;
    fn alifRustC_objects_baSize(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_baExports(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_baSetSize(o: *mut c_void, n: AlifSizeT);
    fn alifRustC_objects_baSetBuffer(o: *mut c_void, bytes: *mut c_char, start: *mut c_char, alloc: usize);
    fn alifRustC_objects_dataAlloc(n: usize) -> *mut c_char;
    fn alifRustC_objects_dataRealloc(p: *mut c_char, n: usize) -> *mut c_char;
    fn alifRustC_objects_dataFree(p: *mut c_char);
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_none() -> *mut c_void;
    fn alifRustC_objects_baNegSizeError();
    fn alifRustC_objects_baOverflowError();
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_byteArrayFromStringAndSize(
    bytes: *const c_char,
    size: AlifSizeT,
) -> *mut c_void {
    if size < 0 {
        alifRustC_objects_baNegSizeError();
        return core::ptr::null_mut();
    }
    if size == SIZET_MAX {
        return core::ptr::null_mut();
    }

    let new_ = alifRustC_objects_baNew();
    if new_.is_null() {
        return core::ptr::null_mut();
    }

    let mut alloc: usize = 0;
    let mut buf: *mut c_char = core::ptr::null_mut();
    if size == 0 {
        alifRustC_objects_baSetBuffer(new_, core::ptr::null_mut(), core::ptr::null_mut(), 0);
    } else {
        alloc = (size as usize) + 1;
        buf = alifRustC_objects_dataAlloc(alloc);
        if buf.is_null() {
            alifRustC_objects_decref(new_);
            return core::ptr::null_mut();
        }
        if !bytes.is_null() && size > 0 {
            core::ptr::copy_nonoverlapping(bytes, buf, size as usize);
        }
        *buf.add(size as usize) = 0;
        alifRustC_objects_baSetBuffer(new_, buf, buf, alloc);
    }
    alifRustC_objects_baSetSize(new_, size);
    new_
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_byteArrayResize(
    obj: *mut c_void,
    requestedSize: AlifSizeT,
) -> AlifIntT {
    let alloc0 = alifRustC_objects_baAlloc(obj);
    let start = alifRustC_objects_baStart(obj);
    let bytes = alifRustC_objects_baBytes(obj);
    let logicalOffset = start as usize - bytes as usize;
    let mut alloc = alloc0;
    let size = requestedSize as usize;

    if requestedSize == alifRustC_objects_baSize(obj) {
        return 0;
    }
    if alifRustC_objects_baExports(obj) > 0 {
        return -1;
    }

    if size + logicalOffset + 1 <= alloc {
        if size < alloc / 2 {
            alloc = size + 1;
        } else {
            alifRustC_objects_baSetSize(obj, size as AlifSizeT);
            *alifRustC_objects_baBytes(obj).add(size) = 0;
            return 0;
        }
    } else if (size as f64) <= (alloc as f64) * 1.125 {
        alloc = size + (size >> 3) + if size < 9 { 3 } else { 6 };
    } else {
        alloc = size + 1;
    }
    if alloc > SIZET_MAX as usize {
        return -1;
    }

    let sval;
    if logicalOffset > 0 {
        sval = alifRustC_objects_dataAlloc(alloc);
        if sval.is_null() {
            return -1;
        }
        let curSize = alifRustC_objects_baSize(obj) as usize;
        let n = if (requestedSize as usize) < curSize { requestedSize as usize } else { curSize };
        core::ptr::copy_nonoverlapping(start, sval, n);
        alifRustC_objects_dataFree(bytes);
    } else {
        sval = alifRustC_objects_dataRealloc(bytes, alloc);
        if sval.is_null() {
            return -1;
        }
    }

    alifRustC_objects_baSetBuffer(obj, sval, sval, alloc);
    alifRustC_objects_baSetSize(obj, size as AlifSizeT);
    *sval.add(size) = 0;
    0
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_byteArrayAppendImpl(
    obj: *mut c_void,
    item: AlifIntT,
) -> *mut c_void {
    let n = alifRustC_objects_baSize(obj);
    if n == SIZET_MAX {
        alifRustC_objects_baOverflowError();
        return core::ptr::null_mut();
    }
    if alifRustObjects_byteArrayResize(obj, n + 1) < 0 {
        return core::ptr::null_mut();
    }
    *alifRustC_objects_baBytes(obj).add(n as usize) = item as c_char;
    alifRustC_objects_none()
}
