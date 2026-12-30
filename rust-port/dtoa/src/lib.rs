//! نقل dtoa إلى رست: نواة Bigint أولًا.
//!
//! المصدر المرجعي: `source/AlifCore/Objects/dtoa/DoubleToASCII.cpp`
//! (نسخة David Gay). كل دالة هنا تقابل دالة ++C بالاسم نفسه، والمنطق منقول
//! سطرًا بسطر: الخوارزمية دقيقة، وأي «تحسين» فيها يغيّر آخر رقم.
//!
//! الفرق البنيوي الوحيد: ++C يدير `Bigint` بقائمة حرة (`freeList`) وذاكرة
//! محجوزة مسبقًا في حالة المفسّر، ويخزّن قوى 5 في `p5s`. هنا `Bigint` يملك
//! `Vec<u32>`، والقوى تُحسب عند الطلب. الحساب نفسه، والتخصيص مختلف - وهذا
//! لا يظهر في أي ناتج.

pub const KMAX: usize = 7;

/// عدد صحيح كبير بلا إشارة في الحساب: `x` كلمات 32 بت، الأقل أهمية أولًا.
/// `sign` إشارة النتيجة في `diff` وحده، كما في ++C.
#[derive(Clone, Debug, Default)]
pub struct Bigint {
    pub sign: i32,
    pub x: Vec<u32>,
}

impl Bigint {
    pub fn new() -> Self {
        Bigint { sign: 0, x: vec![0] }
    }

    fn from_word(w: u32) -> Self {
        Bigint { sign: 0, x: vec![w] }
    }

    fn from_slice(words: &[u32]) -> Self {
        let mut b = Bigint { sign: 0, x: words.to_vec() };
        b.trim();
        b
    }

    /// `c->wds` في ++C: عدد الكلمات بعد إسقاط الأصفار العليا، بحد أدنى كلمة.
    pub fn wds(&self) -> usize {
        self.x.len()
    }

    fn trim(&mut self) {
        while self.x.len() > 1 && *self.x.last().unwrap() == 0 {
            self.x.pop();
        }
    }

    pub fn is_zero(&self) -> bool {
        self.x.len() == 1 && self.x[0] == 0
    }
}

/// `multadd`: b = b * m + a، بإرجاع نتيجة جديدة (++C يعدّل مكانه أحيانًا
/// ويحرّر؛ هنا لا حرّر فالناتج قيمة جديدة دائمًا).
pub fn multadd(b: &Bigint, m: i32, a: i32) -> Bigint {
    let m = m as u64;
    let mut carry = a as u64;
    let mut out = Vec::with_capacity(b.x.len() + 1);
    for &w in &b.x {
        let y = (w as u64) * m + carry;
        carry = y >> 32;
        out.push((y & 0xFFFF_FFFF) as u32);
    }
    if carry != 0 {
        out.push(carry as u32);
    }
    Bigint::from_slice(&out)
}

/// `s2b`: من نص عشري إلى Bigint، بعد أن يكون أول 9 أرقام في `y9`.
/// `s` هو النص كاملًا مع موضع الفاصلة `nd0`، والعدد الكلي للأرقام `nd`.
pub fn s2b(digits: &[u8], nd0: usize, nd: usize, y9: u32) -> Bigint {
    let mut b = Bigint::from_word(y9);
    if nd <= 9 {
        return b;
    }
    // ++C: s += 9، ثم الأرقام حتى nd0 (مع تجاوز الفاصلة عند nd0)، ثم الباقي.
    let mut i = 9;
    while i < nd0 {
        b = multadd(&b, 10, (digits[i] - b'0') as i32);
        i += 1;
    }
    // ++C: `s++` يتجاوز الفاصلة لكن `i` لا يتقدّم، فيُقرأ الرقم i من الموضع i+1.
    while i < nd {
        b = multadd(&b, 10, (digits[i + 1] - b'0') as i32);
        i += 1;
    }
    b
}

/// `hi0bits`: عدد البتات الصفرية العليا في كلمة 32 بت.
pub fn hi0bits(mut x: u32) -> i32 {
    let mut k = 0;
    if x & 0xffff_0000 == 0 {
        k = 16;
        x <<= 16;
    }
    if x & 0xff00_0000 == 0 {
        k += 8;
        x <<= 8;
    }
    if x & 0xf000_0000 == 0 {
        k += 4;
        x <<= 4;
    }
    if x & 0xc000_0000 == 0 {
        k += 2;
        x <<= 2;
    }
    if x & 0x8000_0000 == 0 {
        k += 1;
        if x & 0x4000_0000 == 0 {
            return 32;
        }
    }
    k
}

/// `lo0bits`: عدد البتات الصفرية الدنيا، مع إزاحة `y` يمينًا بها.
pub fn lo0bits(y: &mut u32) -> i32 {
    let mut x = *y;
    if x & 7 != 0 {
        if x & 1 != 0 {
            return 0;
        }
        if x & 2 != 0 {
            *y = x >> 1;
            return 1;
        }
        *y = x >> 2;
        return 2;
    }
    let mut k = 0;
    if x & 0xffff == 0 {
        k = 16;
        x >>= 16;
    }
    if x & 0xff == 0 {
        k += 8;
        x >>= 8;
    }
    if x & 0xf == 0 {
        k += 4;
        x >>= 4;
    }
    if x & 0x3 == 0 {
        k += 2;
        x >>= 2;
    }
    if x & 1 == 0 {
        k += 1;
        x >>= 1;
        if x == 0 {
            return 32;
        }
    }
    *y = x;
    k
}

/// `i2b`: عدد صغير غير سالب إلى Bigint.
pub fn i2b(i: i32) -> Bigint {
    Bigint::from_word(i as u32)
}

