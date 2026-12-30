//! The object model, one type family at a time.
//!
//! Slice is the first: three functions, 201 lines of C++, and the ownership
//! asymmetry in `alifSlice_new` is the whole reason this file exists as more than
//! a translation. Read `benchmarks/eval/slice-ownership-audit.md` before changing
//! anything here - the comments marked "not redundant" are load-bearing.

use core::ffi::c_void;

type AlifIntT = i32;
type AlifSizeT = i64;

extern "C" {
    fn alifRustC_objects_none() -> *mut c_void;
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_buildSlice(
        start: *mut c_void,
        stop: *mut c_void,
        step: *mut c_void,
    ) -> *mut c_void;
    fn alifRustC_objects_sliceField(r: *mut c_void, which: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_sliceIndex(o: *mut c_void, out: *mut AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_setStepZeroError();
}

/// The C++ `ALIF_SIZET_MAX` / `ALIF_SIZET_MIN`: the widest `AlifSizeT`.
const SIZET_MAX: AlifSizeT = AlifSizeT::MAX;
const SIZET_MIN: AlifSizeT = AlifSizeT::MIN;

/// Build a slice from three borrowed-or-null arguments.
///
/// A null argument means `None`, and the substitution happens **before** the
/// reference is taken, so what gets a new reference is `None` and not null. Taking
/// the reference first and substituting afterwards would incref null.
///
/// The asymmetry between the fields is deliberate and is not a cleanup target:
/// `start` and `stop` are handed to the builder as new references and stolen by it
/// (it decrefs both if allocation fails), while `step` is passed borrowed and the
/// builder takes its own reference. Making the three uniform leaks one reference
/// per slice if you incref `step` here, and frees `start`/`stop` twice if you stop
/// incref'ing them.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_sliceNew(
    start: *mut c_void,
    stop: *mut c_void,
    step: *mut c_void,
) -> *mut c_void {
    let none = alifRustC_objects_none();
    let start = if start.is_null() { none } else { start };
    let stop = if stop.is_null() { none } else { stop };
    let step = if step.is_null() { none } else { step };
    alifRustC_objects_buildSlice(
        alifRustC_objects_newref(start),
        alifRustC_objects_newref(stop),
        step,
    )
}

/// Unpack a slice into three indices.
///
/// Returns 0 on success and -1 with an exception set on failure. This function
/// changes no reference count on any path, including the error paths.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_sliceUnpack(
    r: *mut c_void,
    start: *mut AlifSizeT,
    stop: *mut AlifSizeT,
    step: *mut AlifSizeT,
) -> AlifIntT {
    let none = alifRustC_objects_none();

    let rStep = alifRustC_objects_sliceField(r, 2);
    if rStep == none {
        *step = 1;
    } else {
        if alifRustC_objects_sliceIndex(rStep, step) == 0 {
            return -1;
        }
        if *step == 0 {
            alifRustC_objects_setStepZeroError();
            return -1;
        }
        // Not redundant: *step may be -SIZET_MAX-1 here, and a later `-step` in a
        // reversal would overflow. Clamping changes no semantics.
        if *step < -SIZET_MAX {
            *step = -SIZET_MAX;
        }
    }

    let rStart = alifRustC_objects_sliceField(r, 0);
    if rStart == none {
        // Not redundant: the default start depends on the sign of the step, so a
        // slice with no start runs backwards from the end.
        *start = if *step < 0 { SIZET_MAX } else { 0 };
    } else {
        if alifRustC_objects_sliceIndex(rStart, start) == 0 {
            return -1;
        }
    }

    let rStop = alifRustC_objects_sliceField(r, 1);
    if rStop == none {
        *stop = if *step < 0 { SIZET_MIN } else { SIZET_MAX };
    } else {
        if alifRustC_objects_sliceIndex(rStop, stop) == 0 {
            return -1;
        }
    }

    0
}

