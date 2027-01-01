//! `Marshal.cpp` — جانب القراءة: `r_object` وحده.
//!
//! الحالة (`RFILE`: العمق، `allowCode`، جدول المراجع) تبقى في ++C، وكل جسر هنا
//! **وصول لا نسخة**: لا يخزّن رست عمقًا ولا عنصر جدول بين نداءين.

use core::ffi::c_void;

type AlifIntT = i32;
type AlifSizeT = i64;

const EOF: AlifIntT = -1;
const FLAG_REF: AlifIntT = 0x80;
const SIZE32_MAX: AlifSizeT = 0x7fff_ffff;

const TYPE_NULL: AlifIntT = b'0' as AlifIntT;
const TYPE_NONE: AlifIntT = b'N' as AlifIntT;
const TYPE_FALSE: AlifIntT = b'F' as AlifIntT;
const TYPE_TRUE: AlifIntT = b'T' as AlifIntT;
const TYPE_STOPITER: AlifIntT = b'S' as AlifIntT;
const TYPE_ELLIPSIS: AlifIntT = b'.' as AlifIntT;
const TYPE_BINARY_FLOAT: AlifIntT = b'g' as AlifIntT;
const TYPE_BINARY_COMPLEX: AlifIntT = b'y' as AlifIntT;
const TYPE_LONG: AlifIntT = b'l' as AlifIntT;
const TYPE_STRING: AlifIntT = b's' as AlifIntT;
const TYPE_SMALL_TUPLE: AlifIntT = b')' as AlifIntT;
const TYPE_TUPLE: AlifIntT = b'(' as AlifIntT;
const TYPE_LIST: AlifIntT = b'[' as AlifIntT;
const TYPE_DICT: AlifIntT = b'{' as AlifIntT;
const TYPE_CODE: AlifIntT = b'c' as AlifIntT;
const TYPE_UNICODE: AlifIntT = b'u' as AlifIntT;
const TYPE_SET: AlifIntT = b'<' as AlifIntT;
const TYPE_FROZENSET: AlifIntT = b'>' as AlifIntT;
const TYPE_INTERNED: AlifIntT = b't' as AlifIntT;
const TYPE_ASCII: AlifIntT = b'a' as AlifIntT;
const TYPE_ASCII_INTERNED: AlifIntT = b'A' as AlifIntT;
const TYPE_SHORT_ASCII: AlifIntT = b'z' as AlifIntT;
const TYPE_SHORT_ASCII_INTERNED: AlifIntT = b'Z' as AlifIntT;
const TYPE_INT: AlifIntT = b'i' as AlifIntT;
const TYPE_INT64: AlifIntT = b'I' as AlifIntT;
const TYPE_FLOAT: AlifIntT = b'f' as AlifIntT;
const TYPE_COMPLEX: AlifIntT = b'x' as AlifIntT;
const TYPE_REF: AlifIntT = b'r' as AlifIntT;

const USTR_1BYTE_KIND: AlifIntT = 1;
const CONSTANT_EMPTY_STR: AlifIntT = 0;