/// `mult`: جداء عددين كبيرين، بإهمال الإشارتين.
pub fn mult(a: &Bigint, b: &Bigint) -> Bigint {
    if a.is_zero() || b.is_zero() {
        return Bigint::from_word(0);
    }
    let (a, b) = if a.x.len() < b.x.len() { (b, a) } else { (a, b) };
    let wa = a.x.len();
    let wb = b.x.len();
    let wc = wa + wb;
    let mut c = vec![0u32; wc];
    for (j, &bv) in b.x.iter().enumerate() {
        if bv == 0 {
            continue;
        }
        let mut carry: u64 = 0;
        for i in 0..wa {
            let z = (a.x[i] as u64) * (bv as u64) + (c[i + j] as u64) + carry;
            carry = z >> 32;
            c[i + j] = (z & 0xFFFF_FFFF) as u32;
        }
        c[j + wa] = carry as u32;
    }
    Bigint::from_slice(&c)
}

/// `pow5mult`: b * 5^k. ++C يخزّن قوى 5 في حالة المفسّر؛ هنا تُحسب عند الطلب.
pub fn pow5mult(b: &Bigint, k: i32) -> Bigint {
    const P05: [i32; 3] = [5, 25, 125];
    let mut b = b.clone();
    let mut k = k;
    if k & 3 != 0 {
        b = multadd(&b, P05[(k & 3) as usize - 1], 0);
    }
    k >>= 2;
    if k == 0 {
        return b;
    }
    // ++C يبدأ بـp5s[0] = 5^4 لا 5: بعد `k >>= 2` صار k يقيس مضاعفات 5^4.
    let mut p5 = Bigint::from_word(625);
    loop {
        if k & 1 != 0 {
            b = mult(&b, &p5);
        }
        k >>= 1;
        if k == 0 {
            break;
        }
        p5 = mult(&p5, &p5);
    }
    b
}

/// `lshift`: b << k.
pub fn lshift(b: &Bigint, k: i32) -> Bigint {
    if k == 0 || b.is_zero() {
        return b.clone();
    }
    let n = (k >> 5) as usize;
    let mut out = vec![0u32; n];
    let mut rem = k & 0x1f;
    if rem != 0 {
        let mut z: u32 = 0;
        let k1 = 32 - rem;
        for &w in &b.x {
            out.push((w << rem) | z);
            z = w >> k1;
        }
        if z != 0 {
            out.push(z);
        }
    } else {
        out.extend_from_slice(&b.x);
    }
    rem = 0;
    let _ = rem;
    Bigint::from_slice(&out)
}

/// `cmp`: مقارنة ثلاثية بإهمال الإشارتين.
pub fn cmp(a: &Bigint, b: &Bigint) -> i32 {
    if a.x.len() != b.x.len() {
        return (a.x.len() as i32) - (b.x.len() as i32);
    }
    for i in (0..a.x.len()).rev() {
        if a.x[i] != b.x[i] {
            return if a.x[i] < b.x[i] { -1 } else { 1 };
        }
    }
    0
}

/// `diff`: a - b بإهمال الإشارتين، مع ضبط `sign` كما في ++C.
pub fn diff(a: &Bigint, b: &Bigint) -> Bigint {
    let i = cmp(a, b);
    if i == 0 {
        return Bigint::from_word(0);
    }
    let (a, b, sign) = if i < 0 { (b, a, 1) } else { (a, b, 0) };
    let mut out = Vec::with_capacity(a.x.len());
    let mut borrow: u64 = 0;
    for j in 0..a.x.len() {
        let bv = if j < b.x.len() { b.x[j] as u64 } else { 0 };
        let y = (a.x[j] as u64).wrapping_sub(bv).wrapping_sub(borrow);
        borrow = (y >> 32) & 1;
        out.push((y & 0xFFFF_FFFF) as u32);
    }
    let mut c = Bigint::from_slice(&out);
    c.sign = sign;
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multadd_matches_longhand() {
        let b = Bigint::from_word(123456789);
        let r = multadd(&b, 10, 7);
        assert_eq!(r.x[0], 1234567897u64 as u32);
    }

    #[test]
    fn mult_carries_between_words() {
        // (2^32 - 1) * (2^32 - 1) = 2^64 - 2^33 + 1
        let a = Bigint::from_slice(&[0xFFFF_FFFF, 0xFFFF_FFFF]);
        let r = mult(&a, &a);
        // (2^64 - 1)^2 = 2^128 - 2^65 + 1
        assert_eq!(r.x, vec![1u32, 0, 0xFFFF_FFFE, 0xFFFF_FFFF]);
    }

    #[test]
    fn lshift_moves_across_words() {
        let b = Bigint::from_word(1);
        let r = lshift(&b, 32);
        assert_eq!(r.x, vec![0u32, 1u32]);
    }

    #[test]
    fn cmp_and_diff_agree() {
        let a = Bigint::from_slice(&[5, 1]);
        let b = Bigint::from_slice(&[9]);
        assert_eq!(cmp(&a, &b), 1);
        let d = diff(&a, &b);
        // (2^32 + 5) - 9 = 2^32 - 4، وكلمة الصفر العليا تُسقَط كما في ++C.
        assert_eq!(d.x, vec![0xFFFF_FFFCu32]);
        assert_eq!(d.sign, 0);
    }

    #[test]
    fn ratio_of_small_bigints() {
        // نسبة عددين صغيرين: b2d يعيد أعلى البتات و ratio يصحّح الأسّ.
        assert!((ratio(&i2b(3), &i2b(4)) - 0.75).abs() < 1e-12);
        assert!((ratio(&i2b(1), &i2b(10)) - 0.1).abs() < 1e-12);
    }

    #[test]
    fn d2b_gives_odd_mantissa() {
        // العقد في ++C: d = b * 2^e، وb فردي دائمًا.
        let mut e = 0;
        let mut bits = 0;
        let b = d2b(0.1, &mut e, &mut bits);
        assert_eq!(b.x[0] & 1, 1, "mantissa must be odd");
        assert!(bits > 0 && bits <= 53, "bits={bits}");
    }

    #[test]
    fn pow5_multiplies_by_five() {
        let b = Bigint::from_word(1);
        let r = pow5mult(&b, 3);
        assert_eq!(r.x[0], 125);
    }
}