/// Clamp the indices to `0..length` and return the number of elements the slice
/// selects. Pure arithmetic: no references, no allocation, no error path.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_sliceAdjustIndices(
    length: AlifSizeT,
    start: *mut AlifSizeT,
    stop: *mut AlifSizeT,
    step: AlifSizeT,
) -> AlifSizeT {
    if *start < 0 {
        *start += length;
        if *start < 0 {
            *start = if step < 0 { -1 } else { 0 };
        }
    } else if *start >= length {
        *start = if step < 0 { length - 1 } else { length };
    }

    if *stop < 0 {
        *stop += length;
        if *stop < 0 {
            *stop = if step < 0 { -1 } else { 0 };
        }
    } else if *stop >= length {
        *stop = if step < 0 { length - 1 } else { length };
    }

    if step < 0 {
        if *stop < *start {
            return (*start - *stop - 1) / (-step) + 1;
        }
    } else if *start < *stop {
        return (*stop - *start - 1) / step + 1;
    }
    0
}

/// قناع الفتحات: `(1 << log2Size) - 1`، من المرآة لا من جسر.
#[inline]
unsafe fn dk_mask(dk: *const DictKeysObject) -> u64 {
    ((1u64) << (*dk).log2_size) - 1
}

/// `dictKeys_getIndex` بعرض المؤشر حسب `log2Size`: 8/16/32/64 بتًا. الجداول
/// تبدأ عند `indices` وتمتد بعد البنية في نفس التخصيص، فالقاعدة مؤشّر `indices`.
#[inline]
unsafe fn dk_index(dk: *const DictKeysObject, i: u64) -> AlifSizeT {
    let log2 = (*dk).log2_size;
    let base = (*dk).indices.as_ptr();
    if log2 < 8 {
        *(base.add(i as usize) as *const i8) as AlifSizeT
    } else if log2 < 16 {
        *(base.add((i as usize) * 2) as *const i16) as AlifSizeT
    } else if log2 >= 32 {
        *(base.add((i as usize) * 8) as *const i64) as AlifSizeT
    } else {
        *(base.add((i as usize) * 4) as *const i32) as AlifSizeT
    }
}

const DKIX_DUMMY: AlifSizeT = -2;
const DKIX_EMPTY: AlifSizeT = -1;

