//! وحدة برمجيات_ترميز: نقل _CodecsModule.cpp إلى رست.

use crate::rt::*;
use std::ptr::null_mut;

/// تسجيل دالة بحث عن الترميزات. ترجع لا_شيء عند النجاح، وفارغاً عند الخطأ
/// (نفس سلوك النسخة ++C).
#[no_mangle]
pub unsafe extern "C" fn alifRustCodecs_register(_module: P, search_function: P) -> P {
    if alifRustC_codecRegister(search_function) != 0 {
        return null_mut();
    }
    alifRustC_none()
}
