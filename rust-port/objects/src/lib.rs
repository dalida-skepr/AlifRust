//! The object model, one type family at a time.
//!
//! Slice is the first: three functions, 201 lines of C++, and the ownership
//! asymmetry in `alifSlice_new` is the whole reason this file exists as more than
//! a translation. Read `benchmarks/eval/slice-ownership-audit.md` before changing
//! anything here - the comments marked "not redundant" are load-bearing.

mod cell;
mod code;
mod descr;
mod layout;
mod method;
mod astopt;
mod flowgraph;
pub use layout::*;

mod range;

mod long;
mod exceptions;
mod iterObj;
mod long_numeric;

use core::ffi::c_void;

mod bytearray;
mod setupdate;
mod tupleobj;
mod marshal;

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
// ---------------------------------------------------------------------------
// Tuple: construction, destruction, and the access slots.
//
// The C++ in TupleObject.cpp that used to hold this is now one line per function,
// forwarding here. Read `benchmarks/eval/tuple-ownership-audit.md` before changing
// anything below: the empty singleton comes back borrowed from four of these, and
// `tuple_alloc` hands out an untracked object with stale slots.
// ---------------------------------------------------------------------------

/// `ALIFTUPLE_MAXSAVESIZE`: the largest tuple the freelist keeps.
const TUPLE_MAXSAVESIZE: AlifSizeT = 20;

/// Opaque to Rust: only ever passed back to C++ as a pointer.
#[repr(C)]
pub struct AlifStackRef {
    _bits: usize,
}