// ===== طبقة تحويل العائم <-> Bigint =====
// الثوابت من DoubleToASCII.cpp كما هي، وأسماؤها هناك.

const EXP_SHIFT: u32 = 20;
const EXP_MSK1: u32 = 0x0010_0000;
const EXP_MASK: u32 = 0x7ff0_0000;
const P53: i32 = 53;
const BIAS: i32 = 1023;
const ETINY: i32 = -1074;
const EXP_1: u32 = 0x3ff0_0000;
const EBITS: i32 = 11;
const FRAC_MASK: u32 = 0x000f_ffff;
const KSHIFT: i32 = 5;
const KMASK: i32 = 31;

/// `word0`/`word1`/`dval` في ++C، عبر بتات f64.
fn word0(x: f64) -> u32 {
    (x.to_bits() >> 32) as u32
}
fn word1(x: f64) -> u32 {
    (x.to_bits() & 0xFFFF_FFFF) as u32
}
fn mk(word0: u32, word1: u32) -> f64 {
    f64::from_bits(((word0 as u64) << 32) | word1 as u64)
}

/// `ulp`: نصف قطر التقريب عند x.
pub fn ulp(x: f64) -> f64 {
    let l = (word0(x) & EXP_MASK).wrapping_sub((P53 - 1) as u32 * EXP_MSK1);
    mk(l, 0)
}

/// `b2d`: من Bigint إلى عائم مع أسّ.
pub fn b2d(a: &Bigint, e: &mut i32) -> f64 {
    let n = a.x.len();
    let mut i = n - 1;
    let mut y = a.x[i];
    let mut k = hi0bits(y);
    *e = 32 - k;
    if k < EBITS {
        let w0 = EXP_1 | (y >> (EBITS - k) as u32);
        if i > 0 {
            i -= 1;
        }
        let w = if i < n { a.x[i] } else { 0 };
        let w1 = (y << ((32 - EBITS as u32) + k as u32)) | (w >> (EBITS - k) as u32);
        return mk(w0, w1);
    }
    let z = if i > 0 {
        i -= 1;
        a.x[i]
    } else {
        0
    };
    k -= EBITS;
    if k != 0 {
        let w0 = EXP_1 | (y << k as u32) | (z >> (32 - k) as u32);
        let y2 = if i > 0 {
            i -= 1;
            a.x[i]
        } else {
            0
        };
        let w1 = (z << k as u32) | (y2 >> (32 - k) as u32);
        mk(w0, w1)
    } else {
        mk(EXP_1 | y, z)
    }
}

/// `sd2b`: من عائم مقرَّب إلى Bigint مع إزاحة `scale`.
pub fn sd2b(d: f64, mut scale: i32, e: &mut i32) -> Bigint {
    let mut x = vec![word1(d), word0(d) & FRAC_MASK];
    *e = ETINY - 1 + ((word0(d) & EXP_MASK) >> EXP_SHIFT) as i32;
    if *e < ETINY {
        *e = ETINY;
    } else {
        x[1] |= EXP_MSK1;
    }
    if scale != 0 && (x[0] != 0 || x[1] != 0) {
        *e -= scale;
        if *e < ETINY {
            scale = ETINY - *e;
            *e = ETINY;
            if scale >= 32 {
                x[0] = x[1];
                x[1] = 0;
                scale -= 32;
            }
            if scale != 0 {
                x[0] = (x[0] >> scale) | (x[1] << (32 - scale));
                x[1] >>= scale;
            }
        }
    }
    Bigint::from_slice(&x)
}

/// `d2b`: من عائم منتهٍ غير صفري إلى Bigint فردي وأسّ.
pub fn d2b(d: f64, e: &mut i32, bits: &mut i32) -> Bigint {
    let mut z = word0(d) & FRAC_MASK;
    let w0 = word0(d) & 0x7fff_ffff;
    let de = (w0 >> EXP_SHIFT) as i32;
    if de != 0 {
        z |= EXP_MSK1;
    }
    let mut x0;
    let mut x1;
    let mut i;
    let mut k;
    let y = word1(d);
    if y != 0 {
        let mut yy = y;
        k = lo0bits(&mut yy);
        if k != 0 {
            x0 = yy | (z << (32 - k) as u32);
            z >>= k as u32;
        } else {
            x0 = yy;
        }
        x1 = z;
        i = if x1 != 0 { 2 } else { 1 };
    } else {
        k = lo0bits(&mut z);
        x0 = z;
        x1 = 0;
        i = 1;
        k += 32;
    }
    if de != 0 {
        *e = de - BIAS - (P53 - 1) + k;
        *bits = P53 - k;
    } else {
        *e = de - BIAS - (P53 - 1) + 1 + k;
        *bits = 32 * i - hi0bits(if i == 2 { x1 } else { x0 });
    }
    Bigint::from_slice(&[x0, x1])
}

/// `ratio`: نسبة عددين كبيرين كعائم، بخطأ حتى 2.5 ulp.
pub fn ratio(a: &Bigint, b: &Bigint) -> f64 {
    let mut ka = 0;
    let mut kb = 0;
    let da = b2d(a, &mut ka);
    let db = b2d(b, &mut kb);
    let mut k = ka - kb + 32 * (a.x.len() as i32 - b.x.len() as i32);
    let (da, db) = if k > 0 {
        (mk(word0(da).wrapping_add(k as u32 * EXP_MSK1), word1(da)), db)
    } else {
        k = -k;
        (da, mk(word0(db).wrapping_add(k as u32 * EXP_MSK1), word1(db)))
    };
    da / db
}

