//! `FastSearch.h`: اختيار الخوارزمية، والبحث في الاتجاهين، والعدّ.
//!
//! ++C يبني من القالب نفسه أربع نسخ (ascii/ucs1/ucs2/ucs4) بحسب `STRINGLIB_CHAR`،
//! والفروق بينها في عرض الوحدة لا في الخوارزمية. هنا نسخة واحدة عامة على عرض
//! الوحدة: النص يُقرأ من مؤشره بعرض `K::W`، والإبرة تُستخرج قيمًا إلى `&[u32]`
//! مرة واحدة. هذا يوافق ++C في كل مقارنة، لأن ++C يوسّع الإبرة إلى نوع النص
//! قبل البحث، والقيمة بعد التوسيع هي القيمة نفسها.
//
// المحرّف الطرفي: `ss[i + 1]` في `defaultFind` يبلغ عند `i == w` الموضع `s[n]`،
// وهو المحرّف الصفري الذي تنتهي به كل نصوص ألف. هنا يُقرأ صفرًا عند تجاوز
// الطول، فلا قراءة خارج المخزن، والسلوك كما هو.
//
// القيم والأسماء منقولة كما هي: عتبات `FASTSEARCH`، وعرض البصمة 64 (LONG_BIT
// 64 على المنصّات الثلاث)، و`gap`/`table`، و`hits > m / 4 && w - i > 2000`.

/// أثر الفروع على stderr، ليُقارن بأثر `tools/fastsearch-trace` حرفًا بحرف.
/// مطفأ إلا إن كان `ALIF_FASTSEARCH_TRACE` مضبوطًا، فالمسار الحيّ لا يدفع ثمنه.
fn tracing() -> bool {
    use std::sync::OnceLock;
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ALIF_FASTSEARCH_TRACE").is_some())
}

macro_rules! trace {
    ($($arg:tt)*) => {
        if tracing() {
            eprintln!("  [{}]", format_args!($($arg)*));
        }
    };
}

pub const FAST_COUNT: i32 = 0;
pub const FAST_SEARCH: i32 = 1;
pub const FAST_RSEARCH: i32 = 2;

const BLOOM_WIDTH: u32 = 64;
const TABLE_SIZE_BITS: u32 = 6;
const TABLE_SIZE: usize = 1 << TABLE_SIZE_BITS;
const TABLE_MASK: u32 = (TABLE_SIZE as u32) - 1;
const MAX_SHIFT: i64 = u8::MAX as i64;

/// عرض الوحدة في نص ألف: 1 أو 2 أو 4 بايت.
pub trait Kind: Copy {
    const W: usize;
    /// الوحدة عند `i`، أو صفر عند تجاوز الطول (المحرّف الطرفي).
    unsafe fn at(base: *const u8, len: i64, i: i64) -> u32;
}

macro_rules! kind {
    ($name:ident, $ty:ty, $w:expr) => {
        #[derive(Clone, Copy)]
        pub struct $name;
        impl Kind for $name {
            const W: usize = $w;
            #[inline]
            unsafe fn at(base: *const u8, len: i64, i: i64) -> u32 {
                if i < 0 || i >= len {
                    return 0;
                }
                *(base as *const $ty).offset(i as isize) as u32
            }
        }
    };
}

kind!(K1, u8, 1);
kind!(K2, u16, 2);
kind!(K4, u32, 4);

/// مؤشر إلى الوحدة `i`، لا إلى البايت `i`: ++C يزيد المؤشر بالوحدات.
#[inline]
pub fn elem<K: Kind>(base: *const u8, i: i64) -> *const u8 {
    unsafe { base.offset((i * K::W as i64) as isize) }
}

#[inline]
fn bloom_add(mask: &mut u64, ch: u32) {
    *mask |= 1u64 << (ch & (BLOOM_WIDTH - 1));
}

#[inline]
fn bloom(mask: u64, ch: u32) -> bool {
    mask & (1u64 << (ch & (BLOOM_WIDTH - 1))) != 0
}

/// `findChar`: أول موضع للمحرف.
fn find_char<K: Kind>(s: *const u8, n: i64, ch: u32) -> i64 {
    trace!("findChar");
    let mut i = 0;
    while i < n {
        if unsafe { K::at(s, n, i) } == ch {
            return i;
        }
        i += 1;
    }
    -1
}

