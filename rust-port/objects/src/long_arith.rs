//! `LongObject.cpp` arithmetic: the digit-array loops, as `alifRustLongArith_*`.
//!
//! Compare and hash belong to `long_numeric.rs`; conversions and vIadd/vIsub to `long.rs`.
//! This module owns the arithmetic bodies only, and adds no bridge: every C++ accessor it
//! reads already exists on the tree.
//!
//! لا تخصيص هنا إلا عبر `longNew`، ولا قراءة خانة نوع. الإزاحات والثوابت
//! (`ALIFLONG_MASK`/`ALIFLONG_SHIFT`) تُقرأ من ++C عند الإقلاع لا تُنسخ.

use core::ffi::c_void;

use crate::AlifIntT;

extern "C" {
    fn alifRustLong_vIadd(x: *mut u32, m: crate::AlifSizeT, y: *mut u32, n: crate::AlifSizeT) -> u32;
    fn alifRustLong_vIsub(x: *mut u32, m: crate::AlifSizeT, y: *mut u32, n: crate::AlifSizeT) -> u32;
    fn alifRustC_objects_longSetSignAndCount(o: *mut c_void, sign: AlifIntT, n: crate::AlifSizeT);
    fn alifRustC_objects_decrefInt(o: *mut c_void);
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_xdecref(o: *mut c_void);
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_longConsts(out: *mut u64);
    fn alifRustC_objects_bitLengthDigit(v: u32) -> AlifIntT;
    fn alifRustC_objects_vLShift(z: *mut u32, a: *mut u32, size: crate::AlifSizeT, d: AlifIntT) -> u32;
    fn alifRustC_objects_vRShift(z: *mut u32, a: *mut u32, size: crate::AlifSizeT, d: AlifIntT) -> u32;
    fn alifRustC_objects_longNew(size: crate::AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_digitValue(ch: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_isSpace(ch: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_overflowError() -> *mut c_void;
    fn alifRustC_objects_inplaceDivrem1(z: *mut u32, a: *const u32, size: crate::AlifSizeT, n: u32) -> u32;
    fn alifRustC_objects_floatFromDouble(v: f64) -> *mut c_void;
    fn alifRustC_objects_arithmeticError() -> *mut c_void;
    fn alifRustC_objects_longAsInt64(o: *mut c_void, out: *mut i64) -> AlifIntT;
    fn alifRustC_objects_exceptionMatchesOverflow() -> AlifIntT;
    fn alifRustC_objects_errClear();
    fn alifRustC_objects_rShiftBy(o: *mut c_void, by: i64) -> *mut c_void;
    fn alifRustC_objects_lShiftBy(o: *mut c_void, by: i64) -> *mut c_void;
    fn alifRustC_objects_maxStrDigits() -> AlifIntT;
    fn alifRustC_objects_valueError() -> *mut c_void;
    fn alifRustC_objects_errSetString(exc: *mut c_void, msg: *const u8);
    fn alifRustC_objects_intFromString(start: *const u8, end: *const u8,
        res: *mut *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longSize(o: *mut c_void) -> crate::AlifSizeT;
    fn alifRustC_objects_longDigits(o: *mut c_void) -> *mut u32;
    fn alifRustC_objects_longNormalize(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_longFromLong(v: isize) -> *mut c_void;
    fn alifRustC_objects_longFlipSign(o: *mut c_void);
    fn alifRustC_objects_maybeSmallLong(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_isLong(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_notImplementedBorrowed() -> *mut c_void;
    fn alifRustC_objects_longBothAreCompact(a: *mut c_void, b: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longCompactValue(a: *mut c_void) -> crate::AlifSizeT;
    fn alifRustC_objects_longSignedDigitCount(a: *mut c_void) -> crate::AlifSizeT;
    fn alifRustC_objects_longDigitCount(a: *mut c_void) -> crate::AlifSizeT;
    fn alifRustC_objects_longIsNegative(a: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longIsZero(a: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_boolObject(v: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_richCompareOps(out: *mut AlifIntT);
    fn alifRustC_objects_longMediumValue(a: *mut c_void) -> i64;
    fn alifRustC_objects_longFromSTwoDigits(v: i64) -> *mut c_void;
    fn alifRustC_objects_longSameSign(a: *mut c_void, b: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longNegate(pp: *mut *mut c_void);
    fn alifRustC_objects_longIsCompact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longNonCompactSign(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longCopy(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_longLongOf(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_longCompactSign(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_divrem1(a: *mut c_void, n: u32, p_rem: *mut u32) -> *mut c_void;
    fn alifRustC_objects_longGetZero() -> *mut c_void;
    fn alifRustC_objects_raiseDivideByZero() -> AlifIntT;
    fn alifRustC_objects_longIsPositive(a: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longGetOne() -> *mut c_void;
    fn alifRustC_objects_decimalConsts(out: *mut u64);
    fn alifRustC_objects_longFromInt64(v: i64) -> *mut c_void;
    fn alifRustLong_numBits(v: *mut c_void) -> i64;
    fn alifRustLong_asDouble(v: *mut c_void) -> f64;
    fn alifRustC_objects_errOccurred() -> AlifIntT;
    fn alifRustC_objects_refcnt(o: *mut c_void) -> isize;
    fn alifRustLong_asLong(o: *mut c_void) -> core::ffi::c_long;
    fn alifRustLong_compare(a: *mut c_void, b: *mut c_void) -> crate::AlifSizeT;
    fn alifRustC_objects_longIsNonNegativeCompact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longInvmod(a: *mut c_void, n: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_noneBits() -> *mut c_void;
    fn alifRustC_objects_floatPower(v: *mut c_void, w: *mut c_void, x: *mut c_void) -> *mut c_void;
}

static mut LONG_MASK: u32 = 0;
static mut LONG_SHIFT: u32 = 0;
static mut LONG_BASE: u64 = 0;
static mut KARATSUBA_CUTOFF: crate::AlifSizeT = 0;
static mut KARATSUBA_SQUARE_CUTOFF: crate::AlifSizeT = 0;

/// `ALIFHASH_MODULUS` و`ALIFHASH_BITS` تُقرآن من ++C عند الإقلاع لا تُنسخ أرقامًا.
static mut HASH_MODULUS: u64 = 0;
static mut HASH_BITS: u32 = 0;

/// رموز المقارنة (`ALIF_LT`..`ALIF_GE`) تُقرأ من ++C عند الإقلاع لا تُنسخ أرقامًا.
static mut RC_OPS: [AlifIntT; 6] = [0; 6];

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_longInit() -> AlifIntT {
    let mut c = [0u64; 7];
    alifRustC_objects_longConsts(c.as_mut_ptr());
    LONG_MASK = c[0] as u32;
    LONG_SHIFT = c[1] as u32;
    LONG_BASE = c[2];
    KARATSUBA_CUTOFF = c[3] as crate::AlifSizeT;
    KARATSUBA_SQUARE_CUTOFF = c[4] as crate::AlifSizeT;
    HASH_MODULUS = c[5];
    HASH_BITS = c[6] as u32;
    alifRustC_objects_richCompareOps(RC_OPS.as_mut_ptr());
    0
}

/// `a + b` على الأرقام: الأكبر أولًا، ثم حمل واحد في النهاية.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_xAdd(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    let mut x = a;
    let mut y = b;
    let mut size_a = alifRustC_objects_longSize(x);
    let mut size_b = alifRustC_objects_longSize(y);

    if size_a < size_b {
        core::mem::swap(&mut x, &mut y);
        core::mem::swap(&mut size_a, &mut size_b);
    }

    let z = alifRustC_objects_longNew(size_a + 1);
    if z.is_null() {
        return core::ptr::null_mut();
    }

    let dx = alifRustC_objects_longDigits(x);
    let dy = alifRustC_objects_longDigits(y);
    let dz = alifRustC_objects_longDigits(z);

    let mut carry: u64 = 0;
    let mut i: crate::AlifSizeT = 0;
    while i < size_b {
        carry += *dx.offset(i as isize) as u64 + *dy.offset(i as isize) as u64;
        *dz.offset(i as isize) = (carry & LONG_MASK as u64) as u32;
        carry >>= LONG_SHIFT;
        i += 1;
    }
    while i < size_a {
        carry += *dx.offset(i as isize) as u64;
        *dz.offset(i as isize) = (carry & LONG_MASK as u64) as u32;
        carry >>= LONG_SHIFT;
        i += 1;
    }
    *dz.offset(i as isize) = carry as u32;
    alifRustC_objects_longNormalize(z)
}

/// `a * b`: مسار التربيع عندما `a == b`، وإلا الضرب المدرسي.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_xMul(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    let size_a = alifRustC_objects_longSize(a);
    let size_b = alifRustC_objects_longSize(b);

    let z = alifRustC_objects_longNew(size_a + size_b);
    if z.is_null() {
        return core::ptr::null_mut();
    }

    let dz = alifRustC_objects_longDigits(z);
    let zsize = alifRustC_objects_longSize(z);
    core::ptr::write_bytes(dz, 0, zsize as usize);

    let da = alifRustC_objects_longDigits(a);
    let db = alifRustC_objects_longDigits(b);

    if a == b {
        let mut i: crate::AlifSizeT = 0;
        while i < size_a {
            let mut carry: u64 = 0;
            let mut f = *da.offset(i as isize) as u64;
            let mut pz = dz.offset((i << 1) as isize);
            let mut pa = da.offset((i + 1) as isize);
            let paend = da.offset(size_a as isize);

            carry = *pz as u64 + f * f;
            *pz = (carry & LONG_MASK as u64) as u32;
            pz = pz.add(1);
            carry >>= LONG_SHIFT;
            f <<= 1;
            while pa < paend {
                carry += *pz as u64 + (*pa as u64) * f;
                *pz = (carry & LONG_MASK as u64) as u32;
                pz = pz.add(1);
                pa = pa.add(1);
                carry >>= LONG_SHIFT;
            }
            if carry != 0 {
                carry += *pz as u64;
                *pz = (carry & LONG_MASK as u64) as u32;
                carry >>= LONG_SHIFT;
                if carry != 0 {
                    *pz.add(1) = carry as u32;
                }
            }
            i += 1;
        }
    } else {
        let mut i: crate::AlifSizeT = 0;
        while i < size_a {
            let mut carry: u64 = 0;
            let f = *da.offset(i as isize) as u64;
            let mut pz = dz.offset(i as isize);
            let mut pb = db;
            let pbend = db.offset(size_b as isize);

            while pb < pbend {
                carry += *pz as u64 + (*pb as u64) * f;
                *pz = (carry & LONG_MASK as u64) as u32;
                pz = pz.add(1);
                pb = pb.add(1);
                carry >>= LONG_SHIFT;
            }
            if carry != 0 {
                *pz = (*pz).wrapping_add((carry & LONG_MASK as u64) as u32);
            }
            i += 1;
        }
    }
    alifRustC_objects_longNormalize(z)
}

/// `a - b` على الأرقام: الأكبر أولًا، والاستلاف يبقى بتًا واحدًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_xSub(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    let mut x = a;
    let mut y = b;
    let mut size_a = alifRustC_objects_longSize(x);
    let mut size_b = alifRustC_objects_longSize(y);
    let mut sign: AlifIntT = 1;

    if size_a < size_b {
        sign = -1;
        core::mem::swap(&mut x, &mut y);
        core::mem::swap(&mut size_a, &mut size_b);
    } else if size_a == size_b {
        let dx = alifRustC_objects_longDigits(x);
        let dy = alifRustC_objects_longDigits(y);
        let mut i = size_a;
        loop {
            i -= 1;
            if i < 0 {
                return alifRustC_objects_longFromLong(0);
            }
            if *dx.offset(i as isize) != *dy.offset(i as isize) {
                break;
            }
        }
        if *dx.offset(i as isize) < *dy.offset(i as isize) {
            sign = -1;
            core::mem::swap(&mut x, &mut y);
        }
        size_a = i + 1;
        size_b = size_a;
    }

    let z = alifRustC_objects_longNew(size_a);
    if z.is_null() {
        return core::ptr::null_mut();
    }

    let dx = alifRustC_objects_longDigits(x);
    let dy = alifRustC_objects_longDigits(y);
    let dz = alifRustC_objects_longDigits(z);

    let mut borrow: u32 = 0;
    let mut i: crate::AlifSizeT = 0;
    while i < size_b {
        // الحساب غير الموقَّع: الاستلاف يُقصّ إلى بت واحد بعد كل خطوة.
        borrow = (*dx.offset(i as isize))
            .wrapping_sub(*dy.offset(i as isize))
            .wrapping_sub(borrow);
        *dz.offset(i as isize) = borrow & LONG_MASK;
        borrow >>= LONG_SHIFT;
        borrow &= 1;
        i += 1;
    }
    while i < size_a {
        borrow = (*dx.offset(i as isize)).wrapping_sub(borrow);
        *dz.offset(i as isize) = borrow & LONG_MASK;
        borrow >>= LONG_SHIFT;
        borrow &= 1;
        i += 1;
    }

    if sign < 0 {
        alifRustC_objects_longFlipSign(z);
    }
    alifRustC_objects_maybeSmallLong(alifRustC_objects_longNormalize(z))
}

/// قسمة كنوث: إزاحة يسارية للمقسوم والمقسوم عليه، ثم استخراج الأرقام واحدًا
/// واحدًا مع تصحيح التقدير، وأخيرًا إعادة إزاحة الباقي.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_xDivrem(
    v1: *mut c_void,
    w1: *mut c_void,
    pRem: *mut *mut c_void,
) -> *mut c_void {
    use crate::AlifSizeT;

    let mut size_v = alifRustC_objects_longSize(v1);
    let size_w = alifRustC_objects_longSize(w1);

    let v = alifRustC_objects_longNew(size_v + 1);
    if v.is_null() {
        *pRem = core::ptr::null_mut();
        return core::ptr::null_mut();
    }
    let w = alifRustC_objects_longNew(size_w);
    if w.is_null() {
        alifRustC_objects_decref(v);
        *pRem = core::ptr::null_mut();
        return core::ptr::null_mut();
    }

    let dv = alifRustC_objects_longDigits(v);
    let dw = alifRustC_objects_longDigits(w);
    let d1 = alifRustC_objects_longDigits(v1);
    let d2 = alifRustC_objects_longDigits(w1);

    let d = LONG_SHIFT as AlifIntT - alifRustC_objects_bitLengthDigit(*d2.offset((size_w - 1) as isize));
    let mut carry = alifRustC_objects_vLShift(dw, d2, size_w, d);
    carry = alifRustC_objects_vLShift(dv, d1, size_v, d);
    if carry != 0 || *dv.offset((size_v - 1) as isize) >= *dw.offset((size_w - 1) as isize) {
        *dv.offset(size_v as isize) = carry;
        size_v += 1;
    }

    let k = size_v - size_w;
    let a = alifRustC_objects_longNew(k);
    if a.is_null() {
        alifRustC_objects_decref(w);
        alifRustC_objects_decref(v);
        *pRem = core::ptr::null_mut();
        return core::ptr::null_mut();
    }

    let da = alifRustC_objects_longDigits(a);
    let wm1 = *dw.offset((size_w - 1) as isize);
    let wm2 = *dw.offset((size_w - 2) as isize);

    let mut vk = dv.offset(k as isize);
    let mut ak = da.offset(k as isize);
    loop {
        let cur = vk;
        vk = vk.sub(1);
        if cur <= dv {
            break;
        }

        let vtop = *vk.offset(size_w as isize);
        let vv: u64 = ((vtop as u64) << LONG_SHIFT) | *vk.offset((size_w - 1) as isize) as u64;

        let mut q: u32 = (vv / wm1 as u64) as u32;
        let mut r: u32 = (vv % wm1 as u64) as u32;
        while (wm2 as u64) * (q as u64)
            > (((r as u64) << LONG_SHIFT) | *vk.offset((size_w - 2) as isize) as u64)
        {
            q = q.wrapping_sub(1);
            r = r.wrapping_add(wm1);
            if (r as u64) >= LONG_BASE {
                break;
            }
        }

        let mut zhi: i64 = 0;
        let mut i: AlifSizeT = 0;
        while i < size_w {
            let z: i64 = (*vk.offset(i as isize) as i64)
                + zhi
                - (q as i64) * (*dw.offset(i as isize) as i64);
            *vk.offset(i as isize) = (z as u32) & LONG_MASK;
            zhi = z >> LONG_SHIFT;
            i += 1;
        }

        if (vtop as i32 as i64) + zhi < 0 {
            let mut c: u32 = 0;
            let mut i: AlifSizeT = 0;
            while i < size_w {
                c += *vk.offset(i as isize) + *dw.offset(i as isize);
                *vk.offset(i as isize) = c & LONG_MASK;
                c >>= LONG_SHIFT;
                i += 1;
            }
            q = q.wrapping_sub(1);
        }

        ak = ak.sub(1);
        *ak = q;
    }

    alifRustC_objects_vRShift(dw, dv, size_w, d);
    alifRustC_objects_decref(v);

    *pRem = alifRustC_objects_longNormalize(w);
    alifRustC_objects_longNormalize(a)
}

/// شطر عدد إلى نصفين عند `size`: الأعلى والأدنى، كلٌّ مُطبَّع.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_kMulSplit(
    n: *mut c_void,
    size: crate::AlifSizeT,
    high: *mut *mut c_void,
    low: *mut *mut c_void,
) -> AlifIntT {
    use crate::AlifSizeT;

    let size_n = alifRustC_objects_longSize(n);
    let size_lo = if size_n < size { size_n } else { size };
    let size_hi: AlifSizeT = size_n - size_lo;

    let hi = alifRustC_objects_longNew(size_hi);
    if hi.is_null() {
        return -1;
    }
    let lo = alifRustC_objects_longNew(size_lo);
    if lo.is_null() {
        alifRustC_objects_decref(hi);
        return -1;
    }

    let dn = alifRustC_objects_longDigits(n);
    let dlo = alifRustC_objects_longDigits(lo);
    let dhi = alifRustC_objects_longDigits(hi);
    core::ptr::copy_nonoverlapping(dn, dlo, size_lo as usize);
    core::ptr::copy_nonoverlapping(dn.offset(size_lo as isize), dhi, size_hi as usize);

    *high = alifRustC_objects_longNormalize(hi);
    *low = alifRustC_objects_longNormalize(lo);
    0
}

/// ضرب غير متكافئ: شرائح من العدد الأطول تُضرب في الأقصر وتُجمع في الناتج.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_kLopsidedMul(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    use crate::AlifSizeT;

    let asize = alifRustC_objects_longSize(a);
    let mut bsize = alifRustC_objects_longSize(b);

    let ret = alifRustC_objects_longNew(asize + bsize);
    if ret.is_null() {
        return core::ptr::null_mut();
    }
    let dret = alifRustC_objects_longDigits(ret);
    core::ptr::write_bytes(dret, 0, alifRustC_objects_longSize(ret) as usize);

    let bslice = alifRustC_objects_longNew(asize);
    if bslice.is_null() {
        alifRustC_objects_decref(ret);
        return core::ptr::null_mut();
    }

    let db = alifRustC_objects_longDigits(b);
    let dbs = alifRustC_objects_longDigits(bslice);
    let mut nbdone: AlifSizeT = 0;

    while bsize > 0 {
        let nbtouse: AlifSizeT = if bsize < asize { bsize } else { asize };
        core::ptr::copy_nonoverlapping(db.offset(nbdone as isize), dbs, nbtouse as usize);
        alifRustC_objects_longSetSignAndCount(bslice, 1, nbtouse);

        let product = alifRustLongArith_kMul(a, bslice);
        if product.is_null() {
            alifRustC_objects_decref(ret);
            alifRustC_objects_xdecref(bslice);
            return core::ptr::null_mut();
        }

        alifRustLong_vIadd(
            dret.offset(nbdone as isize),
            alifRustC_objects_longSize(ret) - nbdone,
            alifRustC_objects_longDigits(product),
            alifRustC_objects_longSize(product),
        );
        alifRustC_objects_decrefInt(product);

        bsize -= nbtouse;
        nbdone += nbtouse;
    }

    alifRustC_objects_decrefInt(bslice);
    alifRustC_objects_longNormalize(ret)
}

/// كاراتسوبا: شطر، ثلاث ضربات، وجمع/طرح على الأرقام.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_kMul(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    use crate::AlifSizeT;

    let mut x = a;
    let mut y = b;
    let mut asize = alifRustC_objects_longSize(x);
    let mut bsize = alifRustC_objects_longSize(y);

    if asize > bsize {
        core::mem::swap(&mut x, &mut y);
        core::mem::swap(&mut asize, &mut bsize);
    }

    let cutoff = if x == y { KARATSUBA_SQUARE_CUTOFF } else { KARATSUBA_CUTOFF };
    if asize <= cutoff {
        if asize == 0 {
            return alifRustC_objects_longFromLong(0);
        }
        return alifRustLongArith_xMul(x, y);
    }
    if 2 * asize <= bsize {
        return alifRustLongArith_kLopsidedMul(x, y);
    }

    let shift: AlifSizeT = bsize >> 1;
    let mut ah: *mut c_void = core::ptr::null_mut();
    let mut al: *mut c_void = core::ptr::null_mut();
    if alifRustLongArith_kMulSplit(x, shift, &mut ah, &mut al) < 0 {
        return core::ptr::null_mut();
    }

    let mut bh: *mut c_void = core::ptr::null_mut();
    let mut bl: *mut c_void = core::ptr::null_mut();
    if x == y {
        bh = alifRustC_objects_newref(ah);
        bl = alifRustC_objects_newref(al);
    } else if alifRustLongArith_kMulSplit(y, shift, &mut bh, &mut bl) < 0 {
        alifRustC_objects_xdecref(ah);
        alifRustC_objects_xdecref(al);
        return core::ptr::null_mut();
    }

    let ret = alifRustC_objects_longNew(asize + bsize);
    if ret.is_null() {
        alifRustC_objects_xdecref(ah);
        alifRustC_objects_xdecref(al);
        alifRustC_objects_xdecref(bh);
        alifRustC_objects_xdecref(bl);
        return core::ptr::null_mut();
    }
    let dret = alifRustC_objects_longDigits(ret);

    let t1 = alifRustLongArith_kMul(ah, bh);
    if t1.is_null() {
        alifRustC_objects_xdecref(ret);
        alifRustC_objects_xdecref(ah);
        alifRustC_objects_xdecref(al);
        alifRustC_objects_xdecref(bh);
        alifRustC_objects_xdecref(bl);
        return core::ptr::null_mut();
    }
    let t1size = alifRustC_objects_longSize(t1);
    core::ptr::copy_nonoverlapping(
        alifRustC_objects_longDigits(t1),
        dret.offset((2 * shift) as isize),
        t1size as usize,
    );
    let mut gap = alifRustC_objects_longSize(ret) - 2 * shift - t1size;
    if gap != 0 {
        core::ptr::write_bytes(dret.offset((2 * shift + t1size) as isize), 0, gap as usize);
    }

    let t2 = alifRustLongArith_kMul(al, bl);
    if t2.is_null() {
        alifRustC_objects_decref(t1);
        alifRustC_objects_xdecref(ret);
        alifRustC_objects_xdecref(ah);
        alifRustC_objects_xdecref(al);
        alifRustC_objects_xdecref(bh);
        alifRustC_objects_xdecref(bl);
        return core::ptr::null_mut();
    }
    let t2size = alifRustC_objects_longSize(t2);
    core::ptr::copy_nonoverlapping(alifRustC_objects_longDigits(t2), dret, t2size as usize);
    gap = 2 * shift - t2size;
    if gap != 0 {
        core::ptr::write_bytes(dret.offset(t2size as isize), 0, gap as usize);
    }

    let tail_len: AlifSizeT = alifRustC_objects_longSize(ret) - shift;
    alifRustLong_vIsub(
        dret.offset(shift as isize),
        tail_len,
        alifRustC_objects_longDigits(t2),
        t2size,
    );
    alifRustC_objects_decrefInt(t2);

    alifRustLong_vIsub(
        dret.offset(shift as isize),
        tail_len,
        alifRustC_objects_longDigits(t1),
        t1size,
    );
    alifRustC_objects_decrefInt(t1);

    let s1 = alifRustLongArith_xAdd(ah, al);
    if s1.is_null() {
        alifRustC_objects_xdecref(ret);
        alifRustC_objects_xdecref(ah);
        alifRustC_objects_xdecref(al);
        alifRustC_objects_xdecref(bh);
        alifRustC_objects_xdecref(bl);
        return core::ptr::null_mut();
    }
    alifRustC_objects_decrefInt(ah);
    alifRustC_objects_decrefInt(al);

    let s2 = if x == y {
        alifRustC_objects_newref(s1)
    } else {
        let t = alifRustLongArith_xAdd(bh, bl);
        if t.is_null() {
            alifRustC_objects_decref(s1);
            alifRustC_objects_xdecref(ret);
            alifRustC_objects_xdecref(bh);
            alifRustC_objects_xdecref(bl);
            return core::ptr::null_mut();
        }
        t
    };
    alifRustC_objects_decrefInt(bh);
    alifRustC_objects_decrefInt(bl);

    let t3 = alifRustLongArith_kMul(s1, s2);
    alifRustC_objects_decrefInt(s1);
    alifRustC_objects_decrefInt(s2);
    if t3.is_null() {
        alifRustC_objects_xdecref(ret);
        return core::ptr::null_mut();
    }
    alifRustLong_vIadd(
        dret.offset(shift as isize),
        tail_len,
        alifRustC_objects_longDigits(t3),
        alifRustC_objects_longSize(t3),
    );
    alifRustC_objects_decrefInt(t3);

    alifRustC_objects_longNormalize(ret)
}

/// `long_add`: يجمع أو يطرح حسب العلامتين، والمسار المضغوط يسبق كل شيء.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longAdd(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_longBothAreCompact(a, b) != 0 {
        return alifRustC_objects_longFromSTwoDigits(
            alifRustC_objects_longMediumValue(a).wrapping_add(alifRustC_objects_longMediumValue(b)),
        );
    }
    if alifRustC_objects_longIsNegative(a) != 0 {
        if alifRustC_objects_longIsNegative(b) != 0 {
            let z = alifRustLongArith_xAdd(a, b);
            if !z.is_null() {
                alifRustC_objects_longFlipSign(z);
            }
            return z;
        }
        return alifRustLongArith_xSub(b, a);
    }
    if alifRustC_objects_longIsNegative(b) != 0 {
        return alifRustLongArith_xSub(a, b);
    }
    alifRustLongArith_xAdd(a, b)
}

/// `long_sub`: `a - b` بالقلب حيث يلزم.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longSub(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_longBothAreCompact(a, b) != 0 {
        return alifRustC_objects_longFromSTwoDigits(
            alifRustC_objects_longMediumValue(a).wrapping_sub(alifRustC_objects_longMediumValue(b)),
        );
    }
    if alifRustC_objects_longIsNegative(a) != 0 {
        if alifRustC_objects_longIsNegative(b) != 0 {
            return alifRustLongArith_xSub(b, a);
        }
        let z = alifRustLongArith_xAdd(a, b);
        if !z.is_null() {
            alifRustC_objects_longFlipSign(z);
        }
        return z;
    }
    if alifRustC_objects_longIsNegative(b) != 0 {
        return alifRustLongArith_xAdd(a, b);
    }
    alifRustLongArith_xSub(a, b)
}

/// `long_mul`: المسار المضغوط، ثم Karatsuba، ثم تصحيح العلامة.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longMul(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_longBothAreCompact(a, b) != 0 {
        return alifRustC_objects_longFromSTwoDigits(
            alifRustC_objects_longMediumValue(a).wrapping_mul(alifRustC_objects_longMediumValue(b)),
        );
    }
    let z = alifRustLongArith_kMul(a, b);
    if alifRustC_objects_longSameSign(a, b) == 0 && !z.is_null() {
        let mut p = z;
        alifRustC_objects_longNegate(&mut p);
        return p;
    }
    z
}

/// `long_neg`: المسار المضغوط يقلب الرقم مباشرة، والكبير يُنسخ ثم تُقلب علامته.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longNeg(v: *mut c_void) -> *mut c_void {
    if alifRustC_objects_longIsCompact(v) != 0 {
        return alifRustC_objects_longFromSTwoDigits(
            alifRustC_objects_longMediumValue(v).wrapping_neg(),
        );
    }
    let z = alifRustC_objects_longCopy(v);
    if !z.is_null() {
        alifRustC_objects_longFlipSign(z);
    }
    z
}

/// `long_abs`: سالب يُقلب، وغير السالب يُعاد كمرجع جديد كما يفعل `long_long`.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longAbs(v: *mut c_void) -> *mut c_void {
    if alifRustC_objects_longIsNegative(v) != 0 {
        alifRustLongArith_longNeg(v)
    } else {
        alifRustC_objects_longLongOf(v)
    }
}

/// `alifLong_gcd`: خوارزمية ليمر، بإزالة أولية للعلامة وتبديل ليضمن `0 <= b <= a`،
/// ثم حلقة إقليدية على الأعداد التي تفي بخانتين، وأخيرًا إقليدس العادي على `long`.
/// النقل حرفي: كل ملكية مرجع وكل مسار فشل كما في ++C.
unsafe fn gcd_fail(
    a: *mut c_void,
    b: *mut c_void,
    c: *mut c_void,
    d: *mut c_void,
) -> *mut c_void {
    alifRustC_objects_decref(a);
    alifRustC_objects_decref(b);
    alifRustC_objects_xdecref(c);
    alifRustC_objects_xdecref(d);
    core::ptr::null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longGcd(
    a_arg: *mut c_void,
    b_arg: *mut c_void,
) -> *mut c_void {
    use crate::AlifSizeT;

    let mut a: *mut c_void = a_arg;
    let mut b: *mut c_void = b_arg;
    let mut c: *mut c_void = core::ptr::null_mut();
    let mut d: *mut c_void = core::ptr::null_mut();
    let mut r: *mut c_void = core::ptr::null_mut();

    let mut x: i64 = 0;
    let mut y: i64 = 0;
    let mut q: i64;
    let mut s: i64;
    let mut t: i64;
    let mut c_carry: i64;
    let mut d_carry: i64;
    let mut aa: i64;
    let mut bb: i64;
    let mut cc: i64;
    let mut dd: i64;
    let mut tmp: i64;
    let mut n_bits: AlifIntT;
    let mut k: AlifIntT;
    let mut size_a: AlifSizeT;
    let mut size_b: AlifSizeT;
    let mut alloc_a: AlifSizeT;
    let mut alloc_b: AlifSizeT;

    let shift = LONG_SHIFT as i64;
    let mask = LONG_MASK as i64;

    'outer: {
        if alifRustC_objects_longDigitCount(a) <= 2 && alifRustC_objects_longDigitCount(b) <= 2 {
            alifRustC_objects_newref(a);
            alifRustC_objects_newref(b);
            break 'outer;
        }

        a = alifRustLongArith_longAbs(a);
        if a.is_null() {
            return core::ptr::null_mut();
        }
        b = alifRustLongArith_longAbs(b);
        if b.is_null() {
            alifRustC_objects_decref(a);
            return core::ptr::null_mut();
        }
        if alifRustLong_compare(a, b) < 0 {
            r = a;
            a = b;
            b = r;
        }

        alloc_a = alifRustC_objects_longDigitCount(a);
        alloc_b = alifRustC_objects_longDigitCount(b);

        loop {
            size_a = alifRustC_objects_longDigitCount(a);
            if size_a <= 2 {
                break;
            }
            let da = alifRustC_objects_longDigits(a);
            let db = alifRustC_objects_longDigits(b);
            n_bits = alifRustC_objects_bitLengthDigit(*da.offset((size_a - 1) as isize));
            size_b = alifRustC_objects_longDigitCount(b);
            if size_b == 0 {
                if size_a < alloc_a {
                    r = alifRustC_objects_longCopy(a);
                    alifRustC_objects_decref(a);
                } else {
                    r = a;
                }
                alifRustC_objects_decref(b);
                alifRustC_objects_xdecref(c);
                alifRustC_objects_xdecref(d);
                return r;
            }
            x = ((*da.offset((size_a - 1) as isize) as i64) << (2 * shift - n_bits as i64))
                | ((*da.offset((size_a - 2) as isize) as i64) << (shift - n_bits as i64))
                | ((*da.offset((size_a - 3) as isize) as i64) >> n_bits);
            y = (if size_b >= size_a - 2 {
                (*db.offset((size_a - 3) as isize) as i64) >> n_bits
            } else {
                0
            }) | (if size_b >= size_a - 1 {
                (*db.offset((size_a - 2) as isize) as i64) << (shift - n_bits as i64)
            } else {
                0
            }) | (if size_b >= size_a {
                (*db.offset((size_a - 1) as isize) as i64) << (2 * shift - n_bits as i64)
            } else {
                0
            });

            aa = 1;
            bb = 0;
            cc = 0;
            dd = 1;
            k = 0;
            loop {
                if y - cc == 0 {
                    break;
                }
                q = (x + (aa - 1)) / (y - cc);
                s = bb + q * dd;
                t = x - q * y;
                if s > t {
                    break;
                }
                x = y;
                y = t;
                tmp = aa + q * cc;
                aa = dd;
                bb = cc;
                cc = s;
                dd = tmp;
                k += 1;
            }

            if k == 0 {
                if alifRustLongArith_lMod(a, b, &mut r) < 0 {
                    return gcd_fail(a, b, c, d);
                }
                alifRustC_objects_decref(a);
                a = b;
                b = r;
                alloc_a = alloc_b;
                alloc_b = alifRustC_objects_longDigitCount(b);
                continue;
            }

            if k & 1 != 0 {
                tmp = -aa;
                aa = -bb;
                bb = tmp;
                tmp = -cc;
                cc = -dd;
                dd = tmp;
            }

            if !c.is_null() {
                alifRustC_objects_longSetSignAndCount(c, 1, size_a);
            } else if alifRustC_objects_refcnt(a) == 1 {
                c = alifRustC_objects_newref(a);
            } else {
                alloc_a = size_a;
                c = alifRustC_objects_longNew(size_a);
                if c.is_null() {
                    return gcd_fail(a, b, c, d);
                }
            }

            if !d.is_null() {
                alifRustC_objects_longSetSignAndCount(d, 1, size_a);
            } else if alifRustC_objects_refcnt(b) == 1 && size_a <= alloc_b {
                d = alifRustC_objects_newref(b);
                alifRustC_objects_longSetSignAndCount(d, 1, size_a);
            } else {
                alloc_b = size_a;
                d = alifRustC_objects_longNew(size_a);
                if d.is_null() {
                    return gcd_fail(a, b, c, d);
                }
            }

            let mut a_digit = alifRustC_objects_longDigits(a);
            let mut b_digit = alifRustC_objects_longDigits(b);
            let mut c_digit = alifRustC_objects_longDigits(c);
            let mut d_digit = alifRustC_objects_longDigits(d);
            let a_end = alifRustC_objects_longDigits(a).offset(size_a as isize);
            let b_end = alifRustC_objects_longDigits(b).offset(size_b as isize);
            c_carry = 0;
            d_carry = 0;
            while b_digit < b_end {
                c_carry += (aa * *a_digit as i64) - (bb * *b_digit as i64);
                d_carry += (dd * *b_digit as i64) - (cc * *a_digit as i64);
                b_digit = b_digit.add(1);
                a_digit = a_digit.add(1);
                *c_digit = (c_carry & mask) as u32;
                *d_digit = (d_carry & mask) as u32;
                c_digit = c_digit.add(1);
                d_digit = d_digit.add(1);
                c_carry >>= shift;
                d_carry >>= shift;
            }
            while a_digit < a_end {
                c_carry += aa * *a_digit as i64;
                d_carry -= cc * *a_digit as i64;
                a_digit = a_digit.add(1);
                *c_digit = (c_carry & mask) as u32;
                *d_digit = (d_carry & mask) as u32;
                c_digit = c_digit.add(1);
                d_digit = d_digit.add(1);
                c_carry >>= shift;
                d_carry >>= shift;
            }

            alifRustC_objects_newref(c);
            alifRustC_objects_newref(d);
            alifRustC_objects_decref(a);
            alifRustC_objects_decref(b);
            a = alifRustC_objects_longNormalize(c);
            b = alifRustC_objects_longNormalize(d);
        }
        alifRustC_objects_xdecref(c);
        alifRustC_objects_xdecref(d);
    }

    let xl: i64 = alifRustLong_asLong(a) as i64;
    let yl: i64 = alifRustLong_asLong(b) as i64;
    x = if xl < 0 { -xl } else { xl };
    y = if yl < 0 { -yl } else { yl };
    alifRustC_objects_decref(a);
    alifRustC_objects_decref(b);

    while y != 0 {
        t = y;
        y = x % y;
        x = t;
    }
    alifRustC_objects_longFromLong(x as isize)
}

/// `long_bool`: الصدق يعني «ليس صفرًا» فقط؛ لا خطأ ولا تخصيص.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longBool(v: *mut c_void) -> AlifIntT {
    if alifRustC_objects_longIsZero(v) == 0 { 1 } else { 0 }
}

/// `long_float`: التحويل إلى double. الفشل يُعلَن بالخطأ المضبوط لا بالقيمة وحدها،
/// فـ`-1.0` نتيجة صحيحة ما لم يكن هناك خطأ معلَّق.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longFloat(v: *mut c_void) -> *mut c_void {
    let result = alifRustLong_asDouble(v);
    if result == -1.0 && alifRustC_objects_errOccurred() != 0 {
        return core::ptr::null_mut();
    }
    alifRustC_objects_floatFromDouble(result)
}

/// `long_richCompare`: `CHECK_BINOP`، ثم الصفر عندما يكون الطرفان نفس الكائن، ثم `long_compare`،
/// ثم الرمز `_op` يُقارن بالقيم الست المقروءة من ++C عند الإقلاع (`RC_OPS`) لا بأرقام منسوخة.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longRichCompare(
    a: *mut c_void,
    b: *mut c_void,
    op: AlifIntT,
) -> *mut c_void {
    if alifRustC_objects_isLong(a) == 0 || alifRustC_objects_isLong(b) == 0 {
        return alifRustC_objects_notImplementedBorrowed();
    }
    let result = if a == b {
        0
    } else {
        alifRustLong_compare(a, b)
    };
    let truth = if op == RC_OPS[2] {
        result == 0 // ALIF_EQ
    } else if op == RC_OPS[3] {
        result != 0 // ALIF_NE
    } else if op == RC_OPS[0] {
        result < 0 // ALIF_LT
    } else if op == RC_OPS[4] {
        result > 0 // ALIF_GT
    } else if op == RC_OPS[1] {
        result <= 0 // ALIF_LE
    } else if op == RC_OPS[5] {
        result >= 0 // ALIF_GE
    } else {
        // ++C: ALIF_UNREACHABLE(). `_op` لا يأتي إلا من الرموز الست.
        panic!("long_richCompare: unknown comparison op");
    };
    alifRustC_objects_boolObject(if truth { 1 } else { 0 })
}

