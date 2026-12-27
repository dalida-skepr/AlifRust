//! وحدة عشوائي: نقل _RandomModule.cpp إلى رست.
//!
//! حالة المولّد (624 كلمة وموقع القراءة) تُقرأ وتُكتب عبر مؤشرين تأتي بهما
//! جسور من random_def.cpp، فلا نكرّر تخطيط الكائن في رست.
//! القفل حول كل نداء يبقى في الجسر أيضًا، لأن ALIF_BEGIN_CRITICAL_SECTION
//! يحتاج مخزنًا على المكدس من نوع AlifCriticalSection.

use crate::rt::*;
use std::ffi::CStr;
use std::ptr::null_mut;

const N: usize = 624;
const M: usize = 397;
const MATRIX_A: u32 = 0x9908b0df;
const UPPER_MASK: u32 = 0x80000000;
const LOWER_MASK: u32 = 0x7fffffff;

const MSG_BITS: &CStr = c"عدد البتات يجب أن يكون اكبر من صفر";
const MSG_ARGS: &CStr = c"عشوائية() يتطلب 0 او 1 وسيطات";

unsafe fn state_slice<'a>(self_: P) -> &'a mut [u32] {
    std::slice::from_raw_parts_mut(alifRustC_randomState(self_), N)
}

unsafe fn index_ptr(self_: P) -> *mut i32 {
    alifRustC_randomIndex(self_)
}

unsafe fn genrand_uint32(self_: P) -> u32 {
    let mt = state_slice(self_);
    let index = index_ptr(self_);
    let mut y: u32;
    if *index >= N as i32 {
        for kk in 0..N - M {
            y = (mt[kk] & UPPER_MASK) | (mt[kk + 1] & LOWER_MASK);
            mt[kk] = mt[kk + M] ^ (y >> 1) ^ (MATRIX_A & 0u32.wrapping_sub(y & 1));
        }
        for kk in N - M..N - 1 {
            y = (mt[kk] & UPPER_MASK) | (mt[kk + 1] & LOWER_MASK);
            mt[kk] = mt[kk - (N - M)] ^ (y >> 1) ^ (MATRIX_A & 0u32.wrapping_sub(y & 1));
        }
        y = (mt[N - 1] & UPPER_MASK) | (mt[0] & LOWER_MASK);
        mt[N - 1] = mt[M - 1] ^ (y >> 1) ^ (MATRIX_A & 0u32.wrapping_sub(y & 1));
        *index = 0;
    }

    y = mt[*index as usize];
    *index += 1;
    y ^= y >> 11;
    y ^= (y << 7) & 0x9d2c5680;
    y ^= (y << 15) & 0xefc60000;
    y ^= y >> 18;
    y
}

unsafe fn init_genrand(self_: P, s: u32) {
    let mt = state_slice(self_);
    mt[0] = s;
    for mti in 1..N {
        mt[mti] = 1812433253u32
            .wrapping_mul(mt[mti - 1] ^ (mt[mti - 1] >> 30))
            .wrapping_add(mti as u32);
    }
    *index_ptr(self_) = N as i32;
}

unsafe fn init_by_array(self_: P, key: &[u32]) {
    init_genrand(self_, 19650218);
    let key_length = key.len();
    let mt = state_slice(self_);
    let mut i: usize = 1;
    let mut j: usize = 0;
    let mut k = if N > key_length { N } else { key_length };
    while k > 0 {
        mt[i] = (mt[i] ^ ((mt[i - 1] ^ (mt[i - 1] >> 30)).wrapping_mul(1664525)))
            .wrapping_add(key[j])
            .wrapping_add(j as u32);
        i += 1;
        j += 1;
        if i >= N {
            mt[0] = mt[N - 1];
            i = 1;
        }
        if j >= key_length {
            j = 0;
        }
        k -= 1;
    }
    k = N - 1;
    while k > 0 {
        mt[i] = (mt[i] ^ ((mt[i - 1] ^ (mt[i - 1] >> 30)).wrapping_mul(1566083941)))
            .wrapping_sub(i as u32);
        i += 1;
        if i >= N {
            mt[0] = mt[N - 1];
            i = 1;
        }
        k -= 1;
    }
    mt[0] = 0x80000000;
}

unsafe fn seed_urandom(self_: P) -> i32 {
    let mut key = [0u32; N];
    if alifRustC_uRandomNonBlock(key.as_mut_ptr() as *mut u8, (N * 4) as i64) < 0 {
        return -1;
    }
    init_by_array(self_, &key);
    0
}

unsafe fn seed_time_pid(self_: P) -> i32 {
    let mut now: i64 = 0;
    if alifRustC_timeNow(&mut now) < 0 {
        return -1;
    }
    let mut key = [0u32; 5];
    key[0] = (now as u64 & 0xffffffff) as u32;
    key[1] = ((now as u64) >> 32) as u32;
    key[2] = alifRustC_getpid() as u32;
    if alifRustC_monotonic(&mut now) < 0 {
        return -1;
    }
    key[3] = (now as u64 & 0xffffffff) as u32;
    key[4] = ((now as u64) >> 32) as u32;
    init_by_array(self_, &key);
    0
}

