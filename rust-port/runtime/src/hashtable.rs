//! `HashTable.cpp`: الجدول المتسلسل، والتحميل، وإعادة التوزيع.
//!
//! البنية `AlifHashTableT` تعيش في ترويسة ++C ويقرأها غير هذا الملف، فلها هنا
//! مرآة `#[repr(C)]` تُقارن إزاحاتها بإزاحات ++C قبل أول استعمال، كما يفعل
//! نقل النص. والمنطق كله في رست: التحميل، والبحث، والوضع، وإعادة التوزيع،
//! والتدمير.
//!
//! النداءات الراجعة (تجزئة، مقارنة، تحرير) لا تُطابق توقيعاتها في رست: تمرّ
//! مؤشرات مبهمة إلى جسور ++C تناديها بتوقيعها الأصلي. مطابقة توقيع مؤشر دالة
//! ++C في رست تعمل على منصّة وتنكسر على أخرى، ولا حاجة إليها هنا.

use core::ffi::c_void;
use core::ptr::{null_mut, write_bytes};
use core::sync::atomic::{AtomicU32, Ordering};

pub type P = *mut c_void;

const HASHTABLE_MIN_SIZE: usize = 16;
const HASHTABLE_HIGH: f32 = 0.50;
const HASHTABLE_LOW: f32 = 0.10;
const HASHTABLE_REHASH_FACTOR: f32 = 2.0 / (HASHTABLE_LOW + HASHTABLE_HIGH);

/// `AlifSListItemT`.
#[repr(C)]
pub struct SListItem {
    pub next: *mut SListItem,
}

/// `AlifSListT`.
#[repr(C)]
pub struct SList {
    pub head: *mut SListItem,
}

/// `AlifHashTableEntryT`.
#[repr(C)]
pub struct Entry {
    pub item: SListItem,
    pub key_hash: u64,
    pub key: *mut c_void,
    pub value: *mut c_void,
}

/// `AlifHashTableAllocatorT`.
#[repr(C)]
pub struct Alloc {
    pub malloc: *const c_void,
    pub free: *const c_void,
}

/// `AlifHashTableT`.
#[repr(C)]
pub struct Ht {
    pub nentries: usize,
    pub nbuckets: usize,
    pub buckets: *mut SList,
    pub get_entry: *const c_void,
    pub hash: *const c_void,
    pub compare: *const c_void,
    pub key_destroy: *const c_void,
    pub value_destroy: *const c_void,
    pub alloc: Alloc,
}

extern "C" {
    fn alifRustC_htHashRaw(key: *const c_void) -> u64;
    fn alifRustC_htCallHash(f: *const c_void, key: *const c_void) -> u64;
    fn alifRustC_htCallCompare(f: *const c_void, a: *const c_void, b: *const c_void) -> i32;
    fn alifRustC_htCallDestroy(f: *const c_void, p: *mut c_void);
    fn alifRustC_htCallMalloc(f: *const c_void, size: u64) -> *mut c_void;
    fn alifRustC_htCallFree(f: *const c_void, p: *mut c_void);
    fn alifRustC_htDefaultAlloc(m: *mut *const c_void, f: *mut *const c_void);
    fn alifRustC_htLayoutOffsets(out: *mut u64, n: i32) -> i32;
    fn alifRustC_htCallGetEntry(f: *const c_void, ht: *mut Ht, key: *const c_void) -> *mut c_void;
    fn alifRustC_htGenericAddr() -> *const c_void;
    fn alifRustC_htPtrAddr() -> *const c_void;
    fn alifRustC_htHashPtrAddr() -> *const c_void;
    fn alifRustC_htCompareDirectAddr() -> *const c_void;
}

static LAYOUT_OK: AtomicU32 = AtomicU32::new(0);

/// التحقق من المرآة مرة واحدة: الطول، وكل إزاحة يعرفها رست.
unsafe fn ensure_layout() {
    if LAYOUT_OK.load(Ordering::Relaxed) == 1 {
        return;
    }
    // 0: sizeof(Ht) 1: nentries 2: nbuckets 3: buckets 4: get_entry 5: hash
    // 6: compare 7: key_destroy 8: value_destroy 9: alloc
    // 10: sizeof(Entry) 11: entry.key_hash 12: entry.key 13: entry.value
    // 14: sizeof(SList) 15: sizeof(Alloc)
    let mut c = [0u64; 16];
    if alifRustC_htLayoutOffsets(c.as_mut_ptr(), 16) != 0 {
        eprintln!("[hashtable] فشل قراءة تخطيط ++C");
        std::process::abort();
    }
    let mine: [u64; 16] = [
        core::mem::size_of::<Ht>() as u64,
        core::mem::offset_of!(Ht, nentries) as u64,
        core::mem::offset_of!(Ht, nbuckets) as u64,
        core::mem::offset_of!(Ht, buckets) as u64,
        core::mem::offset_of!(Ht, get_entry) as u64,
        core::mem::offset_of!(Ht, hash) as u64,
        core::mem::offset_of!(Ht, compare) as u64,
        core::mem::offset_of!(Ht, key_destroy) as u64,
        core::mem::offset_of!(Ht, value_destroy) as u64,
        core::mem::offset_of!(Ht, alloc) as u64,
        core::mem::size_of::<Entry>() as u64,
        core::mem::offset_of!(Entry, key_hash) as u64,
        core::mem::offset_of!(Entry, key) as u64,
        core::mem::offset_of!(Entry, value) as u64,
        core::mem::size_of::<SList>() as u64,
        core::mem::size_of::<Alloc>() as u64,
    ];
    for i in 0..16 {
        if c[i] != mine[i] {
            eprintln!("[hashtable] تخطيط غير متوقع عند {i}: ++C {} ورست {}", c[i], mine[i]);
            std::process::abort();
        }
    }
    LAYOUT_OK.store(1, Ordering::Relaxed);
}