#[inline]
fn isUnusableSlot(ix: AlifSizeT) -> bool {
    ix >= 0 || ix == DKIX_DUMMY
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_findEmptySlot(dk: *mut c_void, hash: u64) -> u64 {
    let keys = dk as *const DictKeysObject;
    let mask = dk_mask(keys);
    let mut i = hash & mask;
    let mut ix = dk_index(keys, i);
    let mut perturb = hash;
    while isUnusableSlot(ix) {
        perturb >>= 5;
        i = (i.wrapping_mul(5).wrapping_add(perturb).wrapping_add(1)) & mask;
        ix = dk_index(keys, i);
    }
    i
}

// ---- مرآة `DictKeysObject` (تخطيط ++C، لا ملكية) ----
//
// الحقول حتى `mutex` ثابتة الإزاحة على كل منصّة (8/1/1/1/1). أما `version`
// وما بعده فإزاحتها تعتمد على حجم `AlifMutex` - اليوم بايت واحد، فـ`version`
// عند 12. هذه الحقول **PLATFORM-DIVERGENT**: لا يُفترض رقمها، بل تُقاس عند
// أول إنشاء مفاتيح وتُقارن بإزاحات ++C؛ أي فرق يُجهض العملية بدل أن يُقرأ
// حقل في مكانه الخطأ.
/// مدخل جدول المفاتيح: `AlifDictKeyEntry` في ++C، و`hash` أولًا.
#[repr(C)]
pub struct DictKeyEntry {
    pub hash: u64,
    pub key: *mut c_void,
    pub value: *mut c_void,
}

/// مدخل جدول نصي: `AlifDictUStrEntry` في ++C - مفتاح وقيمة بلا هاش مخزَّن،
/// والهاش يُقرأ من الكائن نفسه.
#[repr(C)]
pub struct DictUStrEntry {
    pub key: *mut c_void,
    pub value: *mut c_void,
}

#[repr(C)]
pub struct DictKeysObject {
    pub ref_cnt: isize,          // 0   ثابت
    pub log2_size: u8,           // 8   ثابت
    pub log2_index_bytes: u8,    // 9   ثابت
    pub kind: u8,                // 10  ثابت
    pub mutex: u8,               // 11  PLATFORM-DIVERGENT (حجم AlifMutex)
    pub version: u32,            // 12  PLATFORM-DIVERGENT
    pub usable: isize,           // 16  PLATFORM-DIVERGENT
    pub nentries: isize,         // 24  PLATFORM-DIVERGENT
    pub indices: [i8; 8],        // 32  PLATFORM-DIVERGENT
}

extern "C" {
    fn alifRustC_objects_dkOffsets(out: *mut i64) -> i64;
}

/// يقارن إزاحات رست بإزاحات ++C لكل حقل ولكل الحجم. يُنادى مرة واحدة عند أول
/// إنشاء مفاتيح. يجهض عند أي فرق: قراءة حقل في إزاحة خاطئة أسوأ من التوقف.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_checkDictLayout() {
    let mut cpp = [0i64; 17];
    alifRustC_objects_dkOffsets(cpp.as_mut_ptr());
    let rust: [i64; 17] = [
        core::mem::offset_of!(DictKeysObject, ref_cnt) as i64,
        core::mem::offset_of!(DictKeysObject, log2_size) as i64,
        core::mem::offset_of!(DictKeysObject, log2_index_bytes) as i64,
        core::mem::offset_of!(DictKeysObject, kind) as i64,
        core::mem::offset_of!(DictKeysObject, mutex) as i64,
        core::mem::offset_of!(DictKeysObject, version) as i64,
        core::mem::offset_of!(DictKeysObject, usable) as i64,
        core::mem::offset_of!(DictKeysObject, nentries) as i64,
        core::mem::offset_of!(DictKeysObject, indices) as i64,
        core::mem::size_of::<DictKeysObject>() as i64,
        core::mem::offset_of!(DictKeyEntry, hash) as i64,
        core::mem::offset_of!(DictKeyEntry, key) as i64,
        core::mem::offset_of!(DictKeyEntry, value) as i64,
        core::mem::size_of::<DictKeyEntry>() as i64,
        core::mem::offset_of!(DictUStrEntry, key) as i64,
        core::mem::offset_of!(DictUStrEntry, value) as i64,
        core::mem::size_of::<DictUStrEntry>() as i64,
    ];
    const NAMES: [&str; 17] = [
        "refCnt", "log2Size", "log2IndexBytes", "kind", "mutex",
        "version", "usable", "nentries", "indices", "sizeof",
        "entry.hash", "entry.key", "entry.value", "entry.sizeof",
        "ustr.key", "ustr.value", "ustr.sizeof",
    ];
    let mut i = 0;
    while i < 17 {
        if cpp[i] != rust[i] {
            eprintln!(
                "[DICT-LAYOUT] {} cpp={} rust={}",
                NAMES[i], cpp[i], rust[i]
            );
            std::process::abort();
        }
        i += 1;
    }
}

/// `dictKeys_setIndex`: كتابة فتحة بعرض المؤشر حسب `log2Size`، بمخزن ذرّي
/// مرتخٍ كما في ++C (`STORE_INDEX`). المحاذاة مضمونة: `indices` عند إزاحة
/// 8 بايتات، ومضاعفات 1/2/4/8 تُبقيها محاذاة للنوع.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_dkSetIndex(dk: *mut c_void, i: u64, ix: AlifSizeT) {
    use core::sync::atomic::{AtomicI16, AtomicI32, AtomicI64, AtomicI8, Ordering};
    let keys = dk as *mut DictKeysObject;
    let log2 = (*keys).log2_size;
    let base = (*keys).indices.as_mut_ptr();
    if log2 < 8 {
        (*(base.add(i as usize) as *mut AtomicI8)).store(ix as i8, Ordering::Relaxed);
    } else if log2 < 16 {
        (*(base.add((i as usize) * 2) as *mut AtomicI16)).store(ix as i16, Ordering::Relaxed);
    } else if log2 >= 32 {
        (*(base.add((i as usize) * 8) as *mut AtomicI64)).store(ix as i64, Ordering::Relaxed);
    } else {
        (*(base.add((i as usize) * 4) as *mut AtomicI32)).store(ix as i32, Ordering::Relaxed);
    }
}