/// `rFindChar`: آخر موضع للمحرف.
fn rfind_char<K: Kind>(s: *const u8, n: i64, ch: u32) -> i64 {
    let mut i = n;
    while i > 0 {
        i -= 1;
        if unsafe { K::at(s, n, i) } == ch {
            return i;
        }
    }
    -1
}

fn count_char<K: Kind>(s: *const u8, n: i64, ch: u32, maxcount: i64) -> i64 {
    let mut count = 0;
    let mut i = 0;
    while i < n {
        if unsafe { K::at(s, n, i) } == ch {
            count += 1;
            if count == maxcount {
                return maxcount;
            }
        }
        i += 1;
    }
    count
}

fn count_char_no_maxcount<K: Kind>(s: *const u8, n: i64, ch: u32) -> i64 {
    let mut count = 0;
    let mut i = 0;
    while i < n {
        if unsafe { K::at(s, n, i) } == ch {
            count += 1;
        }
        i += 1;
    }
    count
}

/// `lexSearch`: أكبر لاحقة معجميًا، ودور النصف الأيمن.
fn lex_search(needle: &[u32], invert: bool) -> (i64, i64) {
    let len = needle.len() as i64;
    let mut max_suffix: i64 = 0;
    let mut candidate: i64 = 1;
    let mut k: i64 = 0;
    let mut period: i64 = 1;

    while candidate + k < len {
        let a = needle[(candidate + k) as usize];
        let b = needle[(max_suffix + k) as usize];
        if if invert { b < a } else { a < b } {
            candidate += k + 1;
            k = 0;
            period = candidate - max_suffix;
        } else if a == b {
            if k + 1 != period {
                k += 1;
            } else {
                candidate += period;
                k = 0;
            }
        } else {
            max_suffix = candidate;
            candidate += 1;
            k = 0;
            period = 1;
        }
    }
    (max_suffix, period)
}

/// `factorize`: القطع الحرج.
fn factorize(needle: &[u32]) -> (i64, i64) {
    let (cut1, period1) = lex_search(needle, false);
    let (cut2, period2) = lex_search(needle, true);
    if cut1 > cut2 {
        (cut1, period1)
    } else {
        (cut2, period2)
    }
}

/// `STRINGLIB(preWork)`: ما يُحسب مرة واحدة قبل `twoWay`.
pub struct PreWork {
    cut: i64,
    period: i64,
    gap: i64,
    is_periodic: bool,
    table: [u8; TABLE_SIZE],
}

/// `STRINGLIB(preProcess)`.
fn pre_process(needle: &[u32]) -> PreWork {
    let len_needle = needle.len() as i64;
    let (cut, mut period) = factorize(needle);

    // isPeriodic: memcmp(needle, needle + period, cut * sizeof(char)) == 0
    let mut is_periodic = true;
    let mut i = 0;
    while i < cut {
        let a = needle[i as usize];
        let b = if i + period < len_needle { needle[(i + period) as usize] } else { 0 };
        if a != b {
            is_periodic = false;
            break;
        }
        i += 1;
    }
    if !is_periodic {
        period = cut.max(len_needle - cut) + 1;
    }

    let mut gap = len_needle;
    let last = needle[(len_needle - 1) as usize] & TABLE_MASK;
    let mut i = len_needle - 2;
    while i >= 0 {
        let x = needle[i as usize] & TABLE_MASK;
        if x == last {
            gap = len_needle - 1 - i;
            break;
        }
        i -= 1;
    }

    let not_found_shift = len_needle.min(MAX_SHIFT);
    let mut table = [not_found_shift as u8; TABLE_SIZE];
    let mut i = len_needle - not_found_shift;
    while i < len_needle {
        table[(needle[i as usize] & TABLE_MASK) as usize] = (len_needle - 1 - i) as u8;
        i += 1;
    }

    PreWork { cut, period, gap, is_periodic, table }
}