/// `fast_mod`: باقي عددين كل منهما رقم واحد، بإشارة المقسوم عليه.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_fastMod(a: *mut c_void, b: *mut c_void) -> *mut c_void {
    let left = *alifRustC_objects_longDigits(a) as i32;
    let right = *alifRustC_objects_longDigits(b) as i32;
    let sign = alifRustC_objects_longCompactSign(b);
    let m = if alifRustC_objects_longSameSign(a, b) != 0 {
        left % right
    } else {
        right - 1 - (left - 1) % right
    };
    alifRustC_objects_longFromLong(m.wrapping_mul(sign) as isize)
}

/// `fast_floorDiv`: قسمة أرضية لعددين كل منهما رقم واحد.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_fastFloorDiv(a: *mut c_void, b: *mut c_void) -> *mut c_void {
    let left = *alifRustC_objects_longDigits(a) as i32;
    let right = *alifRustC_objects_longDigits(b) as i32;
    let d = if alifRustC_objects_longSameSign(a, b) != 0 {
        left / right
    } else {
        -1 - (left - 1) / right
    };
    alifRustC_objects_longFromLong(d as isize)
}

/// `long_divrem`: قسمة كاملة مع باقٍ، بإشارة المقسوم.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longDivrem(
    a: *mut c_void,
    b: *mut c_void,
    pdiv: *mut *mut c_void,
    prem: *mut *mut c_void,
) -> AlifIntT {
    let size_a = alifRustC_objects_longDigitCount(a);
    let size_b = alifRustC_objects_longDigitCount(b);
    if size_b == 0 {
        return alifRustC_objects_raiseDivideByZero();
    }
    let da = alifRustC_objects_longDigits(a);
    let db = alifRustC_objects_longDigits(b);
    if size_a < size_b
        || (size_a == size_b
            && *da.offset((size_a - 1) as isize) < *db.offset((size_b - 1) as isize))
    {
        let rem = alifRustC_objects_longLongOf(a);
        if rem.is_null() {
            return -1;
        }
        *prem = rem;
        *pdiv = alifRustC_objects_longGetZero();
        return 0;
    }
    let mut z;
    if size_b == 1 {
        let mut r: u32 = 0;
        z = alifRustC_objects_divrem1(a, *db, &mut r);
        if z.is_null() {
            return -1;
        }
        let rem = alifRustC_objects_longFromLong(r as isize);
        if rem.is_null() {
            alifRustC_objects_decref(z);
            return -1;
        }
        *prem = rem;
    } else {
        z = alifRustLongArith_xDivrem(a, b, prem);
        *prem = alifRustC_objects_maybeSmallLong(*prem);
        if z.is_null() {
            return -1;
        }
    }
    if (alifRustC_objects_longIsNegative(a) != 0) != (alifRustC_objects_longIsNegative(b) != 0) {
        alifRustC_objects_longNegate(&mut z);
        if z.is_null() {
            alifRustC_objects_xdecref(*prem);
            *prem = core::ptr::null_mut();
            return -1;
        }
    }
    if alifRustC_objects_longIsNegative(a) != 0 && alifRustC_objects_longIsZero(*prem) == 0 {
        alifRustC_objects_longNegate(prem);
        if (*prem).is_null() {
            alifRustC_objects_decref(z);
            return -1;
        }
    }
    *pdiv = alifRustC_objects_maybeSmallLong(z);
    0
}