/// `dshift`: إزاحة تقريب للقسمة.
pub fn dshift(b: &Bigint, p2: i32) -> i32 {
    let mut rv = hi0bits(*b.x.last().unwrap()) - 4;
    if p2 > 0 {
        rv -= p2;
    }
    rv & KMASK
}

/// `quorem`: قسمة خاصة، خارج القسمة دائمًا في [0, 10). يعدّل b مكانه.
pub fn quorem(b: &mut Bigint, s: &Bigint) -> i32 {
    let n = s.x.len();
    if b.x.len() < n {
        return 0;
    }
    let mut n = n - 1;
    let sxe = s.x[n];
    let mut q = b.x[n] / (sxe + 1);
    if q != 0 {
        let mut borrow: u64 = 0;
        let mut carry: u64 = 0;
        let mut bx = 0usize;
        let mut sx = 0usize;
        loop {
            let ys = (s.x[sx] as u64) * (q as u64) + carry;
            carry = ys >> 32;
            let y = (b.x[bx] as u64)
                .wrapping_sub(ys & 0xFFFF_FFFF)
                .wrapping_sub(borrow);
            borrow = (y >> 32) & 1;
            b.x[bx] = (y & 0xFFFF_FFFF) as u32;
            bx += 1;
            sx += 1;
            if sx > n {
                break;
            }
        }
        if b.x[bx - 1] == 0 {
            trim_to_at_least_one(b);
        }
    }
    if cmp(b, s) >= 0 {
        q += 1;
        let mut borrow: u64 = 0;
        let mut carry: u64 = 0;
        let mut bx = 0usize;
        let mut sx = 0usize;
        loop {
            let ys = (s.x[sx] as u64) + carry;
            carry = ys >> 32;
            let y = (b.x[bx] as u64)
                .wrapping_sub(ys & 0xFFFF_FFFF)
                .wrapping_sub(borrow);
            borrow = (y >> 32) & 1;
            b.x[bx] = (y & 0xFFFF_FFFF) as u32;
            bx += 1;
            sx += 1;
            if sx > n {
                break;
            }
        }
        trim_to_at_least_one(b);
    }
    let _ = &mut n;
    q as i32
}

fn trim_to_at_least_one(b: &mut Bigint) {
    while b.x.len() > 1 && *b.x.last().unwrap() == 0 {
        b.x.pop();
    }
}

/// `BCinfo`
#[derive(Clone, Copy, Default, Debug)]
pub struct BCinfo {
    pub e0: i32,
    pub nd: i32,
    pub nd0: i32,
    pub scale: i32,
}

/// `sulp`: نصف قطر التقريب عند x مع مراعاة `scale`.
pub fn sulp(x: f64, bc: &BCinfo) -> f64 {
    if bc.scale != 0 && 2 * P53 + 1 > ((word0(x) & EXP_MASK) >> EXP_SHIFT) as i32 {
        mk((P53 + 2) as u32 * EXP_MSK1, 0)
    } else {
        ulp(x)
    }
}

/// `bigcomp`: مقارنة النص المضبوط بـrv، وتصحيح التقريب عند الحاجة.
/// يرجع 0 عند النجاح.
pub fn bigcomp(rv: &mut f64, s0: &[u8], bc: &BCinfo) -> i32 {
    let nd = bc.nd;
    let nd0 = bc.nd0;
    let p5 = nd + bc.e0;
    let mut p2 = 0;
    let mut b = sd2b(*rv, bc.scale, &mut p2);
    let odd = b.x[0] & 1;
    b = lshift(&b, 1);
    b.x[0] |= 1;
    p2 -= 1;
    p2 -= p5;
    let mut d = i2b(1);
    if p5 > 0 {
        d = pow5mult(&d, p5);
    } else if p5 < 0 {
        b = pow5mult(&b, -p5);
    }
    let mut b2;
    let mut d2;
    if p2 > 0 {
        b2 = p2;
        d2 = 0;
    } else {
        b2 = 0;
        d2 = -p2;
    }
    let i = dshift(&d, d2);
    b2 += i;
    if b2 > 0 {
        b = lshift(&b, b2);
    }
    d2 += i;
    if d2 > 0 {
        d = lshift(&d, d2);
    }
    let mut dd: i32 = -1;
    if cmp(&b, &d) >= 0 {
        dd = -1;
    } else {
        let mut i = 0i32;
        loop {
            b = multadd(&b, 10, 0);
            let idx = (if i < nd0 { i } else { i + 1 }) as usize;
            let q = quorem(&mut b, &d);
            dd = s0[idx] as i32 - b'0' as i32 - q;
            i += 1;
            if dd != 0 {
                break;
            }
            if b.is_zero() {
                let dd2 = if i < nd { 1 } else { 0 };
                return finish_bigcomp(rv, bc, dd2, odd);
            }
            if i >= nd {
                return finish_bigcomp(rv, bc, -1, odd);
            }
        }
    }
    finish_bigcomp(rv, bc, dd, odd)
}

fn finish_bigcomp(rv: &mut f64, bc: &BCinfo, dd: i32, odd: u32) -> i32 {
    if dd > 0 || (dd == 0 && odd != 0) {
        *rv += sulp(*rv, bc);
    }
    0
}

// ===== `_alif_dgStrToDouble` =====
// نقل سطرًا بسطر عن DoubleToASCII.cpp:910. الأسماء كما هي هناك: nd, nd0, e, e1,
// rv, bb/bd/bs/delta، والثوابت من الملف نفسه. المخارج التي كانت goto صارت
// قيمة من `Exit`.

