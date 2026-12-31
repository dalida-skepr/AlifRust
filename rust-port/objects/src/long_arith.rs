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
    fn alifRustC_objects_longRem(a: *mut c_void, b: *mut c_void, prem: *mut *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longIsPositive(a: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longGetOne() -> *mut c_void;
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
    if alifRustC_objects_longRem(v, w, &mut m) < 0 {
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