/// `l_mod`: الباقي بإشارة المقسوم عليه.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_lMod(
    v: *mut c_void,
    w: *mut c_void,
    pmod: *mut *mut c_void,
) -> AlifIntT {
    if alifRustC_objects_longDigitCount(w) == 0 {
        return alifRustC_objects_raiseDivideByZero();
    }
    if alifRustC_objects_longDigitCount(v) == 1 && alifRustC_objects_longDigitCount(w) == 1 {
        let m = alifRustLongArith_fastMod(v, w);
        *pmod = m;
        return if m.is_null() { -1 } else { 0 };
    }
    let mut m: *mut c_void = core::ptr::null_mut();
    if alifRustLongArith_longRem(v, w, &mut m) < 0 {
        return -1;
    }
    if (alifRustC_objects_longIsNegative(m) != 0 && alifRustC_objects_longIsPositive(w) != 0)
        || (alifRustC_objects_longIsPositive(m) != 0 && alifRustC_objects_longIsNegative(w) != 0)
    {
        let t = alifRustLongArith_longAdd(m, w);
        alifRustC_objects_decref(m);
        m = t;
        if m.is_null() {
            return -1;
        }
    }
    *pmod = m;
    0
}

/// `l_divmod`: القسمة الكاملة مع الباقي، بتصحيح الإشارة كما في ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_lDivmod(
    v: *mut c_void,
    w: *mut c_void,
    pdiv: *mut *mut c_void,
    pmod: *mut *mut c_void,
) -> AlifIntT {
    if alifRustC_objects_longDigitCount(w) == 0 {
        return alifRustC_objects_raiseDivideByZero();
    }
    let mut div: *mut c_void = core::ptr::null_mut();
    let mut m: *mut c_void = core::ptr::null_mut();
    if alifRustC_objects_longDigitCount(v) == 1 && alifRustC_objects_longDigitCount(w) == 1 {
        if !pdiv.is_null() {
            div = alifRustLongArith_fastFloorDiv(v, w);
            if div.is_null() {
                return -1;
            }
        }
        if !pmod.is_null() {
            m = alifRustLongArith_fastMod(v, w);
            if m.is_null() {
                alifRustC_objects_xdecref(div);
                return -1;
            }
            *pmod = m;
        }
        if !pdiv.is_null() {
            *pdiv = div;
        }
        return 0;
    }
    // WITH_ALIFLONG_MODULE is 1 in LongObject.cpp: a divisor longer than 300 digits with
    // a quotient wider than 150 digits takes the module path, and that path returns -1
    // today (alifLong_intDivmod returns -1 unconditionally). Keep the same answer.
    let size_v = alifRustC_objects_longDigitCount(v);
    let size_w = alifRustC_objects_longDigitCount(w);
    if size_w > 300 && (size_v - size_w) > 150 {
        return -1;
    }
    if alifRustLongArith_longDivrem(v, w, &mut div, &mut m) < 0 {
        return -1;
    }
    if (alifRustC_objects_longIsNegative(m) != 0 && alifRustC_objects_longIsPositive(w) != 0)
        || (alifRustC_objects_longIsPositive(m) != 0 && alifRustC_objects_longIsNegative(w) != 0)
    {
        let t = alifRustLongArith_longAdd(m, w);
        alifRustC_objects_decref(m);
        m = t;
        if m.is_null() {
            alifRustC_objects_decref(div);
            return -1;
        }
        let t2 = alifRustLongArith_longSub(div, alifRustC_objects_longGetOne());
        if t2.is_null() {
            alifRustC_objects_decref(m);
            alifRustC_objects_decref(div);
            return -1;
        }
        alifRustC_objects_decref(div);
        div = t2;
    }
    if !pdiv.is_null() {
        *pdiv = div;
    } else {
        alifRustC_objects_decref(div);
    }
    if !pmod.is_null() {
        *pmod = m;
    } else {
        alifRustC_objects_decref(m);
    }
    0
}