const DBL_DIG: i32 = 15;
const DBL_MAX_10_EXP: i32 = 308;
const DBL_MAX_EXP: i32 = 1024;
const FLT_RADIX: i32 = 2;
const TEN_PMAX: i32 = 22;
const BNDRY_MASK: u32 = 0x000f_ffff;
const BNDRY_MASK1: u32 = 0x000f_ffff;
const TINY1: u32 = 1;
const BIG0: u32 = FRAC_MASK | EXP_MSK1 * (DBL_MAX_EXP as u32 + BIAS as u32 - 1);
const BIG1: u32 = 0xFFFF_FFFF;
const SCALE_BIT: i32 = 0x10;
const N_BIGTENS: i32 = 5;
const STRTOD_DIGLIM: i32 = 40;
const MAX_ABS_EXP: u32 = 1_100_000_000;
const MAX_DIGITS: usize = 1_000_000_000;

const TENS: [f64; 23] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];
const BIGTENS: [f64; 5] = [1e16, 1e32, 1e64, 1e128, 1e256];
const TINYTENS: [f64; 5] = [
    1e-16,
    1e-32,
    1e-64,
    1e-128,
    9007199254740992. * 9007199254740992e-256,
];

/// مخارج الدالة كما كانت في ++C.
enum Exit {
    Ret,
    Undfl,
    Ovfl,
    ParseError,
}

fn dig(s0: &[u8], nd0: i32, i: i32) -> u8 {
    let idx = if i < nd0 { i } else { i + 1 };
    s0[idx as usize]
}