/// `STRINGLIB(twoWay)`: خوارزمية Crochemore–Perrin.
fn two_way<K: Kind>(haystack: *const u8, len_haystack: i64, needle: &[u32], p: &PreWork) -> i64 {
    trace!("twoWay");
    let len_needle = needle.len() as i64;
    let cut = p.cut;
    let mut period = p.period;
    let mut window_last = len_needle - 1;
    let table = &p.table;
    let gap = p.gap;
    let gap_jump_end = len_needle.min(cut + gap);
    let at = |i: i64| unsafe { K::at(haystack, len_haystack, i) };

    if p.is_periodic {
        let mut memory: i64 = 0;
        // `no_shift` هو `goto no_shift` في ++C: القفزة تصل إلى مقارنة النصف
        // الأيمن بلا حلقة هورشبول جديدة، وبالذاكرة كما هي.
        let mut no_shift = false;
        'periodic: while window_last < len_haystack {
            if !no_shift {
                loop {
                    let shift = table[(at(window_last) & TABLE_MASK) as usize] as i64;
                    window_last += shift;
                    if shift == 0 {
                        break;
                    }
                    if window_last >= len_haystack {
                        return -1;
                    }
                }
            }
            no_shift = false;
            let window = window_last - len_needle + 1;
            let mut i = cut.max(memory);
            while i < len_needle {
                if needle[i as usize] != at(window + i) {
                    if i < gap_jump_end {
                        window_last += gap;
                    } else {
                        window_last += i - cut + 1;
                    }
                    memory = 0;
                    continue 'periodic;
                }
                i += 1;
            }
            i = memory;
            while i < cut {
                if needle[i as usize] != at(window + i) {
                    window_last += period;
                    memory = len_needle - period;
                    if window_last >= len_haystack {
                        return -1;
                    }
                    let shift = table[(at(window_last) & TABLE_MASK) as usize] as i64;
                    if shift != 0 {
                        let mem_jump = cut.max(memory) - cut + 1;
                        memory = 0;
                        window_last += shift.max(mem_jump);
                        continue 'periodic;
                    }
                    no_shift = true;
                    continue 'periodic;
                }
                i += 1;
            }
            return window;
        }
    } else {
        period = gap.max(period);
        'window: while window_last < len_haystack {
            loop {
                let shift = table[(at(window_last) & TABLE_MASK) as usize] as i64;
                window_last += shift;
                if shift == 0 {
                    break;
                }
                if window_last >= len_haystack {
                    return -1;
                }
            }
            let window = window_last - len_needle + 1;
            let mut i = cut;
            while i < len_needle {
                if needle[i as usize] != at(window + i) {
                    if i < gap_jump_end {
                        window_last += gap;
                    } else {
                        window_last += i - cut + 1;
                    }
                    continue 'window;
                }
                i += 1;
            }
            let mut i = 0;
            while i < cut {
                if needle[i as usize] != at(window + i) {
                    window_last += period;
                    continue 'window;
                }
                i += 1;
            }
            return window;
        }
    }
    -1
}

/// `STRINGLIB(twoWayFind)`.
fn two_way_find<K: Kind>(haystack: *const u8, len_haystack: i64, needle: &[u32]) -> i64 {
    trace!("twoWayFind");
    let p = pre_process(needle);
    two_way::<K>(haystack, len_haystack, needle, &p)
}

/// `STRINGLIB(twoWayCount)`: مطابقات غير متداخلة.
fn two_way_count<K: Kind>(haystack: *const u8, len_haystack: i64, needle: &[u32], maxcount: i64) -> i64 {
    trace!("twoWayCount");
    let p = pre_process(needle);
    let len_needle = needle.len() as i64;
    let mut index: i64 = 0;
    let mut count: i64 = 0;
    loop {
        let result = two_way::<K>(
            elem::<K>(haystack, index),
            len_haystack - index,
            needle,
            &p,
        );
        if result == -1 {
            return count;
        }
        count += 1;
        if count == maxcount {
            return maxcount;
        }
        index += result + len_needle;
    }
}

/// `STRINGLIB(defaultFind)`: البصمة، و`gap`، وقفزة `m` أو `gap`.
fn default_find<K: Kind>(s: *const u8, n: i64, needle: &[u32], maxcount: i64, mode: i32) -> i64 {
    trace!("defaultFind");
    let m = needle.len() as i64;
    let w = n - m;
    let mlast = m - 1;
    let mut count: i64 = 0;
    let mut gap = mlast;
    let last = needle[mlast as usize];

    let mut mask: u64 = 0;
    let mut i = 0;
    while i < mlast {
        bloom_add(&mut mask, needle[i as usize]);
        if needle[i as usize] == last {
            gap = mlast - i - 1;
        }
        i += 1;
    }
    bloom_add(&mut mask, last);

    let at = |i: i64| unsafe { K::at(s, n, i) };
    let mut i: i64 = 0;
    while i <= w {
        if at(mlast + i) == last {
            let mut j = 0;
            while j < mlast {
                if at(i + j) != needle[j as usize] {
                    break;
                }
                j += 1;
            }
            if j == mlast {
                if mode != FAST_COUNT {
                    return i;
                }
                count += 1;
                if count == maxcount {
                    return maxcount;
                }
                i += mlast;
                i += 1;
                continue;
            }
            if !bloom(mask, at(mlast + i + 1)) {
                i += m;
            } else {
                i += gap;
            }
        } else if !bloom(mask, at(mlast + i + 1)) {
            i += m;
        }
        i += 1;
    }
    if mode == FAST_COUNT { count } else { -1 }
}