/// `dictKeys_getIndex`: قراءة فتحة من المرآة، بنفس عرض `log2Size` الذي يقرأه
/// `findEmptySlot` - دالة واحدة تحكم العرضين فلا ينحرف أحدهما عن الآخر.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_dkGetIndex(dk: *mut c_void, i: u64) -> AlifSizeT {
    dk_index(dk as *const DictKeysObject, i)
}

/// `build_indicesGeneric`: بناء جدول الفتحات من مدخلات مرتّبة. يستعمل
/// `dk_index`/`dk_setIndex` نفسيهما، فقاعدة العرض واحدة في المواضع الثلاثة.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_buildIndicesGeneric(
    dk: *mut c_void,
    ep: *mut c_void,
    n: AlifSizeT,
) {
    let keys = dk as *mut DictKeysObject;
    let mask = dk_mask(keys);
    let stride = core::mem::size_of::<DictKeyEntry>();
    let mut ix: AlifSizeT = 0;
    while ix != n {
        let e = (ep as *const u8).add((ix as usize) * stride) as *const DictKeyEntry;
        let hash = (*e).hash;
        let mut i = hash & mask;
        let mut perturb = hash;
        while dk_index(keys, i) != DKIX_EMPTY {
            perturb >>= 5;
            i = mask & (i.wrapping_mul(5).wrapping_add(perturb).wrapping_add(1));
        }
        alifRustObjects_dkSetIndex(dk, i, ix);
        ix += 1;
    }
}


extern "C" {
    fn alifRustC_dictUStrHash(o: *mut c_void) -> u64;
}

/// `build_indicesUStr`: بناء جدول الفتحات من مدخلات نصية، والهاش من الكائن.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_buildIndicesUStr(
    dk: *mut c_void,
    ep: *mut c_void,
    n: AlifSizeT,
) {
    let keys = dk as *mut DictKeysObject;
    let mask = dk_mask(keys);
    let stride = core::mem::size_of::<DictUStrEntry>();
    let mut ix: AlifSizeT = 0;
    while ix != n {
        let e = (ep as *const u8).add((ix as usize) * stride) as *const DictUStrEntry;
        let hash = alifRustC_dictUStrHash((*e).key);
        let mut i = hash & mask;
        let mut perturb = hash;
        while dk_index(keys, i) != DKIX_EMPTY {
            perturb >>= 5;
            i = mask & (i.wrapping_mul(5).wrapping_add(perturb).wrapping_add(1));
        }
        alifRustObjects_dkSetIndex(dk, i, ix);
        ix += 1;
    }
}

extern "C" {
    fn alifRustC_objects_dictOffsets(out: *mut i64) -> i64;
}

/// معقود إزاحات كائن القاموس: أرقام **مثبَّتة** تُقارن بإزاحات ++C عند أول
/// مفاتيح. `ALIFOBJECT_HEAD` يملكه نموذج الكائن، فلا ننسخه؛ نثبّت ما ينتج عنه
/// ونُجهض إن تغيّر.
pub const DICT_OFF_USED: usize = 32;
pub const DICT_OFF_WATCHER_TAG: usize = 40;
pub const DICT_OFF_KEYS: usize = 48;
pub const DICT_OFF_VALUES: usize = 56;
pub const DICT_SIZE: usize = 64;
pub const VALUES_OFF_CAPACITY: usize = 0;
pub const VALUES_OFF_SIZE: usize = 1;
pub const VALUES_OFF_EMBEDDED: usize = 2;
pub const VALUES_OFF_VALID: usize = 3;
pub const VALUES_OFF_VALUES: usize = 8;
pub const VALUES_SIZE: usize = 16;

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_checkDictObjectOffsets() {
    let mut cpp = [0i64; 11];
    alifRustC_objects_dictOffsets(cpp.as_mut_ptr());
    let rust: [i64; 11] = [
        DICT_OFF_USED as i64,
        DICT_OFF_WATCHER_TAG as i64,
        DICT_OFF_KEYS as i64,
        DICT_OFF_VALUES as i64,
        DICT_SIZE as i64,
        VALUES_OFF_CAPACITY as i64,
        VALUES_OFF_SIZE as i64,
        VALUES_OFF_EMBEDDED as i64,
        VALUES_OFF_VALID as i64,
        VALUES_OFF_VALUES as i64,
        VALUES_SIZE as i64,
    ];
    const NAMES: [&str; 11] = [
        "used", "watcherTag", "keys", "values", "dict.sizeof",
        "val.capacity", "val.size", "val.embedded", "val.valid", "val.values", "val.sizeof",
    ];
    let mut i = 0;
    while i < 11 {
        if cpp[i] != rust[i] {
            eprintln!("[DICT-OBJ] {} cpp={} rust={}", NAMES[i], cpp[i], rust[i]);
            std::process::abort();
        }
        i += 1;
    }
}