/// `_alif_dgStrToDouble`: من نص إلى عائم، بنفس تقريب ++C بالضبط.
/// يرجع (القيمة، عدد البايتات المستهلكة).
pub fn strtod(input: &[u8]) -> (f64, usize) {
    let s00 = input;
    let mut i = 0usize;
    let mut c = *s00.first().unwrap_or(&0);

    let mut sign = false;
    if c == b'-' || c == b'+' {
        sign = c == b'-';
        i += 1;
        c = *s00.get(i).unwrap_or(&0);
    }

    // الأصفار البادئة
    let s1 = i;
    while c == b'0' {
        i += 1;
        c = *s00.get(i).unwrap_or(&0);
    }
    let mut lz = i != s1;

    let mut s0 = i;
    let s1 = i;
    while c.is_ascii_digit() {
        i += 1;
        c = *s00.get(i).unwrap_or(&0);
    }
    let mut ndigits: usize = i - s1;
    let mut fraclen: usize = 0;

    if c == b'.' {
        i += 1;
        c = *s00.get(i).unwrap_or(&0);
        if ndigits == 0 {
            let s1 = i;
            while c == b'0' {
                i += 1;
                c = *s00.get(i).unwrap_or(&0);
            }
            lz = lz || i != s1;
            fraclen += i - s1;
            s0 = i;
        }
        let s1 = i;
        while c.is_ascii_digit() {
            i += 1;
            c = *s00.get(i).unwrap_or(&0);
        }
        ndigits += i - s1;
        fraclen += i - s1;
    }

    if ndigits == 0 && !lz {
        return (0.0, 0);
    }
    if ndigits > MAX_DIGITS || fraclen > MAX_DIGITS {
        return (0.0, 0);
    }
    let mut nd: i32 = ndigits as i32;
    let mut nd0: i32 = ndigits as i32 - fraclen as i32;

    // الأسّ
    let mut e: i32 = 0;
    if c == b'e' || c == b'E' {
        let save = i;
        i += 1;
        c = *s00.get(i).unwrap_or(&0);
        let mut esign = false;
        if c == b'-' || c == b'+' {
            esign = c == b'-';
            i += 1;
            c = *s00.get(i).unwrap_or(&0);
        }
        let s1 = i;
        while c == b'0' {
            i += 1;
            c = *s00.get(i).unwrap_or(&0);
        }
        let lz2 = i != s1;
        let s1 = i;
        let mut abs_exp: u32 = 0;
        while c.is_ascii_digit() {
            abs_exp = 10u32.wrapping_mul(abs_exp).wrapping_add((c - b'0') as u32);
            i += 1;
            c = *s00.get(i).unwrap_or(&0);
        }
        if i - s1 > 9 || abs_exp > MAX_ABS_EXP {
            e = MAX_ABS_EXP as i32;
        } else {
            e = abs_exp as i32;
        }
        if esign {
            e = -e;
        }
        if i == s1 && !lz2 {
            i = save;
        }
    }

    e -= nd - nd0;
    if nd0 <= 0 {
        nd0 = nd;
    }
    let consumed = i;

    let mut rv: f64 = 0.0;
    let mut e1;
    let mut bc = BCinfo::default();

    if nd == 0 {
        let r = if sign { -0.0 } else { 0.0 };
        return (r, consumed);
    }

    // إسقاط الأصفار الزائدة
    {
        let mut k = nd;
        while k > 0 {
            k -= 1;
            if dig(&s00[s0..], nd0, k) != b'0' {
                k += 1;
                break;
            }
        }
        e += nd - k;
        nd = k;
        if nd0 > nd {
            nd0 = nd;
        }
    }

    bc.e0 = e;
    e1 = e;
    let mut y: u32 = 0;
    let mut z: u32 = 0;
    let mut idx = 0i32;
    while idx < nd {
        if idx < 9 {
            y = 10 * y + (dig(&s00[s0..], nd0, idx) - b'0') as u32;
        } else if idx < DBL_DIG + 1 {
            z = 10 * z + (dig(&s00[s0..], nd0, idx) - b'0') as u32;
        } else {
            break;
        }
        idx += 1;
    }

    let k = if nd < DBL_DIG + 1 { nd } else { DBL_DIG + 1 };
    rv = y as f64;
    if k > 9 {
        rv = TENS[(k - 9) as usize] * rv + z as f64;
    }

    let mut exit: Option<Exit> = None;

    if nd <= DBL_DIG {
        if e == 0 {
            exit = Some(Exit::Ret);
        } else if e > 0 {
            if e <= TEN_PMAX {
                rv *= TENS[e as usize];
                exit = Some(Exit::Ret);
            } else {
                let i2 = DBL_DIG - nd;
                if e <= TEN_PMAX + i2 {
                    e -= i2;
                    rv *= TENS[i2 as usize];
                    rv *= TENS[e as usize];
                    exit = Some(Exit::Ret);
                }
            }
        } else if e >= -TEN_PMAX {
            rv /= TENS[(-e) as usize];
            exit = Some(Exit::Ret);
        }
    }

    if exit.is_none() {
        e1 += nd - k;
        bc.scale = 0;

        if e1 > 0 {
            let mut i2 = e1 & 15;
            if i2 != 0 {
                rv *= TENS[i2 as usize];
            }
            let mut e1b = e1 & !15;
            if e1b != 0 {
                if e1b > DBL_MAX_10_EXP {
                    exit = Some(Exit::Ovfl);
                } else {
                    e1b >>= 4;
                    let mut j = 0usize;
                    while e1b > 1 {
                        if e1b & 1 != 0 {
                            rv *= BIGTENS[j];
                        }
                        j += 1;
                        e1b >>= 1;
                    }
                    rv = mk(word0(rv).wrapping_sub(P53 as u32 * EXP_MSK1), word1(rv));
                    rv *= BIGTENS[j];
                    let zz = word0(rv) & EXP_MASK;
                    if zz > EXP_MSK1 * (DBL_MAX_EXP as u32 + BIAS as u32 - P53 as u32) {
                        exit = Some(Exit::Ovfl);
                    } else if zz > EXP_MSK1 * (DBL_MAX_EXP as u32 + BIAS as u32 - 1 - P53 as u32) {
                        rv = mk(BIG0, BIG1);
                    } else {
                        rv = mk(word0(rv).wrapping_add(P53 as u32 * EXP_MSK1), word1(rv));
                    }
                }
            }
        } else if e1 < 0 {
            let mut e1b = -e1;
            let i2 = e1b & 15;
            if i2 != 0 {
                rv /= TENS[i2 as usize];
            }
            e1b >>= 4;
            if e1b != 0 {
                if e1b >= 1 << N_BIGTENS {
                    exit = Some(Exit::Undfl);
                } else {
                    if e1b & SCALE_BIT != 0 {
                        bc.scale = 2 * P53;
                    }
                    let mut j = 0usize;
                    while e1b > 0 {
                        if e1b & 1 != 0 {
                            rv *= TINYTENS[j];
                        }
                        j += 1;
                        e1b >>= 1;
                    }
                    if bc.scale != 0 {
                        let jj = 2 * P53 + 1 - ((word0(rv) & EXP_MASK) >> EXP_SHIFT) as i32;
                        if jj > 0 {
                            if jj >= 32 {
                                let w1 = 0u32;
                                let w0 = if jj >= 53 {
                                    (P53 + 2) as u32 * EXP_MSK1
                                } else {
                                    word0(rv) & (0xFFFF_FFFFu32 << (jj - 32))
                                };
                                rv = mk(w0, w1);
                            } else {
                                rv = mk(word0(rv), word1(rv) & (0xFFFF_FFFFu32 << jj));
                            }
                        }
                    }
                    if rv == 0.0 {
                        exit = Some(Exit::Undfl);
                    }
                }
            }
        }
    }

    if let Some(x) = exit {
        return (finish_strtod(x, rv, sign), consumed);
    }

    bc.nd = nd;
    bc.nd0 = nd0;
    let mut s0off = s0;

    if nd > STRTOD_DIGLIM {
        let mut k2 = 18;
        while k2 > 0 {
            k2 -= 1;
            if dig(&s00[s0off..], nd0, k2) != b'0' {
                k2 += 1;
                break;
            }
        }
        e += nd - k2;
        nd = k2;
        if nd0 > nd {
            nd0 = nd;
        }
        if nd < 9 {
            let mut yy: u32 = 0;
            let mut i3 = 0i32;
            while i3 < nd0 {
                yy = 10 * yy + (s00[s0off + i3 as usize] - b'0') as u32;
                i3 += 1;
            }
            while i3 < nd {
                yy = 10 * yy + (s00[s0off + (i3 + 1) as usize] - b'0') as u32;
                i3 += 1;
            }
            y = yy;
        }
    }

    let s0slice: Vec<u8> = s00[s0off..].to_vec();
    let mut bd0 = s2b(&s0slice, nd0.max(0) as usize, nd.max(0) as usize, y);

    let result = strtod_core(
        &mut rv, &mut bc, &mut bd0, &s0slice, nd, nd0, e, &mut exit, sign,
    );
    if let Some(x) = exit {
        return (finish_strtod(x, rv, sign), consumed);
    }
    (result, consumed)
}

fn finish_strtod(x: Exit, rv: f64, sign: bool) -> f64 {
    match x {
        Exit::Ret => {
            if sign {
                -rv
            } else {
                rv
            }
        }
        Exit::Undfl => {
            if sign {
                -0.0
            } else {
                0.0
            }
        }
        Exit::Ovfl => {
            let v = mk(EXP_MASK, 0);
            if sign {
                -v
            } else {
                v
            }
        }
        Exit::ParseError => 0.0,
    }
}