/// `v_complement`: متمم الاثنين على مصفوفة الأرقام، واليد `_m` خانة.
unsafe fn v_complement(z: *mut u32, a: *mut u32, m: crate::AlifSizeT) {
    let mut carry: u64 = 1;
    let mut i: crate::AlifSizeT = 0;
    while i < m {
        carry += (*a.offset(i as isize) ^ LONG_MASK) as u64;
        *z.offset(i as isize) = (carry & LONG_MASK as u64) as u32;
        carry >>= LONG_SHIFT;
        i += 1;
    }
}

/// `long_bitwise`: `&` و`|` و`*|` بمتمم الاثنين للطرف السالب، ثم الخانات، ثم المتمم مرة أخرى.
unsafe fn long_bitwise(a: *mut c_void, op: u8, b: *mut c_void) -> *mut c_void {
    let mut x = a;
    let mut y = b;
    let mut size_a = alifRustC_objects_longDigitCount(x);
    let mut nega = alifRustC_objects_longIsNegative(x);
    if nega != 0 {
        let z = alifRustC_objects_longNew(size_a);
        if z.is_null() {
            return core::ptr::null_mut();
        }
        v_complement(
            alifRustC_objects_longDigits(z),
            alifRustC_objects_longDigits(x),
            size_a,
        );
        x = z;
    } else {
        alifRustC_objects_newref(x);
    }

    let mut size_b = alifRustC_objects_longDigitCount(y);
    let mut negb = alifRustC_objects_longIsNegative(y);
    if negb != 0 {
        let z = alifRustC_objects_longNew(size_b);
        if z.is_null() {
            alifRustC_objects_decref(x);
            return core::ptr::null_mut();
        }
        v_complement(
            alifRustC_objects_longDigits(z),
            alifRustC_objects_longDigits(y),
            size_b,
        );
        y = z;
    } else {
        alifRustC_objects_newref(y);
    }

    if size_a < size_b {
        core::mem::swap(&mut x, &mut y);
        core::mem::swap(&mut size_a, &mut size_b);
        core::mem::swap(&mut nega, &mut negb);
    }

    let negz: AlifIntT;
    let size_z: crate::AlifSizeT;
    match op {
        b'^' => {
            negz = nega ^ negb;
            size_z = size_a;
        }
        b'&' => {
            negz = nega & negb;
            size_z = if negb != 0 { size_a } else { size_b };
        }
        b'|' => {
            negz = nega | negb;
            size_z = if negb != 0 { size_b } else { size_a };
        }
        _ => {
            alifRustC_objects_decref(x);
            alifRustC_objects_decref(y);
            return core::ptr::null_mut();
        }
    }

    let z = alifRustC_objects_longNew(size_z + negz as crate::AlifSizeT);
    if z.is_null() {
        alifRustC_objects_decref(x);
        alifRustC_objects_decref(y);
        return core::ptr::null_mut();
    }

    let dz = alifRustC_objects_longDigits(z);
    let dx = alifRustC_objects_longDigits(x);
    let dy = alifRustC_objects_longDigits(y);

    let mut i: crate::AlifSizeT = 0;
    while i < size_b {
        let ax = *dx.offset(i as isize);
        let bx = *dy.offset(i as isize);
        *dz.offset(i as isize) = match op {
            b'&' => ax & bx,
            b'|' => ax | bx,
            _ => ax ^ bx,
        };
        i += 1;
    }

    if op == b'^' && negb != 0 {
        while i < size_z {
            *dz.offset(i as isize) = *dx.offset(i as isize) ^ LONG_MASK;
            i += 1;
        }
    } else if i < size_z {
        core::ptr::copy_nonoverlapping(
            dx.offset(i as isize),
            dz.offset(i as isize),
            (size_z - i) as usize,
        );
    }

    if negz != 0 {
        alifRustC_objects_longFlipSign(z);
        *dz.offset(size_z as isize) = LONG_MASK;
        v_complement(dz, dz, size_z + 1);
    }

    alifRustC_objects_decref(x);
    alifRustC_objects_decref(y);
    alifRustC_objects_maybeSmallLong(alifRustC_objects_longNormalize(z))
}