/// `STRINGLIB(adaptiveFind)`: كما فوق، مع تسليم ما تبقّى إلى two-way.
fn adaptive_find<K: Kind>(s: *const u8, n: i64, needle: &[u32], maxcount: i64, mode: i32) -> i64 {
    trace!("adaptiveFind");
    let m = needle.len() as i64;
    let w = n - m;
    let mlast = m - 1;
    let mut count: i64 = 0;
    let mut gap = mlast;
    let mut hits: i64 = 0;
    let last = needle[mlast as usize];

    let mut mask: u64 = 0;
    let mut i = 0;
    while i < mlast {
        bloom_add(&mut mask, needle[i as usize]);
        if needle[i as usize] == last {
            gap = mlast - i - 1;
        }
        i += 1;
    }
    bloom_add(&mut mask, last);

    let at = |i: i64| unsafe { K::at(s, n, i) };
    let mut i: i64 = 0;
    while i <= w {
        if at(mlast + i) == last {
            let mut j = 0;
            while j < mlast {
                if at(i + j) != needle[j as usize] {
                    break;
                }
                j += 1;
            }
            if j == mlast {
                if mode != FAST_COUNT {
                    return i;
                }
                count += 1;
                if count == maxcount {
                    return maxcount;
                }
                i += mlast;
                i += 1;
                continue;
            }
            hits += j + 1;
            if hits > m / 4 && w - i > 2000 {
                trace!("HANDOFF i={} hits={} w-i={} count={}", i, hits, w - i, count);
                if mode == FAST_SEARCH {
                    let res = two_way_find::<K>(elem::<K>(s, i), n - i, needle);
                    return if res == -1 { -1 } else { res + i };
                } else {
                    let res = two_way_count::<K>(elem::<K>(s, i), n - i, needle, maxcount - count);
                    return res + count;
                }
            }
            if !bloom(mask, at(mlast + i + 1)) {
                i += m;
            } else {
                i += gap;
            }
        } else if !bloom(mask, at(mlast + i + 1)) {
            i += m;
        }
        i += 1;
    }
    if mode == FAST_COUNT { count } else { -1 }
}

/// `STRINGLIB(defaultRfind)`: من اليمين، مع `skip`.
fn default_rfind<K: Kind>(s: *const u8, n: i64, needle: &[u32]) -> i64 {
    let m = needle.len() as i64;
    let mlast = m - 1;
    let mut skip = m - 1;
    let w = n - m;
    let at = |i: i64| unsafe { K::at(s, n, i) };

    let mut mask: u64 = 0;
    bloom_add(&mut mask, needle[0]);
    let mut i = mlast;
    while i > 0 {
        bloom_add(&mut mask, needle[i as usize]);
        if needle[i as usize] == needle[0] {
            skip = i - 1;
        }
        i -= 1;
    }

    let mut i = w;
    while i >= 0 {
        if at(i) == needle[0] {
            let mut j = mlast;
            while j > 0 {
                if at(i + j) != needle[j as usize] {
                    break;
                }
                j -= 1;
            }
            if j == 0 {
                return i;
            }
            if i > 0 && !bloom(mask, at(i - 1)) {
                i -= m;
            } else {
                i -= skip;
            }
        } else if i > 0 && !bloom(mask, at(i - 1)) {
            i -= m;
        }
        i -= 1;
    }
    -1
}