#[inline]
unsafe fn prepend(list: *mut SList, item: *mut SListItem) {
    (*item).next = (*list).head;
    (*list).head = item;
}

#[inline]
unsafe fn table_head(ht: *mut Ht, bucket: usize) -> *mut Entry {
    (*(*ht).buckets.add(bucket)).head as *mut Entry
}

/// `round_size`: أصغر قوة للاثنين لا تقلّ عن `s`، وبحدّ أدنى 16.
fn round_size(mut s: usize) -> usize {
    if s < HASHTABLE_MIN_SIZE {
        return HASHTABLE_MIN_SIZE;
    }
    let mut i = 1usize;
    while i < s {
        i <<= 1;
    }
    s = i;
    s
}

/// `alifHashTable_getEntryGeneric`: بحث بالمقارنة.
#[no_mangle]
pub unsafe extern "C" fn alifRustHashTable_getEntryGeneric(ht: *mut Ht, key: *const c_void) -> *mut c_void {
    get_entry_generic(ht, key) as *mut c_void
}

/// `alifHashTable_getEntryPtr`: بحث بهوية المؤشر.
#[no_mangle]
pub unsafe extern "C" fn alifRustHashTable_getEntryPtr(ht: *mut Ht, key: *const c_void) -> *mut c_void {
    get_entry_ptr(ht, key) as *mut c_void
}

unsafe fn get_entry_generic(ht: *mut Ht, key: *const c_void) -> *mut Entry {
    let key_hash = alifRustC_htCallHash((*ht).hash, key);
    let index = (key_hash as usize) & ((*ht).nbuckets - 1);
    let mut entry = table_head(ht, index);
    loop {
        if entry.is_null() {
            return null_mut();
        }
        if (*entry).key_hash == key_hash
            && alifRustC_htCallCompare((*ht).compare, key, (*entry).key) != 0
        {
            break;
        }
        entry = (*entry).item.next as *mut Entry;
    }
    entry
}

/// `alifHashTable_getEntryPtr`: بحث بهوية المؤشر.
unsafe fn get_entry_ptr(ht: *mut Ht, key: *const c_void) -> *mut Entry {
    let key_hash = alifRustC_htHashRaw(key);
    let index = (key_hash as usize) & ((*ht).nbuckets - 1);
    let mut entry = table_head(ht, index);
    loop {
        if entry.is_null() {
            return null_mut();
        }
        if (*entry).key == key as *mut c_void {
            break;
        }
        entry = (*entry).item.next as *mut Entry;
    }
    entry
}

/// `hashTable_rehash`.
unsafe fn rehash(ht: *mut Ht) -> i32 {
    let new_size = round_size(((*ht).nentries as f32 * HASHTABLE_REHASH_FACTOR) as usize);
    if new_size == (*ht).nbuckets {
        return 0;
    }

    let buckets_size = new_size * core::mem::size_of::<SList>();
    let new_buckets = alifRustC_htCallMalloc((*ht).alloc.malloc, buckets_size as u64) as *mut SList;
    if new_buckets.is_null() {
        return -1;
    }
    write_bytes(new_buckets, 0, new_size);

    let mut bucket = 0;
    while bucket < (*ht).nbuckets {
        let mut entry = table_head(ht, bucket);
        while !entry.is_null() {
            let next = (*entry).item.next as *mut Entry;
            let entry_index = ((*entry).key_hash as usize) & (new_size - 1);
            prepend(new_buckets.add(entry_index), &mut (*entry).item);
            entry = next;
        }
        bucket += 1;
    }

    alifRustC_htCallFree((*ht).alloc.free, (*ht).buckets as *mut c_void);
    (*ht).nbuckets = new_size;
    (*ht).buckets = new_buckets;
    0
}