/// `long_and`: المسار المضغوط أولًا، وإلا `long_bitwise` بـ`&`.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longAnd(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_isLong(a) == 0 || alifRustC_objects_isLong(b) == 0 {
        return alifRustC_objects_notImplementedBorrowed();
    }
    if alifRustC_objects_longBothAreCompact(a, b) != 0 {
        return alifRustC_objects_longFromSTwoDigits(
            alifRustC_objects_longMediumValue(a) & alifRustC_objects_longMediumValue(b),
        );
    }
    long_bitwise(a, b'&', b)
}

/// `long_or`: المسار المضغوط أولًا، وإلا `long_bitwise` بـ`|`.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longOr(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_isLong(a) == 0 || alifRustC_objects_isLong(b) == 0 {
        return alifRustC_objects_notImplementedBorrowed();
    }
    if alifRustC_objects_longBothAreCompact(a, b) != 0 {
        return alifRustC_objects_longFromSTwoDigits(
            alifRustC_objects_longMediumValue(a) | alifRustC_objects_longMediumValue(b),
        );
    }
    long_bitwise(a, b'|', b)
}

/// `long_xor`: المسار المضغوط أولًا، وإلا `long_bitwise` بـ`^`.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longXor(
    a: *mut c_void,
    b: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_isLong(a) == 0 || alifRustC_objects_isLong(b) == 0 {
        return alifRustC_objects_notImplementedBorrowed();
    }
    if alifRustC_objects_longBothAreCompact(a, b) != 0 {
        return alifRustC_objects_longFromSTwoDigits(
            alifRustC_objects_longMediumValue(a) ^ alifRustC_objects_longMediumValue(b),
        );
    }
    long_bitwise(a, b'^', b)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longRShift1(
    a: *mut c_void,
    word_shift: crate::AlifSizeT,
    rem_shift: u32,
) -> *mut c_void {
    if alifRustC_objects_longIsCompact(a) != 0 {
        let m = alifRustC_objects_longMediumValue(a);
        let shift = if word_shift == 0 { rem_shift } else { LONG_SHIFT };
        let x = if m < 0 { !((!m) >> shift) } else { m >> shift };
        return alifRustC_objects_longFromSTwoDigits(x);
    }
    let a_neg = alifRustC_objects_longIsNegative(a) != 0;
    let size_a = alifRustC_objects_longDigitCount(a);
    let mut word_shift = word_shift;
    let mut rem_shift = rem_shift;
    if a_neg && rem_shift == 0 {
        if word_shift == 0 {
            return alifRustC_objects_longLongOf(a);
        }
        rem_shift = LONG_SHIFT;
        word_shift -= 1;
    }
    let new_size = size_a - word_shift;
    if new_size <= 0 {
        return alifRustC_objects_longFromLong(if a_neg { -1 } else { 0 });
    }
    let z = alifRustC_objects_longNew(new_size);
    if z.is_null() {
        return core::ptr::null_mut();
    }
    let hi_shift = LONG_SHIFT - rem_shift;
    let da = alifRustC_objects_longDigits(a);
    let dz = alifRustC_objects_longDigits(z);
    let mut accum: u64 = *da.offset(word_shift as isize) as u64;
    if a_neg {
        alifRustC_objects_longSetSignAndCount(z, -1, new_size);
        let mut sticky: u32 = 0;
        let mut j: isize = 0;
        while j < word_shift as isize {
            sticky |= *da.offset(j);
            j += 1;
        }
        accum += ((LONG_MASK >> hi_shift) as u64) + if sticky != 0 { 1 } else { 0 };
    }
    accum >>= rem_shift;
    let mut i: isize = 0;
    let mut j = word_shift + 1;
    while j < size_a {
        accum += (*da.offset(j as isize) as u64) << hi_shift;
        *dz.offset(i) = (accum & LONG_MASK as u64) as u32;
        accum >>= LONG_SHIFT;
        i += 1;
        j += 1;
    }
    *dz.offset((new_size - 1) as isize) = accum as u32;
    let z2 = alifRustC_objects_longNormalize(z);
    alifRustC_objects_maybeSmallLong(z2)
}

/// `long_lShift1`: إزاحة يسار على الأرقام.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longLShift1(
    a: *mut c_void,
    word_shift: crate::AlifSizeT,
    rem_shift: u32,
) -> *mut c_void {
    if word_shift == 0 && alifRustC_objects_longIsCompact(a) != 0 {
        let m = alifRustC_objects_longMediumValue(a);
        let x = if m < 0 {
            -((!m).wrapping_add(1).wrapping_shl(rem_shift))
        } else {
            m.wrapping_shl(rem_shift)
        };
        return alifRustC_objects_longFromSTwoDigits(x);
    }
    let old_size = alifRustC_objects_longDigitCount(a);
    let mut new_size = old_size + word_shift;
    if rem_shift != 0 {
        new_size += 1;
    }
    let z = alifRustC_objects_longNew(new_size);
    if z.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustC_objects_longIsNegative(a) != 0 {
        alifRustC_objects_longFlipSign(z);
    }
    let da = alifRustC_objects_longDigits(a);
    let dz = alifRustC_objects_longDigits(z);
    let mut i: isize = 0;
    while i < word_shift as isize {
        *dz.offset(i) = 0;
        i += 1;
    }
    let mut accum: u64 = 0;
    let mut j: isize = 0;
    while j < old_size as isize {
        accum |= (*da.offset(j) as u64) << rem_shift;
        *dz.offset(i) = (accum & LONG_MASK as u64) as u32;
        accum >>= LONG_SHIFT;
        i += 1;
        j += 1;
    }
    if rem_shift != 0 {
        *dz.offset((new_size - 1) as isize) = accum as u32;
        return alifRustC_objects_maybeSmallLong(z);
    }
    let z2 = alifRustC_objects_longNormalize(z);
    alifRustC_objects_maybeSmallLong(z2)
}

/// `inplace_rem1`: باقي القسمة على رقم واحد، من أعلى خانة لأسفلها.
unsafe fn inplace_rem1(pin: *mut u32, size: crate::AlifSizeT, n: u32) -> u32 {
    let mut rem: u64 = 0;
    let mut i = size;
    while i > 0 {
        i -= 1;
        rem = ((rem << LONG_SHIFT) | *pin.offset(i as isize) as u64) % n as u64;
    }
    rem as u32
}

/// `rem1`: باقي القسمة على رقم واحد، ككائن.
unsafe fn rem1(a: *mut c_void, n: u32) -> *mut c_void {
    let size = alifRustC_objects_longDigitCount(a);
    let r = inplace_rem1(alifRustC_objects_longDigits(a), size, n);
    alifRustC_objects_longFromLong(r as isize)
}

/// `long_rem`: الباقي بإشارة المقسوم، بلا تصحيح إشارة المقسوم عليه (ده في `lMod`).
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longRem(
    a: *mut c_void,
    b: *mut c_void,
    prem: *mut *mut c_void,
) -> AlifIntT {
    let size_a = alifRustC_objects_longDigitCount(a);
    let size_b = alifRustC_objects_longDigitCount(b);

    if size_b == 0 {
        alifRustC_objects_raiseDivideByZero();
        return -1;
    }
    if size_a < size_b
        || (size_a == size_b
            && *alifRustC_objects_longDigits(a).offset((size_a - 1) as isize)
                < *alifRustC_objects_longDigits(b).offset((size_b - 1) as isize))
    {
        *prem = alifRustC_objects_longLongOf(a);
        return if (*prem).is_null() { -1 } else { 0 };
    }
    if size_b == 1 {
        *prem = rem1(a, *alifRustC_objects_longDigits(b));
        if (*prem).is_null() {
            return -1;
        }
    } else {
        let q = alifRustLongArith_xDivrem(a, b, prem);
        if !q.is_null() {
            alifRustC_objects_decref(q);
        }
        *prem = alifRustC_objects_maybeSmallLong(*prem);
        if (*prem).is_null() {
            return -1;
        }
    }
    if alifRustC_objects_longIsNegative(a) != 0 && alifRustC_objects_longIsZero(*prem) == 0 {
        alifRustC_objects_longNegate(prem);
        if (*prem).is_null() {
            return -1;
        }
    }
    0
}