/// `FASTSEARCH`: الاختيار نفسه، بنفس ترتيبه وعتباته.
pub fn fast_search<K: Kind>(s: *const u8, n: i64, needle: &[u32], maxcount: i64, mode: i32) -> i64 {
    let m = needle.len() as i64;
    if n < m || (mode == FAST_COUNT && maxcount == 0) {
        return -1;
    }

    if m <= 1 {
        if m <= 0 {
            return -1;
        }
        let ch = needle[0];
        if mode == FAST_SEARCH {
            return find_char::<K>(s, n, ch);
        } else if mode == FAST_RSEARCH {
            return rfind_char::<K>(s, n, ch);
        } else {
            if maxcount == i64::MAX {
                return count_char_no_maxcount::<K>(s, n, ch);
            }
            return count_char::<K>(s, n, ch, maxcount);
        }
    }

    if mode != FAST_RSEARCH {
        if n < 2500 || (m < 100 && n < 30000) || m < 6 {
            trace!("DISPATCH default n={} m={}", n, m);
            return default_find::<K>(s, n, needle, maxcount, mode);
        } else if (m >> 2) * 3 < (n >> 2) {
            if mode == FAST_SEARCH {
                trace!("DISPATCH twoway n={} m={}", n, m);
                return two_way_find::<K>(s, n, needle);
            } else {
                trace!("DISPATCH twowaycount n={} m={}", n, m);
                return two_way_count::<K>(s, n, needle, maxcount);
            }
        } else {
            trace!("DISPATCH adaptive n={} m={}", n, m);
            return adaptive_find::<K>(s, n, needle, maxcount, mode);
        }
    } else {
        trace!("DISPATCH rsearch n={} m={}", n, m);
        default_rfind::<K>(s, n, needle)
    }
}

/// `find_char` على المدى `[start, end)`، والنتيجة بإزاحة `start` كما في `any_findSlice`.
pub fn find_char_slice<K: Kind>(s: *const u8, start: i64, end: i64, ch: u32) -> i64 {
    let r = find_char::<K>(elem::<K>(s, start), end - start, ch);
    if r == -1 { -1 } else { start + r }
}

/// `STRINGLIB(find)`: الإبرة الفارغة ترد الإزاحة، والنص يُقرأ من `offset`.
pub fn find<K: Kind>(s: *const u8, str_len: i64, needle: &[u32], offset: i64) -> i64 {
    if needle.is_empty() {
        return offset;
    }
    let pos = fast_search::<K>(s, str_len, needle, -1, FAST_SEARCH);
    if pos >= 0 { pos + offset } else { pos }
}

/// `STRINGLIB(findSlice)`.
pub fn find_slice<K: Kind>(s: *const u8, needle: &[u32], start: i64, end: i64) -> i64 {
    find::<K>(elem::<K>(s, start), end - start, needle, start)
}

