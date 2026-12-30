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
    i += 1; // تجاوز الفاصلة
    while i < nd {
        b = multadd(&b, 10, (digits[i] - b'0') as i32);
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
    let mut p5 = Bigint::from_word(5);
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
    fn pow5_multiplies_by_five() {
        let b = Bigint::from_word(1);
        let r = pow5mult(&b, 3);
        assert_eq!(r.x[0], 125);
    }
}