#[allow(clippy::too_many_arguments)]
fn strtod_core(
    rv: &mut f64,
    bc: &mut BCinfo,
    bd0: &mut Bigint,
    s0: &[u8],
    nd: i32,
    nd0: i32,
    e: i32,
    exit: &mut Option<Exit>,
    sign: bool,
) -> f64 {
    let mut bd;
    let mut bb;
    let mut bs;
    let mut delta;
    loop {
        bd = bd0.clone();
        let mut bbe = 0;
        bb = sd2b(*rv, bc.scale, &mut bbe);
        let mut odd = bb.x[0] & 1;
        bs = i2b(1);

        let mut bb2;
        let mut bb5;
        let mut bd2;
        let mut bd5;
        if e >= 0 {
            bb2 = 0;
            bb5 = 0;
            bd2 = e;
            bd5 = e;
        } else {
            bb2 = -e;
            bb5 = -e;
            bd2 = 0;
            bd5 = 0;
        }
        if bbe >= 0 {
            bb2 += bbe;
        } else {
            bd2 -= bbe;
        }
        let mut bs2 = bb2;
        bb2 += 1;
        bd2 += 1;

        let mut i = if bb2 < bd2 { bb2 } else { bd2 };
        if i > bs2 {
            i = bs2;
        }
        if i > 0 {
            bb2 -= i;
            bd2 -= i;
            bs2 -= i;
        }

        if bb5 > 0 {
            bs = pow5mult(&bs, bb5);
            bb = mult(&bs, &bb);
        }
        if bb2 > 0 {
            bb = lshift(&bb, bb2);
        }
        if bd5 > 0 {
            bd = pow5mult(&bd, bd5);
        }
        if bd2 > 0 {
            bd = lshift(&bd, bd2);
        }
        if bs2 > 0 {
            bs = lshift(&bs, bs2);
        }

        delta = diff(&bb, &bd);
        let dsign = delta.sign != 0;
        delta.sign = 0;
        i = cmp(&delta, &bs);

        if bc.nd > nd && i <= 0 {
            if dsign {
                break;
            }
            if word1(*rv) == 0 && (word0(*rv) & BNDRY_MASK) == 0 {
                let j = ((word0(*rv) & EXP_MASK) >> EXP_SHIFT) as i32;
                if j - bc.scale >= 2 {
                    *rv -= 0.5 * sulp(*rv, bc);
                    break;
                }
            }
            bc.nd = nd;
            i = -1;
        }

        if i < 0 {
            if dsign
                || word1(*rv) != 0
                || (word0(*rv) & BNDRY_MASK) != 0
                || (word0(*rv) & EXP_MASK) <= (2 * P53 + 1) as u32 * EXP_MSK1
            {
                break;
            }
            if delta.is_zero() {
                break;
            }
            delta = lshift(&delta, 1);
            if cmp(&delta, &bs) > 0 {
                // drop_down
                match drop_down(rv, bc, nd) {
                    Some(x) => {
                        *exit = Some(x);
                        return 0.0;
                    }
                    None => break,
                }
            }
            break;
        }

        if i == 0 {
            if dsign {
                let cond = if bc.scale != 0 {
                    let y = word0(*rv) & EXP_MASK;
                    if y <= 2 * P53 as u32 * EXP_MSK1 {
                        0xFFFF_FFFFu32 & (0xFFFF_FFFFu32 << (2 * P53 + 1 - (y >> EXP_SHIFT) as i32))
                    } else {
                        0xFFFF_FFFF
                    }
                } else {
                    0xFFFF_FFFF
                };
                if (word0(*rv) & BNDRY_MASK1) == BNDRY_MASK1 && word1(*rv) == cond {
                    let w0 = (word0(*rv) & EXP_MASK) + EXP_MSK1;
                    *rv = mk(w0, 0);
                    break;
                }
            } else if (word0(*rv) & BNDRY_MASK) == 0 && word1(*rv) == 0 {
                match drop_down(rv, bc, nd) {
                    Some(x) => {
                        *exit = Some(x);
                        return 0.0;
                    }
                    None => break,
                }
            }
            if odd == 0 {
                break;
            }
            if dsign {
                *rv += sulp(*rv, bc);
            } else {
                *rv -= sulp(*rv, bc);
                if *rv == 0.0 {
                    if bc.nd > nd {
                        break;
                    }
                    *exit = Some(Exit::Undfl);
                    return 0.0;
                }
            }
            break;
        }

        // i > 0
        let mut aadj = ratio(&delta, &bs);
        let mut aadj1;
        if aadj <= 2.0 {
            if dsign {
                aadj = 1.0;
                aadj1 = 1.0;
            } else if word1(*rv) != 0 || (word0(*rv) & BNDRY_MASK) != 0 {
                if word1(*rv) == TINY1 && word0(*rv) == 0 {
                    if bc.nd > nd {
                        break;
                    }
                    *exit = Some(Exit::Undfl);
                    return 0.0;
                }
                aadj = 1.0;
                aadj1 = -1.0;
            } else {
                if aadj < 2.0 / FLT_RADIX as f64 {
                    aadj = 1.0 / FLT_RADIX as f64;
                } else {
                    aadj *= 0.5;
                }
                aadj1 = -aadj;
            }
        } else {
            aadj *= 0.5;
            aadj1 = if dsign { aadj } else { -aadj };
        }
        let y = word0(*rv) & EXP_MASK;

        if y == EXP_MSK1 * (DBL_MAX_EXP as u32 + BIAS as u32 - 1) {
            let rv0 = *rv;
            *rv = mk(word0(*rv).wrapping_sub(P53 as u32 * EXP_MSK1), word1(*rv));
            let adj = aadj1 * ulp(*rv);
            *rv += adj;
            if (word0(*rv) & EXP_MASK) >= EXP_MSK1 * (DBL_MAX_EXP as u32 + BIAS as u32 - P53 as u32) {
                if word0(rv0) == BIG0 && word1(rv0) == BIG1 {
                    *exit = Some(Exit::Ovfl);
                    return 0.0;
                }
                *rv = mk(BIG0, BIG1);
                continue;
            } else {
                *rv = mk(word0(*rv).wrapping_add(P53 as u32 * EXP_MSK1), word1(*rv));
            }
        } else {
            if bc.scale != 0 && y <= 2 * P53 as u32 * EXP_MSK1 {
                if aadj <= 0x7fff_ffff as f64 {
                    let mut z = aadj as u32;
                    if z == 0 {
                        z = 1;
                    }
                    aadj = z as f64;
                    aadj1 = if dsign { aadj } else { -aadj };
                }
                let aadj2 = mk(
                    word0(aadj1).wrapping_add((2 * P53 + 1) as u32 * EXP_MSK1 - y),
                    word1(aadj1),
                );
                aadj1 = aadj2;
            }
            let adj = aadj1 * ulp(*rv);
            *rv += adj;
        }
        let z = word0(*rv) & EXP_MASK;
        if bc.nd == nd && bc.scale == 0 && y == z {
            let l = aadj as i64;
            let frac = aadj - l as f64;
            if dsign || word1(*rv) != 0 || (word0(*rv) & BNDRY_MASK) != 0 {
                if frac < 0.4999999 || frac > 0.5000001 {
                    break;
                }
            } else if frac < 0.4999999 / FLT_RADIX as f64 {
                break;
            }
        }
    }

    if bc.nd > nd {
        let mut rvv = *rv;
        bigcomp(&mut rvv, s0, bc);
        *rv = rvv;
    }
    if bc.scale != 0 {
        let rv0 = mk(EXP_1 - 2 * P53 as u32 * EXP_MSK1, 0);
        *rv *= rv0;
    }
    let _ = sign;
    *rv
}

