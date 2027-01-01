//! `StringTokenizer.cpp`: `decode_str` — تحويل المدخل إلى UTF-8 والتحقق من ترويسة الترميز.
//! حقول `TokenState` تُقرأ وتُكتب عبر جسور عنوان إلى بنية ++C (وصول لا نسخ).

type P = *mut core::ffi::c_void;

extern "C" {
    fn alifRustC_tokInputAddr(t: P) -> *mut *mut i8;
    fn alifRustC_tokStringAddr(t: P) -> *mut *mut i8;
    fn alifRustC_tokEncAddr(t: P) -> *mut *const i8;
    fn alifRustC_tokDecodingBufferAddr(t: P) -> *mut P;
    fn alifRustC_tokDecodingState(t: P) -> i32;
    fn alifRustC_tokTranslateNewlines(input: *const i8, single: i32, preserve: i32, t: P) -> *mut i8;
    fn alifRustC_tokCheckBom(t: P) -> i32;
    fn alifRustC_tokTranslateIntoUtf8(s: *mut i8, enc: *const i8) -> P;
    fn alifRustC_tokCheckCodingSpec(s: *const i8, len: i64, t: P) -> i32;
    fn alifRustC_tokErrorRet(t: P) -> *mut i8;
    fn alifRustC_tokBytesAsString(o: P) -> *mut i8;
}

/// `DecodingState_`: 0 = `State_Init`، 1 = `State_Seek_Coding`، **2 = `State_Normal`**.
const STATE_NORMAL: i32 = 2;

/// `decode_str` (`StringTokenizer.cpp:47`): يحوّل المدخل إلى UTF-8 بعد فحص BOM
/// وترويسة الترميز في أول سطرين. يرجع النص أو null بعد رفع الخطأ (في ++C).
#[no_mangle]
pub unsafe extern "C" fn alifRustTokenizer_decodeStr(
    input: *const i8,
    single: i32,
    tok: P,
    preserve_crlf: i32,
) -> P {
    let input_addr = alifRustC_tokInputAddr(tok);
    let string_addr = alifRustC_tokStringAddr(tok);
    let enc_addr = alifRustC_tokEncAddr(tok);

    let str_ = alifRustC_tokTranslateNewlines(input, single, preserve_crlf, tok);
    *input_addr = str_;
    *string_addr = str_;
    if str_.is_null() {
        return core::ptr::null_mut();
    }
    *enc_addr = core::ptr::null();
    if alifRustC_tokCheckBom(tok) == 0 {
        return alifRustC_tokErrorRet(tok) as P;
    }
    let mut str_ = *string_addr;
    let mut utf8: P = core::ptr::null_mut();
    if !(*enc_addr).is_null() {
        utf8 = alifRustC_tokTranslateIntoUtf8(str_, *enc_addr);
        if utf8.is_null() {
            return alifRustC_tokErrorRet(tok) as P;
        }
        str_ = alifRustC_tokBytesAsString(utf8);
    }

    let mut newl: [*const i8; 2] = [core::ptr::null(); 2];
    let mut lineno: usize = 0;
    let mut s = str_ as *const i8;
    loop {
        if *s == 0 {
            break;
        } else if *s == b'\n' as i8 {
            newl[lineno] = s;
            lineno += 1;
            if lineno == 2 {
                break;
            }
        }
        s = s.offset(1);
    }

    *enc_addr = core::ptr::null();
    if !newl[0].is_null() {
        let len = newl[0].offset_from(str_ as *const i8) as i64;
        if alifRustC_tokCheckCodingSpec(str_ as *const i8, len, tok) == 0 {
            return core::ptr::null_mut();
        }
        if (*enc_addr).is_null()
            && alifRustC_tokDecodingState(tok) != STATE_NORMAL
            && !newl[1].is_null()
        {
            let s2 = newl[0].offset(1);
            let len2 = newl[1].offset_from(newl[0]) as i64;
            if alifRustC_tokCheckCodingSpec(s2, len2, tok) == 0 {
                return core::ptr::null_mut();
            }
        }
    }
    if !(*enc_addr).is_null() {
        utf8 = alifRustC_tokTranslateIntoUtf8(str_, *enc_addr);
        if utf8.is_null() {
            return alifRustC_tokErrorRet(tok) as P;
        }
        str_ = alifRustC_tokBytesAsString(utf8);
    }
    *alifRustC_tokDecodingBufferAddr(tok) = utf8;
    str_ as P
}