unsafe fn seed_from(self_: P, arg: P) -> i32 {
    if arg.is_null() || arg == alifRustC_none() {
        if seed_urandom(self_) < 0 {
            alifRustC_errClear();
            if seed_time_pid(self_) < 0 {
                return -1;
            }
        }
        return 0;
    }

    let n: P;
    if alifRustC_longCheckExact(arg) != 0 {
        n = alifRustC_numberAbsolute(arg);
    } else if alifRustC_longCheck(arg) != 0 {
        n = alifRustC_callOneArg(alifRustC_randomLongAbs(), arg);
    } else {
        let hash = alifRustC_objectHash(arg);
        if hash == -1 {
            return -1;
        }
        n = alifRustC_longFromSizeT(hash as i64);
    }
    if n.is_null() {
        return -1;
    }

    let bits = alifRustC_longNumBits(n);
    let keyused: usize = if bits == 0 {
        1
    } else {
        (((bits - 1) / 32) + 1) as usize
    };

    let mut key = vec![0u32; keyused];
    let res = alifRustC_longAsByteArrayLittle(
        n,
        key.as_mut_ptr() as *mut u8,
        (keyused * 4) as u64,
    );
    if res == -1 {
        alifRustC_decref(n);
        return -1;
    }

    init_by_array(self_, &key);
    alifRustC_decref(n);
    0
}

/* ---- دوال تُنادى من الجسور (تحت القفل) ---- */

pub unsafe extern "C" fn alifRustRandom_randomImpl(self_: P) -> P {
    let a = genrand_uint32(self_) >> 5;
    let b = genrand_uint32(self_) >> 6;
    alifRustC_floatFromDouble((a as f64 * 67108864.0 + b as f64) * (1.0 / 9007199254740992.0))
}

pub unsafe extern "C" fn alifRustRandom_seedImpl(self_: P, n: P) -> P {
    if seed_from(self_, n) < 0 {
        return null_mut();
    }
    alifRustC_none()
}

pub unsafe extern "C" fn alifRustRandom_getRandBitsImpl(self_: P, k: i32) -> P {
    if k < 0 {
        alifRustC_errSetString(alifRustC_excValueError(), MSG_BITS.as_ptr());
        return null_mut();
    }
    if k == 0 {
        return alifRustC_longFromLong(0);
    }
    if k <= 32 {
        return alifRustC_longFromUnsignedLong((genrand_uint32(self_) >> (32 - k)) as u64);
    }

    let words = (((k - 1) / 32) + 1) as usize;
    let mut word_array = vec![0u32; words];
    let mut remaining = k;
    for item in word_array.iter_mut().take(words) {
        let mut r = genrand_uint32(self_);
        if remaining < 32 {
            r >>= 32 - remaining;
        }
        *item = r;
        remaining -= 32;
    }
    alifRustC_longFromByteArray(
        word_array.as_ptr() as *const u8,
        (words * 4) as u64,
        1, /* little endian */
        0, /* unsigned */
    )
}

/* ---- الدوال الظاهرة في جدول الوحدة ---- */

#[no_mangle]
pub unsafe extern "C" fn alifRustRandom_random(self_: P, _ignored: P) -> P {
    alifRustC_randomWithLock(self_, alifRustRandom_randomImpl)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustRandom_seed(self_: P, args: *const P, nargs: i64) -> P {
    if alifRustC_argCheckPositional(c"بذرة".as_ptr(), nargs, 0, 1) == 0 {
        return null_mut();
    }
    let n = if nargs < 1 {
        alifRustC_none()
    } else {
        *args
    };
    alifRustC_randomSeedWithLock(self_, n, alifRustRandom_seedImpl)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustRandom_getRandBits(self_: P, arg: P) -> P {
    let k = alifRustC_longAsInt(arg);
    if k == -1 && !alifRustC_errOccurred().is_null() {
        return null_mut();
    }
    alifRustC_randomBitsWithLock(self_, k, alifRustRandom_getRandBitsImpl)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustRandom_init(self_: P, args: P, kwds: P) -> i32 {
    if alifRustC_randomTypeCheck(self_) != 0
        && alifRustC_noKeywords(c"عشوائية".as_ptr(), kwds) == 0
    {
        return -1;
    }
    let n_args = alifRustC_tupleSize(args);
    if n_args > 1 {
        alifRustC_errSetString(alifRustC_excTypeError(), MSG_ARGS.as_ptr());
        return -1;
    }
    let arg = if n_args == 1 {
        alifRustC_tupleItem(args, 0)
    } else {
        null_mut()
    };
    seed_from(self_, arg)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustRandom_exec(module: P) -> i32 {
    let state = alifRustC_moduleState(module) as *mut P;
    if state.is_null() {
        return -1;
    }
    let type_object = alifRustC_randomTypeFromSpec(module);
    if type_object.is_null() {
        return -1;
    }
    *state = type_object;
    if alifRustC_moduleAddType(module, type_object) < 0 {
        return -1;
    }
    let abs_name = alifRustC_randomLongAbs();
    if abs_name.is_null() {
        return -1;
    }
    *state.add(1) = abs_name;
    0
}