/// `REDUCE` في ++C: تقليل الناتج بالمعامل الثالث إن وُجد.
unsafe fn pow_reduce(x: &mut *mut c_void, c: *mut c_void) -> bool {
    if c.is_null() {
        return true;
    }
    let mut t: *mut c_void = core::ptr::null_mut();
    if alifRustLongArith_lMod(*x, c, &mut t) < 0 {
        return false;
    }
    alifRustC_objects_xdecref(*x);
    *x = t;
    true
}

/// `MULT` في ++C: ضرب ثم تحرير الناتج القديم ثم تقليل.
unsafe fn pow_mult(x: *mut c_void, y: *mut c_void, res: &mut *mut c_void, c: *mut c_void) -> bool {
    let t = alifRustLongArith_longMul(x, y);
    if t.is_null() {
        return false;
    }
    alifRustC_objects_xdecref(*res);
    *res = t;
    pow_reduce(res, c)
}

/// `ABSORB_PENDING` في ++C: استهلاك نافذة الأس.
unsafe fn pow_absorb(
    z: &mut *mut c_void,
    pending: &mut u32,
    b_len: &mut i32,
    table: &[*mut c_void; 16],
    c: *mut c_void,
) -> bool {
    let mut ntz: i32 = 0;
    while (*pending & 1) == 0 {
        ntz += 1;
        *pending >>= 1;
    }
    *b_len -= ntz;
    loop {
        if !pow_mult(*z, *z, z, c) {
            return false;
        }
        *b_len -= 1;
        if *b_len == 0 {
            break;
        }
    }
    if !pow_mult(*z, table[(*pending >> 1) as usize], z, c) {
        return false;
    }
    while ntz > 0 {
        if !pow_mult(*z, *z, z, c) {
            return false;
        }
        ntz -= 1;
    }
    *pending = 0;
    true
}

/// `long_pow`: الأس الصحيح، مع الطرح (`c_`) وجدول النوافذ للأس الكبير.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longPow(
    v: *mut c_void,
    w: *mut c_void,
    x: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_isLong(v) == 0 || alifRustC_objects_isLong(w) == 0 {
        return alifRustC_objects_notImplementedBorrowed();
    }
    let mut a = alifRustC_objects_newref(v);
    let mut b = alifRustC_objects_newref(w);
    let mut c: *mut c_void = core::ptr::null_mut();
    if alifRustC_objects_isLong(x) != 0 {
        c = alifRustC_objects_newref(x);
    } else if x != alifRustC_objects_noneBits() {
        alifRustC_objects_decref(a);
        alifRustC_objects_decref(b);
        return alifRustC_objects_notImplementedBorrowed();
    }

    if alifRustC_objects_longIsNegative(b) != 0 && c.is_null() {
        alifRustC_objects_decref(a);
        alifRustC_objects_decref(b);
        return alifRustC_objects_floatPower(v, w, x);
    }

    let mut negative_output = false;
    let mut temp: *mut c_void = core::ptr::null_mut();
    let mut table: [*mut c_void; 16] = [core::ptr::null_mut(); 16];
    let mut num_table_entries: usize = 0;
    let mut z: *mut c_void = core::ptr::null_mut();
    let mut a2: *mut c_void = core::ptr::null_mut();
    let mut ok = true;

    'done: {
        if !c.is_null() {
            if alifRustC_objects_longIsZero(c) != 0 {
                ok = false;
                break 'done;
            }
            if alifRustC_objects_longIsNegative(c) != 0 {
                negative_output = true;
                temp = alifRustC_objects_longCopy(c);
                if temp.is_null() {
                    ok = false;
                    break 'done;
                }
                alifRustC_objects_decref(c);
                c = temp;
                temp = core::ptr::null_mut();
                alifRustC_objects_longNegate(&mut c);
                if c.is_null() {
                    ok = false;
                    break 'done;
                }
            }
            if alifRustC_objects_longIsNonNegativeCompact(c) != 0
                && *alifRustC_objects_longDigits(c) == 1
            {
                z = alifRustC_objects_longFromLong(0);
                break 'done;
            }
            if alifRustC_objects_longIsNegative(b) != 0 {
                temp = alifRustC_objects_longCopy(b);
                if temp.is_null() {
                    ok = false;
                    break 'done;
                }
                alifRustC_objects_decref(b);
                b = temp;
                temp = core::ptr::null_mut();
                alifRustC_objects_longNegate(&mut b);
                if b.is_null() {
                    ok = false;
                    break 'done;
                }
                temp = alifRustC_objects_longInvmod(a, c);
                if temp.is_null() {
                    ok = false;
                    break 'done;
                }
                alifRustC_objects_decref(a);
                a = temp;
                temp = core::ptr::null_mut();
            }
            if alifRustC_objects_longIsNegative(a) != 0
                || alifRustC_objects_longDigitCount(a) > alifRustC_objects_longDigitCount(c)
            {
                let mut m: *mut c_void = core::ptr::null_mut();
                if alifRustLongArith_lMod(a, c, &mut m) < 0 {
                    ok = false;
                    break 'done;
                }
                alifRustC_objects_decref(a);
                a = m;
            }
        }

        z = alifRustC_objects_longFromLong(1);
        if z.is_null() {
            ok = false;
            break 'done;
        }

        let db = alifRustC_objects_longDigits(b);
        let mut i = alifRustC_objects_longSignedDigitCount(b);
        let mut bi: u32 = if i != 0 { *db.offset((i - 1) as isize) } else { 0 };

        if i <= 1 && bi <= 3 {
            if bi >= 2 {
                if !pow_mult(a, a, &mut z, c) {
                    ok = false;
                    break 'done;
                }
                if bi == 3 && !pow_mult(z, a, &mut z, c) {
                    ok = false;
                    break 'done;
                }
            } else if bi == 1 && !pow_mult(a, z, &mut z, c) {
                ok = false;
                break 'done;
            }
        } else if i <= 60 / LONG_SHIFT as crate::AlifSizeT {
            alifRustC_objects_decref(z);
            z = alifRustC_objects_newref(a);
            let mut bit: u32 = 2;
            loop {
                if bit > bi {
                    bit >>= 1;
                    break;
                }
                bit <<= 1;
            }
            i -= 1;
            bit >>= 1;
            loop {
                while bit != 0 {
                    if !pow_mult(z, z, &mut z, c) {
                        ok = false;
                        break 'done;
                    }
                    if (bi & bit) != 0 && !pow_mult(z, a, &mut z, c) {
                        ok = false;
                        break 'done;
                    }
                    bit >>= 1;
                }
                i -= 1;
                if i < 0 {
                    break;
                }
                bi = *db.offset(i as isize);
                bit = 1 << (LONG_SHIFT - 1);
            }
        } else {
            table[0] = alifRustC_objects_newref(a);
            num_table_entries = 1;
            if !pow_mult(a, a, &mut a2, c) {
                ok = false;
                break 'done;
            }
            let mut k = 1;
            while k < 16 {
                table[k] = core::ptr::null_mut();
                let prev = table[k - 1];
                if !pow_mult(prev, a2, &mut table[k], c) {
                    ok = false;
                    break 'done;
                }
                num_table_entries += 1;
                k += 1;
            }
            alifRustC_objects_decref(a2);
            a2 = core::ptr::null_mut();

            let mut pending: u32 = 0;
            let mut b_len: i32 = 0;
            let mut idx = alifRustC_objects_longSignedDigitCount(b) - 1;
            while idx >= 0 {
                let d = *db.offset(idx as isize);
                let mut j: i32 = LONG_SHIFT as i32 - 1;
                while j >= 0 {
                    let bit = (d >> j) & 1;
                    pending = (pending << 1) | bit;
                    if pending != 0 {
                        b_len += 1;
                        if b_len == 5 && !pow_absorb(&mut z, &mut pending, &mut b_len, &table, c) {
                            ok = false;
                            break 'done;
                        }
                    } else if !pow_mult(z, z, &mut z, c) {
                        ok = false;
                        break 'done;
                    }
                    j -= 1;
                }
                idx -= 1;
            }
            if pending != 0 && !pow_absorb(&mut z, &mut pending, &mut b_len, &table, c) {
                ok = false;
                break 'done;
            }
        }

        if negative_output && alifRustC_objects_longIsZero(z) == 0 {
            temp = alifRustLongArith_longSub(z, c);
            if temp.is_null() {
                ok = false;
                break 'done;
            }
            alifRustC_objects_decref(z);
            z = temp;
            temp = core::ptr::null_mut();
        }
    }

    if !ok {
        z = core::ptr::null_mut();
    }
    let mut k = 0;
    while k < num_table_entries {
        alifRustC_objects_decref(table[k]);
        k += 1;
    }
    alifRustC_objects_decref(a);
    alifRustC_objects_decref(b);
    if !c.is_null() {
        alifRustC_objects_xdecref(c);
    }
    if !a2.is_null() {
        alifRustC_objects_xdecref(a2);
    }
    if !temp.is_null() {
        alifRustC_objects_xdecref(temp);
    }
    z
}

/// `int_bitLengthImpl`: عدد بتات العدد، كعدد صحيح جديد.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_intBitLength(o: *mut c_void) -> *mut c_void {
    let nbits = alifRustLong_numBits(o);
    alifRustC_objects_longFromInt64(nbits)
}

/// `long_toDecimalStringInternal`'s digit loop: من أساس 2^30 إلى أساس 10^9 في `scratch`.
/// يعيد عدد خانات الأساس العشري، أو -1 عند الفشل.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longToDecimalDigits(
    a: *mut c_void,
    scratch: *mut c_void,
) -> crate::AlifSizeT {
    let mut c = [0u64; 2];
    alifRustC_objects_decimalConsts(c.as_mut_ptr());
    let dec_base = c[1];
    if dec_base == 0 || LONG_SHIFT == 0 {
        return -1;
    }

    let size_a = alifRustC_objects_longDigitCount(a);
    let pin = alifRustC_objects_longDigits(a);
    let pout = alifRustC_objects_longDigits(scratch);
    let mut size: crate::AlifSizeT = 0;

    let mut i = size_a;
    while i > 0 {
        i -= 1;
        let mut hi: u64 = *pin.offset(i as isize) as u64;
        let mut j: crate::AlifSizeT = 0;
        while j < size {
            let z: u64 = ((*pout.offset(j as isize) as u64) << LONG_SHIFT) | hi;
            hi = z / dec_base;
            *pout.offset(j as isize) = (z - hi * dec_base) as u32;
            j += 1;
        }
        while hi != 0 {
            *pout.offset(size as isize) = (hi % dec_base) as u32;
            size += 1;
            hi /= dec_base;
        }
    }
    if size == 0 {
        *pout = 0;
        size = 1;
    }
    size
}