/// `_alifHashTable_set`.
#[no_mangle]
pub unsafe extern "C" fn alifRustHashTable_set(ht: *mut Ht, key: *const c_void, value: *mut c_void) -> i32 {
    ensure_layout();

    let entry = alifRustC_htCallMalloc((*ht).alloc.malloc,
                                       core::mem::size_of::<Entry>() as u64) as *mut Entry;
    if entry.is_null() {
        return -1;
    }

    (*entry).key_hash = alifRustC_htCallHash((*ht).hash, key);
    (*entry).key = key as *mut c_void;
    (*entry).value = value;

    (*ht).nentries += 1;
    if ((*ht).nentries as f32 / (*ht).nbuckets as f32) > HASHTABLE_HIGH {
        if rehash(ht) < 0 {
            (*ht).nentries -= 1;
            alifRustC_htCallFree((*ht).alloc.free, entry as *mut c_void);
            return -1;
        }
    }

    let index = ((*entry).key_hash as usize) & ((*ht).nbuckets - 1);
    prepend((*ht).buckets.add(index), &mut (*entry).item);
    0
}

/// `_alifHashTable_get`.
#[no_mangle]
pub unsafe extern "C" fn alifRustHashTable_get(ht: *mut Ht, key: *const c_void) -> *mut c_void {
    ensure_layout();

    // getEntryFunc مؤشر دالة ++C: يُنادَى عبر جسر بتوقيعه، لا بتوقيع رست.
    let entry = alifRustC_htCallGetEntry((*ht).get_entry, ht, key) as *mut Entry;
    if entry.is_null() {
        null_mut()
    } else {
        (*entry).value
    }
}

/// `_alifHashTable_destroyEntry` + `_alifHashTable_destroy`.
#[no_mangle]
pub unsafe extern "C" fn alifRustHashTable_destroy(ht: *mut Ht) {
    ensure_layout();

    let mut i = 0;
    while i < (*ht).nbuckets {
        let mut entry = table_head(ht, i);
        while !entry.is_null() {
            let next = (*entry).item.next as *mut Entry;
            if !(*ht).key_destroy.is_null() {
                alifRustC_htCallDestroy((*ht).key_destroy, (*entry).key);
            }
            if !(*ht).value_destroy.is_null() {
                alifRustC_htCallDestroy((*ht).value_destroy, (*entry).value);
            }
            alifRustC_htCallFree((*ht).alloc.free, entry as *mut c_void);
            entry = next;
        }
        i += 1;
    }

    alifRustC_htCallFree((*ht).alloc.free, (*ht).buckets as *mut c_void);
    alifRustC_htCallFree((*ht).alloc.free, ht as *mut c_void);
}

/// `_alifHashTable_newFull`.
#[no_mangle]
pub unsafe extern "C" fn alifRustHashTable_newFull(
    hash_func: *const c_void,
    compare_func: *const c_void,
    key_destroy: *const c_void,
    value_destroy: *const c_void,
    allocator: *const Alloc,
) -> *mut Ht {
    ensure_layout();

    let alloc = if allocator.is_null() {
        let mut m: *const c_void = null_mut();
        let mut f: *const c_void = null_mut();
        alifRustC_htDefaultAlloc(&mut m, &mut f);
        Alloc { malloc: m, free: f }
    } else {
        Alloc { malloc: (*allocator).malloc, free: (*allocator).free }
    };

    let ht = alifRustC_htCallMalloc(alloc.malloc, core::mem::size_of::<Ht>() as u64) as *mut Ht;
    if ht.is_null() {
        return ht;
    }

    (*ht).nbuckets = HASHTABLE_MIN_SIZE;
    (*ht).nentries = 0;

    let buckets_size = (*ht).nbuckets * core::mem::size_of::<SList>();
    (*ht).buckets = alifRustC_htCallMalloc(alloc.malloc, buckets_size as u64) as *mut SList;
    if (*ht).buckets.is_null() {
        alifRustC_htCallFree(alloc.free, ht as *mut c_void);
        return null_mut();
    }
    write_bytes((*ht).buckets, 0, (*ht).nbuckets);

    (*ht).get_entry = alifRustC_htGenericAddr();
    (*ht).hash = hash_func;
    (*ht).compare = compare_func;
    (*ht).key_destroy = key_destroy;
    (*ht).value_destroy = value_destroy;
    (*ht).alloc = alloc;
    if hash_func == alifRustC_htHashPtrAddr() && compare_func == alifRustC_htCompareDirectAddr() {
        (*ht).get_entry = alifRustC_htPtrAddr();
    }
    ht
}

/// `_alifHashTable_hashPtr`.
#[no_mangle]
pub unsafe extern "C" fn alifRustHashTable_hashPtr(key: *const c_void) -> u64 {
    alifRustC_htHashRaw(key)
}

/// `_alifHashTable_compareDirect`.
#[no_mangle]
pub unsafe extern "C" fn alifRustHashTable_compareDirect(a: *const c_void, b: *const c_void) -> i32 {
    (a == b) as i32
}