/// `STRINGLIB(count)`: الإبرة الفارغة ترد `str_len + 1`.
pub fn count<K: Kind>(s: *const u8, str_len: i64, needle: &[u32], maxcount: i64) -> i64 {
    if str_len < 0 {
        return 0;
    }
    if needle.is_empty() {
        return if str_len < maxcount { str_len + 1 } else { maxcount };
    }
    let c = fast_search::<K>(s, str_len, needle, maxcount, FAST_COUNT);
    if c < 0 { 0 } else { c }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hay_u16(v: &[u16]) -> Vec<u16> {
        v.to_vec()
    }

    fn needle_u32(v: &[u16]) -> Vec<u32> {
        v.iter().map(|&c| c as u32).collect()
    }

    /// نفس نداء `uStr.اوجد` على نص من وحدات 16 بت.
    fn find16(hay: &[u16], needle: &[u16], start: i64, end: i64) -> i64 {
        let n = needle_u32(needle);
        let len = hay.len() as i64;
        let (mut start, mut end) = (start, end);
        if end > len {
            end = len;
        } else if end < 0 {
            end += len;
            if end < 0 {
                end = 0;
            }
        }
        if start < 0 {
            start += len;
            if start < 0 {
                start = 0;
            }
        }
        if end - start < needle.len() as i64 {
            return -1;
        }
        if needle.len() == 1 {
            // كما في ++C: البحث داخل [start, end) ثم إضافة start.
            let r = find_char::<K2>(elem::<K2>(hay.as_ptr() as *const u8, start),
                                    end - start, needle[0] as u32);
            return if r == -1 { -1 } else { start + r };
        }
        find_slice::<K2>(hay.as_ptr() as *const u8, &n, start, end)
    }

    fn count16(hay: &[u16], needle: &[u16]) -> i64 {
        let n = needle_u32(needle);
        let len = hay.len() as i64;
        if len < needle.len() as i64 {
            return 0;
        }
        count::<K2>(hay.as_ptr() as *const u8, len, &n, i64::MAX)
    }

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn conf174() {
        let s = u("أبج أبج أبج");
        assert_eq!(find16(&s, &u("بج"), 0, 11), 1);
        assert_eq!(find16(&s, &u("س"), 0, 11), -1);
        assert_eq!(find16(&s, &u("أبج أبج أبج س"), 0, 11), -1);
        assert_eq!(find16(&s, &u("ج"), 3, 11), 6);
        assert_eq!(find16(&s, &u("أ"), -3, 11), 8);
        assert_eq!(count16(&s, &u("أ")), 3);
        assert_eq!(count16(&s, &u("أبج")), 3);
        assert_eq!(count16(&s, &u("س")), 0);
        assert_eq!(find16(&[], &u("أ"), 0, 0), -1);
        assert_eq!(count16(&[], &u("أ")), 0);
        let m1: Vec<u16> = "أ".repeat(500).encode_utf16().collect();
        assert_eq!(find16(&m1, &u("أب"), 0, 500), -1);
        assert_eq!(count16(&m1, &u("أب")), 0);
        let m2: Vec<u16> = ("أ".repeat(3000) + "أأأب").encode_utf16().collect();
        assert_eq!(find16(&m2, &u("أأأب"), 0, 3004), 3000);
        assert_eq!(count16(&m2, &u("أأأب")), 1);
        assert_eq!(find16(&m2, &u("أب"), 0, 3004), 3002);
        let ab: Vec<u16> = u("abababab");
        assert_eq!(find16(&ab, &u("abab"), 0, 8), 0);
        assert_eq!(count16(&ab, &u("abab")), 2);
    }

    #[test]
    fn conf175() {
        let a2000: Vec<u16> = "أ".repeat(2000).encode_utf16().collect();
        let b2000: Vec<u16> = "ب".repeat(2000).encode_utf16().collect();
        let b120: Vec<u16> = "ب".repeat(120).encode_utf16().collect();
        let b100: Vec<u16> = "ب".repeat(100).encode_utf16().collect();
        let a100: Vec<u16> = "أ".repeat(100).encode_utf16().collect();

        let mut ab = a2000.clone();
        ab.extend(&b2000);
        assert_eq!(find16(&ab, &b120, 0, 4000), 2000);
        assert_eq!(find16(&a2000, &b120, 0, 2000), -1);
        let mut bb = b2000.clone();
        bb.extend(&b2000);
        assert_eq!(count16(&bb, &b120), 33);

        let a2400: Vec<u16> = "أ".repeat(2400).encode_utf16().collect();
        let a2399: Vec<u16> = "أ".repeat(2399).encode_utf16().collect();
        let mut h1 = a2400.clone();
        h1.extend(&b100);
        assert_eq!(find16(&h1, &b100, 0, 2500), 2400);
        let mut h2 = a2399.clone();
        h2.extend(&b100);
        assert_eq!(find16(&h2, &b100, 0, 2499), 2399);

        let a1299: Vec<u16> = "أ".repeat(1299).encode_utf16().collect();
        let mut n1400 = a100.clone();
        n1400.extend(&u("ب"));
        n1400.extend(&a1299);
        let a2600: Vec<u16> = "أ".repeat(2600).encode_utf16().collect();
        let mut h3 = a2600.clone();
        h3.extend(&n1400);
        assert_eq!(find16(&h3, &n1400, 0, 4000), 2600);
        let mut a4000 = a2000.clone();
        a4000.extend(&a2000);
        assert_eq!(find16(&a4000, &n1400, 0, 4000), -1);

        let a2899: Vec<u16> = "أ".repeat(2899).encode_utf16().collect();
        let mut n3000 = a100.clone();
        n3000.extend(&u("ب"));
        n3000.extend(&a2899);
        let a3000: Vec<u16> = "أ".repeat(3000).encode_utf16().collect();
        let mut h4 = n3000.clone();
        h4.extend(&a3000);
        h4.extend(&n3000);
        assert_eq!(count16(&h4, &n3000), 2);
    }

    #[test]
    fn ascii_kind() {
        let s: Vec<u8> = b"abababab".to_vec();
        let n: Vec<u32> = "abab".bytes().map(|c| c as u32).collect();
        assert_eq!(find_slice::<K1>(s.as_ptr(), &n, 0, 8), 0);
        assert_eq!(count::<K1>(s.as_ptr(), 8, &n, i64::MAX), 2);
        let _ = hay_u16(&[1, 2, 3]);
    }
}
