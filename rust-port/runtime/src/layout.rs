//! مرايا البنى المشتركة بين ++C ورست.
//!
//! اصطلاح واحد لكل المرايا في المستودع:
//! - ++C يصدّر `alifRustC_<lane><Struct>Layout(uint64_t* out, int32_t n)`:
//!   `out[0]` = `sizeof`، ثم الإزاحات بترتيب التصريح.
//! - رست تعرّف `#[repr(C)]` بنفس الترتيب، وتقارن الأرقام في `ensure_*_layout()`
//!   عند أول استعمال وتُجهض عند أول اختلاف.
//!
//! السبب: إزاحة خاطئة لا تُنتج خطأً، بل تُنتج بنية تالفة تُقرأ كأنها صحيحة.

use std::ffi::{c_int, c_void};
use std::sync::atomic::{AtomicU32, Ordering};

pub type P = *mut c_void;

/// إزاحة `item` داخل `AlifListObject`. رقم يملكه هذا الملف، ويُتحقق منه مقابل
/// `offsetof(AlifListObject, item)` عند أول استعمال.
pub const LIST_ITEM_OFF: usize = 40;

/// مرآة `AlifListObject`: رأس غير شفاف بعدد بايتات ثابت، ثم الحقلان اللذان
/// يقرأهما المنطق المنقول. إزاحات رأس `AlifObject` تُؤخذ من تصدير مسار نموذج
/// الكائنات (`alifRustC_objectLayout`) ولا تُصدَّر هنا مرة ثانية.
#[repr(C)]
pub struct ListMirror {
    head: [u8; LIST_ITEM_OFF],
    pub item: *mut P,
    pub allocated: i64,
}

extern "C" {
    fn alifRustC_listLayout(out: *mut u64, n: c_int) -> c_int;
}

static LIST_LAYOUT_OK: AtomicU32 = AtomicU32::new(0);

pub unsafe fn ensure_list_layout() {
    if LIST_LAYOUT_OK.load(Ordering::Relaxed) == 1 {
        return;
    }
    let mut c = [0u64; 3];
    if alifRustC_listLayout(c.as_mut_ptr(), 3) != 0 {
        eprintln!("[list] فشل قراءة تخطيط AlifListObject من ++C");
        std::process::abort();
    }
    let mine: [u64; 3] = [
        core::mem::size_of::<ListMirror>() as u64,
        core::mem::offset_of!(ListMirror, item) as u64,
        core::mem::offset_of!(ListMirror, allocated) as u64,
    ];
    for i in 0..3 {
        if c[i] != mine[i] {
            eprintln!(
                "[list] تخطيط AlifListObject مختلف عند {i}: ++C {} ورست {}",
                c[i], mine[i]
            );
            std::process::abort();
        }
    }
    LIST_LAYOUT_OK.store(1, Ordering::Relaxed);
}