/// `long_fromBinaryBase`: نص بأساس قوة اثنين → عدد، من اليمين لليسار.
///
/// الشواهد: `صحيح("ff", 16)` = 255، `صحيح("0b1010", 2)` = 10، `صحيح("777", 8)` = 511،
/// و`صحيح("1_0", 2)` = 2 (الشرطة السفلية تُتخطّى)، و`صحيح("سff", 16)` (باية عربية زائدة).
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longFromBinaryBase(
    start: *const u8,
    end: *const u8,
    digits: crate::AlifSizeT,
    base: AlifIntT,
    res: *mut *mut c_void,
) -> AlifIntT {
    if LONG_SHIFT == 0 {
        *res = core::ptr::null_mut();
        return 0;
    }
    let mut bits_per_char: AlifIntT = -1;
    let mut n = base as crate::AlifSizeT;
    while n != 0 {
        bits_per_char += 1;
        n >>= 1;
    }
    if bits_per_char <= 0 {
        *res = core::ptr::null_mut();
        return 0;
    }
    let shift = LONG_SHIFT as crate::AlifSizeT;
    if digits > (crate::AlifSizeT::MAX - (shift - 1)) / bits_per_char as crate::AlifSizeT {
        *res = core::ptr::null_mut();
        return 0;
    }
    let n_digits = (digits * bits_per_char as crate::AlifSizeT + shift - 1) / shift;
    let z = alifRustC_objects_longNew(n_digits);
    if z.is_null() {
        *res = core::ptr::null_mut();
        return 0;
    }
    let pdigit = alifRustC_objects_longDigits(z);
    let mut accum: u64 = 0;
    let mut bits_in_accum: AlifIntT = 0;
    let mut written: crate::AlifSizeT = 0;
    let mut p = end;
    while p > start {
        p = p.offset(-1);
        let c = *p;
        if c == 216 || c == 217 || c == b'_' {
            continue;
        }
        let k = alifRustC_objects_digitValue(c as AlifIntT);
        accum |= (k as u64) << bits_in_accum;
        bits_in_accum += bits_per_char;
        if bits_in_accum >= LONG_SHIFT as AlifIntT {
            *pdigit.offset(written as isize) = (accum & LONG_MASK as u64) as u32;
            written += 1;
            accum >>= LONG_SHIFT;
            bits_in_accum -= LONG_SHIFT as AlifIntT;
        }
    }
    if bits_in_accum != 0 {
        *pdigit.offset(written as isize) = accum as u32;
        written += 1;
    }
    while written < n_digits {
        *pdigit.offset(written as isize) = 0;
        written += 1;
    }
    *res = z;
    0
}


const ALIF_LONG_MAX_STR_DIGITS_THRESHOLD: crate::AlifSizeT = 640;

/// `long_fromStringBase`: التحقق من النص وعدّ الأرقام، ثم التفويض إلى مسار الأساس.
///
/// الشواهد: `صحيح("ff", 16)` = 255، `صحيح("1_000")` = 1000، `صحيح("١٢٣")`،
/// والرفض `صحيح("_1")` و`صحيح("1_")` و`صحيح("1__0")` و`صحيح("12x")`.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longFromStringBase(
    strp: *mut *const u8,
    base: AlifIntT,
    res: *mut *mut c_void,
) -> AlifIntT {
    let start = *strp;
    let mut p = start;
    let mut prev: u8 = 0;
    let mut digits: crate::AlifSizeT = 0;
    let is_binary_base = (base & (base - 1)) == 0;

    if *start == b'_' {
        return -1;
    }
    if *p == 216 || *p == 217 {
        p = p.offset(1);
    }
    while alifRustC_objects_digitValue(*p as AlifIntT) < base || *p == b'_' {
        if *p == b'_' {
            if prev == b'_' {
                *strp = p.offset(-1);
                return -1;
            }
        } else {
            digits += 1;
        }
        prev = *p;
        p = p.offset(1);
        if *p == 216 || *p == 217 {
            p = p.offset(1);
        }
    }
    if prev == b'_' {
        *strp = p.offset(-1);
        return -1;
    }
    *strp = p;
    let end = p;
    if start == end {
        return -1;
    }
    while *p != 0 && alifRustC_objects_isSpace(*p as AlifIntT) != 0 {
        p = p.offset(1);
    }
    *strp = p;
    if *p != 0 {
        return -1;
    }

    if is_binary_base {
        return alifRustLongArith_longFromBinaryBase(start, end, digits, base, res);
    }

    /* الحد الأقصى يُقرأ من حالة المفسّر، لا يُنسخ رقمًا في رست */
    if digits > ALIF_LONG_MAX_STR_DIGITS_THRESHOLD {
        let max_str_digits = alifRustC_objects_maxStrDigits();
        if max_str_digits > 0 && digits > max_str_digits as crate::AlifSizeT {
            setMaxStrDigitsError(digits, max_str_digits);
            *res = core::ptr::null_mut();
            return 0;
        }
    }
    /* WITH_ALIFLONG_MODULE=1 في هذه الشجرة: الفرع حيّ، ويُحفظ سلوكه كما هو */
    if digits > 6000 && base == 10 {
        return alifRustC_objects_intFromString(start, end, res);
    }
    alifRustLongArith_longFromNonBinaryBase(start, end, digits, base, res)
}

/// رسالة المرجع نفسها: «تحويل نص إلى عدد صحيح يتجاوز الحد المسموح (%d رقمًا، والحد %d)»
/// تُبنى بأرقام ASCII على شكل `%d` وتُرفع كـ`ValueError`.
unsafe fn setMaxStrDigitsError(digits: crate::AlifSizeT, max: AlifIntT) {
    let prefix: &[u8] = "تحويل نص إلى عدد صحيح يتجاوز الحد المسموح (".as_bytes();
    let mid: &[u8] = " رقمًا، والحد ".as_bytes();
    let mut buf = [0u8; 192];
    let mut i = 0usize;
    for b in prefix {
        buf[i] = *b;
        i += 1;
    }
    i += writeDecimal(&mut buf[i..], digits);
    for b in mid {
        buf[i] = *b;
        i += 1;
    }
    i += writeDecimal(&mut buf[i..], max as crate::AlifSizeT);
    buf[i] = b')';
    i += 1;
    buf[i] = 0;
    alifRustC_objects_errSetString(alifRustC_objects_valueError(), buf.as_ptr());
}

unsafe fn writeDecimal(out: &mut [u8], v: crate::AlifSizeT) -> usize {
    if v == 0 {
        out[0] = b'0';
        return 1;
    }
    let mut n = v;
    let mut tmp = [0u8; 24];
    let mut k = 0usize;
    while n > 0 {
        tmp[k] = b'0' + (n % 10) as u8;
        n /= 10;
        k += 1;
    }
    let mut w = 0usize;
    while k > 0 {
        k -= 1;
        out[w] = tmp[k];
        w += 1;
    }
    w
}


/* مخابئ الأساس غير الثنائي، كما في ++C: تُملأ عند أول نداء لكل أساس. */
static mut LOG_BASE_BASE: [f64; 37] = [0.0; 37];
static mut CONVWIDTH_BASE: [AlifIntT; 37] = [0; 37];
static mut CONVMULTMAX_BASE: [u64; 37] = [0; 37];

/// `long_fromNonBinaryBase`: الأساس غير الثنائي بالخوارزمية التربيعية.
///
/// الشواهد: `صحيح("z" * 40, 36)`، `صحيح("123456789012345678901234567890")`،
/// `صحيح("1_000")`، والسالب `صحيح("-ff", 16)` عبر مسار الأساس الثنائي.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longFromNonBinaryBase(
    start: *const u8,
    end: *const u8,
    digits: crate::AlifSizeT,
    base: AlifIntT,
    res: *mut *mut c_void,
) -> AlifIntT {
    let mut size_z: crate::AlifSizeT;

    if LOG_BASE_BASE[base as usize] == 0.0 {
        let mut convmax: u64 = base as u64;
        let mut i: AlifIntT = 1;
        LOG_BASE_BASE[base as usize] = (base as f64).ln() / (LONG_BASE as f64).ln();
        loop {
            let next: u64 = convmax * base as u64;
            if next > LONG_BASE {
                break;
            }
            convmax = next;
            i += 1;
        }
        CONVMULTMAX_BASE[base as usize] = convmax;
        CONVWIDTH_BASE[base as usize] = i;
    }

    let max_long_digits = (i64::MAX - 1) / LONG_SHIFT as i64;
    let fsize_z: f64 = digits as f64 * LOG_BASE_BASE[base as usize] + 1.0;
    if fsize_z > max_long_digits as f64 {
        alifRustC_objects_errSetString(
            alifRustC_objects_overflowError(),
            "إنشاء عدد صحيح مع تمرير الكثير من الأرقام\0".as_bytes().as_ptr(),
        );
        *res = core::ptr::null_mut();
        return 0;
    }
    size_z = fsize_z as crate::AlifSizeT;
    let mut z = alifRustC_objects_longNew(size_z);
    if z.is_null() {
        *res = core::ptr::null_mut();
        return 0;
    }
    alifRustC_objects_longSetSignAndCount(z, 0, 0);

    let convwidth = CONVWIDTH_BASE[base as usize];
    let convmultmax = CONVMULTMAX_BASE[base as usize];

    let mut p = start;
    while p < end {
        if *p == b'_' {
            p = p.offset(1);
            continue;
        }
        /* حتى `convwidth` رقمًا تُقرأ كرقم واحد في الأساس `convmultmax` */
        let mut c: u64 = alifRustC_objects_digitValue(*p as AlifIntT) as u64;
        p = p.offset(1);
        let mut i: AlifIntT = 1;
        while i < convwidth && p != end {
            if *p == b'_' {
                p = p.offset(1);
                continue;
            }
            i += 1;
            c = c * base as u64 + alifRustC_objects_digitValue(*p as AlifIntT) as u64;
            p = p.offset(1);
        }

        let mut convmult: u64 = convmultmax;
        if i != convwidth {
            convmult = base as u64;
            while i > 1 {
                convmult *= base as u64;
                i -= 1;
            }
        }

        /* اضرب z في convmult وأضف c */
        let pz = alifRustC_objects_longDigits(z);
        let pzstop = pz.offset(alifRustC_objects_longDigitCount(z) as isize);
        let mut cur = pz;
        while cur < pzstop {
            c += (*cur as u64) * convmult;
            *cur = (c & LONG_MASK as u64) as u32;
            c >>= LONG_SHIFT;
            cur = cur.offset(1);
        }
        /* حمل خارج النهاية؟ */
        if c != 0 {
            if alifRustC_objects_longDigitCount(z) < size_z {
                *cur = c as u32;
                alifRustC_objects_longSetSignAndCount(z, 1, alifRustC_objects_longDigitCount(z) + 1);
            } else {
                let tmp = alifRustC_objects_longNew(size_z + 1);
                if tmp.is_null() {
                    alifRustC_objects_decref(z);
                    *res = core::ptr::null_mut();
                    return 0;
                }
                core::ptr::copy_nonoverlapping(
                    alifRustC_objects_longDigits(z),
                    alifRustC_objects_longDigits(tmp),
                    size_z as usize,
                );
                alifRustC_objects_decref(z);
                z = tmp;
                *alifRustC_objects_longDigits(z).offset(size_z as isize) = c as u32;
                size_z += 1;
            }
        }
    }
    *res = z;
    0
}

const ZERO_DIV_MSG: &[u8] = "القسمة على صفر\0".as_bytes();
const MID_OVERFLOW_MSG: &[u8] = "التجاوز المتوسط أثناء القسمة\0".as_bytes();
const RESULT_OVERFLOW_MSG: &[u8] =
    "نتيجة قسمة عدد صحيح أكبر بكثير من القيمة التي يمكن أن يخزنها عدد عشري\0".as_bytes();

/// `ldexp` بدقة كاملة: الضرب في قوة اثنين دقيق، والتجزئة تمنع تجاوز الوسيط.
unsafe fn ldexp2(mut x: f64, mut n: AlifIntT) -> f64 {
    while n > 1000 {
        x *= 2f64.powi(1000);
        n -= 1000;
    }
    while n < -1000 {
        x *= 2f64.powi(-1000);
        n += 1000;
    }
    x * 2f64.powi(n)
}

