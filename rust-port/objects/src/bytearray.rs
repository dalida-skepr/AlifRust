//! ByteArray: the constructor, the resize engine, and the append that uses both.
//!
//! The logical size of a bytearray is not its buffer length. `مصفوفة_ثمانية([1,2,3])`
//! builds a three-byte buffer and leaves `ALIF_SIZE` at 0, so iterating it yields
//! nothing; after `م.اضف(4)` the size becomes 1 and the loop yields only `4`. That is
//! the reference's behaviour, proved by `tests/conformance/cont08_bytearray_size_defect`,
//! and the port reproduces it deliberately. Do not "fix" the size here.
//!
//! `long` in the C++ is `c_long` here on purpose: 64-bit on Linux, 32-bit under MSVC.

use core::ffi::{c_char, c_long, c_void};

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

// ---- byteArray_extend and _get_bytevalue (ported) -------------------------
extern "C" {
    fn alifRustC_objects_errorOccurred() -> AlifIntT;
    fn alifRustC_objects_checkBuffer(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_objectGetIter(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_iterNext(it: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_baSetSlice(
        self_: *mut c_void,
        lo: AlifSizeT,
        hi: AlifSizeT,
        it: *mut c_void,
    ) -> AlifIntT;
    fn alifRustC_objects_lengthHint(o: *mut c_void, dflt: AlifSizeT) -> AlifSizeT;
    fn alifRustC_objects_longAsLongAndOverflow(o: *mut c_void, overflow: *mut AlifIntT) -> c_long;
    fn alifRustC_objects_isUStr(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_baRangeError();
    fn alifRustC_objects_baExtendNotIterableError(o: *mut c_void);
    fn alifRustC_objects_baExtendStrError();
    fn alifRustC_objects_typeErrorMatches() -> AlifIntT;
}

/// `_get_bytevalue`: 1 and the value, or 0 with an exception set. The `-1` check comes
/// first because a legitimate `-1` and a failed conversion are indistinguishable from
/// the return value alone.
unsafe fn getBytevalue(arg: *mut c_void, value: *mut AlifIntT) -> AlifIntT {
    let mut overflow: AlifIntT = 0;
    let faceValue = alifRustC_objects_longAsLongAndOverflow(arg, &mut overflow);
    if faceValue == -1 && alifRustC_objects_errorOccurred() != 0 {
        *value = -1;
        return 0;
    }
    if faceValue < 0 || faceValue >= 256 {
        // This includes an overflow in the conversion to C long.
        alifRustC_objects_baRangeError();
        *value = -1;
        return 0;
    }
    *value = faceValue as AlifIntT;
    1
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_byteArrayExtend(
    self_: *mut c_void,
    iterableOfInts: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_checkBuffer(iterableOfInts) != 0 {
        let n = alifRustC_objects_baSize(self_);
        if alifRustC_objects_baSetSlice(self_, n, n, iterableOfInts) == -1 {
            return core::ptr::null_mut();
        }
        return alifRustC_objects_none();
    }

    let it = alifRustC_objects_objectGetIter(iterableOfInts);
    if it.is_null() {
        if alifRustC_objects_typeErrorMatches() != 0 {
            alifRustC_objects_baExtendNotIterableError(iterableOfInts);
        }
        return core::ptr::null_mut();
    }

    let mut bufSize = alifRustC_objects_lengthHint(iterableOfInts, 32);
    if bufSize == -1 {
        alifRustC_objects_decref(it);
        return core::ptr::null_mut();
    }

    let byteArrayObj = alifRustObjects_byteArrayFromStringAndSize(core::ptr::null(), bufSize);
    if byteArrayObj.is_null() {
        alifRustC_objects_decref(it);
        return core::ptr::null_mut();
    }
    let mut buf = alifRustC_objects_baBytes(byteArrayObj);
    let mut len: AlifSizeT = 0;

    loop {
        let item = alifRustC_objects_iterNext(it);
        if item.is_null() {
            break;
        }
        let mut value: AlifIntT = 0;
        if getBytevalue(item, &mut value) == 0 {
            if alifRustC_objects_typeErrorMatches() != 0
                && alifRustC_objects_isUStr(iterableOfInts) != 0
            {
                alifRustC_objects_baExtendStrError();
            }
            alifRustC_objects_decref(item);
            alifRustC_objects_decref(it);
            alifRustC_objects_decref(byteArrayObj);
            return core::ptr::null_mut();
        }
        *buf.add(len as usize) = value as c_char;
        len += 1;
        alifRustC_objects_decref(item);

        if len >= bufSize {
            if len == SIZET_MAX {
                alifRustC_objects_decref(it);
                alifRustC_objects_decref(byteArrayObj);
                return core::ptr::null_mut();
            }
            let addition = len >> 1;
            bufSize = if addition > SIZET_MAX - len - 1 {
                SIZET_MAX
            } else {
                len + addition + 1
            };
            if alifRustObjects_byteArrayResize(byteArrayObj, bufSize) < 0 {
                alifRustC_objects_decref(it);
                alifRustC_objects_decref(byteArrayObj);
                return core::ptr::null_mut();
            }
            buf = alifRustC_objects_baBytes(byteArrayObj);
        }
    }
    alifRustC_objects_decref(it);

    if alifRustC_objects_errorOccurred() != 0 {
        alifRustC_objects_decref(byteArrayObj);
        return core::ptr::null_mut();
    }

    // Resize down to the exact size before it is appended.
    if alifRustObjects_byteArrayResize(byteArrayObj, len) < 0 {
        alifRustC_objects_decref(byteArrayObj);
        return core::ptr::null_mut();
    }

    let n = alifRustC_objects_baSize(self_);
    if alifRustC_objects_baSetSlice(self_, n, n, byteArrayObj) == -1 {
        alifRustC_objects_decref(byteArrayObj);
        return core::ptr::null_mut();
    }
    alifRustC_objects_decref(byteArrayObj);
    alifRustC_objects_none()
}

// ---- byteArray_setSliceLinear -------------------------------------------------
//
// The C++ clamps `lo`/`hi` before it gets here; this routine trusts them, exactly as
// the original did. `_can_resize` is `exports == 0`: a bytearray whose data has been
// exported may not be reallocated underneath its exporter.
//
// One deliberate difference, behaviourally identical: the final copy uses memmove
// semantics instead of memcpy. The C++ passed a plain memcpy, which is undefined when
// the source overlaps the destination; nothing reachable from the language does that,
// but the safe primitive costs nothing and cannot corrupt a buffer silently.

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_byteArraySetSliceLinear(
    self_: *mut c_void,
    lo: AlifSizeT,
    hi: AlifSizeT,
    bytes: *mut c_char,
    bytesLen: AlifSizeT,
) -> AlifIntT {
    let avail = hi - lo;
    let mut buf = alifRustC_objects_baStart(self_);
    let growth = bytesLen - avail;
    let mut res: AlifIntT = 0;

    if growth < 0 {
        if alifRustC_objects_baExports(self_) > 0 {
            return -1;
        }
        if lo == 0 {
            // Shrink from the front: advance the logical start instead of moving bytes.
            let base = alifRustC_objects_baBytes(self_);
            let start = alifRustC_objects_baStart(self_);
            let alloc = alifRustC_objects_baAlloc(self_);
            alifRustC_objects_baSetBuffer(self_, base, start.offset((-growth) as isize), alloc);
        } else {
            let size = alifRustC_objects_baSize(self_);
            core::ptr::copy(
                buf.offset(hi as isize),
                buf.offset((lo + bytesLen) as isize),
                (size - hi) as usize,
            );
        }
        if alifRustObjects_byteArrayResize(self_, alifRustC_objects_baSize(self_) + growth) < 0 {
            if lo == 0 {
                let base = alifRustC_objects_baBytes(self_);
                let start = alifRustC_objects_baStart(self_);
                let alloc = alifRustC_objects_baAlloc(self_);
                alifRustC_objects_baSetBuffer(self_, base, start.offset(growth as isize), alloc);
                return -1;
            }
            alifRustC_objects_baSetSize(self_, alifRustC_objects_baSize(self_) + growth);
            res = -1;
        }
        buf = alifRustC_objects_baStart(self_);
    } else if growth > 0 {
        if alifRustC_objects_baSize(self_) > SIZET_MAX - growth {
            return -1;
        }
        if alifRustObjects_byteArrayResize(self_, alifRustC_objects_baSize(self_) + growth) < 0 {
            return -1;
        }
        buf = alifRustC_objects_baStart(self_);
        let size = alifRustC_objects_baSize(self_);
        core::ptr::copy(
            buf.offset(hi as isize),
            buf.offset((lo + bytesLen) as isize),
            (size - lo - bytesLen) as usize,
        );
    }

    if bytesLen > 0 {
        core::ptr::copy(bytes, buf.offset(lo as isize), bytesLen as usize);
    }
    res
}

// ---- byteArray_setSlice -------------------------------------------------------
//
// Reached from the language through `م.اطل(ث"...")`: extend asks for a slice that
// spans the whole array. A value that is not the array itself must expose the buffer
// protocol; `مصفوفة_ثمانية` does not, so the reference's TypeError stands as it is.

#[repr(C)]
pub struct AlifBuffer {
    pub buf: *mut c_void,
    pub obj: *mut c_void,
    pub len: AlifSizeT,
    pub itemSize: AlifSizeT,
    pub readonly: AlifIntT,
    pub nDim: AlifIntT,
    pub format: *mut c_char,
    pub shape: *mut AlifSizeT,
    pub strides: *mut AlifSizeT,
    pub subOffsets: *mut AlifSizeT,
    pub internal: *mut c_void,
}

extern "C" {
    fn alifRustC_objects_bufferSimple() -> AlifIntT;
    fn alifRustC_objects_getBufferView(x: *mut c_void, view: *mut c_void, flags: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_bufferReleaseView(view: *mut c_void);
    fn alifRustC_objects_byteArraySetSliceTypeError(v: *mut c_void);
    fn alifRustC_objects_byteArrayFromStringAndSize(s: *const u8, size: AlifSizeT) -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_byteArraySetSlice(
    self_: *mut c_void,
    lo: AlifSizeT,
    hi: AlifSizeT,
    values: *mut c_void,
) -> AlifIntT {
    let mut lo = lo;
    let mut hi = hi;
    let mut vbytes: AlifBuffer = core::mem::zeroed();
    vbytes.len = -1;

    if values == self_ {
        let copy = alifRustC_objects_byteArrayFromStringAndSize(
            alifRustC_objects_baBytes(self_) as *const u8,
            alifRustC_objects_baSize(self_),
        );
        if copy.is_null() {
            return -1;
        }
        let err = alifRustObjects_byteArraySetSlice(self_, lo, hi, copy);
        alifRustC_objects_decref(copy);
        return err;
    }

    let bytes: *mut c_char;
    let needed: AlifSizeT;
    if values.is_null() {
        bytes = core::ptr::null_mut();
        needed = 0;
    } else {
        let viewPtr = &mut vbytes as *mut AlifBuffer as *mut c_void;
        if alifRustC_objects_getBufferView(values, viewPtr, alifRustC_objects_bufferSimple()) != 0 {
            alifRustC_objects_byteArraySetSliceTypeError(values);
            return -1;
        }
        needed = vbytes.len;
        bytes = vbytes.buf as *mut c_char;
    }

    if lo < 0 {
        lo = 0;
    }
    if hi < lo {
        hi = lo;
    }
    let selfSize = alifRustC_objects_baSize(self_);
    if hi > selfSize {
        hi = selfSize;
    }

    let res = alifRustObjects_byteArraySetSliceLinear(self_, lo, hi, bytes, needed);
    if vbytes.len != -1 {
        alifRustC_objects_bufferReleaseView(&mut vbytes as *mut AlifBuffer as *mut c_void);
    }
    res
}