/// عنوان أول مدخل في جدول المفاتيح: `_dk_entries` في ++C =
/// `indices + (1 << log2IndexBytes)` بايتًا.
#[inline]
unsafe fn dk_entries(keys: *const DictKeysObject) -> *mut u8 {
    (*keys).indices.as_ptr() as *mut u8
}

#[inline]
unsafe fn entries_base(keys: *const DictKeysObject) -> *mut u8 {
    dk_entries(keys).add(1usize << (*keys).log2_index_bytes)
}

/// `_alifDict_next` بجسمه: يمرّ على القاموس من موضع ويعيد مفتاحًا وقيمة وهاشًا.
/// فحص النوع (`ALIFDICT_CHECK`) يبقى في ++C، والمرور هنا عبر معقود الإزاحات.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_dictNext(
    op: *mut c_void,
    ppos: *mut AlifSizeT,
    pkey: *mut *mut c_void,
    pvalue: *mut *mut c_void,
    phash: *mut u64,
) -> i32 {
    let base = op as *mut u8;
    let used = *(base.add(DICT_OFF_USED) as *const AlifSizeT);
    let keys = *(base.add(DICT_OFF_KEYS) as *const *mut DictKeysObject);
    let values = *(base.add(DICT_OFF_VALUES) as *const *mut u8);
    let mut i = *ppos;
    let key: *mut c_void;
    let value: *mut c_void;
    let hash: u64;

    if !values.is_null() {
        // قاموس مشطور: ترتيب الإدراج يعطي فهرسًا في مصفوفة القيم.
        if i < 0 || i >= used {
            return 0;
        }
        let capacity = *(values.add(VALUES_OFF_CAPACITY)) as usize;
        let order = values.add(VALUES_OFF_VALUES + capacity * core::mem::size_of::<*mut c_void>());
        let index = *(order.add(i as usize)) as usize;
        let slot = values
            .add(VALUES_OFF_VALUES)
            .add(index * core::mem::size_of::<*mut c_void>()) as *const *mut c_void;
        value = *slot;
        let entry = entries_base(keys).add(index * core::mem::size_of::<DictUStrEntry>())
            as *const DictUStrEntry;
        let key_slot = entry as *const core::sync::atomic::AtomicPtr<c_void>;
        key = (*key_slot).load(core::sync::atomic::Ordering::Acquire);
        hash = alifRustC_dictUStrHash(key);
    } else {
        let n = (*keys).nentries as AlifSizeT;
        if i < 0 || i >= n {
            return 0;
        }
        if (*keys).kind != 0 {
            // مدخلات نصية: (مفتاح، قيمة) بلا هاش مخزَّن.
            let stride = core::mem::size_of::<DictUStrEntry>();
            let mut e = entries_base(keys).add((i as usize) * stride) as *const DictUStrEntry;
            while i < n && (*e).value.is_null() {
                e = (e as *const u8).add(stride) as *const DictUStrEntry;
                i += 1;
            }
            if i >= n {
                return 0;
            }
            key = (*e).key;
            value = (*e).value;
            hash = alifRustC_dictUStrHash(key);
        } else {
            let stride = core::mem::size_of::<DictKeyEntry>();
            let mut e = entries_base(keys).add((i as usize) * stride) as *const DictKeyEntry;
            while i < n && (*e).value.is_null() {
                e = (e as *const u8).add(stride) as *const DictKeyEntry;
                i += 1;
            }
            if i >= n {
                return 0;
            }
            key = (*e).key;
            value = (*e).value;
            hash = (*e).hash;
        }
    }

    *ppos = i + 1;
    if !pkey.is_null() {
        *pkey = key;
    }
    if !pvalue.is_null() {
        *pvalue = value;
    }
    if !phash.is_null() {
        *phash = hash;
    }
    1
}