unsafe fn digitAt(o: *mut c_void, i: crate::AlifSizeT) -> u32 {
    *alifRustC_objects_longDigits(o).offset(i as isize)
}

/// `long_trueDivide`: قسمة حقيقية بين عددين صحيحين، تُرجع عددًا عشريًا.
///
/// الشواهد: `اطبع(7 \ 2)` = 3.5، `اطبع(1 \ 3)` = 0.3333333333333333،
/// `اطبع(2 ^ 100 \ 3)` = 4.2255020007607644هـ+29، و`اطبع(7 \ 0)` = خطأ حسابي.
/// عيب المرجع (فقدان الدقة في الأعداد الكبيرة) يُورَّث ولا يُصلح.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longTrueDivide(vv: *mut c_void, ww: *mut c_void) -> *mut c_void {
    /* CHECK_BINOP: الطرفان يجب أن يكونا صحيحين، وإلا فالتنفيذ ليس لنا */
    if alifRustC_objects_isLong(vv) == 0 || alifRustC_objects_isLong(ww) == 0 {
        return alifRustC_objects_notImplementedBorrowed();
    }
    let a = vv;
    let b = ww;
    let mut a_size = alifRustC_objects_longDigitCount(a);
    let mut b_size = alifRustC_objects_longDigitCount(b);
    let negate = (alifRustC_objects_longIsNegative(a) != 0) != (alifRustC_objects_longIsNegative(b) != 0);
    let mut result: f64;

    if b_size == 0 {
        alifRustC_objects_errSetString(alifRustC_objects_arithmeticError(), ZERO_DIV_MSG.as_ptr());
        return core::ptr::null_mut();
    }
    if a_size == 0 {
        return alifRustC_objects_floatFromDouble(if negate { -0.0 } else { 0.0 });
    }

    let mant_dig_digits = (f64::MANTISSA_DIGITS as u32 / LONG_SHIFT) as crate::AlifSizeT;
    let mant_dig_bits = f64::MANTISSA_DIGITS as u32 % LONG_SHIFT;
    let dbl_max_exp = f64::MAX_EXP as crate::AlifSizeT;
    let dbl_min_exp = f64::MIN_EXP as crate::AlifSizeT;
    let dbl_mant_dig = f64::MANTISSA_DIGITS as crate::AlifSizeT;

    let a_is_small = a_size <= mant_dig_digits
        || (a_size == mant_dig_digits + 1 && (digitAt(a, mant_dig_digits) >> mant_dig_bits) == 0);
    let b_is_small = b_size <= mant_dig_digits
        || (b_size == mant_dig_digits + 1 && (digitAt(b, mant_dig_digits) >> mant_dig_bits) == 0);
    if a_is_small && b_is_small {
        a_size -= 1;
        let mut da = digitAt(a, a_size) as f64;
        while a_size > 0 {
            a_size -= 1;
            da = da * LONG_BASE as f64 + digitAt(a, a_size) as f64;
        }
        b_size -= 1;
        let mut db = digitAt(b, b_size) as f64;
        while b_size > 0 {
            b_size -= 1;
            db = db * LONG_BASE as f64 + digitAt(b, b_size) as f64;
        }
        result = da / db;
        return alifRustC_objects_floatFromDouble(if negate { -result } else { result });
    }

    let mut diff = a_size - b_size;
    if diff > i64::MAX / LONG_SHIFT as i64 - 1 {
        alifRustC_objects_errSetString(alifRustC_objects_overflowError(), RESULT_OVERFLOW_MSG.as_ptr());
        return core::ptr::null_mut();
    } else if diff < 1 - i64::MAX / LONG_SHIFT as i64 {
        return alifRustC_objects_floatFromDouble(if negate { -0.0 } else { 0.0 });
    }
    diff = diff * LONG_SHIFT as i64
        + alifRustC_objects_bitLengthDigit(digitAt(a, a_size - 1)) as i64
        - alifRustC_objects_bitLengthDigit(digitAt(b, b_size - 1)) as i64;
    if diff > dbl_max_exp {
        alifRustC_objects_errSetString(alifRustC_objects_overflowError(), RESULT_OVERFLOW_MSG.as_ptr());
        return core::ptr::null_mut();
    } else if diff < dbl_min_exp - dbl_mant_dig - 1 {
        return alifRustC_objects_floatFromDouble(if negate { -0.0 } else { 0.0 });
    }

    let mut shift = core::cmp::max(diff, dbl_min_exp) - dbl_mant_dig - 2;
    let mut inexact: AlifIntT = 0;
    let mut x: *mut c_void;

    if shift <= 0 {
        let mut shift_digits = -shift / LONG_SHIFT as i64;
        if a_size >= i64::MAX - 1 - shift_digits {
            alifRustC_objects_errSetString(alifRustC_objects_overflowError(), MID_OVERFLOW_MSG.as_ptr());
            return core::ptr::null_mut();
        }
        x = alifRustC_objects_longNew(a_size + shift_digits + 1);
        if x.is_null() {
            return core::ptr::null_mut();
        }
        let mut i: crate::AlifSizeT = 0;
        while i < shift_digits {
            *alifRustC_objects_longDigits(x).offset(i as isize) = 0;
            i += 1;
        }
        let rem = alifRustC_objects_vLShift(
            alifRustC_objects_longDigits(x).offset(shift_digits as isize),
            alifRustC_objects_longDigits(a),
            a_size,
            (-shift % LONG_SHIFT as i64) as AlifIntT,
        );
        *alifRustC_objects_longDigits(x).offset((a_size + shift_digits) as isize) = rem;
    } else {
        let mut shift_digits = shift / LONG_SHIFT as i64;
        x = alifRustC_objects_longNew(a_size - shift_digits);
        if x.is_null() {
            return core::ptr::null_mut();
        }
        let rem = alifRustC_objects_vRShift(
            alifRustC_objects_longDigits(x),
            alifRustC_objects_longDigits(a).offset(shift_digits as isize),
            a_size - shift_digits,
            (shift % LONG_SHIFT as i64) as AlifIntT,
        );
        if rem != 0 {
            inexact = 1;
        }
        while inexact == 0 && shift_digits > 0 {
            shift_digits -= 1;
            if digitAt(a, shift_digits) != 0 {
                inexact = 1;
            }
        }
    }
    x = alifRustC_objects_longNormalize(x);
    let mut x_size = alifRustC_objects_longSignedDigitCount(x);

    if b_size == 1 {
        let rem = alifRustC_objects_inplaceDivrem1(
            alifRustC_objects_longDigits(x),
            alifRustC_objects_longDigits(x),
            x_size,
            digitAt(b, 0),
        );
        x = alifRustC_objects_longNormalize(x);
        if rem != 0 {
            inexact = 1;
        }
    } else {
        let mut rem: *mut c_void = core::ptr::null_mut();
        let div = alifRustLongArith_xDivrem(x, b, &mut rem);
        alifRustC_objects_decref(x);
        x = div;
        if x.is_null() {
            return core::ptr::null_mut();
        }
        if alifRustC_objects_longIsZero(rem) == 0 {
            inexact = 1;
        }
        alifRustC_objects_decref(rem);
    }
    x_size = alifRustC_objects_longDigitCount(x);
    let x_bits = (x_size - 1) * LONG_SHIFT as i64
        + alifRustC_objects_bitLengthDigit(digitAt(x, x_size - 1)) as i64;

    let extra_bits = core::cmp::max(x_bits, dbl_min_exp - shift) - dbl_mant_dig;

    let mask: u32 = 1u32 << (extra_bits - 1);
    let mut low = digitAt(x, 0) | inexact as u32;
    if (low & mask) != 0 && (low & (3u32.wrapping_mul(mask).wrapping_sub(1))) != 0 {
        low = low.wrapping_add(mask);
    }
    *alifRustC_objects_longDigits(x) = low & !(2u32.wrapping_mul(mask).wrapping_sub(1));

    x_size -= 1;
    let mut dx = digitAt(x, x_size) as f64;
    while x_size > 0 {
        x_size -= 1;
        dx = dx * LONG_BASE as f64 + digitAt(x, x_size) as f64;
    }
    alifRustC_objects_decref(x);

    if shift + x_bits >= dbl_max_exp
        && (shift + x_bits > dbl_max_exp || dx == ldexp2(1.0, x_bits as AlifIntT))
    {
        alifRustC_objects_errSetString(alifRustC_objects_overflowError(), RESULT_OVERFLOW_MSG.as_ptr());
        return core::ptr::null_mut();
    }
    result = ldexp2(dx, shift as AlifIntT);
    alifRustC_objects_floatFromDouble(if negate { -result } else { result })
}



const NEG_SHIFT_MSG: &[u8] = "عدد الإزاحة سالب\0".as_bytes();

/// `long_rShift`: الإزاحة يمينًا، مع كل فروع ++C (سالب، صفر، فائض، إشارة).
///
/// الشواهد: `objnum27_big_shift`، `04_bitwise`، `op06_bits`، `objnum21_bit_and_division`.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longRShift(aa: *mut c_void, bb: *mut c_void) -> *mut c_void {
    /* CHECK_BINOP */
    if alifRustC_objects_isLong(aa) == 0 || alifRustC_objects_isLong(bb) == 0 {
        return alifRustC_objects_notImplementedBorrowed();
    }
    if alifRustC_objects_longIsNegative(bb) != 0 {
        alifRustC_objects_errSetString(alifRustC_objects_valueError(), NEG_SHIFT_MSG.as_ptr());
        return core::ptr::null_mut();
    }
    if alifRustC_objects_longIsZero(aa) != 0 {
        return alifRustC_objects_longFromLong(0);
    }
    let mut shift_by: i64 = 0;
    if alifRustC_objects_longAsInt64(bb, &mut shift_by) < 0 {
        if alifRustC_objects_exceptionMatchesOverflow() == 0 {
            return core::ptr::null_mut();
        }
        alifRustC_objects_errClear();
        return if alifRustC_objects_longIsNegative(aa) != 0 {
            alifRustC_objects_longFromLong(-1)
        } else {
            alifRustC_objects_longFromLong(0)
        };
    }
    alifRustC_objects_rShiftBy(aa, shift_by)
}


const TOO_MANY_DIGITS_MSG: &[u8] = "إنشاء عدد صحيح مع تمرير الكثير من الأرقام\0".as_bytes();

/// `long_lShiftMethod`: الإزاحة يسارًا، مع كل فروع ++C.
///
/// الشواهد: `objnum27_big_shift`، `04_bitwise`، `op06_bits`.
#[no_mangle]
pub unsafe extern "C" fn alifRustLongArith_longLShiftMethod(aa: *mut c_void, bb: *mut c_void) -> *mut c_void {
    /* CHECK_BINOP */
    if alifRustC_objects_isLong(aa) == 0 || alifRustC_objects_isLong(bb) == 0 {
        return alifRustC_objects_notImplementedBorrowed();
    }
    if alifRustC_objects_longIsNegative(bb) != 0 {
        alifRustC_objects_errSetString(alifRustC_objects_valueError(), NEG_SHIFT_MSG.as_ptr());
        return core::ptr::null_mut();
    }
    if alifRustC_objects_longIsZero(aa) != 0 {
        return alifRustC_objects_longFromLong(0);
    }
    let mut shift_by: i64 = 0;
    if alifRustC_objects_longAsInt64(bb, &mut shift_by) < 0 {
        if alifRustC_objects_exceptionMatchesOverflow() != 0 {
            alifRustC_objects_errSetString(alifRustC_objects_overflowError(), TOO_MANY_DIGITS_MSG.as_ptr());
        }
        return core::ptr::null_mut();
    }
    alifRustC_objects_lShiftBy(aa, shift_by)
}