fn drop_down(rv: &mut f64, bc: &BCinfo, nd: i32) -> Option<Exit> {
    if bc.scale != 0 {
        let l = word0(*rv) & EXP_MASK;
        if l <= (2 * P53 + 1) as u32 * EXP_MSK1 {
            if l > (P53 + 2) as u32 * EXP_MSK1 {
                return None;
            }
            if bc.nd > nd {
                return None;
            }
            return Some(Exit::Undfl);
        }
    }
    let l = (word0(*rv) & EXP_MASK).wrapping_sub(EXP_MSK1);
    *rv = mk(l | BNDRY_MASK1, 0xFFFF_FFFF);
    None
}

#[cfg(test)]
mod strtod_tests {
    use super::*;

    /// مقارنة تفاضلية مع محلّل رست نفسه: كلاهما يجب أن يعطي نفس البتات.
    fn same(text: &str) {
        let want: f64 = text.parse().unwrap();
        let (got, _) = strtod(text.as_bytes());
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "text={text} got={got:?} want={want:?}"
        );
    }

    #[test]
    fn matches_rust_parser_on_plain_values() {
        for t in [
            "0", "1", "10", "0.1", "0.25", "2.675", "1.5", "3.14159", "1.23456789012345678",
            "0.30000000000000004", "123456789", "1234567890123456789", "0.000001", "1000000",
        ] {
            same(t);
        }
    }

    #[test]
    fn matches_rust_parser_on_exponents() {
        for t in [
            "1e10", "1e-10", "1.5e300", "1e300", "1e-300", "5e-324", "1e-320", "2.2250738585072014e-308",
            "1.7976931348623157e308", "1e22", "1e23", "0.1e1", "123.456e-7",
        ] {
            same(t);
        }
    }

    #[test]
    fn matches_rust_parser_on_long_digits() {
        for t in [
            "3.14159265358979323846264338327950288",
            "0.10000000000000000000000000000000000001",
            "1.0000000000000000000000000000000000000000001",
            "9007199254740993",
            "9007199254740993.0000000000000001",
        ] {
            same(t);
        }
    }

    #[test]
    fn overflow_and_underflow() {
        assert!(strtod(b"1e400").0.is_infinite());
        assert_eq!(strtod(b"1e-400").0, 0.0);
    }
}

#[cfg(test)]
mod debug_tests {
    use super::*;

    #[test]
    fn pow5_known_values() {
        for (k, want) in [(1u32, 5u64), (2, 25), (3, 125), (4, 625), (17, 762939453125)] {
            let b = pow5mult(&i2b(1), k as i32);
            // القيمة كـ u64 من الكلمات
            let mut v: u128 = 0;
            for &w in b.x.iter().rev() {
                v = (v << 32) | w as u128;
            }
            assert_eq!(v, want as u128, "5^{k}");
        }
    }

    #[test]
    fn s2b_known_digits() {
        let s = b"123456789012345678";
        let b = s2b(s, 18, 18, 123456789);
        let mut v: u128 = 0;
        for &w in b.x.iter().rev() {
            v = (v << 32) | w as u128;
        }
        assert_eq!(v, 123456789012345678u128);
    }
}

#[cfg(test)]
mod ratio_more {
    use super::*;

    fn from_u128(v: u128) -> Bigint {
        let mut words = Vec::new();
        let mut x = v;
        while x > 0 {
            words.push((x & 0xFFFF_FFFF) as u32);
            x >>= 32;
        }
        if words.is_empty() {
            words.push(0);
        }
        Bigint::from_slice(&words)
    }

    #[test]
    fn ratio_multiword() {
        let a = from_u128(123456789012345678u128);
        let b = from_u128(100000000000000000u128);
        let r = ratio(&a, &b);
        assert!((r - 1.2345678901234567).abs() < 1e-15, "r={r}");
    }

}

#[cfg(test)]
mod isolate {
    use super::*;
    #[test]
    fn probe() {
        for t in ["1234567890123456", "12345678901234567", "123456789012345678", "1234567890123456.0", "12345.67890123456"] {
            let (got, _) = strtod(t.as_bytes());
            let want: f64 = t.parse().unwrap();
            println!("{t}: got={got:?} want={want:?} same={}", got == want);
        }
    }
}