extern "C" {
    // ---- حالة RFILE: وصول، لا نسخة ----
    fn alifRustC_marshal_depthInc(p: *mut c_void) -> AlifIntT;
    fn alifRustC_marshal_depthDec(p: *mut c_void);
    fn alifRustC_marshal_maxDepth() -> AlifIntT;
    fn alifRustC_marshal_allowCode(p: *mut c_void) -> AlifIntT;
    fn alifRustC_marshal_refsLen(p: *mut c_void) -> AlifSizeT;
    fn alifRustC_marshal_refItem(p: *mut c_void, n: AlifSizeT) -> *mut c_void;

    // ---- قرّاء البايتات ----
    fn alifRustC_marshal_rByte(p: *mut c_void) -> AlifIntT;
    fn alifRustC_marshal_rLong(p: *mut c_void) -> i64;
    fn alifRustC_marshal_rString(n: AlifSizeT, p: *mut c_void) -> *const u8;
    fn alifRustC_marshal_rFloatStr(p: *mut c_void) -> f64;
    fn alifRustC_marshal_rFloatBin(p: *mut c_void) -> f64;
    fn alifRustC_marshal_rAlifLong(p: *mut c_void) -> *mut c_void;
    fn alifRustC_marshal_rLong64(p: *mut c_void) -> *mut c_void;
    fn alifRustC_marshal_rRef(o: *mut c_void, flag: AlifIntT, p: *mut c_void) -> *mut c_void;
    fn alifRustC_marshal_rRefReserve(flag: AlifIntT, p: *mut c_void) -> AlifSizeT;
    fn alifRustC_marshal_rRefInsert(o: *mut c_void, idx: AlifSizeT, flag: AlifIntT, p: *mut c_void) -> *mut c_void;

    // ---- بناء الكائنات ----
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_longFromLong(v: i64) -> *mut c_void;
    fn alifRustC_objects_floatFromDouble(v: f64) -> *mut c_void;
    fn alifRustC_objects_bytesFromStringAndSize(s: *const u8, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_marshal_bytesData(b: *mut c_void) -> *mut u8;
    fn alifRustC_marshal_uStrFromKindAndData(kind: AlifIntT, ptr: *const u8, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_marshal_uStrDecodeUTF8(ptr: *const u8, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_marshal_emptyStr() -> *mut c_void;
    fn alifRustC_marshal_internImmortal(o: *mut *mut c_void);
    fn alifRustC_marshal_tupleNew(n: AlifSizeT) -> *mut c_void;
    fn alifRustC_marshal_tupleSetItem(t: *mut c_void, i: AlifSizeT, v: *mut c_void);
    fn alifRustC_marshal_listNew(n: AlifSizeT) -> *mut c_void;
    fn alifRustC_marshal_listSetItem(l: *mut c_void, i: AlifSizeT, v: *mut c_void);
    fn alifRustC_marshal_dictNew() -> *mut c_void;
    fn alifRustC_marshal_dictSetItem(d: *mut c_void, k: *mut c_void, v: *mut c_void) -> AlifIntT;
    fn alifRustC_marshal_setNew() -> *mut c_void;
    fn alifRustC_marshal_frozenSetNew() -> *mut c_void;
    fn alifRustC_marshal_setAdd(s: *mut c_void, v: *mut c_void) -> AlifIntT;
    fn alifRustC_marshal_frozenSetCallNoArgs() -> *mut c_void;
    fn alifRustC_marshal_codeNew(
        argcount: AlifIntT, posonly: AlifIntT, kwonly: AlifIntT, stacksize: AlifIntT, flags: AlifIntT,
        code: *mut c_void, consts: *mut c_void, names: *mut c_void,
        localsplusnames: *mut c_void, localspluskinds: *mut c_void,
        filename: *mut c_void, name: *mut c_void, qualname: *mut c_void,
        firstlineno: AlifIntT, linetable: *mut c_void, exceptiontable: *mut c_void,
    ) -> *mut c_void;

    // ---- ثوابت وأخطاء ----
    fn alifRustC_marshal_none() -> *mut c_void;
    fn alifRustC_marshal_ellipsis() -> *mut c_void;
    fn alifRustC_marshal_false() -> *mut c_void;
    fn alifRustC_marshal_true() -> *mut c_void;
    fn alifRustC_marshal_stopIteration() -> *mut c_void;
    fn alifRustC_objects_errOccurred() -> AlifIntT;
    fn alifRustC_marshal_setValueError(msg: *const u8);
}

/// نداء ذاتي على نفس الموزِّع (الموزِّع في رست، فالتكرار نداء رست لا جسرًا).
unsafe fn r_object(p: *mut c_void) -> *mut c_void {
    alifRustMarshal_rObject(p)
}

unsafe fn bad_size(n: AlifSizeT) -> bool {
    n < 0 || n > SIZE32_MAX
}

/// `_read_ascii`: جسم اللصقة المشتركة بين `TYPE_ASCII*` و`TYPE_SHORT_ASCII*`.
unsafe fn read_ascii(n: AlifSizeT, is_interned: AlifIntT, p: *mut c_void) -> *mut c_void {
    let ptr = alifRustC_marshal_rString(n, p);
    if ptr.is_null() {
        return core::ptr::null_mut();
    }
    let mut v = alifRustC_marshal_uStrFromKindAndData(USTR_1BYTE_KIND, ptr, n);
    if v.is_null() {
        return core::ptr::null_mut();
    }
    if is_interned != 0 {
        alifRustC_marshal_internImmortal(&mut v);
    }
    v
}

/// `_read_tuple`: جسم اللصقة المشتركة بين `TYPE_TUPLE` و`TYPE_SMALL_TUPLE`.
unsafe fn read_tuple(n: AlifSizeT, flag: AlifIntT, p: *mut c_void) -> *mut c_void {
    let mut v = alifRustC_marshal_tupleNew(n);
    if flag != 0 {
        v = alifRustC_marshal_rRef(v, flag, p);
    }
    if v.is_null() {
        return core::ptr::null_mut();
    }
    let mut i: AlifSizeT = 0;
    while i < n {
        let v2 = r_object(p);
        if v2.is_null() {
            if alifRustC_objects_errOccurred() == 0 {
                v = core::ptr::null_mut();
            }
            break;
        }
        alifRustC_marshal_tupleSetItem(v, i, v2);
        i += 1;
    }
    v
}

#[no_mangle]
pub unsafe extern "C" fn alifRustMarshal_rObject(p: *mut c_void) -> *mut c_void {
    let code = alifRustC_marshal_rByte(p);
    if code == EOF {
        return core::ptr::null_mut();
    }

    if alifRustC_marshal_depthInc(p) > alifRustC_marshal_maxDepth() {
        alifRustC_marshal_depthDec(p);
        alifRustC_marshal_setValueError(b"recursion limit exceeded\0".as_ptr());
        return core::ptr::null_mut();
    }

    let flag = code & FLAG_REF;
    let ty = code & !FLAG_REF;
    let mut retval: *mut c_void = core::ptr::null_mut();
    let mut v: *mut c_void;

    match ty {
        TYPE_NULL => {}
        TYPE_NONE => retval = alifRustC_marshal_none(),
        TYPE_STOPITER => retval = alifRustC_marshal_stopIteration(),
        TYPE_ELLIPSIS => retval = alifRustC_marshal_ellipsis(),
        TYPE_FALSE => retval = alifRustC_marshal_false(),
        TYPE_TRUE => retval = alifRustC_marshal_true(),

        TYPE_INT => {
            let n = alifRustC_marshal_rLong(p);
            if n == -1 && alifRustC_objects_errOccurred() != 0 {
                // break
            } else {
                retval = alifRustC_objects_longFromLong(n);
                if flag != 0 {
                    retval = alifRustC_marshal_rRef(retval, flag, p);
                }
            }
        }
        TYPE_INT64 => {
            retval = alifRustC_marshal_rLong64(p);
            if flag != 0 {
                retval = alifRustC_marshal_rRef(retval, flag, p);
            }
        }
        TYPE_LONG => {
            retval = alifRustC_marshal_rAlifLong(p);
            if flag != 0 {
                retval = alifRustC_marshal_rRef(retval, flag, p);
            }
        }
        TYPE_FLOAT => {
            let x = alifRustC_marshal_rFloatStr(p);
            if !(x == -1.0 && alifRustC_objects_errOccurred() != 0) {
                retval = alifRustC_objects_floatFromDouble(x);
                if flag != 0 {
                    retval = alifRustC_marshal_rRef(retval, flag, p);
                }
            }
        }
        TYPE_BINARY_FLOAT => {
            let x = alifRustC_marshal_rFloatBin(p);
            if !(x == -1.0 && alifRustC_objects_errOccurred() != 0) {
                retval = alifRustC_objects_floatFromDouble(x);
                if flag != 0 {
                    retval = alifRustC_marshal_rRef(retval, flag, p);
                }
            }
        }
        // في ++C: يُقرأ العددان ثم يُترك `retval` فارغًا (`alifComplex_fromCComplex` معلَّق).
        TYPE_COMPLEX => {
            let real = alifRustC_marshal_rFloatStr(p);
            if !(real == -1.0 && alifRustC_objects_errOccurred() != 0) {
                let imag = alifRustC_marshal_rFloatStr(p);
                if !(imag == -1.0 && alifRustC_objects_errOccurred() != 0) {
                    if flag != 0 {
                        retval = alifRustC_marshal_rRef(retval, flag, p);
                    }
                }
            }
        }
        TYPE_BINARY_COMPLEX => {
            let real = alifRustC_marshal_rFloatBin(p);
            if !(real == -1.0 && alifRustC_objects_errOccurred() != 0) {
                let imag = alifRustC_marshal_rFloatBin(p);
                if !(imag == -1.0 && alifRustC_objects_errOccurred() != 0) {
                    if flag != 0 {
                        retval = alifRustC_marshal_rRef(retval, flag, p);
                    }
                }
            }
        }
        TYPE_STRING => {
            let n = alifRustC_marshal_rLong(p);
            if !bad_size(n) {
                v = alifRustC_objects_bytesFromStringAndSize(core::ptr::null(), n);
                if !v.is_null() {
                    let ptr = alifRustC_marshal_rString(n, p);
                    if !ptr.is_null() {
                        core::ptr::copy_nonoverlapping(
                            ptr,
                            alifRustC_marshal_bytesData(v),
                            n as usize,
                        );
                        retval = v;
                        if flag != 0 {
                            retval = alifRustC_marshal_rRef(retval, flag, p);
                        }
                    } else {
                        alifRustC_objects_decref(v);
                    }
                }
            }
        }
        TYPE_ASCII_INTERNED | TYPE_ASCII => {
            let is_interned = if ty == TYPE_ASCII_INTERNED { 1 } else { 0 };
            let n = alifRustC_marshal_rLong(p);
            if !bad_size(n) {
                retval = read_ascii(n, is_interned, p);
                if !retval.is_null() && flag != 0 {
                    retval = alifRustC_marshal_rRef(retval, flag, p);
                }
            }
        }
        TYPE_SHORT_ASCII_INTERNED | TYPE_SHORT_ASCII => {
            let is_interned = if ty == TYPE_SHORT_ASCII_INTERNED { 1 } else { 0 };
            let n = alifRustC_marshal_rByte(p) as AlifSizeT;
            if n != EOF as AlifSizeT {
                retval = read_ascii(n, is_interned, p);
                if !retval.is_null() && flag != 0 {
                    retval = alifRustC_marshal_rRef(retval, flag, p);
                }
            }
        }
        TYPE_INTERNED | TYPE_UNICODE => {
            let is_interned = if ty == TYPE_INTERNED { 1 } else { 0 };
            let n = alifRustC_marshal_rLong(p);
            if !bad_size(n) {
                v = if n != 0 {
                    let buffer = alifRustC_marshal_rString(n, p);
                    if buffer.is_null() {
                        core::ptr::null_mut()
                    } else {
                        alifRustC_marshal_uStrDecodeUTF8(buffer, n)
                    }
                } else {
                    alifRustC_marshal_emptyStr()
                };
                if !v.is_null() {
                    if is_interned != 0 {
                        alifRustC_marshal_internImmortal(&mut v);
                    }
                    retval = v;
                    if flag != 0 {
                        retval = alifRustC_marshal_rRef(retval, flag, p);
                    }
                }
            }
        }
        TYPE_SMALL_TUPLE => {
            let n = alifRustC_marshal_rByte(p) as AlifSizeT;
            if n != EOF as AlifSizeT {
                retval = read_tuple(n, flag, p);
            }
        }
        TYPE_TUPLE => {
            let n = alifRustC_marshal_rLong(p);
            if !bad_size(n) {
                retval = read_tuple(n, flag, p);
            }
        }
        TYPE_LIST => {
            let n = alifRustC_marshal_rLong(p);
            if !bad_size(n) {
                v = alifRustC_marshal_listNew(n);
                if flag != 0 {
                    v = alifRustC_marshal_rRef(v, flag, p);
                }
                if !v.is_null() {
                    let mut i: AlifSizeT = 0;
                    while i < n {
                        let v2 = r_object(p);
                        if v2.is_null() {
                            if alifRustC_objects_errOccurred() == 0 {
                                v = core::ptr::null_mut();
                            }
                            break;
                        }
                        alifRustC_marshal_listSetItem(v, i, v2);
                        i += 1;
                    }
                    retval = v;
                }
            }
        }
        TYPE_DICT => {
            v = alifRustC_marshal_dictNew();
            if flag != 0 {
                v = alifRustC_marshal_rRef(v, flag, p);
            }
            if !v.is_null() {
                loop {
                    let key = r_object(p);
                    if key.is_null() {
                        break;
                    }
                    let val = r_object(p);
                    if val.is_null() {
                        alifRustC_objects_decref(key);
                        break;
                    }
                    if alifRustC_marshal_dictSetItem(v, key, val) < 0 {
                        alifRustC_objects_decref(key);
                        alifRustC_objects_decref(val);
                        break;
                    }
                    alifRustC_objects_decref(key);
                    alifRustC_objects_decref(val);
                }
                if alifRustC_objects_errOccurred() != 0 {
                    v = core::ptr::null_mut();
                }
                retval = v;
            }
        }
        TYPE_SET | TYPE_FROZENSET => {
            let n = alifRustC_marshal_rLong(p);
            if !bad_size(n) {
                if n == 0 && ty == TYPE_FROZENSET {
                    v = alifRustC_marshal_frozenSetCallNoArgs();
                    if !v.is_null() {
                        if flag != 0 {
                            v = alifRustC_marshal_rRef(v, flag, p);
                        }
                        retval = v;
                    }
                } else {
                    let mut idx: AlifSizeT = -1;
                    v = if ty == TYPE_SET {
                        alifRustC_marshal_setNew()
                    } else {
                        alifRustC_marshal_frozenSetNew()
                    };
                    if ty == TYPE_SET {
                        if flag != 0 {
                            v = alifRustC_marshal_rRef(v, flag, p);
                        }
                    } else {
                        idx = alifRustC_marshal_rRefReserve(flag, p);
                        if idx < 0 {
                            v = core::ptr::null_mut();
                        }
                    }
                    if !v.is_null() {
                        let mut i: AlifSizeT = 0;
                        while i < n {
                            let v2 = r_object(p);
                            if v2.is_null() {
                                if alifRustC_objects_errOccurred() == 0 {
                                    v = core::ptr::null_mut();
                                }
                                break;
                            }
                            if alifRustC_marshal_setAdd(v, v2) == -1 {
                                alifRustC_objects_decref(v);
                                alifRustC_objects_decref(v2);
                                v = core::ptr::null_mut();
                                break;
                            }
                            alifRustC_objects_decref(v2);
                            i += 1;
                        }
                        if ty != TYPE_SET {
                            v = alifRustC_marshal_rRefInsert(v, idx, flag, p);
                        }
                        retval = v;
                    }
                }
            }
        }
        TYPE_CODE => {
            if alifRustC_marshal_allowCode(p) == 0 {
                // في ++C: رسالة معلَّقة، والمخرج فارغ بلا استثناء.
            } else {
                let idx = alifRustC_marshal_rRefReserve(flag, p);
                if idx >= 0 {
                    retval = read_code(flag, idx, p);
                }
            }
        }
        TYPE_REF => {
            let n = alifRustC_marshal_rLong(p);
            if n >= 0 && n < alifRustC_marshal_refsLen(p) {
                let item = alifRustC_marshal_refItem(p, n);
                if !item.is_null() && item != alifRustC_marshal_none() {
                    retval = alifRustC_objects_newref(item);
                }
            }
        }
        _ => {}
    }

    alifRustC_marshal_depthDec(p);
    retval
}

/// حالة `TYPE_CODE`: تُقرأ الأجزاء هنا، ويُبنى الكائن ويُتحقق منه في ++C بنداء واحد
/// (بنية `AlifCodeConstructor` تبقى هناك، فلا نسخة منها في رست).
unsafe fn read_code(flag: AlifIntT, idx: AlifSizeT, p: *mut c_void) -> *mut c_void {
    // ثمانية كائنات: code, consts, names, localsplusnames, localspluskinds,
    // filename, name, qualname — ثم firstlineno (عدد) ثم linetable و exceptiontable.
    let mut parts: [*mut c_void; 8] = [core::ptr::null_mut(); 8];

    let argcount = alifRustC_marshal_rLong(p) as AlifIntT;
    if argcount == -1 && alifRustC_objects_errOccurred() != 0 {
        return core::ptr::null_mut();
    }
    let posonly = alifRustC_marshal_rLong(p) as AlifIntT;
    if posonly == -1 && alifRustC_objects_errOccurred() != 0 {
        return core::ptr::null_mut();
    }
    let kwonly = alifRustC_marshal_rLong(p) as AlifIntT;
    if kwonly == -1 && alifRustC_objects_errOccurred() != 0 {
        return core::ptr::null_mut();
    }
    let stacksize = alifRustC_marshal_rLong(p) as AlifIntT;
    if stacksize == -1 && alifRustC_objects_errOccurred() != 0 {
        return core::ptr::null_mut();
    }
    let flags = alifRustC_marshal_rLong(p) as AlifIntT;
    if flags == -1 && alifRustC_objects_errOccurred() != 0 {
        return core::ptr::null_mut();
    }

    for slot in parts.iter_mut() {
        let o = r_object(p);
        if o.is_null() {
            for done in parts.iter() {
                if !done.is_null() {
                    alifRustC_objects_decref(*done);
                }
            }
            return core::ptr::null_mut();
        }
        *slot = o;
    }

    let firstlineno = alifRustC_marshal_rLong(p) as AlifIntT;
    if firstlineno == -1 && alifRustC_objects_errOccurred() != 0 {
        for done in parts.iter() {
            if !done.is_null() {
                alifRustC_objects_decref(*done);
            }
        }
        return core::ptr::null_mut();
    }
    let linetable = r_object(p);
    if linetable.is_null() {
        for done in parts.iter() {
            if !done.is_null() {
                alifRustC_objects_decref(*done);
            }
        }
        return core::ptr::null_mut();
    }
    let exceptiontable = r_object(p);
    if exceptiontable.is_null() {
        alifRustC_objects_decref(linetable);
        for done in parts.iter() {
            if !done.is_null() {
                alifRustC_objects_decref(*done);
            }
        }
        return core::ptr::null_mut();
    }

    let allow: AlifIntT = 1;
    let v = alifRustC_marshal_codeNew(
        argcount, posonly, kwonly, stacksize, flags,
        parts[0], parts[1], parts[2], parts[3], parts[4], parts[5], parts[6], parts[7],
        firstlineno, linetable, exceptiontable,
    );
    let out = alifRustC_marshal_rRefInsert(v, idx, flag, p);
    alifRustC_objects_decref(linetable);
    alifRustC_objects_decref(exceptiontable);
    out
}