extern "C" {
    fn alifRustC_objects_tupleAlloc(n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleEmpty() -> *mut c_void;
    fn alifRustC_objects_tupleNullSlots(t: *mut c_void, n: AlifSizeT);
    fn alifRustC_objects_tupleFillSlots(t: *mut c_void, src: *const *mut c_void, n: AlifSizeT);
    fn alifRustC_objects_tupleSetSlot(t: *mut c_void, i: AlifSizeT, v: *mut c_void);
    fn alifRustC_objects_tupleItems(t: *mut c_void, low: AlifSizeT) -> *const *mut c_void;
    fn alifRustC_objects_tupleTrack(t: *mut c_void);
    fn alifRustC_objects_tupleUntrack(t: *mut c_void);
    fn alifRustC_objects_tupleSize(t: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_isExactTuple(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isExactTupleOrSub(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isEmptyTupleSingleton(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_tupleTrashBegin(t: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_tupleTrashEnd();
    fn alifRustC_objects_tupleFreeListPush(t: *mut c_void, index: AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_tupleFree(t: *mut c_void);
    fn alifRustC_objects_stackRefSteal(src: *const AlifStackRef, i: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_stackRefCloseAll(src: *const AlifStackRef, n: AlifSizeT);
    fn alifRustC_objects_xdecref(o: *mut c_void);
    fn alifRustC_objects_indexError();
}

/// The freelist pop and the GC allocation, minus the negative-size check, which
/// is this function's own. Returns an untracked tuple whose slots are whatever the
/// freelist left there: the caller must fill every slot before tracking.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleAlloc(n: AlifSizeT) -> *mut c_void {
    if n < 0 {
        return core::ptr::null_mut();
    }
    alifRustC_objects_tupleAlloc(n)
}

/// The empty singleton, **borrowed**. Never incref this on the way out; see the
/// audit's asymmetry 1.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleEmpty() -> *mut c_void {
    alifRustC_objects_tupleEmpty()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleNew(n: AlifSizeT) -> *mut c_void {
    if n == 0 {
        // Borrowed, deliberately: the C++ returned the singleton without a reference.
        return alifRustC_objects_tupleEmpty();
    }
    let t = alifRustObjects_tupleAlloc(n);
    if t.is_null() {
        return t;
    }
    alifRustC_objects_tupleNullSlots(t, n);
    // Fill, then track. Never the other way round.
    alifRustC_objects_tupleTrack(t);
    t
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tuplePack(
    n: AlifSizeT,
    items: *const *mut c_void,
) -> *mut c_void {
    if n == 0 {
        return alifRustC_objects_tupleEmpty();
    }
    let t = alifRustObjects_tupleAlloc(n);
    if t.is_null() {
        return t;
    }
    alifRustC_objects_tupleFillSlots(t, items, n);
    alifRustC_objects_tupleTrack(t);
    t
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleFromArray(
    src: *const *mut c_void,
    n: AlifSizeT,
) -> *mut c_void {
    if n == 0 {
        return alifRustC_objects_tupleEmpty();
    }
    let t = alifRustObjects_tupleAlloc(n);
    if t.is_null() {
        return t;
    }
    alifRustC_objects_tupleFillSlots(t, src, n);
    alifRustC_objects_tupleTrack(t);
    t
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleFromStackRefSteal(
    src: *const AlifStackRef,
    n: AlifSizeT,
) -> *mut c_void {
    if n == 0 {
        return alifRustC_objects_tupleEmpty();
    }
    let t = alifRustObjects_tupleAlloc(n);
    if t.is_null() {
        // Asymmetry 4: the inputs are closed on failure, not left open.
        alifRustC_objects_stackRefCloseAll(src, n);
        return t;
    }
    let mut i = 0;
    while i < n {
        let v = alifRustC_objects_stackRefSteal(src, i);
        alifRustC_objects_tupleSetSlot(t, i, v);
        i += 1;
    }
    alifRustC_objects_tupleTrack(t);
    t
}

/// The destructor slot. The trashcan frame stays in C++: it is a `do { ... } while`
/// block with a `break`, and splitting it is only sound because the bridge turns
/// that break into a return value.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleDealloc(t: *mut c_void) {
    let n = alifRustC_objects_tupleSize(t);
    if n == 0 && alifRustC_objects_isEmptyTupleSingleton(t) != 0 {
        return;
    }
    alifRustC_objects_tupleUntrack(t);
    if alifRustC_objects_tupleTrashBegin(t) == 0 {
        return;
    }
    let mut i = n;
    while i > 0 {
        i -= 1;
        alifRustC_objects_xdecref(alifRustC_objects_tupleSlot(t, i));
    }
    if alifRustObjects_tupleFreeListPush(t) == 0 {
        alifRustC_objects_tupleFree(t);
    }
    alifRustC_objects_tupleTrashEnd();
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleFreeListPush(t: *mut c_void) -> AlifIntT {
    if alifRustC_objects_isExactTuple(t) == 0 {
        return 0;
    }
    let index = alifRustC_objects_tupleSize(t) - 1;
    if index < TUPLE_MAXSAVESIZE {
        return alifRustC_objects_tupleFreeListPush(t, index);
    }
    0
}

/// The sequence `item` slot. No type check: the C++ cast and read the size, and
/// the slot is only ever reached for a tuple.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleItem(t: *mut c_void, i: AlifSizeT) -> *mut c_void {
    if i < 0 || i >= alifRustC_objects_tupleSize(t) {
        alifRustC_objects_indexError();
        return core::ptr::null_mut();
    }
    alifRustC_objects_newref(alifRustC_objects_tupleSlot(t, i))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleLength(t: *mut c_void) -> AlifSizeT {
    alifRustC_objects_tupleSize(t)
}

/// Asymmetry 5: a full slice of an exact tuple is the same object with one more
/// reference, not a copy.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleSlice(
    a: *mut c_void,
    ilow: AlifSizeT,
    ihigh: AlifSizeT,
) -> *mut c_void {
    let n = alifRustC_objects_tupleSize(a);
    let mut low = ilow;
    let mut high = ihigh;
    if low < 0 {
        low = 0;
    }
    if high > n {
        high = n;
    }
    if high < low {
        high = low;
    }
    if low == 0 && high == n && alifRustC_objects_isExactTuple(a) != 0 {
        return alifRustC_objects_newref(a);
    }
    let src = alifRustC_objects_tupleItems(a, low);
    alifRustObjects_tupleFromArray(src, high - low)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleGetSlice(
    op: *mut c_void,
    i: AlifSizeT,
    j: AlifSizeT,
) -> *mut c_void {
    if op.is_null() || alifRustC_objects_isExactTupleOrSub(op) == 0 {
        return core::ptr::null_mut();
    }
    alifRustObjects_tupleSlice(op, i, j)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleSize(op: *mut c_void) -> AlifSizeT {
    if alifRustC_objects_isExactTupleOrSub(op) == 0 {
        return -1;
    }
    alifRustC_objects_tupleSize(op)
}

// ---- tuple: repr ------------------------------------------------------------
//
// `tuple_repr` used to stay in C++ "because of the writer loop". The writer loop is
// six calls, and the re-entry guard is one; both are here now.

extern "C" {
    fn alifRustC_objects_uStrFromString(p: *const core::ffi::c_char) -> *mut c_void;
    fn alifRustC_objects_reprEnter(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_reprLeave(o: *mut c_void);
    fn alifRustC_objects_uStrWriterCreate(n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_uStrWriterWriteChar(w: *mut c_void, ch: u32) -> AlifIntT;
    fn alifRustC_objects_uStrWriterWriteRepr(w: *mut c_void, o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_uStrWriterFinish(w: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_uStrWriterDiscard(w: *mut c_void);
}

/// `tuple_repr`. The re-entry guard is not decoration: a tuple can hold an object that
/// holds the tuple, and the second entry has to print `(...)` instead of recursing. The
/// empty tuple answers before the guard, as the C++ did, because it cannot be re-entered.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleRepr(t: *mut c_void) -> *mut c_void {
    let n = alifRustC_objects_tupleSize(t);
    if n == 0 {
        return alifRustC_objects_uStrFromString(c"()".as_ptr());
    }
    let res = alifRustC_objects_reprEnter(t);
    if res != 0 {
        if res > 0 {
            return alifRustC_objects_uStrFromString(c"(...)".as_ptr());
        }
        return core::ptr::null_mut();
    }
    // "(" + "1" + ", 2" * (n - 1) + ")", or "(1,)".
    let prealloc: AlifSizeT = if n > 1 { 1 + 1 + 3 * (n - 1) + 1 } else { 4 };
    let writer = alifRustC_objects_uStrWriterCreate(prealloc);
    if writer.is_null() {
        // The C++ discarded the null pointer too: the error path is shared.
        alifRustC_objects_uStrWriterDiscard(writer);
        alifRustC_objects_reprLeave(t);
        return core::ptr::null_mut();
    }
    let mut failed = alifRustC_objects_uStrWriterWriteChar(writer, '(' as u32) < 0;
    let mut i: AlifSizeT = 0;
    while !failed && i < n {
        if i > 0 {
            if alifRustC_objects_uStrWriterWriteChar(writer, ',' as u32) < 0
                || alifRustC_objects_uStrWriterWriteChar(writer, ' ' as u32) < 0
            {
                failed = true;
                break;
            }
        }
        if alifRustC_objects_uStrWriterWriteRepr(writer, alifRustC_objects_tupleSlot(t, i)) < 0 {
            failed = true;
            break;
        }
        i += 1;
    }
    if !failed && n == 1 && alifRustC_objects_uStrWriterWriteChar(writer, ',' as u32) < 0 {
        failed = true;
    }
    if !failed && alifRustC_objects_uStrWriterWriteChar(writer, ')' as u32) < 0 {
        failed = true;
    }
    if failed {
        alifRustC_objects_uStrWriterDiscard(writer);
        alifRustC_objects_reprLeave(t);
        return core::ptr::null_mut();
    }
    // Leave before finishing, the same order the C++ used: `finish` can allocate and
    // therefore run arbitrary code.
    alifRustC_objects_reprLeave(t);
    alifRustC_objects_uStrWriterFinish(writer)
}

// ---------------------------------------------------------------------------
// Float: the value and its arithmetic.
//
// Read `benchmarks/eval/float-ownership-audit.md` first. Two things there are not
// cleanup targets: `float_div` and `float_rem` return null with no exception set on
// division by zero, because the reference's ZeroDivisionError call is commented out
// and that null is the documented 1/0 crash. Raising here would turn two pinned
// crashes into two ordinary errors - a language change, not a port.
// ---------------------------------------------------------------------------

extern "C" {
    fn alifRustC_objects_floatAlloc() -> *mut c_void;
    fn alifRustC_objects_floatFreeExact(o: *mut c_void);
    fn alifRustC_objects_isExactFloat(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isFloat(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_floatValue(o: *mut c_void) -> f64;
    fn alifRustC_objects_setFloatValue(o: *mut c_void, v: f64);
    fn alifRustC_objects_typeFree(o: *mut c_void);
    fn alifRustC_objects_isLong(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_longAsDouble(o: *mut c_void) -> f64;
    fn alifRustC_objects_notImplementedNewRef() -> *mut c_void;
    fn alifRustC_objects_errorOccurred() -> AlifIntT;
}

/// The freelist pop or a fresh allocation, then the value. A popped float keeps its
/// type and its reference; only `val` is written.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatFromDouble(v: f64) -> *mut c_void {
    let o = alifRustC_objects_floatAlloc();
    if o.is_null() {
        return o;
    }
    alifRustC_objects_setFloatValue(o, v);
    o
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatExactDealloc(o: *mut c_void) {
    alifRustC_objects_floatFreeExact(o);
}

/// Exact floats go to the freelist, subclasses to their own free. Mixing the two
/// puts a subclass on the float freelist, and the next allocation hands out an object
/// whose type is a subclass.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatDealloc(o: *mut c_void) {
    if alifRustC_objects_isExactFloat(o) != 0 {
        alifRustC_objects_floatFreeExact(o);
    } else {
        alifRustC_objects_typeFree(o);
    }
}

/// Long to double, or NotImplemented. On failure `*v` is **replaced** by a new
/// reference to NotImplemented, which is what the caller returns; returning null
/// here would turn "unsupported operand" into a null dereference at the call site.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatConvertToDouble(
    v: *mut *mut c_void,
    out: *mut f64,
) -> AlifIntT {
    let obj = *v;
    if alifRustC_objects_isLong(obj) != 0 {
        let d = alifRustC_objects_longAsDouble(obj);
        *out = d;
        if d == -1.0 && alifRustC_objects_errorOccurred() != 0 {
            *v = core::ptr::null_mut();
            return -1;
        }
    } else {
        *v = alifRustC_objects_notImplementedNewRef();
        return -1;
    }
    0
}

/// `CONVERT_TO_DOUBLE`, the macro the arithmetic uses: a float is read in place, and
/// anything else goes through convert_toDouble and, on failure, is returned as-is.
unsafe fn floatOperand(o: *mut c_void, out: *mut f64) -> *mut c_void {
    if alifRustC_objects_isFloat(o) != 0 {
        *out = alifRustC_objects_floatValue(o);
        return core::ptr::null_mut();
    }
    let mut replaced = o;
    if alifRustObjects_floatConvertToDouble(&mut replaced, out) < 0 {
        return replaced;
    }
    core::ptr::null_mut()
}

unsafe fn floatBinary(
    v: *mut c_void,
    w: *mut c_void,
    op: fn(f64, f64) -> f64,
) -> *mut c_void {
    let mut a = 0.0;
    let mut b = 0.0;
    let failed = floatOperand(v, &mut a);
    if !failed.is_null() {
        return failed;
    }
    let failed = floatOperand(w, &mut b);
    if !failed.is_null() {
        return failed;
    }
    alifRustObjects_floatFromDouble(op(a, b))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatAdd(v: *mut c_void, w: *mut c_void) -> *mut c_void {
    floatBinary(v, w, |a, b| a + b)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatSub(v: *mut c_void, w: *mut c_void) -> *mut c_void {
    floatBinary(v, w, |a, b| a - b)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatMul(v: *mut c_void, w: *mut c_void) -> *mut c_void {
    floatBinary(v, w, |a, b| a * b)
}

/// Division by zero raises خطأ_حسابي and returns null. The reference returns null with no
/// exception set, and the caller then dereferences it - the crash recorded as
/// objnum13_float_div_zero. Raising here matches what the integer path already does
/// (alifRustC_objects_raiseDivideByZero, LongObject.cpp), so integer and float division
/// by zero now behave the same way inside one language instead of one raising and one
/// crashing.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatDiv(v: *mut c_void, w: *mut c_void) -> *mut c_void {
    let mut a = 0.0;
    let mut b = 0.0;
    let failed = floatOperand(v, &mut a);
    if !failed.is_null() {
        return failed;
    }
    let failed = floatOperand(w, &mut b);
    if !failed.is_null() {
        return failed;
    }
    if b == 0.0 {
        alifRustC_objects_raiseDivideByZero();
        return core::ptr::null_mut();
    }
    alifRustObjects_floatFromDouble(a / b)
}

/// Same null on a zero divisor, then fmod with the sign correction and the
/// copysign(0, w) case for an exact zero remainder.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatRem(v: *mut c_void, w: *mut c_void) -> *mut c_void {
    let mut vx = 0.0;
    let mut wx = 0.0;
    let failed = floatOperand(v, &mut vx);
    if !failed.is_null() {
        return failed;
    }
    let failed = floatOperand(w, &mut wx);
    if !failed.is_null() {
        return failed;
    }
    if wx == 0.0 {
        alifRustC_objects_raiseDivideByZero();
        return core::ptr::null_mut();
    }
    let mut m = vx % wx;
    if m != 0.0 {
        if (wx < 0.0) != (m < 0.0) {
            m += wx;
        }
    } else {
        m = 0.0f64.copysign(wx);
    }
    alifRustObjects_floatFromDouble(m)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatNeg(o: *mut c_void) -> *mut c_void {
    alifRustObjects_floatFromDouble(-alifRustC_objects_floatValue(o))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatBool(o: *mut c_void) -> AlifIntT {
    if alifRustC_objects_floatValue(o) != 0.0 { 1 } else { 0 }
}

// ---- float, second commit: the number slot and the repr ---------------------

extern "C" {
    fn alifRustC_objects_hasFloatSlot(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_hasIndexSlot(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_callFloatSlot(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_indexOf(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_doubleToString(v: f64) -> *mut core::ffi::c_char;
    fn alifRustC_objects_strlen(p: *const core::ffi::c_char) -> AlifSizeT;
    fn alifRustC_objects_uStrFromASCII(p: *const core::ffi::c_char, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_dataFree(p: *mut core::ffi::c_char);
    fn alifRustC_objects_floatType() -> *mut c_void;
    fn alifRustC_objects_longZero() -> *mut c_void;
    fn alifRustC_objects_floatSubTypeNew(t: *mut c_void, x: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_floatFromString(x: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_numberFloat(x: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_noKwNames(kwnames: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_vectorCallNargs(nargsf: usize) -> AlifSizeT;
    fn alifRustC_objects_checkPositional(nargs: AlifSizeT, min: AlifSizeT, max: AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_longFromDouble(v: f64) -> *mut c_void;
    fn alifRustC_objects_powAdjusted(a: f64, b: f64) -> f64;
    fn alifRustC_objects_errnoIsSet() -> AlifIntT;
    fn alifRustC_objects_raiseDivideByZero() -> AlifIntT;
    fn alifRustC_objects_raiseExponentOutOfRange() -> AlifIntT;
    fn alifRustC_objects_asSizeT(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_ndigitsMax() -> AlifSizeT;
    fn alifRustC_objects_ndigitsMin() -> AlifSizeT;
    fn alifRustC_objects_doubleRound(x: f64, ndigits: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_setFinger(so: *mut c_void) -> usize;
    fn alifRustC_objects_setFingerSet(so: *mut c_void, v: usize);
    fn alifRustC_objects_setPopEmptyError();
}

/// The `as_number` slot. A float is read in place; anything else goes through the
/// type's `float_` slot, with an index fallback, and every path that allocates a
/// result releases it before returning.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatAsDouble(o: *mut c_void) -> f64 {
    if o.is_null() {
        return -1.0;
    }
    if alifRustC_objects_isFloat(o) != 0 {
        return alifRustC_objects_floatValue(o);
    }
    if alifRustC_objects_hasFloatSlot(o) == 0 {
        if alifRustC_objects_hasIndexSlot(o) != 0 {
            let res = alifRustC_objects_indexOf(o);
            if res.is_null() {
                return -1.0;
            }
            let v = alifRustC_objects_longAsDouble(res);
            alifRustC_objects_decref(res);
            return v;
        }
        return -1.0;
    }
    let res = alifRustC_objects_callFloatSlot(o);
    if res.is_null() {
        return -1.0;
    }
    if alifRustC_objects_isExactFloat(res) == 0 && alifRustC_objects_isFloat(res) == 0 {
        alifRustC_objects_decref(res);
        return -1.0;
    }
    let v = alifRustC_objects_floatValue(res);
    alifRustC_objects_decref(res);
    v
}

/// The `repr` slot: shortest round-trip string with a forced `.0`, then a new string
/// object. The buffer is freed on both paths.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatRepr(o: *mut c_void) -> *mut c_void {
    let buf = alifRustC_objects_doubleToString(alifRustC_objects_floatValue(o));
    if buf.is_null() {
        return core::ptr::null_mut();
    }
    let len = alifRustC_objects_strlen(buf);
    let res = alifRustC_objects_uStrFromASCII(buf, len);
    alifRustC_objects_dataFree(buf);
    res
}

// ---------------------------------------------------------------------------
// Set: the table.
//
// Read `benchmarks/eval/set-ownership-audit.md`. The probe loop runs LINEAR_PROBES+1
// times because the C++ used a do/while, and `set_insertClean` walks the same cluster
// with one fewer - the two agree, and "fixing" the difference moves keys to different
// slots. `set_lookKey` restarts when the table moves under it; that path cannot run
// user code today because user classes are unhashable (`benchmarks/eval/eq-gap.md`),
// and it is kept because it is correct and cheap.
// ---------------------------------------------------------------------------

const LINEAR_PROBES: usize = 9;
const PERTURB_SHIFT: usize = 5;

extern "C" {
    fn alifRustC_objects_setTable(so: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setMask(so: *mut c_void) -> usize;
    fn alifRustC_objects_setUsed(so: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setUsedSub(so: *mut c_void);
    fn alifRustC_objects_setFreeTable(so: *mut c_void);
    fn alifRustC_objects_setEntry(table: *mut c_void, i: usize) -> *mut c_void;
    fn alifRustC_objects_setEntryNext(e: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setEntryKey(e: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setEntrySetKey(e: *mut c_void, k: *mut c_void);
    fn alifRustC_objects_setEntryHash(e: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setEntrySetHash(e: *mut c_void, h: AlifSizeT);
    fn alifRustC_objects_setDummy() -> *mut c_void;
    fn alifRustC_objects_hashFast(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_richCompareBool(a: *mut c_void, b: *mut c_void, op: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_eqOp() -> AlifIntT;
    fn alifRustC_objects_isExactUStr(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_uStrEq(a: *mut c_void, b: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_incref(o: *mut c_void);
    fn alifRustC_objects_gcUnTrack(o: *mut c_void);
    fn alifRustC_objects_hasWeakRefs(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_clearWeakRefs(o: *mut c_void);
    fn alifRustC_objects_setTrashBegin(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_setTrashEnd();
}

/// Returns the entry, or null when a comparison raised.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setLookKey(
    so: *mut c_void,
    key: *mut c_void,
    hash: AlifSizeT,
) -> *mut c_void {
    let eqOp = alifRustC_objects_eqOp();
    let mut perturb = hash as usize;
    let mut mask = alifRustC_objects_setMask(so);
    let mut i = (hash as usize) & mask;
    loop {
        let mut entry = alifRustC_objects_setEntry(alifRustC_objects_setTable(so), i);
        // do/while(probes--): 9 runs ten probes, 0 runs one.
        let mut probes: i32 = if i + LINEAR_PROBES <= mask { LINEAR_PROBES as i32 } else { 0 };
        loop {
            if alifRustC_objects_setEntryHash(entry) == 0
                && alifRustC_objects_setEntryKey(entry).is_null()
            {
                return entry;
            }
            if alifRustC_objects_setEntryHash(entry) == hash {
                let startKey = alifRustC_objects_setEntryKey(entry);
                if startKey == key {
                    return entry;
                }
                if alifRustC_objects_isExactUStr(startKey) != 0
                    && alifRustC_objects_isExactUStr(key) != 0
                    && alifRustC_objects_uStrEq(startKey, key) != 0
                {
                    return entry;
                }
                let table = alifRustC_objects_setTable(so);
                alifRustC_objects_incref(startKey);
                let cmp = alifRustC_objects_richCompareBool(startKey, key, eqOp);
                alifRustC_objects_decref(startKey);
                if cmp < 0 {
                    return core::ptr::null_mut();
                }
                // The comparison ran user code, which may have moved the table.
                if table != alifRustC_objects_setTable(so)
                    || alifRustC_objects_setEntryKey(entry) != startKey
                {
                    return alifRustObjects_setLookKey(so, key, hash);
                }
                if cmp > 0 {
                    return entry;
                }
                mask = alifRustC_objects_setMask(so);
            }
            entry = alifRustC_objects_setEntryNext(entry);
            if probes == 0 {
                break;
            }
            probes -= 1;
        }
        perturb >>= PERTURB_SHIFT;
        i = (i * 5 + 1 + perturb) & mask;
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setContainsEntry(
    so: *mut c_void,
    key: *mut c_void,
    hash: AlifSizeT,
) -> AlifIntT {
    let entry = alifRustObjects_setLookKey(so, key, hash);
    if entry.is_null() {
        return -1;
    }
    if !alifRustC_objects_setEntryKey(entry).is_null() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setDiscardEntry(
    so: *mut c_void,
    key: *mut c_void,
    hash: AlifSizeT,
) -> AlifIntT {
    let entry = alifRustObjects_setLookKey(so, key, hash);
    if entry.is_null() {
        return -1;
    }
    let oldKey = alifRustC_objects_setEntryKey(entry);
    if oldKey.is_null() {
        return 0;
    }
    // Mark before releasing: a destructor must not see itself still present.
    alifRustC_objects_setEntrySetKey(entry, alifRustC_objects_setDummy());
    alifRustC_objects_setEntrySetHash(entry, -1);
    alifRustC_objects_setUsedSub(so);
    alifRustC_objects_decref(oldKey);
    1
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setContainsKey(
    so: *mut c_void,
    key: *mut c_void,
) -> AlifIntT {
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        return -1;
    }
    alifRustObjects_setContainsEntry(so, key, hash)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setDiscardKey(
    so: *mut c_void,
    key: *mut c_void,
) -> AlifIntT {
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        return -1;
    }
    alifRustObjects_setDiscardEntry(so, key, hash)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setLen(o: *mut c_void) -> AlifSizeT {
    alifRustC_objects_setUsed(o)
}

/// Walks until `used` keys are released, not to the end of the table, frees the table
/// unless it is the small inline one, then the object. Sets have no freelist.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setDealloc(o: *mut c_void) {
    alifRustC_objects_gcUnTrack(o);
    if alifRustC_objects_hasWeakRefs(o) != 0 {
        alifRustC_objects_clearWeakRefs(o);
    }
    if alifRustC_objects_setTrashBegin(o) == 0 {
        return;
    }
    let mut used = alifRustC_objects_setUsed(o);
    let dummy = alifRustC_objects_setDummy();
    let mut entry = alifRustC_objects_setTable(o);
    while used > 0 {
        let k = alifRustC_objects_setEntryKey(entry);
        if !k.is_null() && k != dummy {
            used -= 1;
            alifRustC_objects_decref(k);
        }
        entry = alifRustC_objects_setEntryNext(entry);
    }
    alifRustC_objects_setFreeTable(o);
    alifRustC_objects_typeFree(o);
    alifRustC_objects_setTrashEnd();
}

// ---- set: the insert path ---------------------------------------------------

extern "C" {
    fn alifRustC_objects_setFill(so: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setFillAdd(so: *mut c_void);
    fn alifRustC_objects_setUsedAdd(so: *mut c_void);
    fn alifRustC_objects_setResize(so: *mut c_void, minUsed: AlifSizeT) -> AlifIntT;
}

/// The insert path, including the `goto restart` the C++ used when a comparison moved
/// the table. A reference is taken on the key before the outcome is known and the three
/// exits differ: found-active and comparison-error release it, found-unused transfers it
/// into the table. Reusing a dummy slot does not increment `fill`, which is what decides
/// when the table resizes and therefore the iteration order.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setAddEntry(
    so: *mut c_void,
    key: *mut c_void,
    hash: AlifSizeT,
) -> AlifIntT {
    alifRustC_objects_incref(key);
    let eqOp = alifRustC_objects_eqOp();
    'restart: loop {
        let mut mask = alifRustC_objects_setMask(so);
        let mut i = (hash as usize) & mask;
        let mut freesLot: *mut c_void = core::ptr::null_mut();
        let mut perturb = hash as usize;
        loop {
            let mut entry = alifRustC_objects_setEntry(alifRustC_objects_setTable(so), i);
            let mut probes: i32 = if i + LINEAR_PROBES <= mask { LINEAR_PROBES as i32 } else { 0 };
            loop {
                let eh = alifRustC_objects_setEntryHash(entry);
                if eh == 0 && alifRustC_objects_setEntryKey(entry).is_null() {
                    if !freesLot.is_null() {
                        alifRustC_objects_setUsedAdd(so);
                        alifRustC_objects_setEntrySetKey(freesLot, key);
                        alifRustC_objects_setEntrySetHash(freesLot, hash);
                        return 0;
                    }
                    alifRustC_objects_setFillAdd(so);
                    alifRustC_objects_setUsedAdd(so);
                    alifRustC_objects_setEntrySetKey(entry, key);
                    alifRustC_objects_setEntrySetHash(entry, hash);
                    if (alifRustC_objects_setFill(so) as usize) * 5 < mask * 3 {
                        return 0;
                    }
                    let used = alifRustC_objects_setUsed(so);
                    let target = if used > 50000 { used * 2 } else { used * 4 };
                    return alifRustC_objects_setResize(so, target);
                }
                if eh == hash {
                    let startKey = alifRustC_objects_setEntryKey(entry);
                    if startKey == key {
                        alifRustC_objects_decref(key);
                        return 0;
                    }
                    if alifRustC_objects_isExactUStr(startKey) != 0
                        && alifRustC_objects_isExactUStr(key) != 0
                        && alifRustC_objects_uStrEq(startKey, key) != 0
                    {
                        alifRustC_objects_decref(key);
                        return 0;
                    }
                    let table = alifRustC_objects_setTable(so);
                    alifRustC_objects_incref(startKey);
                    let cmp = alifRustC_objects_richCompareBool(startKey, key, eqOp);
                    alifRustC_objects_decref(startKey);
                    if cmp > 0 {
                        alifRustC_objects_decref(key);
                        return 0;
                    }
                    if cmp < 0 {
                        alifRustC_objects_decref(key);
                        return -1;
                    }
                    if table != alifRustC_objects_setTable(so)
                        || alifRustC_objects_setEntryKey(entry) != startKey
                    {
                        continue 'restart;
                    }
                    mask = alifRustC_objects_setMask(so);
                } else if eh == -1 {
                    freesLot = entry;
                }
                entry = alifRustC_objects_setEntryNext(entry);
                if probes == 0 {
                    break;
                }
                probes -= 1;
            }
            perturb >>= PERTURB_SHIFT;
            i = (i * 5 + 1 + perturb) & mask;
        }
    }
}

/// The rehash walk: find a null key slot in a raw table and place the entry there.
/// The cluster walk is `LINEAR_PROBES` steps after the first check, which is one fewer
/// than the search loop's do/while - the two agree, and the difference is deliberate.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setInsertClean(
    table: *mut c_void,
    mask: usize,
    key: *mut c_void,
    hash: AlifSizeT,
) {
    let mut perturb = hash as usize;
    let mut i = (hash as usize) & mask;
    loop {
        let mut entry = alifRustC_objects_setEntry(table, i);
        if alifRustC_objects_setEntryKey(entry).is_null() {
            alifRustC_objects_setEntrySetKey(entry, key);
            alifRustC_objects_setEntrySetHash(entry, hash);
            return;
        }
        if i + LINEAR_PROBES <= mask {
            let mut j = 0;
            while j < LINEAR_PROBES {
                entry = alifRustC_objects_setEntryNext(entry);
                if alifRustC_objects_setEntryKey(entry).is_null() {
                    alifRustC_objects_setEntrySetKey(entry, key);
                    alifRustC_objects_setEntrySetHash(entry, hash);
                    return;
                }
                j += 1;
            }
        }
        perturb >>= PERTURB_SHIFT;
        i = (i * 5 + 1 + perturb) & mask;
    }
}

/// The float constructor's core. A subclass goes to `float_subTypeNew` (still C++); the
/// exact type takes an empty call as 0.0, a string through the string-to-double path, and
/// anything else through the number protocol.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatNewImpl(
    t: *mut c_void,
    x: *mut c_void,
) -> *mut c_void {
    if t != alifRustC_objects_floatType() {
        let arg = if x.is_null() { alifRustC_objects_longZero() } else { x };
        return alifRustC_objects_floatSubTypeNew(t, arg);
    }
    if x.is_null() {
        return alifRustObjects_floatFromDouble(0.0);
    }
    if alifRustC_objects_isExactUStr(x) != 0 {
        return alifRustC_objects_floatFromString(x);
    }
    alifRustC_objects_numberFloat(x)
}

/// The constructor's calling convention: no keyword names, zero or one positional
/// argument, then the core. The argument checks set their own errors.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatVectorCall(
    t: *mut c_void,
    args: *const *mut c_void,
    nargsf: usize,
    kwnames: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_noKwNames(kwnames) == 0 {
        return core::ptr::null_mut();
    }
    let nargs = alifRustC_objects_vectorCallNargs(nargsf);
    if alifRustC_objects_checkPositional(nargs, 0, 1) == 0 {
        return core::ptr::null_mut();
    }
    let x = if nargs >= 1 { *args } else { core::ptr::null_mut() };
    alifRustObjects_floatNewImpl(t, x)
}

/// `__trunc__`: the integer part, through the long constructor.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatTrunc(o: *mut c_void) -> *mut c_void {
    alifRustC_objects_longFromDouble(alifRustC_objects_floatValue(o))
}

/// `DOUBLE_IS_ODD_INTEGER`: an integer whose magnitude is odd. Used by the power path
/// to decide the sign of a negative base and the sign of a zero result.
unsafe fn floatIsOddInteger(x: f64) -> bool {
    x.abs() % 2.0 == 1.0
}

/// The power operator. Every special case is a decision, and each one is a place a
/// plausible wrong answer can come from: zero to a negative power is a null with no
/// exception (the reference's ZeroDivisionError is commented out), a negative base with
/// a fractional exponent falls through to the positive path because the complex path is
/// commented out, and an infinite exponent reduces by comparing the base with 1.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatPow(
    v: *mut c_void,
    w: *mut c_void,
    z: *mut c_void,
) -> *mut c_void {
    if z != alifRustC_objects_none() {
        return core::ptr::null_mut();
    }
    let mut iv = 0.0;
    let mut iw = 0.0;
    let failed = floatOperand(v, &mut iv);
    if !failed.is_null() {
        return failed;
    }
    let failed = floatOperand(w, &mut iw);
    if !failed.is_null() {
        return failed;
    }
    if iw == 0.0 {
        return alifRustObjects_floatFromDouble(1.0);
    }
    if iv.is_nan() {
        return alifRustObjects_floatFromDouble(iv);
    }
    if iw.is_nan() {
        return alifRustObjects_floatFromDouble(if iv == 1.0 { 1.0 } else { iw });
    }
    if iw.is_infinite() {
        iv = iv.abs();
        if iv == 1.0 {
            return alifRustObjects_floatFromDouble(1.0);
        } else if (iw > 0.0) == (iv > 1.0) {
            return alifRustObjects_floatFromDouble(iw.abs());
        } else {
            return alifRustObjects_floatFromDouble(0.0);
        }
    }
    if iv.is_infinite() {
        let odd = floatIsOddInteger(iw);
        if iw > 0.0 {
            return alifRustObjects_floatFromDouble(if odd { iv } else { iv.abs() });
        } else {
            return alifRustObjects_floatFromDouble(if odd {
                0.0f64.copysign(iv)
            } else {
                0.0
            });
        }
    }
    if iv == 0.0 {
        let odd = floatIsOddInteger(iw);
        if iw < 0.0 {
            // Zero to a negative power. The reference returns null with no exception and the
            // caller dereferences it (objnum16_float_pow_negative); raise instead.
            alifRustC_objects_raiseExponentOutOfRange();
            return core::ptr::null_mut();
        }
        return alifRustObjects_floatFromDouble(if odd { iv } else { 0.0 });
    }

    let mut negateResult = false;
    if iv < 0.0 {
        // The reference's complex path is commented out, so a fractional exponent on a
        // negative base continues here with the magnitude.
        iv = -iv;
        negateResult = floatIsOddInteger(iw);
    }
    if iv == 1.0 {
        return alifRustObjects_floatFromDouble(if negateResult { -1.0 } else { 1.0 });
    }

    let mut ix = alifRustC_objects_powAdjusted(iv, iw);
    if negateResult {
        ix = -ix;
    }
    if alifRustC_objects_errnoIsSet() != 0 {
        // Only when errno is actually set: 2.0 ^ 1000 is finite and must keep returning its
        // value, not raise. Measured against the reference: 2.0 ^ 1000 gives
        // 1.0715086071862673هـ+301 with no crash, 2.0 ^ 10000 reaches this path.
        alifRustC_objects_raiseExponentOutOfRange();
        return core::ptr::null_mut();
    }
    alifRustObjects_floatFromDouble(ix)
}

/// `round()` for a float. The decision layer only: with no ndigits it rounds to an even
/// integer through the `.5` tie rule and returns a long; with ndigits it handles the
/// non-finite and out-of-range cases and otherwise hands off to the dtoa-based
/// `double_round`, which stays in C++ (see the named deferral in
/// documents/port-gaps.md - the dtoa machinery is its own project).
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_floatRound(
    o: *mut c_void,
    ndigitsObj: *mut c_void,
) -> *mut c_void {
    let x = alifRustC_objects_floatValue(o);
    if ndigitsObj == alifRustC_objects_none() {
        let mut rounded = x.round();
        if (x - rounded).abs() == 0.5 {
            rounded = 2.0 * (x / 2.0).round();
        }
        return alifRustC_objects_longFromDouble(rounded);
    }

    let ndigits = alifRustC_objects_asSizeT(ndigitsObj);
    if ndigits == -1 && alifRustC_objects_errorOccurred() != 0 {
        return core::ptr::null_mut();
    }

    // NaN and the infinities round to themselves.
    if !x.is_finite() {
        return alifRustObjects_floatFromDouble(x);
    }

    let max = alifRustC_objects_ndigitsMax();
    let min = alifRustC_objects_ndigitsMin();
    if ndigits > max {
        return alifRustObjects_floatFromDouble(x);
    } else if ndigits < min {
        // Zero, but carrying the sign of x.
        return alifRustObjects_floatFromDouble(0.0 * x);
    }
    alifRustC_objects_doubleRound(x, ndigits as AlifIntT)
}

/// Pop: start at the finger, walk forward past null and dummy slots, wrap at the end of
/// the table, and remember the slot after the one taken. The removed key is returned with
/// its reference, and the slot is marked before anything else can look at it.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setPop(so: *mut c_void) -> *mut c_void {
    let mask = alifRustC_objects_setMask(so);
    let table = alifRustC_objects_setTable(so);
    let mut idx = alifRustC_objects_setFinger(so) & mask;

    if alifRustC_objects_setUsed(so) == 0 {
        alifRustC_objects_setPopEmptyError();
        return core::ptr::null_mut();
    }
    let dummy = alifRustC_objects_setDummy();
    loop {
        let entry = alifRustC_objects_setEntry(table, idx);
        let key = alifRustC_objects_setEntryKey(entry);
        if !key.is_null() && key != dummy {
            alifRustC_objects_setEntrySetKey(entry, dummy);
            alifRustC_objects_setEntrySetHash(entry, -1);
            alifRustC_objects_setUsedSub(so);
            alifRustC_objects_setFingerSet(so, idx + 1);
            return key;
        }
        idx += 1;
        if idx > mask {
            idx = 0;
        }
    }
}

// ---- set: repr --------------------------------------------------------------
//
// `setRepr_lockHeld` was on the audit's "stays in C++" list with the reason "the repr
// re-entry guard". The guard is one call and the print is a list built from the table,
// so the body is here now. What stays in C++ is the critical section, because it is a
// macro over the object's own lock and the C++ keeps that shape at every other entry.

extern "C" {
    fn alifRustC_objects_setReprFormat(
        so: *mut c_void,
        inner: *mut c_void,
        kind: AlifIntT,
    ) -> *mut c_void;
    fn alifRustC_objects_sequenceList(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_objectRepr(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_uStrSubString(s: *mut c_void, a: AlifSizeT, b: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_uStrLength(s: *mut c_void) -> AlifSizeT;
}

/// The repr prints in **slot order, not insertion order**: it goes through a list built
/// from the table, strips the list's brackets, and formats the rest. That is what makes
/// `278_set_geometry_witness` able to see a resize.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setReprLockHeld(so: *mut c_void) -> *mut c_void {
    let status = alifRustC_objects_reprEnter(so);
    if status != 0 {
        if status < 0 {
            return core::ptr::null_mut();
        }
        // Already being printed further up the stack: `name(...)`, and no leave, because
        // the enter did not take.
        return alifRustC_objects_setReprFormat(so, core::ptr::null_mut(), 0);
    }

    // The empty set is `name()`, not `set()`, and it is answered before the list is built.
    if alifRustC_objects_setUsed(so) == 0 {
        alifRustC_objects_reprLeave(so);
        return alifRustC_objects_setReprFormat(so, core::ptr::null_mut(), 1);
    }

    let keys = alifRustC_objects_sequenceList(so);
    if keys.is_null() {
        alifRustC_objects_reprLeave(so);
        return core::ptr::null_mut();
    }
    let listrepr = alifRustC_objects_objectRepr(keys);
    alifRustC_objects_decref(keys);
    if listrepr.is_null() {
        alifRustC_objects_reprLeave(so);
        return core::ptr::null_mut();
    }
    // repr(keys)[1:-1]
    let tmp = alifRustC_objects_uStrSubString(
        listrepr,
        1,
        alifRustC_objects_uStrLength(listrepr) - 1,
    );
    alifRustC_objects_decref(listrepr);
    if tmp.is_null() {
        alifRustC_objects_reprLeave(so);
        return core::ptr::null_mut();
    }

    let result = alifRustC_objects_setReprFormat(so, tmp, 2);
    alifRustC_objects_decref(tmp);
    alifRustC_objects_reprLeave(so);
    result
}

// ---------------------------------------------------------------- bytes
//
// Fourth family. `benchmarks/eval/bytes-writer-checklist.md` is the reference for
// every line here: one line per field set, allocation, reference count and branch
// that can decline. The writer struct itself stays in C++ (C++ callers hold it on
// their stack frames) and Rust receives a pointer; the mirror below is `#[repr(C)]`
// with the same field order, and the layout is checked by the bridge at first use.

#[repr(C)]
pub struct AlifBytesWriter {
    pub buffer: *mut c_void,
    pub allocated: AlifSizeT,
    pub minSize: AlifSizeT,
    pub useByteArray: AlifIntT,
    pub overAllocate: AlifIntT,
    pub useSmallBuffer: AlifIntT,
    pub smallBuffer: [u8; 512],
}

/// `sizeof(writer->smallBuffer)`. The C++ sets `allocated` to this in `alloc`, and the
/// 512 boundary is where the storage shape changes, so it is one constant in one place.
const SMALL_BUFFER_LEN: AlifSizeT = 512;

extern "C" {
    fn alifRustC_objects_bytesEmpty() -> *mut c_void;
    fn alifRustC_objects_bytesCharSingleton(c: u8) -> *mut c_void;
    fn alifRustC_objects_bytesObjectSize() -> AlifSizeT;
    fn alifRustC_objects_bytesAllocObject(size: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_bytesNullTerminate(o: *mut c_void, size: AlifSizeT);
    fn alifRustC_objects_bytesAsStringRaw(o: *mut c_void) -> *mut u8;
    fn alifRustC_objects_byteArrayAsStringRaw(o: *mut c_void) -> *mut u8;
    fn alifRustC_objects_byteArrayFromStringAndSize(s: *const u8, size: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_byteArrayResize(o: *mut c_void, n: AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_bytesResize(o: *mut *mut c_void, n: AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_bytesClear(o: *mut *mut c_void);
    fn alifRustC_objects_bytesCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_bytesLen(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_bytesTypeError(o: *mut c_void);
    fn alifRustC_objects_bytesEmbeddedNullError();
    fn alifRustC_objects_bytesOverflowError(kind: AlifIntT);
    fn alifRustC_objects_bytesNegativeSizeError();
    fn alifRustC_objects_overAllocateFactor() -> AlifSizeT;
    fn alifRustC_objects_bytesHashField(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_bytesSetHashField(o: *mut c_void, v: AlifSizeT);
    fn alifRustC_objects_hashBuffer(p: *const u8, len: AlifSizeT) -> AlifSizeT;
    fn alifRustC_objects_uStrNew(size: AlifSizeT, maxchar: u32) -> *mut c_void;
    fn alifRustC_objects_uStr1ByteData(o: *mut c_void) -> *mut u8;
    fn alifRustC_objects_hexDigit(n: AlifIntT) -> u8;
    fn alifRustC_objects_bytesReprOverflowError();
    fn alifRustC_objects_indexCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_asSizeTIndex(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_errOccurred() -> AlifIntT;
    fn alifRustC_objects_longFromUnsignedChar(c: u8) -> *mut c_void;
    fn alifRustC_objects_sliceCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_emptyBytesConstant() -> *mut c_void;
    fn alifRustC_objects_bytesCheckExact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_bytesIndexOutOfRangeError();
    fn alifRustC_objects_bytesSubscriptTypeError(item: *mut c_void);
}

unsafe fn resizeFailed(w: *mut AlifBytesWriter) -> *mut c_void {
    alifRustObjects_bytesWriterDealloc(w);
    core::ptr::null_mut()
}

/// The current storage, whichever shape the writer is in.
unsafe fn writerAsString(w: *mut AlifBytesWriter) -> *mut u8 {
    if (*w).useSmallBuffer != 0 {
        (*w).smallBuffer.as_mut_ptr()
    } else if (*w).useByteArray != 0 {
        alifRustC_objects_byteArrayAsStringRaw((*w).buffer)
    } else {
        alifRustC_objects_bytesAsStringRaw((*w).buffer)
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesWriterInit(w: *mut AlifBytesWriter) {
    // The header only. `smallBuffer` is deliberately not zeroed: the C++ memsets up to
    // offsetof(smallBuffer), nothing reads it before writing it, and zeroing 512 bytes
    // per writer would be a cost the reference does not pay.
    core::ptr::write_bytes(
        w as *mut u8,
        0,
        core::mem::offset_of!(AlifBytesWriter, smallBuffer),
    );
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesWriterDealloc(w: *mut AlifBytesWriter) {
    alifRustC_objects_bytesClear(core::ptr::addr_of_mut!((*w).buffer));
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesWriterAlloc(
    w: *mut AlifBytesWriter,
    size: AlifSizeT,
) -> *mut c_void {
    (*w).useSmallBuffer = 1;
    (*w).allocated = SMALL_BUFFER_LEN;
    alifRustObjects_bytesWriterPrepare(w, (*w).smallBuffer.as_mut_ptr() as *mut c_void, size)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesWriterPrepare(
    w: *mut AlifBytesWriter,
    str_: *mut c_void,
    size: AlifSizeT,
) -> *mut c_void {
    if size == 0 {
        // No state change at all, so a zero-size write cannot cross the boundary.
        return str_;
    }
    if (*w).minSize > SIZET_MAX - size {
        alifRustObjects_bytesWriterDealloc(w);
        return core::ptr::null_mut();
    }
    let newMinSize = (*w).minSize + size;
    let mut s = str_;
    if newMinSize > (*w).allocated {
        s = alifRustObjects_bytesWriterResize(w, s, newMinSize);
    }
    // Assigned even when resize failed and returned null: the writer is already
    // deallocated there and the write is dead, but the reference assigns it and this
    // is not a cleanup target.
    (*w).minSize = newMinSize;
    s
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesWriterResize(
    w: *mut AlifBytesWriter,
    str_: *mut c_void,
    size: AlifSizeT,
) -> *mut c_void {
    let mut allocated = size;
    let factor = alifRustC_objects_overAllocateFactor();
    if (*w).overAllocate != 0 && allocated <= SIZET_MAX - allocated / factor {
        allocated += allocated / factor;
    }

    // Taken before the shape changes: it is the offset inside the old storage.
    let start = writerAsString(w);
    let pos = (str_ as *mut u8).offset_from(start) as AlifSizeT;

    if (*w).useSmallBuffer == 0 {
        if (*w).useByteArray != 0 {
            if alifRustC_objects_byteArrayResize((*w).buffer, allocated) != 0 {
                return resizeFailed(w);
            }
        } else if alifRustC_objects_bytesResize(core::ptr::addr_of_mut!((*w).buffer), allocated) != 0 {
            return resizeFailed(w);
        }
    } else {
        // The boundary crossing: inline buffer -> object. The new object is owned by
        // `buffer` and carries no extra reference; the inline buffer is not freed.
        let obj = if (*w).useByteArray != 0 {
            alifRustC_objects_byteArrayFromStringAndSize(core::ptr::null(), allocated)
        } else {
            alifRustObjects_bytesFromStringAndSize(core::ptr::null(), allocated)
        };
        if obj.is_null() {
            return resizeFailed(w);
        }
        (*w).buffer = obj;
        if pos != 0 {
            let dest = if (*w).useByteArray != 0 {
                alifRustC_objects_byteArrayAsStringRaw(obj)
            } else {
                alifRustC_objects_bytesAsStringRaw(obj)
            };
            core::ptr::copy_nonoverlapping((*w).smallBuffer.as_ptr(), dest, pos as usize);
        }
        (*w).useSmallBuffer = 0;
    }
    (*w).allocated = allocated;
    writerAsString(w).offset(pos as isize) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesWriterFinish(
    w: *mut AlifBytesWriter,
    str_: *mut c_void,
) -> *mut c_void {
    let start = writerAsString(w);
    let size = (str_ as *mut u8).offset_from(start) as AlifSizeT;

    if size == 0 && (*w).useByteArray == 0 {
        alifRustC_objects_bytesClear(core::ptr::addr_of_mut!((*w).buffer));
        // Borrowed, not a new reference - the only return from `finish` that is.
        return alifRustC_objects_bytesEmpty();
    }
    if (*w).useSmallBuffer != 0 {
        return if (*w).useByteArray != 0 {
            alifRustC_objects_byteArrayFromStringAndSize((*w).smallBuffer.as_ptr(), size)
        } else {
            alifRustObjects_bytesFromStringAndSize((*w).smallBuffer.as_ptr(), size)
        };
    }

    let mut result = (*w).buffer;
    (*w).buffer = core::ptr::null_mut(); // ownership transfer
    if size != (*w).allocated {
        if (*w).useByteArray != 0 {
            if alifRustC_objects_byteArrayResize(result, size) != 0 {
                alifRustC_objects_bytesClear(&mut result);
                return core::ptr::null_mut();
            }
        } else if alifRustC_objects_bytesResize(&mut result, size) != 0 {
            return core::ptr::null_mut();
        }
    }
    result
}

/// `_alifBytes_fromSize`: the allocation every bytes value goes through.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesFromSize(
    size: AlifSizeT,
    useCalloc: AlifIntT,
) -> *mut c_void {
    if size == 0 {
        return alifRustC_objects_bytesEmpty();
    }
    if size > SIZET_MAX - alifRustC_objects_bytesObjectSize() {
        alifRustC_objects_bytesOverflowError(0);
        return core::ptr::null_mut();
    }
    // Both `useCalloc` branches take the same allocation: the calloc is a "need
    // review" comment in the reference. The only difference is the terminating NUL.
    let op = alifRustC_objects_bytesAllocObject(size);
    if op.is_null() {
        return core::ptr::null_mut(); // no exception set, as in the reference
    }
    if useCalloc == 0 {
        alifRustC_objects_bytesNullTerminate(op, size);
    }
    op
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesFromStringAndSize(
    s: *const u8,
    size: AlifSizeT,
) -> *mut c_void {
    if size < 0 {
        alifRustC_objects_bytesNegativeSizeError();
        return core::ptr::null_mut();
    }
    if size == 1 && !s.is_null() {
        return alifRustC_objects_bytesCharSingleton(*s);
    }
    if size == 0 {
        return alifRustC_objects_bytesEmpty();
    }
    let op = alifRustObjects_bytesFromSize(size, 0);
    if op.is_null() || s.is_null() {
        return op;
    }
    core::ptr::copy_nonoverlapping(s, alifRustC_objects_bytesAsStringRaw(op), size as usize);
    op
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesFromString(s: *const u8) -> *mut c_void {
    let size = core::ffi::CStr::from_ptr(s as *const core::ffi::c_char)
        .to_bytes()
        .len() as AlifSizeT;
    if size > SIZET_MAX - alifRustC_objects_bytesObjectSize() {
        alifRustC_objects_bytesOverflowError(1);
        return core::ptr::null_mut();
    }
    if size == 0 {
        return alifRustC_objects_bytesEmpty();
    }
    if size == 1 {
        return alifRustC_objects_bytesCharSingleton(*s);
    }
    // Allocates directly, not through fromSize, and copies size + 1: the terminator
    // comes from the source string.
    let op = alifRustC_objects_bytesAllocObject(size);
    if op.is_null() {
        return core::ptr::null_mut();
    }
    core::ptr::copy_nonoverlapping(s, alifRustC_objects_bytesAsStringRaw(op), size as usize + 1);
    op
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesAsStringAndSize(
    o: *mut c_void,
    strOut: *mut *mut u8,
    lenOut: *mut AlifSizeT,
) -> AlifIntT {
    if strOut.is_null() {
        return -1; // no exception set, as in the reference
    }
    if alifRustC_objects_bytesCheck(o) == 0 {
        alifRustC_objects_bytesTypeError(o);
        return -1;
    }
    let s = alifRustC_objects_bytesAsStringRaw(o);
    *strOut = s;
    if !lenOut.is_null() {
        *lenOut = alifRustC_objects_bytesLen(o);
    } else {
        // The caller is about to treat the buffer as a C string, so an embedded null
        // is refused here and only here.
        let n = core::ffi::CStr::from_ptr(s as *const core::ffi::c_char)
            .to_bytes()
            .len() as AlifSizeT;
        if n != alifRustC_objects_bytesLen(o) {
            alifRustC_objects_bytesEmbeddedNullError();
            return -1;
        }
    }
    0
}

/// `bytes_length`. No reference count, no allocation: the size in the object header.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesLength(o: *mut c_void) -> AlifSizeT {
    alifRustC_objects_bytesLen(o)
}

/// `bytes_compareEq`: 1 when the two are byte-identical, 0 otherwise.
///
/// The reference compares `val[0]` first and then `memcmp`s the whole range. On equal
/// lengths that first byte is inside the range `memcmp` reads anyway, so this is the
/// byte loop alone - and the loop covers the empty case, where `val[0]` is the
/// terminator on both sides.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesCompareEq(
    a: *mut c_void,
    b: *mut c_void,
) -> AlifIntT {
    let len = alifRustC_objects_bytesLen(a);
    if alifRustC_objects_bytesLen(b) != len {
        return 0;
    }
    let pa = alifRustC_objects_bytesAsStringRaw(a);
    let pb = alifRustC_objects_bytesAsStringRaw(b);
    let mut i: AlifSizeT = 0;
    while i < len {
        if *pa.offset(i as isize) != *pb.offset(i as isize) {
            return 0;
        }
        i += 1;
    }
    1
}

/// `bytes_hash`: the cached hash, computed once and written back.
///
/// The cache field starts at -1 and is the object's own storage, so a second call
/// reads it instead of rehashing. The write-back is the whole point of the function.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesHash(o: *mut c_void) -> AlifSizeT {
    let mut h = alifRustC_objects_bytesHashField(o);
    if h == -1 {
        h = alifRustC_objects_hashBuffer(
            alifRustC_objects_bytesAsStringRaw(o),
            alifRustC_objects_bytesLen(o),
        );
        alifRustC_objects_bytesSetHashField(o, h);
    }
    h
}

/// `alifBytes_repr`: `b'...'` with the quoting rules the reference uses.
///
/// Two passes over the value, exactly as the reference: the first counts the output
/// size (quotes are escaped only when the quote character is the one chosen), the
/// second writes it. The quote is `'` unless smart quotes are on, there is a single
/// quote in the value and no double quote - then it flips to `"`, which is why the
/// first pass has to count single quotes twice in the escape term.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesRepr(
    o: *mut c_void,
    smartquotes: AlifIntT,
) -> *mut c_void {
    let length = alifRustC_objects_bytesLen(o);
    let s = alifRustC_objects_bytesAsStringRaw(o);

    let mut newsize: AlifSizeT = 3; // b''
    let mut squotes: AlifSizeT = 0;
    let mut dquotes: AlifSizeT = 0;
    let mut i: AlifSizeT = 0;
    while i < length {
        let c = *s.offset(i as isize);
        let incr: AlifSizeT = match c {
            b'\'' => {
                squotes += 1;
                1
            }
            b'"' => {
                dquotes += 1;
                1
            }
            b'\\' | b'\t' | b'\n' | b'\r' => 2,
            _ => {
                if c < b' ' || c >= 0x7f {
                    4
                } else {
                    1
                }
            }
        };
        if newsize > SIZET_MAX - incr {
            alifRustC_objects_bytesReprOverflowError();
            return core::ptr::null_mut();
        }
        newsize += incr;
        i += 1;
    }

    let mut quote: u8 = b'\'';
    if smartquotes != 0 && squotes != 0 && dquotes == 0 {
        quote = b'"';
    }
    if squotes != 0 && quote == b'\'' {
        if newsize > SIZET_MAX - squotes {
            alifRustC_objects_bytesReprOverflowError();
            return core::ptr::null_mut();
        }
        newsize += squotes;
    }

    let v = alifRustC_objects_uStrNew(newsize, 127);
    if v.is_null() {
        return core::ptr::null_mut();
    }
    let mut p = alifRustC_objects_uStr1ByteData(v);
    *p = b'b';
    *p.add(1) = quote;
    p = p.add(2);

    i = 0;
    while i < length {
        let c = *s.offset(i as isize);
        if c == quote || c == b'\\' {
            *p = b'\\';
            *p.add(1) = c;
            p = p.add(2);
        } else if c == b'\t' {
            *p = b'\\';
            *p.add(1) = b't';
            p = p.add(2);
        } else if c == b'\n' {
            *p = b'\\';
            *p.add(1) = b'n';
            p = p.add(2);
        } else if c == b'\r' {
            *p = b'\\';
            *p.add(1) = b'r';
            p = p.add(2);
        } else if c < b' ' || c >= 0x7f {
            *p = b'\\';
            *p.add(1) = b'x';
            *p.add(2) = alifRustC_objects_hexDigit(((c & 0xf0) >> 4) as AlifIntT);
            *p.add(3) = alifRustC_objects_hexDigit((c & 0x0f) as AlifIntT);
            p = p.add(4);
        } else {
            *p = c;
            p = p.add(1);
        }
        i += 1;
    }
    *p = quote;
    v
}

/// `bytes_subscript`: one index, or a slice.
///
/// The index path returns a fresh int for one byte; the slice path has three shapes,
/// and the two shortcuts in it are the reference's: an empty slice returns the empty
/// singleton **borrowed**, and a whole-value slice of an exact bytes returns `self`
/// with a new reference. The stepped path allocates the result first and fills it
/// byte by byte, because the indices are not contiguous.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesSubscript(
    op: *mut c_void,
    item: *mut c_void,
) -> *mut c_void {
    let len = alifRustC_objects_bytesLen(op);

    if alifRustC_objects_indexCheck(item) != 0 {
        let mut i = alifRustC_objects_asSizeTIndex(item);
        if i == -1 && alifRustC_objects_errOccurred() != 0 {
            return core::ptr::null_mut();
        }
        if i < 0 {
            i += len;
        }
        if i < 0 || i >= len {
            alifRustC_objects_bytesIndexOutOfRangeError();
            return core::ptr::null_mut();
        }
        let c = *alifRustC_objects_bytesAsStringRaw(op).offset(i as isize);
        return alifRustC_objects_longFromUnsignedChar(c);
    }

    if alifRustC_objects_sliceCheck(item) == 0 {
        alifRustC_objects_bytesSubscriptTypeError(item);
        return core::ptr::null_mut();
    }

    let mut start: AlifSizeT = 0;
    let mut stop: AlifSizeT = 0;
    let mut step: AlifSizeT = 0;
    if alifRustObjects_sliceUnpack(item, &mut start, &mut stop, &mut step) < 0 {
        return core::ptr::null_mut();
    }
    let slicelength = alifRustObjects_sliceAdjustIndices(len, &mut start, &mut stop, step);

    if slicelength <= 0 {
        return alifRustC_objects_emptyBytesConstant();
    }
    if start == 0 && step == 1 && slicelength == len && alifRustC_objects_bytesCheckExact(op) != 0 {
        return alifRustC_objects_newref(op);
    }
    if step == 1 {
        return alifRustObjects_bytesFromStringAndSize(
            alifRustC_objects_bytesAsStringRaw(op).offset(start as isize),
            slicelength,
        );
    }

    let source = alifRustC_objects_bytesAsStringRaw(op);
    let result = alifRustObjects_bytesFromStringAndSize(core::ptr::null(), slicelength);
    if result.is_null() {
        return core::ptr::null_mut();
    }
    let dest = alifRustC_objects_bytesAsStringRaw(result);
    let mut cur = start;
    let mut i: AlifSizeT = 0;
    while i < slicelength {
        *dest.offset(i as isize) = *source.offset(cur as isize);
        cur += step;
        i += 1;
    }
    result
}

// ---------------------------------------------------------------- AlifObject
//
// The first set of the refcount family, and the only one that touches no refcount
// decision: initialisation. `benchmarks/eval/alifobject-init-checklist.md` is the
// contract, including the line it records as unobservable in this tree - the type's
// own reference count, which is carried here verbatim because no program in the
// corpus can tell whether it is there, and deleting it as dead code would be wrong.

extern "C" {
    fn alifRustC_objects_setType(op: *mut c_void, tp: *mut c_void);
    fn alifRustC_objects_incRefType(tp: *mut c_void);
    fn alifRustC_objects_newReference(op: *mut c_void);
    fn alifRustC_objects_setSize(op: *mut c_void, size: AlifSizeT);
    fn alifRustC_objects_objectSize(tp: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_objAlloc(size: AlifSizeT) -> *mut c_void;
}

/// `alifObject_init`: a null object comes back null with **no exception set** - the
/// reference's `alifErr_noMemory` is commented out - so the caller sees a null, not a
/// MemoryError. Kept identical on purpose.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_objectInit(
    op: *mut c_void,
    tp: *mut c_void,
) -> *mut c_void {
    if op.is_null() {
        return core::ptr::null_mut();
    }
    alifRustC_objects_setType(op, tp);
    // The type's own reference count. Only heap types move here, and no program in the
    // corpus can observe the difference (see the checklist) - so this line is carried
    // verbatim and is not provable by the gate.
    alifRustC_objects_incRefType(tp);
    alifRustC_objects_newReference(op);
    op
}

/// `alifObject_initVar`: the same, then the var-object size, which is written after the
/// reference count is already 1.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_objectInitVar(
    op: *mut c_void,
    tp: *mut c_void,
    size: AlifSizeT,
) -> *mut c_void {
    if op.is_null() {
        return core::ptr::null_mut();
    }
    alifRustObjects_objectInit(op, tp);
    alifRustC_objects_setSize(op, size);
    op
}

/// `alifObject_new`: allocate, then the same initialisation. Allocation failure returns
/// null with no exception, as in the reference.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_objectNew(tp: *mut c_void) -> *mut c_void {
    let op = alifRustC_objects_objAlloc(alifRustC_objects_objectSize(tp));
    if op.is_null() {
        return core::ptr::null_mut();
    }
    alifRustObjects_objectInit(op, tp)
}

// The increment side: `new_reference` and its two public aliases.
//
// Six field writes and a tracer hook, and about 600,000 calls per corpus. There is no
// branch to hide in and no output to compare, so the evidence for this function is not
// the gate alone - it is the gate plus a call-count instrument run before and after,
// and a sabotage that makes a fresh object look alive or dead.
//
// `refLocal = 1` is the reference the caller now owns: a port that leaves it at zero
// frees the object on its first decref, and a port that writes it twice leaks.

extern "C" {
    fn alifRustC_objects_threadID() -> usize;
    fn alifRustC_objects_setThreadID(op: *mut c_void, id: usize);
    fn alifRustC_objects_setPadding(op: *mut c_void);
    fn alifRustC_objects_setMutexZero(op: *mut c_void);
    fn alifRustC_objects_setGCBitsZero(op: *mut c_void);
    fn alifRustC_objects_setRefLocal(op: *mut c_void, v: u32);
    fn alifRustC_objects_setRefShared(op: *mut c_void, v: AlifSizeT);
    fn alifRustC_objects_refTraceCreate(op: *mut c_void);
}

/// The OS thread pointer, read the way the reference reads it: fs:0 on x86_64 Linux.
/// Everywhere else it falls back to the bridge, which is one call and the same value.
#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
#[inline(always)]
unsafe fn threadID() -> usize {
    let r: usize;
    core::arch::asm!("mov {}, qword ptr fs:[0]", out(reg) r, options(nostack, readonly, preserves_flags));
    r
}

#[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
#[inline(always)]
unsafe fn threadID() -> usize {
    alifRustC_objects_threadID()
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_newReference(op: *mut c_void) {
    let o = op as *mut AlifObjectMirror;
    (*o).threadID = threadID();
    (*o).padding = 0;
    (*o).mutexBits = 0;
    (*o).gcBits = 0;
    (*o).refLocal = 1;
    (*o).refShared = 0;
    if !REF_TRACER
        .load(core::sync::atomic::Ordering::Relaxed)
        .is_null()
    {
        alifRustC_objects_refTraceCreate(op);
    }
}

// The hash dispatcher. The work is in each type's own `hash` slot; what moves here is
// the order the reference asks in: slot if present, else ready the type and ask again,
// else the not-implemented error. 823 programs reach it and the call count is 230,000,
// so this is a dispatcher on a hot path rather than a leaf.
extern "C" {
    fn alifRustC_objects_typeOf(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_typeHashSlot(tp: *mut c_void) -> *const c_void;
    fn alifRustC_objects_callHash(tp: *mut c_void, o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_typeIsReady(tp: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_typeReady(tp: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_hashNotImplemented(o: *mut c_void) -> AlifSizeT;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_objectHash(v: *mut c_void) -> AlifSizeT {
    let tp = alifRustC_objects_typeOf(v);
    if !alifRustC_objects_typeHashSlot(tp).is_null() {
        return alifRustC_objects_callHash(tp, v);
    }
    // Not ready yet: ready it and ask once more. A type that is readied here can gain a
    // hash slot, and a type that cannot be readied reports its own failure as -1.
    if alifRustC_objects_typeIsReady(tp) == 0 {
        if alifRustC_objects_typeReady(tp) < 0 {
            return -1;
        }
        if !alifRustC_objects_typeHashSlot(tp).is_null() {
            return alifRustC_objects_callHash(tp, v);
        }
    }
    alifRustC_objects_hashNotImplemented(v)
}

// repr and str: two dispatchers that look alike and are not.
//
// benchmarks/eval/alifobject-repr-checklist.md is the contract. The three differences that
// are behaviour, not style: an exact text returns itself with a new reference before any
// slot is consulted; a missing str slot falls back to repr, not to a placeholder; and the
// recursion guard must be left on every path out, including the one that returns null.

extern "C" {
    fn alifRustC_objects_uStrFromCStr(s: *const u8) -> *mut c_void;
    fn alifRustC_objects_uStrFromObjectAddress(tp: *mut c_void, v: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_enterRecursive(kind: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_leaveRecursive();
    fn alifRustC_objects_typeReprSlot(tp: *mut c_void) -> *const c_void;
    fn alifRustC_objects_callRepr(tp: *mut c_void, v: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_typeStrSlot(tp: *mut c_void) -> *const c_void;
    fn alifRustC_objects_callStr(tp: *mut c_void, v: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_isUStr(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_reprResultTypeError(res: *mut c_void);
    fn alifRustC_objects_strResultTypeError(res: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_objectRepr(v: *mut c_void) -> *mut c_void {
    if v.is_null() {
        return alifRustC_objects_uStrFromCStr(b"<nullptr>\0".as_ptr());
    }
    let tp = alifRustC_objects_typeOf(v);
    if alifRustC_objects_typeReprSlot(tp).is_null() {
        // The placeholder carries the object's address, so its text differs per run. It is
        // kept in C++ so the format string is not duplicated across two languages.
        return alifRustC_objects_uStrFromObjectAddress(tp, v);
    }
    if alifRustC_objects_enterRecursive(0) != 0 {
        return core::ptr::null_mut();
    }
    let res = alifRustC_objects_callRepr(tp, v);
    // Left before any return: a raised depth counter makes every later call in this thread
    // fail, which looks like an unrelated bug much later.
    alifRustC_objects_leaveRecursive();
    if res.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustC_objects_isUStr(res) == 0 {
        alifRustC_objects_reprResultTypeError(res);
        alifRustC_objects_decref(res);
        return core::ptr::null_mut();
    }
    res
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_objectStr(v: *mut c_void) -> *mut c_void {
    if v.is_null() {
        return alifRustC_objects_uStrFromCStr(b"<nullptr>\0".as_ptr());
    }
    if alifRustC_objects_isExactUStr(v) != 0 {
        // An exact text is its own string: a new reference, no slot, no copy.
        return alifRustC_objects_newref(v);
    }
    let tp = alifRustC_objects_typeOf(v);
    if alifRustC_objects_typeStrSlot(tp).is_null() {
        return alifRustObjects_objectRepr(v);
    }
    if alifRustC_objects_enterRecursive(1) != 0 {
        return core::ptr::null_mut();
    }
    let res = alifRustC_objects_callStr(tp, v);
    alifRustC_objects_leaveRecursive();
    if res.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustC_objects_isUStr(res) == 0 {
        alifRustC_objects_strResultTypeError(res);
        alifRustC_objects_decref(res);
        return core::ptr::null_mut();
    }
    res
}

// ---------------------------------------------------------------- the AlifMemory mirror
//
// The allocator's state is a C++ class (`AlifMemory _alifMem_`) that every allocation reads
// and writes: frag index, the fragment block, the free-segment list, the block pointers and
// the two counters. Rust cannot reach it field by field through bridges at the rate the
// allocator is called, so it gets a mirror here - and a mirror is only safe if its offsets
// are checked against the C++ ones at startup, which is what `memoryLayoutCheck` does.
//
// An assertion that has never fired has not been checked: it was broken deliberately once
// (see benchmarks/eval/alifmemory-mirror.md) and the failure was the expected one.

extern "C" {
    fn alifRustC_objects_memoryLayout(out: *mut usize);
}

/// Returns 0 when the mirror matches the C++ layout, or the 1-based index of the first field
/// that does not. Called once at memory init, so a mismatch stops every program at startup
/// rather than corrupting the heap later.
/// `TypeObject.cpp`: `_alifType_name` and the two `__اسم__` getters. The offsets come from
/// `offsetof` on the C++ side at init, so there is nothing to mirror and nothing to drift -
/// the number is produced by the compiler that lays out the struct.
extern "C" {
    fn alifRustC_objects_typeOffsets(out: *mut usize);
    fn alifRustC_incref(o: *mut c_void);
}

static TYPE_NAME_OFF: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static TYPE_FLAGS_OFF: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static HEAP_NAME_OFF: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static HEAP_QUALNAME_OFF: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
static HEAPTYPE_FLAG: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_typeInit() -> AlifIntT {
    let mut c = [0usize; 5];
    alifRustC_objects_typeOffsets(c.as_mut_ptr());
    TYPE_NAME_OFF.store(c[0], core::sync::atomic::Ordering::Relaxed);
    TYPE_FLAGS_OFF.store(c[1], core::sync::atomic::Ordering::Relaxed);
    HEAP_NAME_OFF.store(c[2], core::sync::atomic::Ordering::Relaxed);
    HEAP_QUALNAME_OFF.store(c[3], core::sync::atomic::Ordering::Relaxed);
    HEAPTYPE_FLAG.store(c[4], core::sync::atomic::Ordering::Relaxed);
    0
}

/// `_alifType_name`: the part of the name after the last dot, or the whole name when there
/// is none. The C++ used `strrchr`; walking the string once backwards gives the same answer
/// without needing a libc call.
#[no_mangle]
pub unsafe extern "C" fn alifRustType_nameOf(tp: *mut u8) -> *const u8 {
    let name = *(tp.add(TYPE_NAME_OFF.load(core::sync::atomic::Ordering::Relaxed))
        as *const *const u8);
    let mut end = 0usize;
    while *name.add(end) != 0 {
        end += 1;
    }
    let mut i = end;
    while i > 0 {
        i -= 1;
        if *name.add(i) == b'.' {
            return name.add(i + 1);
        }
    }
    name
}

/// The two `__اسم__` getters share their shape: a heap type owns a name object and hands
/// back a new reference to it; a static type builds one from the C string.
#[inline(always)]
unsafe fn typeNameOrQualName(tp: *mut u8, off: usize) -> *mut c_void {
    let flags = *(tp.add(TYPE_FLAGS_OFF.load(core::sync::atomic::Ordering::Relaxed))
        as *const u32);
    if flags as usize & HEAPTYPE_FLAG.load(core::sync::atomic::Ordering::Relaxed) != 0 {
        let o = *(tp.add(off) as *const *mut c_void);
        alifRustC_incref(o);
        return o;
    }
    // c_char is i8 on x86_64 linux and u8 on aarch64-android: the cast must name
    // c_char, not i8, or the android build fails with E0308 (measured on CI,
    // "expected raw pointer *const u8, found raw pointer *const i8").
    alifRustC_objects_uStrFromString(alifRustType_nameOf(tp) as *const core::ffi::c_char)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustType_name(tp: *mut u8) -> *mut c_void {
    typeNameOrQualName(tp, HEAP_NAME_OFF.load(core::sync::atomic::Ordering::Relaxed))
}

#[no_mangle]
pub unsafe extern "C" fn alifRustType_qualname(tp: *mut u8) -> *mut c_void {
    typeNameOrQualName(tp, HEAP_QUALNAME_OFF.load(core::sync::atomic::Ordering::Relaxed))
}

/// `BoolObject.cpp`: the smallest complete type, and the one with no allocation in it at
/// all - the two values are singletons, so this slice needs no allocator and no bridge on a
/// hot path. What stays in C++ is `bool_vectorCall`, which is argument parsing
/// (`_ALIFARG_*` and `ALIFVECTORCALL_NARGS`) rather than type semantics; that belongs with
/// the argument helpers, not here.
extern "C" {
    fn alifRustC_bool_trueObj() -> *mut c_void;
    fn alifRustC_bool_falseObj() -> *mut c_void;
    fn alifRustC_bool_strTrue() -> *mut c_void;
    fn alifRustC_bool_strFalse() -> *mut c_void;
    fn alifRustC_bool_type() -> *mut c_void;
    fn alifRustC_bool_longOp(a: *mut c_void, b: *mut c_void, op: AlifIntT) -> *mut c_void;
}

#[inline(always)]
unsafe fn isBool(o: *mut c_void) -> bool {
    (*(o as *mut AlifObjectMirror)).tp == alifRustC_bool_type()
}

/// `bool_repr`: the two values are the only ones this type owns, so the representation is a
/// constant, not a conversion.
#[no_mangle]
pub unsafe extern "C" fn alifRustBool_repr(o: *mut c_void) -> *mut c_void {
    if o == alifRustC_bool_trueObj() {
        alifRustC_bool_strTrue()
    } else {
        alifRustC_bool_strFalse()
    }
}

/// `alifBool_fromLong`: truthiness already decided by the caller, so this only picks the
/// singleton. No allocation, which is why the allocator slice does not block this one.
#[no_mangle]
pub unsafe extern "C" fn alifRustBool_fromLong(ok: isize) -> *mut c_void {
    if ok != 0 {
        alifRustC_bool_trueObj()
    } else {
        alifRustC_bool_falseObj()
    }
}

/// The three logical operators share one shape: if either operand is not a bool, the answer
/// belongs to the long type's number methods; otherwise it is the singleton for the result.
#[inline(always)]
unsafe fn boolOp(a: *mut c_void, b: *mut c_void, op: AlifIntT) -> *mut c_void {
    if !isBool(a) || !isBool(b) {
        return alifRustC_bool_longOp(a, b, op);
    }
    let at = a == alifRustC_bool_trueObj();
    let bt = b == alifRustC_bool_trueObj();
    let r = match op {
        0 => at & bt,
        1 => at | bt,
        _ => at ^ bt,
    };
    alifRustBool_fromLong(r as isize)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustBool_and(a: *mut c_void, b: *mut c_void) -> *mut c_void {
    boolOp(a, b, 0)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustBool_or(a: *mut c_void, b: *mut c_void) -> *mut c_void {
    boolOp(a, b, 1)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustBool_xor(a: *mut c_void, b: *mut c_void) -> *mut c_void {
    boolOp(a, b, 2)
}

/// The object header, mirrored. Same rule as the allocator's: repr(C) over exactly the
/// C++ field order, offsets asserted at startup, direct writes afterwards. Eight crossings
/// per reference increment became none, which is what the 11% regression was.
extern "C" {
    fn alifRustC_objects_objectLayout(out: *mut usize);
    fn alifRustC_objects_refTracerFunc() -> *const c_void;
}

/// The tracer is read once, at init: nothing in this tree installs one, so the per-call
/// check is a null compare and the hook stays in the contract without sitting on the hot path.
static REF_TRACER: core::sync::atomic::AtomicPtr<c_void> =
    core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_refTracerInit() -> AlifIntT {
    REF_TRACER.store(
        alifRustC_objects_refTracerFunc() as *mut c_void,
        core::sync::atomic::Ordering::Relaxed,
    );
    0
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_memoryLayoutCheck() -> AlifIntT {
    let mut got = [0usize; 10];
    alifRustC_objects_memoryLayout(got.as_mut_ptr());

    let want: [usize; 10] = [
        core::mem::size_of::<AlifMemoryMirror>(),
        core::mem::offset_of!(AlifMemoryMirror, fragIdx),
        core::mem::offset_of!(AlifMemoryMirror, fragMem),
        core::mem::offset_of!(AlifMemoryMirror, curSegIdx),
        core::mem::offset_of!(AlifMemoryMirror, freedSegms),
        core::mem::offset_of!(AlifMemoryMirror, freeBlocksNum),
        core::mem::offset_of!(AlifMemoryMirror, headBlock),
        core::mem::offset_of!(AlifMemoryMirror, currentBlock),
        core::mem::offset_of!(AlifMemoryMirror, rawAllocSize),
        core::mem::offset_of!(AlifMemoryMirror, objNums),
    ];

    let mut i = 0;
    while i < 10 {
        if got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }

    // The object header, same mechanism, its own index range so the message says which.
    let mut ogot = [0usize; 8];
    alifRustC_objects_objectLayout(ogot.as_mut_ptr());
    let owant: [usize; 8] = [
        core::mem::size_of::<AlifObjectMirror>(),
        core::mem::offset_of!(AlifObjectMirror, threadID),
        core::mem::offset_of!(AlifObjectMirror, padding),
        core::mem::offset_of!(AlifObjectMirror, mutexBits),
        core::mem::offset_of!(AlifObjectMirror, gcBits),
        core::mem::offset_of!(AlifObjectMirror, refLocal),
        core::mem::offset_of!(AlifObjectMirror, refShared),
        core::mem::offset_of!(AlifObjectMirror, tp),
    ];
    let mut j = 0;
    while j < 8 {
        if ogot[j] != owant[j] {
            return (j as AlifIntT) + 11;
        }
        j += 1;
    }

    // The digit shift, from `LongIntRepr.h`. A constant that exists twice must be checked, or
    // it is two constants that will drift apart silently - index 19 so the message names it.
    if !long::layoutCheck() {
        return 19;
    }

    // The cell, its own index range again.
    let cellBad = cell::layoutMismatch();
    if cellBad != 0 {
        return cellBad + 20;
    }

    // The line-table range and the size of a code unit.
    let rangeBad = code::rangeLayoutMismatch();
    if rangeBad != 0 {
        return rangeBad + 30;
    }

    // The base-exception struct, indices 40-47: this lane's own range.
    let excBad = exceptions::layoutCheck();
    if excBad != 0 {
        return excBad + 40;
    }
    if code::unitSizeMismatch() != 0 {
        return 40;
    }

    // The code object itself, the biggest mirror in this crate.
    let codeObjBad = code::objectLayoutMismatch();
    if codeObjBad != 0 {
        return codeObjBad + 50;
    }
    // The hash constants, same rule, indices 20-21 from the lane's own module.
    if let bad = long_numeric::layoutCheck() {
        if bad != 0 {
            return bad;
        }
    }

    // The code constructor the code object is built from.
    let ctorBad = code::ctorLayoutMismatch();
    if ctorBad != 0 {
        return ctorBad + 90;
    }

    // The builtin function, method and method-definition shapes.
    let methBad = method::layoutMismatch();
    if methBad != 0 {
        return methBad + 200;
    }

    // The descriptor shapes.
    let descrBad = descr::layoutMismatch();
    if descrBad != 0 {
        return descrBad + 220;
    }

    // The property descriptor shape.
    let propBad = descr::propertyLayoutMismatch();
    if propBad != 0 {
        return propBad + 240;
    }
    0
}
// ---------------------------------------------------------------- the error state
//
// The first slice of the errors family: the raised exception itself, which is one
// pointer on the thread (`currentException`). Not the hot check - that one is
// `_alifErr_occurred`, a two-load header inline that stays inline, and porting it
// would add a call to every error test in the interpreter. These two functions are
// out-of-line and reached a few dozen times in the tree, so the crossings here cost
// nothing measurable.
//
// `_alifErr_setRaisedException` drops the reference it replaces; leaving that out
// leaks an exception object per raise, which no program can see and a leak check
// would.

extern "C" {
    fn alifRustC_err_currentException(thread: *mut c_void) -> *mut c_void;
    fn alifRustC_err_setCurrentException(thread: *mut c_void, exc: *mut c_void);
}

/// `_alifErr_getRaisedException`: take the raised exception and clear the slot, so the
/// caller owns the only reference to it.
#[no_mangle]
pub unsafe extern "C" fn alifRustErr_getRaisedException(thread: *mut c_void) -> *mut c_void {
    let exc = alifRustC_err_currentException(thread);
    alifRustC_err_setCurrentException(thread, core::ptr::null_mut());
    exc
}

/// `_alifErr_setRaisedException`: install a new exception and release the one it
/// replaces. The new reference is the caller's; this function does not add one.
#[no_mangle]
pub unsafe extern "C" fn alifRustErr_setRaisedException(thread: *mut c_void, exc: *mut c_void) {
    let old = alifRustC_err_currentException(thread);
    alifRustC_err_setCurrentException(thread, exc);
    if !old.is_null() {
        alifRustC_objects_decref(old);
    }
}

// ---------------------------------------------------------------- the AST mirror
//
// A node is not an AlifObject: `alifAST_name` allocates it with `alifASTMem_malloc`, with
// no reference count and no type slot, so the AlifObject mirror does not carry it. The
// mirror below is generated from AlifCore_AST.h by scripts/ast_mirror_gen.py, because a
// hand-written offset list drifts the first time the header changes and a stale assertion
// that still passes is worse than none. Every offset it believes is compared against the
// C++ `offsetof` list at memory init.
//
// The union widths (EXPR_UNION_BYTES, STMT_UNION_BYTES) are the C++ sizes on this tree. It is not trusted:
// offset 0 of the generated list is sizeof(Expr), so a union of the wrong width fails the
// check at startup instead of corrupting the arena later.

include!("ast_mirror_gen.rs");

extern "C" {
    fn alifRustC_astLayout(out: *mut usize);
}

/// 0 when the mirror matches the C++ layout, otherwise the 1-based index of the first
/// offset that disagrees. Called once at memory init; a mismatch stops every program at
/// startup and names the field, so a wrong mirror reads as a wrong mirror.
#[no_mangle]
pub unsafe extern "C" fn alifRustAST_layoutCheck() -> AlifIntT {
    let want = ast_mirror_offsets();
    let mut got = [0usize; AST_LAYOUT_FIELDS];
    alifRustC_astLayout(got.as_mut_ptr());
    let mut i = 0;
    while i < AST_LAYOUT_FIELDS {
        if got[i] != want[i] {
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    0
}

mod dict;

mod abstractObj;

mod long_arith;
mod import_;

// ===== عدّ المراجع: alif_decRefSharedDebug =====
// الثوابت من الترويسة: ALIF_REF_SHARED_SHIFT=2 (RefCount.h:16)،
// ALIF_REF_MAYBE_WEAKREF=0x1 (:20)، ALIF_REF_QUEUED=0x2 (:21)، ALIF_REF_MERGED=0x3 (:22).
const ALIF_REF_SHARED_SHIFT: i64 = 2;
const ALIF_REF_MAYBE_WEAKREF: i64 = 0x1;
const ALIF_REF_QUEUED: i64 = 0x2;
const ALIF_REF_MERGED: i64 = 0x3;

extern "C" {
    fn alifRustObjects_queueObject(o: *mut c_void);
    fn alifRustObjects_dealloc(o: *mut c_void);
}

/// `alif_decRefSharedDebug` (AlifObject.cpp:322) منقولة: حلقة CAS على `refShared`.
/// ترتيب الذاكرة كما في `AlifAtomicGCC.h`: تحميل Relaxed (سطر 252)، وCAS بـSeqCst
/// على النجاح والفشل معًا (سطر 91).
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_decRefSharedDebug(
    obj: *mut c_void,
    _file: *const core::ffi::c_char,
    _line: i32,
) {
    use core::sync::atomic::{AtomicI64, Ordering};
    let slot = (obj as *mut u8).add(core::mem::offset_of!(AlifObjectMirror, refShared))
        as *mut AtomicI64;
    let mut shared = (*slot).load(Ordering::Relaxed);
    loop {
        let shouldQueue = shared == 0 || shared == ALIF_REF_MAYBE_WEAKREF;
        let newShared = if shouldQueue {
            ALIF_REF_QUEUED
        }
        else {
            shared - (1i64 << ALIF_REF_SHARED_SHIFT)
        };
        match (*slot).compare_exchange(shared, newShared, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => {
                if shouldQueue {
                    alifRustObjects_queueObject(obj);
                }
                else if newShared == ALIF_REF_MERGED {
                    alifRustObjects_dealloc(obj);
                }
                return;
            }
            Err(actual) => shared = actual,
        }
    }
}

/// `alif_mergeZeroLocalRefcount` (AlifObject.cpp:374) منقولة: تحميل Acquire، تصفير
/// `threadID` بـRelaxed، ثم دمج العدّ المحلي مع المشترك بـCAS SeqCst.
/// `ALIFREF_SHARED_FLAG_MASK=0x3` (RefCount.h:17) و`ALIF_REF_MERGED=0x3` (:22).
const ALIFREF_SHARED_FLAG_MASK: i64 = 0x3;

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_mergeZeroLocalRefcount(obj: *mut c_void) {
    use core::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
    let base = obj as *mut u8;
    let sharedSlot = base.add(core::mem::offset_of!(AlifObjectMirror, refShared)) as *mut AtomicI64;
    let tidSlot = base.add(core::mem::offset_of!(AlifObjectMirror, threadID)) as *mut AtomicUsize;
    let mut shared = (*sharedSlot).load(Ordering::Acquire);
    if shared == 0 {
        alifRustObjects_dealloc(obj);
        return;
    }
    (*tidSlot).store(0, Ordering::Relaxed);
    let newShared;
    loop {
        let candidate = (shared & !ALIFREF_SHARED_FLAG_MASK) | ALIF_REF_MERGED;
        match (*sharedSlot).compare_exchange(shared, candidate, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => {
                newShared = candidate;
                break;
            }
            Err(actual) => shared = actual,
        }
    }
    if newShared == ALIF_REF_MERGED {
        alifRustObjects_dealloc(obj);
    }
}
// ---- bytes_richCompare -------------------------------------------------------
//
// `bytes_compareEq` already lives here, so equality is a call away; ordering is a
// lexicographic compare of the payloads followed by a length compare, which is what
// the reference does after its first-byte shortcut. That shortcut reads `val[0]` on
// both sides before `memcmp`, which is out of bounds for an empty string - the slice
// compare below covers the empty case without touching the payload.

const ALIF_LT: AlifIntT = 0;
const ALIF_LE: AlifIntT = 1;
const ALIF_EQ: AlifIntT = 2;
const ALIF_NE: AlifIntT = 3;
const ALIF_GT: AlifIntT = 4;
const ALIF_GE: AlifIntT = 5;

extern "C" {
    fn alifRustC_objects_isBytes(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_bytesVal(o: *mut c_void) -> *mut i8;
    fn alifRustC_objects_bytesSize(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_boolFromLong(v: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_notImplemented() -> *mut c_void;
}

unsafe fn richCompareResult(a: i64, b: i64, op: AlifIntT) -> *mut c_void {
    let r = match op {
        ALIF_LT => a < b,
        ALIF_LE => a <= b,
        ALIF_EQ => a == b,
        ALIF_NE => a != b,
        ALIF_GT => a > b,
        ALIF_GE => a >= b,
        _ => return core::ptr::null_mut(),
    };
    alifRustC_objects_boolFromLong(if r { 1 } else { 0 })
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesRichCompare(
    aa: *mut c_void,
    bb: *mut c_void,
    op: AlifIntT,
) -> *mut c_void {
    if alifRustC_objects_isBytes(aa) == 0 || alifRustC_objects_isBytes(bb) == 0 {
        return alifRustC_objects_notImplemented();
    }
    if aa == bb {
        return match op {
            ALIF_EQ | ALIF_LE | ALIF_GE => alifRustC_objects_boolFromLong(1),
            ALIF_NE | ALIF_LT | ALIF_GT => alifRustC_objects_boolFromLong(0),
            _ => core::ptr::null_mut(),
        };
    }
    if op == ALIF_EQ || op == ALIF_NE {
        let eq = alifRustObjects_bytesCompareEq(aa, bb) != 0;
        let want = if op == ALIF_NE { !eq } else { eq };
        return alifRustC_objects_boolFromLong(if want { 1 } else { 0 });
    }
    let lenA = alifRustC_objects_bytesSize(aa);
    let lenB = alifRustC_objects_bytesSize(bb);
    let minLen = if lenA < lenB { lenA } else { lenB };
    let cmp: i64 = if minLen > 0 {
        let pa = alifRustC_objects_bytesVal(aa) as *const u8;
        let pb = alifRustC_objects_bytesVal(bb) as *const u8;
        let sa = core::slice::from_raw_parts(pa, minLen as usize);
        let sb = core::slice::from_raw_parts(pb, minLen as usize);
        match sa.cmp(sb) {
            core::cmp::Ordering::Less => -1,
            core::cmp::Ordering::Greater => 1,
            core::cmp::Ordering::Equal => 0,
        }
    } else {
        0
    };
    if cmp != 0 {
        richCompareResult(cmp, 0, op)
    } else {
        richCompareResult(lenA, lenB, op)
    }
}

// ---- tuple_concat ------------------------------------------------------------
//
// The two shortcuts return the other operand itself, not a copy, so they must bump
// the reference count. The empty case returns the shared empty-tuple singleton
// without a bump - that is what the reference does, and it is preserved as-is.


#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleConcat(
    aa: *mut c_void,
    bb: *mut c_void,
) -> *mut c_void {
    let sizeA = alifRustC_objects_tupleSize(aa);
    if sizeA == 0 && alifRustC_objects_isExactTuple(bb) != 0 {
        alifRustC_objects_incref(bb);
        return bb;
    }
    if alifRustC_objects_isExactTupleOrSub(bb) == 0 {
        alifRustC_objects_tupleConcatError(bb);
        return core::ptr::null_mut();
    }
    let sizeB = alifRustC_objects_tupleSize(bb);
    if sizeB == 0 && alifRustC_objects_isExactTuple(aa) != 0 {
        alifRustC_objects_incref(aa);
        return aa;
    }
    let size = sizeA + sizeB;
    if size == 0 {
        return alifRustC_objects_tupleEmpty();
    }
    let np = alifRustC_objects_tupleAlloc(size);
    if np.is_null() {
        return core::ptr::null_mut();
    }
    let srcA = alifRustC_objects_tupleItems(aa, 0);
    let srcB = alifRustC_objects_tupleItems(bb, 0);
    let dest = alifRustC_objects_tupleItems(np, 0) as *mut *mut c_void;
    let mut i: AlifSizeT = 0;
    while i < sizeA {
        let v = *srcA.offset(i as isize);
        alifRustC_objects_incref(v);
        *dest.offset(i as isize) = v;
        i += 1;
    }
    i = 0;
    while i < sizeB {
        let v = *srcB.offset(i as isize);
        alifRustC_objects_incref(v);
        *dest.offset((sizeA + i) as isize) = v;
        i += 1;
    }
    alifRustC_objects_tupleTrack(np);
    np
}

extern "C" {
    fn alifRustC_objects_tupleConcatError(o: *mut c_void);
}

// ---- bytes_newImpl -----------------------------------------------------------
//
// The constructor's dispatch, in the reference's order: no argument, an encoding,
// errors without an encoding, a `__ثمانيات__` on the object, a string without an
// encoding (an error), an index (allocate that many zero bytes), then anything else
// through `alifBytes_fromObject`. The order matters: each branch's error message is
// the one a program sees, and moving a check changes which message wins.

extern "C" {
    fn alifRustC_objects_lookupBytesDunder(x: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_callNoArgs(f: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_typeErrorMatches() -> AlifIntT;
    fn alifRustC_objects_errClear();
    fn alifRustC_objects_ustrAsEncodedString(
        s: *mut c_void,
        enc: *const i8,
        err: *const i8,
    ) -> *mut c_void;
    fn alifRustC_objects_overflowError() -> *mut c_void;
    fn alifRustC_objects_bytesType() -> *mut c_void;
    fn alifRustC_objects_asSizeTWithExc(o: *mut c_void, exc: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_bytesFromObject(x: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_bytesFromSize(n: AlifSizeT, calloc: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_bytesSubtypeNew(t: *mut c_void, b: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_replaceRef(slot: *mut *mut c_void, v: *mut c_void);
    fn alifRustC_objects_bytesNewError(which: AlifIntT);
    fn alifRustC_objects_bytesDunderError(o: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesNewImpl(
    type_: *mut c_void,
    x: *mut c_void,
    encoding: *const i8,
    errors: *const i8,
) -> *mut c_void {
    let mut bytes: *mut c_void;

    if x.is_null() {
        if !encoding.is_null() || !errors.is_null() {
            alifRustC_objects_bytesNewError(if !encoding.is_null() { 0 } else { 1 });
            return core::ptr::null_mut();
        }
        bytes = alifRustC_objects_bytesFromSize(0, 1);
    } else if !encoding.is_null() {
        if alifRustC_objects_isUStr(x) == 0 {
            alifRustC_objects_bytesNewError(0);
            return core::ptr::null_mut();
        }
        bytes = alifRustC_objects_ustrAsEncodedString(x, encoding, errors);
    } else if !errors.is_null() {
        alifRustC_objects_bytesNewError(if alifRustC_objects_isUStr(x) != 0 { 2 } else { 1 });
        return core::ptr::null_mut();
    } else {
        let func = alifRustC_objects_lookupBytesDunder(x);
        if !func.is_null() {
            bytes = alifRustC_objects_callNoArgs(func);
            alifRustC_objects_decref(func);
            if bytes.is_null() {
                return core::ptr::null_mut();
            }
            if alifRustC_objects_isBytes(bytes) == 0 {
                alifRustC_objects_bytesDunderError(bytes);
                alifRustC_objects_decref(bytes);
                return core::ptr::null_mut();
            }
        } else if alifRustC_objects_errorOccurred() != 0 {
            return core::ptr::null_mut();
        } else if alifRustC_objects_isUStr(x) != 0 {
            alifRustC_objects_bytesNewError(2);
            return core::ptr::null_mut();
        } else if alifRustC_objects_indexCheck(x) != 0 {
            let size = alifRustC_objects_asSizeTWithExc(x, alifRustC_objects_overflowError());
            if size == -1 && alifRustC_objects_errorOccurred() != 0 {
                if alifRustC_objects_typeErrorMatches() == 0 {
                    return core::ptr::null_mut();
                }
                alifRustC_objects_errClear();
                bytes = alifRustC_objects_bytesFromObject(x);
            } else if size < 0 {
                alifRustC_objects_bytesNewError(3);
                return core::ptr::null_mut();
            } else {
                bytes = alifRustC_objects_bytesFromSize(size, 1);
            }
        } else {
            bytes = alifRustC_objects_bytesFromObject(x);
        }
    }

    if !bytes.is_null() && type_ != alifRustC_objects_bytesType() {
        let newBytes = alifRustC_objects_bytesSubtypeNew(type_, bytes);
        alifRustC_objects_replaceRef(&mut bytes, newBytes);
    }
    bytes
}

// ---- _alifBytes_fromList ------------------------------------------------------
//
// The writer is a C++ object behind a handle: it carries a small inline buffer, so
// its layout never crosses into Rust. The reference grows by one byte at a time once
// the hint runs out, and stops with the writer deallocated on any error - both kept.

extern "C" {
    fn alifRustC_objects_bytesWriterNew() -> *mut c_void;
    fn alifRustC_objects_lengthHint(o: *mut c_void, dflt: AlifSizeT) -> AlifSizeT;
    fn alifRustC_objects_iterNext(it: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_bytesWriterFree(w: *mut c_void);
    fn alifRustC_objects_bytesWriterAlloc(w: *mut c_void, n: AlifSizeT) -> *mut i8;
    fn alifRustC_objects_bytesWriterResize(w: *mut c_void, p: *mut i8, n: AlifSizeT) -> *mut i8;
    fn alifRustC_objects_bytesWriterAllocated(w: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_bytesWriterSetOverAllocate(w: *mut c_void, v: AlifIntT);
    fn alifRustC_objects_bytesWriterFinish(w: *mut c_void, p: *mut i8) -> *mut c_void;
    fn alifRustC_objects_bytesWriterDealloc(w: *mut c_void);
    fn alifRustC_objects_listSize(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_baRangeError();
    fn alifRustC_objects_listItem(o: *mut c_void, i: AlifSizeT) -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesFromList(x: *mut c_void) -> *mut c_void {
    let len = alifRustC_objects_listSize(x);
    let w = alifRustC_objects_bytesWriterNew();
    let mut str = alifRustC_objects_bytesWriterAlloc(w, len);
    if str.is_null() {
        alifRustC_objects_bytesWriterFree(w);
        return core::ptr::null_mut();
    }
    alifRustC_objects_bytesWriterSetOverAllocate(w, 1);
    let mut size = alifRustC_objects_bytesWriterAllocated(w);

    let mut i: AlifSizeT = 0;
    while i < len {
        let item = alifRustC_objects_listItem(x, i);
        alifRustC_objects_incref(item);
        let value = alifRustC_objects_asSizeT(item);
        alifRustC_objects_decref(item);
        if value == -1 && alifRustC_objects_errorOccurred() != 0 {
            alifRustC_objects_bytesWriterDealloc(w);
            return core::ptr::null_mut();
        }
        if value < 0 || value >= 256 {
            alifRustC_objects_baRangeError();
            alifRustC_objects_bytesWriterDealloc(w);
            return core::ptr::null_mut();
        }
        if i >= size {
            str = alifRustC_objects_bytesWriterResize(w, str, size + 1);
            if str.is_null() {
                alifRustC_objects_bytesWriterFree(w);
                return core::ptr::null_mut();
            }
            size = alifRustC_objects_bytesWriterAllocated(w);
        }
        *str = value as i8;
        str = str.add(1);
        i += 1;
    }
    alifRustC_objects_bytesWriterFinish(w, str)
}

// ---- _alifBytes_fromIterator --------------------------------------------------
//
// Same writer as the list path, but the hint comes from the iterable and the source
// is pulled one item at a time. A missing `lengthHint` is 64, not an error; the loop
// stops on a null item only when no exception is set.

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesFromIterator(
    it: *mut c_void,
    x: *mut c_void,
) -> *mut c_void {
    let mut size = alifRustC_objects_lengthHint(x, 64);
    if size == -1 && alifRustC_objects_errorOccurred() != 0 {
        return core::ptr::null_mut();
    }
    let w = alifRustC_objects_bytesWriterNew();
    let mut str = alifRustC_objects_bytesWriterAlloc(w, size);
    if str.is_null() {
        alifRustC_objects_bytesWriterFree(w);
        return core::ptr::null_mut();
    }
    alifRustC_objects_bytesWriterSetOverAllocate(w, 1);
    size = alifRustC_objects_bytesWriterAllocated(w);

    let mut i: AlifSizeT = 0;
    loop {
        let item = alifRustC_objects_iterNext(it);
        if item.is_null() {
            if alifRustC_objects_errorOccurred() != 0 {
                alifRustC_objects_bytesWriterDealloc(w);
                return core::ptr::null_mut();
            }
            break;
        }
        let value = alifRustC_objects_asSizeT(item);
        alifRustC_objects_decref(item);
        if value == -1 && alifRustC_objects_errorOccurred() != 0 {
            alifRustC_objects_bytesWriterDealloc(w);
            return core::ptr::null_mut();
        }
        if value < 0 || value >= 256 {
            alifRustC_objects_baRangeError();
            alifRustC_objects_bytesWriterDealloc(w);
            return core::ptr::null_mut();
        }
        if i >= size {
            str = alifRustC_objects_bytesWriterResize(w, str, size + 1);
            if str.is_null() {
                alifRustC_objects_bytesWriterFree(w);
                return core::ptr::null_mut();
            }
            size = alifRustC_objects_bytesWriterAllocated(w);
        }
        *str = value as i8;
        str = str.add(1);
        i += 1;
    }
    alifRustC_objects_bytesWriterFinish(w, str)
}

// ---- _alifBytes_fromTuple -----------------------------------------------------
//
// Unlike the list path there is no writer: the length is known up front, so the
// object is allocated at the final size and filled in place. On any error the
// half-filled object is dropped rather than returned.

extern "C" {
    fn alifRustC_objects_bytesFromStringAndSizeNull(n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_tupleSlot(t: *mut c_void, i: AlifSizeT) -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesFromTuple(x: *mut c_void) -> *mut c_void {
    let size = alifRustC_objects_tupleSize(x);
    let bytes = alifRustC_objects_bytesFromStringAndSizeNull(size);
    if bytes.is_null() {
        return core::ptr::null_mut();
    }
    let mut str = alifRustC_objects_bytesVal(bytes);
    let mut i: AlifSizeT = 0;
    while i < size {
        let item = alifRustC_objects_tupleSlot(x, i);
        let value = alifRustC_objects_asSizeT(item);
        if value == -1 && alifRustC_objects_errorOccurred() != 0 {
            alifRustC_objects_decref(bytes);
            return core::ptr::null_mut();
        }
        if value < 0 || value >= 256 {
            alifRustC_objects_baRangeError();
            alifRustC_objects_decref(bytes);
            return core::ptr::null_mut();
        }
        *str = value as i8;
        str = str.add(1);
        i += 1;
    }
    bytes
}

// ---- alifBytes_fromObject -----------------------------------------------------
//
// The dispatch order is the reference's: exact bytes are returned as-is (with a new
// reference), a buffer object goes through the C++ buffer path, exact list and tuple
// have their own builders, and everything else is iterated. A `TypeError` from
// `getIter` is swallowed only to produce the reference's own message.

extern "C" {
    fn alifRustC_objects_isExactBytes(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_checkBuffer(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_objectGetIter(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_isExactList(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_bytesFromBuffer(x: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_bytesFromObjectError(x: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesFromObject(x: *mut c_void) -> *mut c_void {
    if x.is_null() {
        return core::ptr::null_mut();
    }
    if alifRustC_objects_isExactBytes(x) != 0 {
        alifRustC_objects_incref(x);
        return x;
    }
    if alifRustC_objects_checkBuffer(x) != 0 {
        return alifRustC_objects_bytesFromBuffer(x);
    }
    if alifRustC_objects_isExactList(x) != 0 {
        return alifRustObjects_bytesFromList(x);
    }
    if alifRustC_objects_isExactTuple(x) != 0 {
        return alifRustObjects_bytesFromTuple(x);
    }
    if alifRustC_objects_isUStr(x) == 0 {
        let it = alifRustC_objects_objectGetIter(x);
        if !it.is_null() {
            let result = alifRustObjects_bytesFromIterator(it, x);
            alifRustC_objects_decref(it);
            return result;
        }
        if alifRustC_objects_typeErrorMatches() == 0 {
            return core::ptr::null_mut();
        }
    }
    alifRustC_objects_bytesFromObjectError(x);
    core::ptr::null_mut()
}

/// حارس مرآة النوع: يقارن ١٨ إزاحة بـ`offsetof` من ++C. أول اختلاف يطبع اسم الحقل
/// والإزاحتين، ثم يعيد رقم الخانة ليقتل المستدعي البرنامج. **لا يشتغل بأرقام غلط.**
extern "C" {
    fn alifRustC_objects_typeLayout(out: *mut usize);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_typeLayoutCheck() -> AlifIntT {
    let mut got = [0usize; 34];
    alifRustC_objects_typeLayout(got.as_mut_ptr());
    let want: [usize; 34] = [
        core::mem::offset_of!(AlifTypeMirror, objBase),
        core::mem::offset_of!(AlifTypeMirror, objSize),
        core::mem::offset_of!(AlifTypeMirror, name),
        core::mem::offset_of!(AlifTypeMirror, basicSize),
        core::mem::offset_of!(AlifTypeMirror, itemSize),
        core::mem::offset_of!(AlifTypeMirror, dealloc),
        core::mem::offset_of!(AlifTypeMirror, vectorCallOffset),
        core::mem::offset_of!(AlifTypeMirror, getAttr),
        core::mem::offset_of!(AlifTypeMirror, setAttr),
        core::mem::offset_of!(AlifTypeMirror, repr),
        core::mem::offset_of!(AlifTypeMirror, asNumber),
        core::mem::offset_of!(AlifTypeMirror, asSequence),
        core::mem::offset_of!(AlifTypeMirror, asMapping),
        core::mem::offset_of!(AlifTypeMirror, hash),
        core::mem::offset_of!(AlifTypeMirror, call),
        core::mem::offset_of!(AlifTypeMirror, str),
        core::mem::offset_of!(AlifTypeMirror, getAttro),
        core::mem::offset_of!(AlifTypeMirror, setAttro),
        core::mem::offset_of!(AlifTypeMirror, asBuffer),
        core::mem::offset_of!(AlifTypeMirror, flags),
        core::mem::offset_of!(AlifTypeMirror, doc),
        core::mem::offset_of!(AlifTypeMirror, traverse),
        core::mem::offset_of!(AlifTypeMirror, clear),
        core::mem::offset_of!(AlifTypeMirror, richCompare),
        core::mem::offset_of!(AlifTypeMirror, weakListOffset),
        core::mem::offset_of!(AlifTypeMirror, iter),
        core::mem::offset_of!(AlifTypeMirror, iterNext),
        core::mem::offset_of!(AlifTypeMirror, methods),
        core::mem::offset_of!(AlifTypeMirror, members),
        core::mem::offset_of!(AlifTypeMirror, getSet),
        core::mem::offset_of!(AlifTypeMirror, base),
        core::mem::offset_of!(AlifTypeMirror, dict),
        core::mem::offset_of!(AlifTypeMirror, descrGet),
        core::mem::offset_of!(AlifTypeMirror, descrSet),
    ];
    let names: [&str; 34] = [
        "objBase", "objSize", "name", "basicSize", "itemSize", "dealloc",
        "vectorCallOffset", "getAttr", "setAttr", "repr", "asNumber", "asSequence",
        "asMapping", "hash", "call", "str", "getAttro", "setAttro",
        "asBuffer", "flags", "doc", "traverse", "clear", "richCompare",
        "weakListOffset", "iter", "iterNext", "methods", "members", "getSet",
        "base", "dict", "descrGet", "descrSet",
    ];
    let mut i = 0;
    while i < 34 {
        if got[i] != want[i] {
            std::eprintln!(
                "مرآة النوع: الحقل {} — رست {}، ++C {}",
                names[i], want[i], got[i]
            );
            return (i as AlifIntT) + 1;
        }
        i += 1;
    }
    0
}

// `alifObject_setAttr` (AlifObject.cpp) منقولة فوق `AlifTypeMirror`.
// الترتيب عقد: INCREF على الاسم، ثم internMortal **والذي قد يغيّر المؤشر**،
// ثم التوزيع، ثم DECREF على **المؤشر المحدَّث**.
extern "C" {
    fn alifRustC_objects_incRef(o: *mut c_void);
    fn alifRustC_objects_interpreterGet() -> *mut c_void;
    fn alifRustC_objects_internMortal(interp: *mut c_void, name: *mut *mut c_void);
    fn alifRustC_objects_uStrAsUTF8(o: *mut c_void) -> *const u8;
    fn alifRustC_objects_setAttrNameTypeError(name: *mut c_void);
    fn alifRustC_objects_setAttrError(tp: *mut c_void, name: *mut c_void,
                                      value: *mut c_void, hasGetAttr: AlifIntT);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setAttr(
    v: *mut c_void,
    name: *mut c_void,
    value: *mut c_void,
) -> AlifIntT {
    let tp = alifRustC_objects_typeOf(v);
    if alifRustC_objects_isUStr(name) == 0 {
        alifRustC_objects_setAttrNameTypeError(name);
        return -1;
    }
    alifRustC_objects_incRef(name);
    let interp = alifRustC_objects_interpreterGet();
    let mut n = name;
    alifRustC_objects_internMortal(interp, &mut n);

    let t = tp as *const AlifTypeMirror;
    let setAttro = (*t).setAttro;
    if !setAttro.is_null() {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> AlifIntT =
            core::mem::transmute(setAttro);
        let err = f(v, n, value);
        alifRustC_objects_decref(n);
        return err;
    }
    let setAttr = (*t).setAttr;
    if !setAttr.is_null() {
        let nameStr = alifRustC_objects_uStrAsUTF8(n);
        if nameStr.is_null() {
            alifRustC_objects_decref(n);
            return -1;
        }
        let f: unsafe extern "C" fn(*mut c_void, *const u8, *mut c_void) -> AlifIntT =
            core::mem::transmute(setAttr);
        let err = f(v, nameStr, value);
        alifRustC_objects_decref(n);
        return err;
    }
    alifRustC_objects_decref(n);
    let hasGetAttr = if (*t).getAttr.is_null() && (*t).getAttro.is_null() { 0 } else { 1 };
    alifRustC_objects_setAttrError(tp, n, value, hasGetAttr);
    -1
}

// `alifObject_getAttr` (AlifObject.cpp): نفس فتحات المرآة، والخطأ يمرّ على
// `_alifObject_setAttributeErrorContext` بعد النتيجة الفارغة.
extern "C" {
    fn alifRustC_objects_getAttrNameTypeError(name: *mut c_void);
    fn alifRustC_objects_attributeError(tp: *mut c_void, name: *mut c_void);
    fn alifRustC_objects_setAttributeErrorContext(v: *mut c_void, name: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_getAttr(
    v: *mut c_void,
    name: *mut c_void,
) -> *mut c_void {
    let tp = alifRustC_objects_typeOf(v);
    if alifRustC_objects_isUStr(name) == 0 {
        alifRustC_objects_getAttrNameTypeError(name);
        return core::ptr::null_mut();
    }
    let t = tp as *const AlifTypeMirror;
    let getAttro = (*t).getAttro;
    let getAttr = (*t).getAttr;
    let mut result: *mut c_void = core::ptr::null_mut();
    if !getAttro.is_null() {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            core::mem::transmute(getAttro);
        result = f(v, name);
    }
    else if !getAttr.is_null() {
        let nameStr = alifRustC_objects_uStrAsUTF8(name);
        if nameStr.is_null() {
            return core::ptr::null_mut();
        }
        let f: unsafe extern "C" fn(*mut c_void, *const u8) -> *mut c_void =
            core::mem::transmute(getAttr);
        result = f(v, nameStr);
    }
    else {
        alifRustC_objects_attributeError(tp, name);
    }
    if result.is_null() {
        alifRustC_objects_setAttributeErrorContext(v, name);
    }
    result
}

// `alifObject_getOptionalAttr` (AlifObject.cpp:375): نفس فتحات المرآة، لكنها تفرّق
// بين ثلاث حالات خاصة بمقارنة عنوان الفتحة - والمقارنة نفسها هنا لا في ++C.
extern "C" {
    fn alifRustC_objects_genericGetAttrAddr() -> *mut c_void;
    fn alifRustC_objects_typeGetAttroAddr() -> *mut c_void;
    fn alifRustC_objects_moduleGetAttroAddr() -> *mut c_void;
    fn alifRustC_objects_genericGetAttrWithDict(v: *mut c_void, name: *mut c_void,
                                                dict: *mut c_void, suppress: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_typeGetAttroImpl(v: *mut c_void, name: *mut c_void,
                                          suppress: *mut AlifIntT) -> *mut c_void;
    fn alifRustC_objects_moduleGetAttroImpl(v: *mut c_void, name: *mut c_void,
                                            suppress: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_exceptionMatchesAttributeError() -> AlifIntT;
    fn alifRustC_objects_threadErrObj() -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_getOptionalAttr(
    v: *mut c_void,
    name: *mut c_void,
    result: *mut *mut c_void,
) -> AlifIntT {
    let tp = alifRustC_objects_typeOf(v);
    if alifRustC_objects_isUStr(name) == 0 {
        alifRustC_objects_getAttrNameTypeError(name);
        *result = core::ptr::null_mut();
        return -1;
    }
    let t = tp as *const AlifTypeMirror;
    let getAttro = (*t).getAttro;
    if getAttro == alifRustC_objects_genericGetAttrAddr() {
        *result = alifRustC_objects_genericGetAttrWithDict(v, name, core::ptr::null_mut(), 1);
        if !(*result).is_null() {
            return 1;
        }
        if !alifRustC_objects_threadErrObj().is_null() {
            return -1;
        }
        return 0;
    }
    if getAttro == alifRustC_objects_typeGetAttroAddr() {
        let mut suppress: AlifIntT = 0;
        *result = alifRustC_objects_typeGetAttroImpl(v, name, &mut suppress);
        if suppress != 0 {
            return 0;
        }
    }
    else if getAttro == alifRustC_objects_moduleGetAttroAddr() {
        *result = alifRustC_objects_moduleGetAttroImpl(v, name, 1);
        if !(*result).is_null() {
            return 1;
        }
        if !alifRustC_objects_threadErrObj().is_null() {
            return -1;
        }
        return 0;
    }
    else if !getAttro.is_null() {
        let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            core::mem::transmute(getAttro);
        *result = f(v, name);
    }
    else {
        let getAttr = (*t).getAttr;
        if getAttr.is_null() {
            *result = core::ptr::null_mut();
            return 0;
        }
        let nameStr = alifRustC_objects_uStrAsUTF8(name);
        if nameStr.is_null() {
            *result = core::ptr::null_mut();
            return -1;
        }
        let f: unsafe extern "C" fn(*mut c_void, *const u8) -> *mut c_void =
            core::mem::transmute(getAttr);
        *result = f(v, nameStr);
    }
    if !(*result).is_null() {
        return 1;
    }
    if alifRustC_objects_exceptionMatchesAttributeError() == 0 {
        return -1;
    }
    alifRustC_objects_errClear();
    0
}

// `_alifObject_genericSetAttrWithDict` (AlifObject.cpp:712): 92 lines.
// INLINE_VALUES = 1<<2 (AlifObject.h:281), MANAGED_DICT = 1<<4 (:283).
// C++ order: INCREF(name), INCREF(tp), lookupRef, branches, then at the end
// XDECREF(descr), DECREF(tp), DECREF(name) - in that exact order.
const ALIF_TPFLAGS_INLINE_VALUES: u64 = 1 << 2;
const ALIF_TPFLAGS_MANAGED_DICT: u64 = 1 << 4;

extern "C" {
    fn alifRustC_objects_typeLookupRef(tp: *mut c_void, name: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_storeInstanceAttribute(o: *mut c_void, n: *mut c_void, v: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_managedDictPointer(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_computedDictPointer(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_dictSetItemOnObject(tp: *mut c_void, o: *mut c_void, dp: *mut *mut c_void,
                                             n: *mut c_void, v: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_dictSetItem(d: *mut c_void, n: *mut c_void, v: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_dictDelItem(d: *mut c_void, n: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_genericSetAttrAddr() -> *mut c_void;
    fn alifRustC_objects_exceptionMatchesKeyError() -> AlifIntT;
    fn alifRustC_objects_noSuchAttrError(tp: *mut c_void, name: *mut c_void, generic: AlifIntT);
    fn alifRustC_objects_readOnlyAttrError(tp: *mut c_void, name: *mut c_void);
    fn alifRustC_objects_keyErrorAsAttrError(tp: *mut c_void, name: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_genericSetAttrWithDict(
    obj: *mut c_void,
    name: *mut c_void,
    value: *mut c_void,
    dict: *mut c_void,
) -> AlifIntT {
    let tp = alifRustC_objects_typeOf(obj);
    let mut res: AlifIntT = -1;
    if alifRustC_objects_isUStr(name) == 0 {
        alifRustC_objects_getAttrNameTypeError(name);
        return -1;
    }
    if alifRustC_objects_typeIsReady(tp) == 0 && alifRustC_objects_typeReady(tp) < 0 {
        return -1;
    }
    alifRustC_objects_incRef(name);
    alifRustC_objects_incRef(tp);
    let descr = alifRustC_objects_typeLookupRef(tp, name);
    let mut done = false;
    let mut errorCheck = false;

    if !descr.is_null() {
        let descrTp = alifRustC_objects_typeOf(descr);
        let f = (*(descrTp as *const AlifTypeMirror)).descrSet;
        if !f.is_null() {
            let call: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> AlifIntT =
                core::mem::transmute(f);
            res = call(descr, obj, value);
            done = true;
        }
    }

    if !done {
        if dict.is_null() {
            let flags = (*(tp as *const AlifTypeMirror)).flags;
            if flags & ALIF_TPFLAGS_INLINE_VALUES != 0 {
                res = alifRustC_objects_storeInstanceAttribute(obj, name, value);
                errorCheck = true;
            }
            else {
                let dictptr = if flags & ALIF_TPFLAGS_MANAGED_DICT != 0 {
                    alifRustC_objects_managedDictPointer(obj) as *mut *mut c_void
                }
                else {
                    alifRustC_objects_computedDictPointer(obj) as *mut *mut c_void
                };
                if dictptr.is_null() {
                    if descr.is_null() {
                        let setAttro = (*(tp as *const AlifTypeMirror)).setAttro;
                        let generic = if setAttro == alifRustC_objects_genericSetAttrAddr() { 1 } else { 0 };
                        alifRustC_objects_noSuchAttrError(tp, name, generic);
                        alifRustC_objects_setAttributeErrorContext(obj, name);
                    }
                    else {
                        alifRustC_objects_readOnlyAttrError(tp, name);
                    }
                    done = true;
                }
                else {
                    res = alifRustC_objects_dictSetItemOnObject(tp, obj, dictptr, name, value);
                    errorCheck = true;
                }
            }
        }
        else {
            alifRustC_objects_incRef(dict);
            res = if value.is_null() {
                alifRustC_objects_dictDelItem(dict, name)
            }
            else {
                alifRustC_objects_dictSetItem(dict, name, value)
            };
            alifRustC_objects_decref(dict);
            errorCheck = true;
        }
    }

    if errorCheck && res < 0 && alifRustC_objects_exceptionMatchesKeyError() != 0 {
        alifRustC_objects_keyErrorAsAttrError(tp, name);
        alifRustC_objects_setAttributeErrorContext(obj, name);
    }
    alifRustC_objects_xdecref(descr);
    alifRustC_objects_decref(tp);
    alifRustC_objects_decref(name);
    res
}

// `alifObject_richCompareBool` (AlifObject.cpp:286): الهوية أولًا، ثم richCompare، ثم
// تحويل النتيجة إلى صحة. ALIF_EQ = 2، ALIF_NE = 3 (AlifObject.h:352-353) معرَّفان أصلًا.
extern "C" {
    fn alifRustC_objects_richCompare(v: *mut c_void, w: *mut c_void, op: AlifIntT) -> *mut c_void;
    fn alifRustC_objects_isBool(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isTrueCall(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_trueObj() -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_richCompareBool(
    v: *mut c_void,
    w: *mut c_void,
    op: AlifIntT,
) -> AlifIntT {
    if v == w {
        if op == ALIF_EQ {
            return 1;
        }
        else if op == ALIF_NE {
            return 0;
        }
    }
    let res = alifRustC_objects_richCompare(v, w, op);
    if res.is_null() {
        return -1;
    }
    let ok = if alifRustC_objects_isBool(res) != 0 {
        if res == alifRustC_objects_trueObj() { 1 } else { 0 }
    }
    else {
        alifRustC_objects_isTrueCall(res)
    };
    alifRustC_objects_decref(res);
    ok
}

// `_alifObject_getMethod` (AlifObject.cpp:437): مسار `obj.name` للنداء.
// METHOD_DESCRIPTOR = 1UL<<17 (AlifObject.h:297). الترتيب كما في ++C:
// descr (قد يُنقص عند الخروج المبكر)، ثم dict (INCREF/DECREF حول getItemRef)،
// وفي كل خروج: XDECREF(descr) إن لم يُسلَّم.
const ALIF_TPFLAGS_METHOD_DESCRIPTOR: u64 = 1 << 17;

extern "C" {
    fn alifRustC_objects_uStrCheckExact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_typeHasFeature(tp: *mut c_void, f: u64) -> AlifIntT;
    fn alifRustC_objects_descrIsData(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_tryGetInstanceAttribute(o: *mut c_void, n: *mut c_void, a: *mut *mut c_void) -> AlifIntT;
    fn alifRustC_objects_getManagedDict(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_dictGetItemRef(d: *mut c_void, n: *mut c_void, res: *mut *mut c_void) -> AlifIntT;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_getMethod(
    obj: *mut c_void,
    name: *mut c_void,
    method: *mut *mut c_void,
) -> AlifIntT {
    let mut methFound: AlifIntT = 0;
    let tp = alifRustC_objects_typeOf(obj);
    if alifRustC_objects_typeIsReady(tp) == 0 && alifRustC_objects_typeReady(tp) < 0 {
        return 0;
    }
    let t = tp as *const AlifTypeMirror;
    let getAttro = (*t).getAttro;
    if getAttro != alifRustC_objects_genericGetAttrAddr()
        || alifRustC_objects_uStrCheckExact(name) == 0
    {
        *method = alifRustObjects_getAttr(obj, name);
        return 0;
    }
    let descr = alifRustC_objects_typeLookupRef(tp, name);
    let mut f: *mut c_void = core::ptr::null_mut();
    if !descr.is_null() {
        let descrTp = alifRustC_objects_typeOf(descr);
        if alifRustC_objects_typeHasFeature(descrTp, ALIF_TPFLAGS_METHOD_DESCRIPTOR) != 0 {
            methFound = 1;
        }
        else {
            f = (*(descrTp as *const AlifTypeMirror)).descrGet;
            if !f.is_null() && alifRustC_objects_descrIsData(descr) != 0 {
                let call: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                    core::mem::transmute(f);
                *method = call(descr, obj, tp);
                alifRustC_objects_decref(descr);
                return 0;
            }
        }
    }
    let mut dict: *mut c_void = core::ptr::null_mut();
    let mut attr: *mut c_void = core::ptr::null_mut();
    let flags = (*t).flags;
    if flags & ALIF_TPFLAGS_INLINE_VALUES != 0
        && alifRustC_objects_tryGetInstanceAttribute(obj, name, &mut attr) != 0
    {
        if !attr.is_null() {
            *method = attr;
            alifRustC_objects_xdecref(descr);
            return 0;
        }
        dict = core::ptr::null_mut();
    }
    else if flags & ALIF_TPFLAGS_MANAGED_DICT != 0 {
        dict = alifRustC_objects_getManagedDict(obj);
    }
    else {
        let dictptr = alifRustC_objects_computedDictPointer(obj) as *mut *mut c_void;
        if !dictptr.is_null() {
            dict = *dictptr;
        }
    }
    if !dict.is_null() {
        alifRustC_objects_incRef(dict);
        if alifRustC_objects_dictGetItemRef(dict, name, method) != 0 {
            alifRustC_objects_decref(dict);
            alifRustC_objects_xdecref(descr);
            return 0;
        }
        alifRustC_objects_decref(dict);
    }
    if methFound != 0 {
        *method = descr;
        return 1;
    }
    if !f.is_null() {
        let call: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            core::mem::transmute(f);
        *method = call(descr, obj, tp);
        alifRustC_objects_decref(descr);
        return 0;
    }
    if !descr.is_null() {
        *method = descr;
        return 0;
    }
    alifRustC_objects_noSuchAttrError(tp, name, 0);
    alifRustC_objects_setAttributeErrorContext(obj, name);
    0
}

// `_alifObject_genericGetAttrWithDict` (AlifObject.cpp:446): 109 lines.
// C++ order: INCREF(name); isReady/ready; lookupRef; descrGet for data descr;
// dict (INCREF/DECREF around getItemRef); f then descr then error; at done:
// XDECREF(descr) then DECREF(name). Error text is the LONG form, as in :626.
extern "C" {
    fn alifRustC_objects_materializeManagedDict(o: *mut c_void) -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_genericGetAttrWithDict(
    obj: *mut c_void,
    name: *mut c_void,
    dict: *mut c_void,
    suppress: AlifIntT,
) -> *mut c_void {
    let tp = alifRustC_objects_typeOf(obj);
    let mut descr: *mut c_void = core::ptr::null_mut();
    let mut res: *mut c_void = core::ptr::null_mut();
    let mut f: *mut c_void = core::ptr::null_mut();
    let mut d = dict;

    if alifRustC_objects_isUStr(name) == 0 {
        alifRustC_objects_getAttrNameTypeError(name);
        return core::ptr::null_mut();
    }
    alifRustC_objects_incRef(name);

    if alifRustC_objects_typeIsReady(tp) == 0 && alifRustC_objects_typeReady(tp) < 0 {
        alifRustC_objects_xdecref(descr);
        alifRustC_objects_decref(name);
        return res;
    }

    descr = alifRustC_objects_typeLookupRef(tp, name);
    let t = tp as *const AlifTypeMirror;
    if !descr.is_null() {
        let descrTp = alifRustC_objects_typeOf(descr);
        f = (*(descrTp as *const AlifTypeMirror)).descrGet;
        if !f.is_null() && alifRustC_objects_descrIsData(descr) != 0 {
            let call: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                core::mem::transmute(f);
            res = call(descr, obj, tp);
            if res.is_null() && suppress != 0
                && alifRustC_objects_exceptionMatchesAttributeError() != 0
            {
                alifRustC_objects_errClear();
            }
            alifRustC_objects_xdecref(descr);
            alifRustC_objects_decref(name);
            return res;
        }
    }

    if d.is_null() {
        let flags = (*t).flags;
        if flags & ALIF_TPFLAGS_INLINE_VALUES != 0 {
            if alifRustC_objects_uStrCheckExact(name) != 0
                && alifRustC_objects_tryGetInstanceAttribute(obj, name, &mut res) != 0
            {
                if !res.is_null() {
                    alifRustC_objects_xdecref(descr);
                    alifRustC_objects_decref(name);
                    return res;
                }
            }
            else {
                d = alifRustC_objects_materializeManagedDict(obj);
                if d.is_null() {
                    alifRustC_objects_xdecref(descr);
                    alifRustC_objects_decref(name);
                    return core::ptr::null_mut();
                }
            }
        }
        else if flags & ALIF_TPFLAGS_MANAGED_DICT != 0 {
            d = alifRustC_objects_getManagedDict(obj);
        }
        else {
            let dictPtr = alifRustC_objects_computedDictPointer(obj) as *mut *mut c_void;
            if !dictPtr.is_null() {
                d = *dictPtr;
            }
        }
    }

    if !d.is_null() {
        alifRustC_objects_incRef(d);
        let rc = alifRustC_objects_dictGetItemRef(d, name, &mut res);
        alifRustC_objects_decref(d);
        if !res.is_null() {
            alifRustC_objects_xdecref(descr);
            alifRustC_objects_decref(name);
            return res;
        }
        else if rc < 0 {
            if suppress != 0 && alifRustC_objects_exceptionMatchesAttributeError() != 0 {
                alifRustC_objects_errClear();
            }
            else {
                alifRustC_objects_xdecref(descr);
                alifRustC_objects_decref(name);
                return res;
            }
        }
    }

    if !f.is_null() {
        let call: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            core::mem::transmute(f);
        res = call(descr, obj, tp);
        if res.is_null() && suppress != 0 {
            alifRustC_objects_errClear();
        }
        alifRustC_objects_xdecref(descr);
        alifRustC_objects_decref(name);
        return res;
    }

    if !descr.is_null() {
        res = descr;
        descr = core::ptr::null_mut();
    }
    else if suppress == 0 {
        alifRustC_objects_noSuchAttrError(tp, name, 0);
        alifRustC_objects_setAttributeErrorContext(obj, name);
    }
    alifRustC_objects_xdecref(descr);
    alifRustC_objects_decref(name);
    res
}

// `_alifErr_restore` (Errors.cpp:51): 39 lines. Order as in C++:
// type==nullptr -> setRaisedException(null); normalized check; else createException
// (XDECREF value, on failure DECREF type + XDECREF tb); traceback validation
// (ALIF_NONE -> DECREF none, tb=null; else TypeError + release all);
// then swap the traceback field, set raised, DECREF type.
extern "C" {
    fn alifRustC_objects_errCreateException(t: *mut c_void, v: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_errSetRaisedException(thread: *mut c_void, v: *mut c_void);
    fn alifRustC_objects_tracebackCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_errSetString(exc: *mut c_void, s: *const u8);
    fn alifRustC_objects_noneObj() -> *mut c_void;
    fn alifRustC_objects_excTraceback(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setExcTraceback(o: *mut c_void, tb: *mut c_void);
    fn alifRustC_objects_typeErrorMessage();
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errRestore(
    thread: *mut c_void,
    ty: *mut c_void,
    value: *mut c_void,
    traceback: *mut c_void,
) {
    let mut v = value;
    let mut tb = traceback;
    if ty.is_null() {
        alifRustC_objects_errSetRaisedException(thread, core::ptr::null_mut());
        return;
    }
    if v.is_null() || ty != alifRustC_objects_typeOf(v) {
        let exc = alifRustC_objects_errCreateException(ty, v);
        alifRustC_objects_xdecref(v);
        if exc.is_null() {
            alifRustC_objects_decref(ty);
            alifRustC_objects_xdecref(tb);
            return;
        }
        v = exc;
    }
    if !tb.is_null() && alifRustC_objects_tracebackCheck(tb) == 0 {
        if tb == alifRustC_objects_noneObj() {
            alifRustC_objects_decref(tb);
            tb = core::ptr::null_mut();
        }
        else {
            alifRustC_objects_typeErrorMessage();
            alifRustC_objects_xdecref(v);
            alifRustC_objects_decref(ty);
            alifRustC_objects_xdecref(tb);
            return;
        }
    }
    let old = alifRustC_objects_excTraceback(v);
    alifRustC_objects_setExcTraceback(v, tb);
    alifRustC_objects_xdecref(old);
    alifRustC_objects_errSetRaisedException(thread, v);
    alifRustC_objects_decref(ty);
}

// ---- tuple_hash ---------------------------------------------------------------
//
// The constants are the reference's, including the 64-bit primes and the 31-bit
// rotate: the hash value feeds dict and set ordering, so any deviation shows up as a
// different iteration order rather than a wrong answer. `(AlifUHashT)-1` from a failed
// element hash is `u64::MAX` here, and the length is mixed in the same way so that
// `hash(())` keeps its historical value.

const ALIFHASH_XXPRIME_1: u64 = 11400714785074694791;
const ALIFHASH_XXPRIME_2: u64 = 14029467366897019727;
const ALIFHASH_XXPRIME_5: u64 = 2870177450012600261;

fn xxrotate(x: u64) -> u64 {
    (x << 31) | (x >> 33)
}

extern "C" {
    fn alifRustC_objects_hash(o: *mut c_void) -> i64;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleHash(op: *mut c_void) -> i64 {
    let len = alifRustC_objects_tupleSize(op);
    let mut acc: u64 = ALIFHASH_XXPRIME_5;
    let mut i: AlifSizeT = 0;
    while i < len {
        let item = alifRustC_objects_tupleSlot(op, i);
        let lane = alifRustC_objects_hash(item) as u64;
        if lane == u64::MAX {
            return -1;
        }
        acc = acc.wrapping_add(lane.wrapping_mul(ALIFHASH_XXPRIME_2));
        acc = xxrotate(acc);
        acc = acc.wrapping_mul(ALIFHASH_XXPRIME_1);
        i += 1;
    }
    acc = acc.wrapping_add((len as u64) ^ (ALIFHASH_XXPRIME_5 ^ 3527539u64));
    if acc == u64::MAX {
        return 1546275796;
    }
    acc as i64
}

// ---- _alifBytes_decodeEscape --------------------------------------------------
//
// Runs while the parser reads a string literal, so it runs during boot as well. The
// C++ walked two raw pointers; this walks one index into the source, which keeps the
// two places that report a position (`\x` and the unknown-escape case) honest.
//
// `firstInvalidEscape` is an out-parameter into the original buffer, and it is set only
// the first time. An unknown escape keeps its backslash and is re-read as a literal
// character, which is the reference's behaviour, not an error.

extern "C" {
    fn alifRustC_objects_digitValue(ch: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_isXDigit(ch: AlifIntT) -> AlifIntT;
}

unsafe fn errorsIs(p: *const i8, want: &[u8]) -> bool {
    if p.is_null() {
        return false;
    }
    let mut i = 0usize;
    loop {
        let c = *p.offset(i as isize) as u8;
        if i >= want.len() {
            return c == 0;
        }
        if c != want[i] {
            return false;
        }
        if c == 0 {
            return true;
        }
        i += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_bytesDecodeEscape(
    s: *const i8,
    len: AlifSizeT,
    errors: *const i8,
    firstInvalidEscape: *mut *const i8,
) -> *mut c_void {
    let w = alifRustC_objects_bytesWriterNew();
    let mut p = alifRustC_objects_bytesWriterAlloc(w, len);
    if p.is_null() {
        alifRustC_objects_bytesWriterFree(w);
        return core::ptr::null_mut();
    }
    alifRustC_objects_bytesWriterSetOverAllocate(w, 1);
    *firstInvalidEscape = core::ptr::null();

    let mut i: AlifSizeT = 0;
    'outer: while i < len {
        let c = *s.offset(i as isize);
        if c != b'\\' as i8 {
            *p = c;
            p = p.add(1);
            i += 1;
            continue;
        }
        i += 1;
        if i == len {
            alifRustC_objects_bytesWriterDealloc(w);
            return core::ptr::null_mut();
        }
        let e = *s.offset(i as isize);
        i += 1;
        match e as u8 {
            b'\n' => {}
            b'\\' => { *p = b'\\' as i8; p = p.add(1); }
            b'\'' => { *p = b'\'' as i8; p = p.add(1); }
            b'"' => { *p = b'"' as i8; p = p.add(1); }
            b'b' => { *p = 8; p = p.add(1); }
            b'f' => { *p = 12; p = p.add(1); }
            b't' => { *p = b'\t' as i8; p = p.add(1); }
            b'n' => { *p = b'\n' as i8; p = p.add(1); }
            b'r' => { *p = b'\r' as i8; p = p.add(1); }
            b'v' => { *p = 11; p = p.add(1); }
            b'a' => { *p = 7; p = p.add(1); }
            b'0'..=b'7' => {
                let mut v: i32 = (e as u8 - b'0') as i32;
                if i < len {
                    let d = *s.offset(i as isize) as u8;
                    if (b'0'..=b'7').contains(&d) {
                        v = (v << 3) + (d - b'0') as i32;
                        i += 1;
                        if i < len {
                            let d2 = *s.offset(i as isize) as u8;
                            if (b'0'..=b'7').contains(&d2) {
                                v = (v << 3) + (d2 - b'0') as i32;
                                i += 1;
                            }
                        }
                    }
                }
                if v > 0o377 && (*firstInvalidEscape).is_null() {
                    *firstInvalidEscape = s.offset((i - 3) as isize);
                }
                *p = v as i8;
                p = p.add(1);
            }
            b'x' => {
                if i + 1 < len {
                    let d1 = alifRustC_objects_digitValue(*s.offset(i as isize) as AlifIntT);
                    let d2 = alifRustC_objects_digitValue(*s.offset((i + 1) as isize) as AlifIntT);
                    if d1 < 16 && d2 < 16 {
                        *p = ((d1 << 4) + d2) as i8;
                        p = p.add(1);
                        i += 2;
                        continue 'outer;
                    }
                }
                if errors.is_null() || errorsIs(errors, b"strict") {
                    alifRustC_objects_bytesWriterDealloc(w);
                    return core::ptr::null_mut();
                }
                if errorsIs(errors, b"replace") {
                    *p = b'?' as i8;
                    p = p.add(1);
                } else if errorsIs(errors, b"ignore") {
                } else {
                    alifRustC_objects_bytesWriterDealloc(w);
                    return core::ptr::null_mut();
                }
                if i < len && alifRustC_objects_isXDigit(*s.offset(i as isize) as AlifIntT) != 0 {
                    i += 1;
                }
            }
            _ => {
                if (*firstInvalidEscape).is_null() {
                    *firstInvalidEscape = s.offset((i - 1) as isize);
                }
                *p = b'\\' as i8;
                p = p.add(1);
                i -= 1;
            }
        }
    }
    alifRustC_objects_bytesWriterFinish(w, p)
}

extern "C" {
    fn alifRustC_objects_refCnt(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_objRealloc(p: *mut c_void, n: usize) -> *mut c_void;
    fn alifRustC_objects_objFree(p: *mut c_void);
    fn alifRustC_objects_newReferenceNoTotal(o: *mut c_void);
    fn alifRustC_objects_bytesSetHash(o: *mut c_void, h: AlifSizeT);
    fn alifRustC_objects_bytesFromStringAndSize(s: *const i8, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_refTraceDestroy(o: *mut c_void);
}

// The C++ side keeps the declaration in AlifCore_BytesObject.h under extern "C",
// so every existing caller in BufferedIO/FileIO/AlifAssemble binds to this symbol.
#[no_mangle]
pub unsafe extern "C" fn _alifBytes_resize(
    pv: *mut *mut c_void,
    newSize: AlifSizeT,
) -> AlifIntT {
    let v = *pv;
    if alifRustC_objects_isBytes(v) == 0 || newSize < 0 {
        *pv = core::ptr::null_mut();
        alifRustC_objects_decref(v);
        return -1;
    }
    let oldsize = alifRustC_objects_bytesSize(v);
    if oldsize == newSize {
        return 0;
    }
    if oldsize == 0 {
        *pv = alifRustC_objects_bytesFromSize(newSize, 0);
        alifRustC_objects_decref(v);
        return if (*pv).is_null() { -1 } else { 0 };
    }
    if newSize == 0 {
        *pv = alifRustC_objects_bytesEmpty();
        alifRustC_objects_decref(v);
        return 0;
    }
    if alifRustC_objects_refCnt(v) != 1 {
        if oldsize < newSize {
            *pv = alifRustC_objects_bytesFromSize(newSize, 0);
            if !(*pv).is_null() {
                core::ptr::copy_nonoverlapping(
                    alifRustC_objects_bytesVal(v) as *const u8,
                    alifRustC_objects_bytesVal(*pv) as *mut u8,
                    oldsize as usize,
                );
            }
        } else {
            *pv = alifRustC_objects_bytesFromStringAndSize(
                alifRustC_objects_bytesVal(v),
                newSize,
            );
        }
        alifRustC_objects_decref(v);
        return if (*pv).is_null() { -1 } else { 0 };
    }
    alifRustC_objects_refTraceDestroy(v);
    *pv = alifRustC_objects_objRealloc(
        v,
        (alifRustC_objects_bytesObjectSize() + newSize) as usize,
    );
    if (*pv).is_null() {
        alifRustC_objects_objFree(v);
        return -1;
    }
    alifRustC_objects_newReferenceNoTotal(*pv);
    alifRustC_objects_setSize(*pv, newSize);
    *alifRustC_objects_bytesVal(*pv).offset(newSize as isize) = 0;
    alifRustC_objects_bytesSetHash(*pv, -1);
    0
}

// ---- tuple_iter -----------------------------------------------------------------
//
// The iterator object is allocated and its fields are set through bridges, so its
// layout stays in C++. The new reference on the tuple is taken here, and the object is
// tracked only after both fields are in place.

extern "C" {
    fn alifRustC_objects_tupleIterNew() -> *mut c_void;
    fn alifRustC_objects_tupleIterSet(it: *mut c_void, index: AlifSizeT, seq: *mut c_void);
    fn alifRustC_objects_gcTrack(o: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_tupleIter(seq: *mut c_void) -> *mut c_void {
    if alifRustC_objects_isExactTupleOrSub(seq) == 0 {
        return core::ptr::null_mut();
    }
    let it = alifRustC_objects_tupleIterNew();
    if it.is_null() {
        return core::ptr::null_mut();
    }
    alifRustC_objects_incref(seq);
    alifRustC_objects_tupleIterSet(it, 0, seq);
    alifRustC_objects_gcTrack(it);
    it
}

extern "C" {
    fn alifRustC_objects_setIterGetSet(si: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setIterSetSet(si: *mut c_void, so: *mut c_void);
    fn alifRustC_objects_setIterGetUsed(si: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setIterSetUsed(si: *mut c_void, v: AlifSizeT);
    fn alifRustC_objects_setIterGetPos(si: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setIterSetPos(si: *mut c_void, v: AlifSizeT);
    fn alifRustC_objects_setIterGetLen(si: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setIterSetLen(si: *mut c_void, v: AlifSizeT);
    fn alifRustC_objects_setIterChangedError();
    fn alifRustC_objects_setLockBegin(storage: *mut c_void, o: *mut c_void);
    fn alifRustC_objects_setLockEnd(storage: *mut c_void);
}

/// The scan runs under the set's own critical section, the same span as the C++ body:
/// the lock is taken before the table and mask are read and released after the key is
/// new-referenced, so a concurrent mutation cannot move the table under the scan.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setIterNext(self_: *mut c_void) -> *mut c_void {
    let so = alifRustC_objects_setIterGetSet(self_);
    if so.is_null() {
        return core::ptr::null_mut();
    }
    let soUsed = alifRustC_objects_setUsed(so);
    let siUsed = alifRustC_objects_setIterGetUsed(self_);
    if siUsed != soUsed {
        alifRustC_objects_setIterChangedError();
        alifRustC_objects_setIterSetUsed(self_, -1);
        return core::ptr::null_mut();
    }

    let mut cs = [0usize; 2];
    let csPtr = cs.as_mut_ptr() as *mut c_void;
    alifRustC_objects_setLockBegin(csPtr, so);
    let mut i = alifRustC_objects_setIterGetPos(self_);
    let table = alifRustC_objects_setTable(so);
    let mask = alifRustC_objects_setMask(so) as AlifSizeT;
    let dummy = alifRustC_objects_setDummy();
    while i <= mask {
        let key = alifRustC_objects_setEntryKey(alifRustC_objects_setEntry(table, i as usize));
        if !key.is_null() && key != dummy {
            break;
        }
        i += 1;
    }
    let key = if i <= mask {
        alifRustC_objects_newref(alifRustC_objects_setEntryKey(alifRustC_objects_setEntry(
            table,
            i as usize,
        )))
    } else {
        core::ptr::null_mut()
    };
    alifRustC_objects_setLockEnd(csPtr);

    alifRustC_objects_setIterSetPos(self_, i + 1);
    if key.is_null() {
        alifRustC_objects_setIterSetSet(self_, core::ptr::null_mut());
        alifRustC_objects_decref(so);
        return core::ptr::null_mut();
    }
    alifRustC_objects_setIterSetLen(self_, alifRustC_objects_setIterGetLen(self_) - 1);
    key
}

// `_alifErr_setObject` (Errors.cpp:118): 154 lines, moved whole.
// Order kept exactly: class check -> subclass check -> XINCREF -> normalize
// (clear, createException, note on failure) -> context chain walk -> traceback -> restore.
extern "C" {
    fn alifRustC_objects_errClearThread(thread: *mut c_void);
    fn alifRustC_objects_isExceptionClass(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isExceptionInstance(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_isSubclass(o: *mut c_void, cls: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_errGetRaisedException(thread: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_errTopMostExcValue(thread: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_exceptionAddNote(exc: *mut c_void, note: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_exceptionGetContext(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_exceptionSetContext(o: *mut c_void, c: *mut c_void);
    fn alifRustC_objects_errFormatNotClass(thread: *mut c_void, exc: *mut c_void);
    fn alifRustC_objects_normalizationFailureNote(thread: *mut c_void, exc: *mut c_void, v: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_traceSetObject(v: *mut c_void, ctx: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errSetObject(
    thread: *mut c_void,
    exception: *mut c_void,
    value: *mut c_void,
) {
    let mut v = value;
    let mut tb: *mut c_void = core::ptr::null_mut();

    if !exception.is_null() && alifRustC_objects_isExceptionClass(exception) == 0 {
        alifRustC_objects_errFormatNotClass(thread, exception);
        return;
    }
    let mut is_subclass: AlifIntT = 0;
    if !v.is_null() && alifRustC_objects_isExceptionInstance(v) != 0 {
        is_subclass = alifRustC_objects_isSubclass(alifRustC_objects_typeOf(v), exception);
        if is_subclass < 0 {
            return;
        }
    }
    if !v.is_null() {
        alifRustC_objects_incref(v);
    }
    if is_subclass == 0 {
        alifRustC_objects_errClearThread(thread);
        let fixed_value = alifRustC_objects_errCreateException(exception, v);
        if fixed_value.is_null() {
            let exc = alifRustC_objects_errGetRaisedException(thread);
            let note = alifRustC_objects_normalizationFailureNote(thread, exception, v);
            alifRustC_objects_xdecref(v);
            if !note.is_null() {
                alifRustC_objects_exceptionAddNote(exc, note);
                alifRustC_objects_decref(note);
            }
            alifRustC_objects_errSetRaisedException(thread, exc);
            return;
        }
        let old = v;
        v = fixed_value;
        alifRustC_objects_xdecref(old);
    }

    let exc_value = alifRustC_objects_errTopMostExcValue(thread);
    alifRustC_objects_traceSetObject(v, exc_value);
    if !exc_value.is_null() && exc_value != alifRustC_objects_noneObj() {
        alifRustC_objects_incref(exc_value);
        if exc_value != v {
            let mut o_ = exc_value;
            let mut slow_obj = o_;
            let mut slow_toggle: AlifIntT = 0;
            loop {
                let context = alifRustC_objects_exceptionGetContext(o_);
                if context.is_null() {
                    break;
                }
                alifRustC_objects_decref(context);
                if context == v {
                    alifRustC_objects_exceptionSetContext(o_, core::ptr::null_mut());
                    break;
                }
                o_ = context;
                if o_ == slow_obj {
                    break;
                }
                if slow_toggle != 0 {
                    slow_obj = alifRustC_objects_exceptionGetContext(slow_obj);
                    alifRustC_objects_decref(slow_obj);
                }
                slow_toggle = if slow_toggle == 0 { 1 } else { 0 };
            }
            alifRustC_objects_exceptionSetContext(v, exc_value);
        }
        else {
            alifRustC_objects_decref(exc_value);
        }
    }
    if alifRustC_objects_isExceptionInstance(v) != 0 {
        tb = alifRustC_objects_excTraceback(v);
    }
    let t = alifRustC_objects_typeOf(v);
    alifRustC_objects_incref(t);
    alifRustObjects_errRestore(thread, t, v, tb);
}

// `_alifErr_setKeyError` (Errors.cpp:157) و`_alifErr_setString` (Errors.cpp:169).
extern "C" {
    fn alifRustC_objects_threadGet() -> *mut c_void;
    fn alifRustC_objects_keyErrorObj() -> *mut c_void;
    fn alifRustC_objects_callOneArg(f: *mut c_void, a: *mut c_void) -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errSetKeyError(arg: *mut c_void) {
    let thread = alifRustC_objects_threadGet();
    let exc = alifRustC_objects_callOneArg(alifRustC_objects_keyErrorObj(), arg);
    if exc.is_null() {
        // المتصل بيتوقع أن الخطأ مضبوط على أي حال.
        return;
    }
    alifRustObjects_errSetObject(thread, alifRustC_objects_typeOf(exc), exc);
    alifRustC_objects_decref(exc);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errSetString(
    thread: *mut c_void,
    exception: *mut c_void,
    s: *const core::ffi::c_char,
) {
    let value = alifRustC_objects_uStrFromString(s);
    if !value.is_null() {
        alifRustObjects_errSetObject(thread, exception, value);
        alifRustC_objects_decref(value);
    }
}

// `_alifErr_setHandledException` (Errors.cpp:286) و`_alifErr_chainStackItem` (:313)
// و`_alifErr_chainExceptions1` (:?): 29 سطرًا.
extern "C" {
    fn alifRustC_objects_errOccurredThread(thread: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_excInfoValue(thread: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setExcInfoValue(thread: *mut c_void, v: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errSetHandledException(thread: *mut c_void, exc: *mut c_void) {
    // ALIF_XSETREF(excInfo->excValue, ALIF_XNEWREF(exc == ALIF_NONE ? nullptr : exc))
    let new_value = if exc.is_null() || exc == alifRustC_objects_noneObj() {
        core::ptr::null_mut()
    }
    else {
        alifRustC_objects_incref(exc);
        exc
    };
    let old = alifRustC_objects_excInfoValue(thread);
    alifRustC_objects_setExcInfoValue(thread, new_value);
    alifRustC_objects_xdecref(old);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errChainStackItem() {
    let tstate = alifRustC_objects_threadGet();
    let held = alifRustC_objects_excInfoValue(tstate);
    if held.is_null() || held == alifRustC_objects_noneObj() {
        return;
    }
    let exc = alifRustC_objects_errGetRaisedException(tstate);
    alifRustObjects_errSetObject(tstate, alifRustC_objects_typeOf(exc), exc);
    alifRustC_objects_decref(exc);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errChainExceptions1(exc: *mut c_void) {
    if exc.is_null() {
        return;
    }
    let thread = alifRustC_objects_threadGet();
    if !alifRustC_objects_errOccurredThread(thread).is_null() {
        let exc2 = alifRustC_objects_errGetRaisedException(thread);
        alifRustC_objects_exceptionSetContext(exc2, exc);
        alifRustC_objects_errSetRaisedException(thread, exc2);
    }
    else {
        alifRustC_objects_errSetRaisedException(thread, exc);
    }
}


/// `set_addKey`: hash first, and a failed hash is the whole answer — the entry is never
/// touched, which is what makes a key whose `__hash__` raises a no-op for the set.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setAddKey(
    so: *mut c_void,
    key: *mut c_void,
) -> AlifIntT {
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        return -1;
    }
    alifRustObjects_setAddEntry(so, key, hash)
}

// `alifErr_givenExceptionMatches` (Errors.cpp:195): 26 lines, moved whole.
extern "C" {
    fn alifRustC_objects_tupleGetItem(t: *mut c_void, i: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_isSubType(a: *mut c_void, b: *mut c_void) -> AlifIntT;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errGivenExceptionMatches(
    err: *mut c_void,
    exc: *mut c_void,
) -> AlifIntT {
    if err.is_null() || exc.is_null() {
        return 0;
    }
    if alifRustC_objects_isExactTupleOrSub(exc) != 0 {
        let n = alifRustC_objects_tupleSize(exc);
        let mut i: AlifSizeT = 0;
        while i < n {
            if alifRustObjects_errGivenExceptionMatches(err, alifRustC_objects_tupleGetItem(exc, i)) != 0 {
                return 1;
            }
            i += 1;
        }
        return 0;
    }
    let mut e = err;
    if alifRustC_objects_isExceptionInstance(e) != 0 {
        e = alifRustC_objects_typeOf(e);
    }
    if alifRustC_objects_isExceptionClass(e) != 0 && alifRustC_objects_isExceptionClass(exc) != 0 {
        return alifRustC_objects_isSubType(e, exc);
    }
    if e == exc { 1 } else { 0 }
}

// `_alifErr_createException` (Errors.cpp:32): 24 lines, moved whole.
extern "C" {
    fn alifRustC_objects_callKw(f: *mut c_void, args: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_errFormatNotException(ty: *mut c_void, exc: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_errCreateException(
    ty: *mut c_void,
    value: *mut c_void,
) -> *mut c_void {
    let mut exc: *mut c_void;
    if value.is_null() || value == alifRustC_objects_noneObj() {
        exc = alifRustC_objects_callNoArgs(ty);
    }
    else if alifRustC_objects_isExactTupleOrSub(value) != 0 {
        exc = alifRustC_objects_callKw(ty, value);
    }
    else {
        exc = alifRustC_objects_callOneArg(ty, value);
    }
    if !exc.is_null() && alifRustC_objects_isExceptionInstance(exc) == 0 {
        alifRustC_objects_errFormatNotException(ty, exc);
        alifRustC_objects_decref(exc);
        exc = core::ptr::null_mut();
    }
    exc
}

// `alifOS_strToULong` (AlifStrToULong.cpp:100): 213 lines, moved whole.
// Branch map: case 0 (87-147), case 16 (148-169), case 8 (170-191), case 2 (192-215),
// base check + zero skip (216-229), conversion loop + overflow (230-269), tail/overflowed (270-285).
extern "C" {
    fn alifRustC_objects_digitLimit(base: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_smallMax(base: AlifIntT) -> u64;
    fn alifRustC_objects_isSpaceC(c: AlifIntT) -> AlifIntT;
    fn alifRustC_objects_setErrnoRange();
}

const AR_DIGIT1: u8 = 216;
const AR_DIGIT2: u8 = 217;
const AR_X: u8 = 179;
const AR_O: u8 = 133;
const AR_B: u8 = 171;

unsafe fn str_to_ulong_overflowed(s: *const u8, ptr: *mut *mut u8, base: AlifIntT) -> u64 {
    if !ptr.is_null() {
        let mut p = s;
        while alifRustC_objects_digitValue(*p as AlifIntT) < base {
            p = p.add(1);
        }
        *ptr = p as *mut u8;
    }
    alifRustC_objects_setErrnoRange();
    u64::MAX
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_strToULong(
    s0: *const u8,
    ptr: *mut *mut u8,
    base0: AlifIntT,
) -> u64 {
    let mut s = s0;
    let mut base = base0;
    let mut result: u64 = 0;
    let mut ov_limit: AlifIntT;

    // skip leading white space
    while *s != 0 && alifRustC_objects_isSpaceC(*s as AlifIntT) != 0 {
        s = s.add(1);
    }

    match base {
        0 => {
            if *s == b'0' {
                s = s.add(1);
                if *s == AR_DIGIT1 || *s == AR_DIGIT2 { s = s.add(1); }
                if *s == AR_X || *s == b'x' || *s == b'X' {
                    let bad = alifRustC_objects_digitValue(*s.add(1) as AlifIntT) >= 16;
                    if bad {
                        if !ptr.is_null() { *ptr = s as *mut u8; }
                        return 0;
                    }
                    s = s.add(1);
                    base = 16;
                }
                else if *s == AR_O || *s == b'o' || *s == b'O' {
                    let bad = alifRustC_objects_digitValue(*s.add(1) as AlifIntT) >= 8;
                    if bad {
                        if !ptr.is_null() { *ptr = s as *mut u8; }
                        return 0;
                    }
                    s = s.add(1);
                    base = 8;
                }
                else if *s == AR_B || *s == b'b' || *s == b'B' {
                    let bad = alifRustC_objects_digitValue(*s.add(1) as AlifIntT) >= 2;
                    if bad {
                        if !ptr.is_null() { *ptr = s as *mut u8; }
                        return 0;
                    }
                    s = s.add(1);
                    base = 2;
                }
                else {
                    // C++ (AlifStrToULong.cpp:169-177): skip the zeroes and the
                    // spaces, hand the pointer back and return 0 — it does not
                    // fall through to the base check.
                    while *s == b'0' { s = s.add(1); }
                    while *s != 0 && alifRustC_objects_isSpaceC(*s as AlifIntT) != 0 { s = s.add(1); }
                    if !ptr.is_null() { *ptr = s as *mut u8; }
                    return 0;
                }
            }
            else {
                base = 10;
            }
        }
        16 => {
            if *s == b'0' {
                s = s.add(1);
                if *s == AR_DIGIT1 || *s == AR_DIGIT2 { s = s.add(1); }
                if *s == AR_X || *s == b'x' || *s == b'X' {
                    let bad = alifRustC_objects_digitValue(*s.add(1) as AlifIntT) >= 16;
                    if bad {
                        if !ptr.is_null() { *ptr = s as *mut u8; }
                        return 0;
                    }
                    s = s.add(1);
                }
            }
        }
        8 => {
            if *s == b'0' {
                s = s.add(1);
                if *s == AR_DIGIT1 || *s == AR_DIGIT2 { s = s.add(1); }
                if *s == AR_O || *s == b'o' || *s == b'O' {
                    let bad = alifRustC_objects_digitValue(*s.add(1) as AlifIntT) >= 8;
                    if bad {
                        if !ptr.is_null() { *ptr = s as *mut u8; }
                        return 0;
                    }
                    s = s.add(1);
                }
            }
        }
        2 => {
            if *s == b'0' {
                s = s.add(1);
                if *s == AR_DIGIT1 || *s == AR_DIGIT2 { s = s.add(1); }
                if *s == AR_B || *s == b'b' || *s == b'B' {
                    let bad = alifRustC_objects_digitValue(*s.add(1) as AlifIntT) >= 2;
                    if bad {
                        if !ptr.is_null() { *ptr = s as *mut u8; }
                        return 0;
                    }
                    s = s.add(1);
                }
            }
        }
        _ => {}
    }

    // catch silly bases
    if base < 2 || base > 36 {
        if !ptr.is_null() { *ptr = s as *mut u8; }
        return 0;
    }

    // skip leading zeroes
    while *s == b'0' { s = s.add(1); }
    if *s == AR_DIGIT1 || *s == AR_DIGIT2 { s = s.add(1); }

    ov_limit = alifRustC_objects_digitLimit(base);

    loop {
        let c = alifRustC_objects_digitValue(*s as AlifIntT);
        if c >= base { break; }
        if ov_limit > 0 {
            result = result.wrapping_mul(base as u64).wrapping_add(c as u64);
        }
        else {
            if ov_limit < 0 {
                return str_to_ulong_overflowed(s, ptr, base);
            }
            if result > alifRustC_objects_smallMax(base) {
                return str_to_ulong_overflowed(s, ptr, base);
            }
            result = result.wrapping_mul(base as u64);
            let temp_result = result.wrapping_add(c as u64);
            if temp_result < result {
                return str_to_ulong_overflowed(s, ptr, base);
            }
            result = temp_result;
        }
        s = s.add(1);
        ov_limit -= 1;
        if *s == AR_DIGIT1 || *s == AR_DIGIT2 { s = s.add(1); }
    }

    if !ptr.is_null() { *ptr = s as *mut u8; }
    result
}

