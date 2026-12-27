//! AlifWStringList: قائمة نصوص عريضة تنمو بالحجز، بنفس سلوك ++C حرفيًا.
//!
//! البنية تبقى في ++C؛ رست تصل إليها بحواشٍ (طول، مؤشر العناصر) ولا تكرّر تخطيطها.

use std::ffi::{c_void, c_int};

pub type P = *mut c_void;

extern "C" {
    fn alifRustC_wslLength(list: P) -> i64;
    fn alifRustC_wslItems(list: P) -> *mut *mut i32;
    fn alifRustC_wslSetLength(list: P, len: i64);
    fn alifRustC_wslSetItems(list: P, items: *mut *mut i32);
    fn alifRustC_wcsDup(s: *const i32) -> *mut i32;
    fn alifRustC_dataAlloc(size: u64) -> *mut c_void;
    fn alifRustC_dataRealloc(p: *mut c_void, size: u64) -> *mut c_void;
    fn alifRustC_dataFree(p: *mut c_void);
}

const ITEM_SIZE: u64 = 8; // sizeof(wchar_t*) على لينكس
const OK: c_int = 0;
const NO_MEMORY: c_int = 1;
const ERR_INDEX: c_int = 2;

/// `_alifWStringList_clear`
#[no_mangle]
pub unsafe extern "C" fn alifRustWStringList_clear(list: P) {
    let len = alifRustC_wslLength(list);
    let items = alifRustC_wslItems(list);
    let mut i = 0;
    while i < len {
        alifRustC_dataFree(*items.offset(i as isize) as *mut c_void);
        i += 1;
    }
    alifRustC_dataFree(items as *mut c_void);
    alifRustC_wslSetLength(list, 0);
    alifRustC_wslSetItems(list, std::ptr::null_mut());
}

/// `_alifWStringList_copy`: نسخة عميقة، ثم استبدال محتوى الهدف.
#[no_mangle]
pub unsafe extern "C" fn alifRustWStringList_copy(dst: P, src: P) -> c_int {
    let src_len = alifRustC_wslLength(src);
    if src_len == 0 {
        alifRustWStringList_clear(dst);
        return 0;
    }
    let size = (src_len as u64) * ITEM_SIZE;
    let items = alifRustC_dataAlloc(size) as *mut *mut i32;
    if items.is_null() {
        return -1;
    }
    let src_items = alifRustC_wslItems(src);
    let mut i: i64 = 0;
    while i < src_len {
        let item = alifRustC_wcsDup(*src_items.offset(i as isize));
        if item.is_null() {
            // تنظيف ما نُسخ حتى الآن
            let mut j: i64 = 0;
            while j < i {
                alifRustC_dataFree(*items.offset(j as isize) as *mut c_void);
                j += 1;
            }
            alifRustC_dataFree(items as *mut c_void);
            return -1;
        }
        *items.offset(i as isize) = item;
        i += 1;
    }
    alifRustWStringList_clear(dst);
    alifRustC_wslSetItems(dst, items);
    alifRustC_wslSetLength(dst, src_len);
    0
}

/// `alifWStringList_insert`: إدراج في موضع، والفهرس الأكبر من الطول يُقصّ إليه.
#[no_mangle]
pub unsafe extern "C" fn alifRustWStringList_insert(list: P, index: i64, item: *const i32) -> c_int {
    let len = alifRustC_wslLength(list);
    if len == i64::MAX {
        return NO_MEMORY;
    }
    if index < 0 {
        return ERR_INDEX;
    }
    let mut index = index;
    if index > len {
        index = len;
    }
    let item2 = alifRustC_wcsDup(item);
    if item2.is_null() {
        return NO_MEMORY;
    }
    let size = ((len + 1) as u64) * ITEM_SIZE;
    let items2 = alifRustC_dataRealloc(alifRustC_wslItems(list) as *mut c_void, size) as *mut *mut i32;
    if items2.is_null() {
        alifRustC_dataFree(item2 as *mut c_void);
        return NO_MEMORY;
    }
    if index < len {
        std::ptr::copy(
            items2.offset(index as isize),
            items2.offset((index + 1) as isize),
            (len - index) as usize,
        );
    }
    *items2.offset(index as isize) = item2;
    alifRustC_wslSetItems(list, items2);
    alifRustC_wslSetLength(list, len + 1);
    OK
}

/// `alifWStringList_append`
#[no_mangle]
pub unsafe extern "C" fn alifRustWStringList_append(list: P, item: *const i32) -> c_int {
    alifRustWStringList_insert(list, alifRustC_wslLength(list), item)
}

/// `_alifWStringList_extend`
#[no_mangle]
pub unsafe extern "C" fn alifRustWStringList_extend(list: P, list2: P) -> c_int {
    let len2 = alifRustC_wslLength(list2);
    let items2 = alifRustC_wslItems(list2);
    let mut i: i64 = 0;
    while i < len2 {
        let status = alifRustWStringList_append(list, *items2.offset(i as isize));
        if status != OK {
            return status;
        }
        i += 1;
    }
    OK
}
