//! `GetOption.cpp`: تحليل خيارات سطر الأوامر. الحالة ملفّية في ++C، والوصول إليها بجسور.

type W = i32;

extern "C" {
    fn alifRustC_osOptInd() -> i64;
    fn alifRustC_osSetOptInd(v: i64);
    fn alifRustC_osOptPtr() -> *const W;
    fn alifRustC_osSetOptPtr(p: *const W);
    fn alifRustC_osSetOptArg(p: *const W);
    fn alifRustC_osShortOpts() -> *const W;
    fn alifRustC_osLongOpt(i: i32, name: *mut *const W, hasArg: *mut i32, val: *mut i32) -> i32;
    fn alifRustC_osSpecialOpt(a: *const W) -> i32;
    fn alifRustC_osErrLong();
    fn alifRustC_osErrUnknownLong(a: *const W);
    fn alifRustC_osErrArgExpected(a: *const W);
    fn alifRustC_osErrUnknownShort(c: W);
}

unsafe fn w_eq(a: *const W, b: *const W) -> bool {
    let mut i = 0isize;
    loop {
        let x = *a.offset(i);
        let y = *b.offset(i);
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
}

unsafe fn w_find(s: *const W, c: W) -> *const W {
    let mut i = 0isize;
    loop {
        let x = *s.offset(i);
        if x == c {
            return s.offset(i);
        }
        if x == 0 {
            return core::ptr::null();
        }
        i += 1;
    }
}

/// `_alifOS_getOpt` (`GetOption.cpp:60`): يرجع الخيار التالي، أو `-1` عند النهاية،
/// و`'_'`/`'-'` عند خطأ كما في ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustOS_getOpt(
    argc: i64,
    argv: *const *const W,
    long_index: *mut i32,
) -> i32 {
    let mut opt_ptr = alifRustC_osOptPtr();
    if *opt_ptr == 0 {
        let mut ind = alifRustC_osOptInd();
        if ind >= argc {
            return -1;
        }
        let cur = *argv.offset(ind as isize);
        if *cur != b'-' as W || *cur.offset(1) == 0 {
            return -1;
        }
        let special = alifRustC_osSpecialOpt(cur);
        if special != 0 {
            alifRustC_osSetOptInd(ind + 1);
            return special;
        }
        alifRustC_osSetOptInd(ind + 1);
        opt_ptr = cur.offset(1);
        alifRustC_osSetOptPtr(opt_ptr);
    }
    let option = *opt_ptr;
    opt_ptr = opt_ptr.offset(1);
    alifRustC_osSetOptPtr(opt_ptr);
    if option == 0 {
        return -1;
    }
    if option == b'-' as W {
        if *opt_ptr == 0 {
            alifRustC_osErrLong();
            return -1;
        }
        *long_index = 0;
        let mut idx: i32 = 0;
        let mut name: *const W = core::ptr::null();
        let mut has_arg: i32 = 0;
        let mut val: i32 = 0;
        loop {
            if alifRustC_osLongOpt(idx, &mut name, &mut has_arg, &mut val) == 0 {
                let ind = alifRustC_osOptInd();
                alifRustC_osErrUnknownLong(*argv.offset(ind as isize - 1));
                return b'_' as i32;
            }
            if w_eq(name, opt_ptr) {
                break;
            }
            idx += 1;
            *long_index = idx;
        }
        let empty: [W; 1] = [0];
        alifRustC_osSetOptPtr(empty.as_ptr());
        if has_arg == 0 {
            return val;
        }
        let ind = alifRustC_osOptInd();
        if ind >= argc {
            alifRustC_osErrArgExpected(*argv.offset(ind as isize - 1));
            return b'_' as i32;
        }
        alifRustC_osSetOptArg(*argv.offset(ind as isize));
        alifRustC_osSetOptInd(ind + 1);
        return val;
    }
    let shorts = alifRustC_osShortOpts();
    let ptr = w_find(shorts, option);
    if ptr.is_null() {
        alifRustC_osErrUnknownShort(option);
        return b'-' as i32;
    }
    if *ptr.offset(1) == b':' as W {
        if *opt_ptr != 0 {
            alifRustC_osSetOptArg(opt_ptr);
            let empty: [W; 1] = [0];
            alifRustC_osSetOptPtr(empty.as_ptr());
        } else {
            let ind = alifRustC_osOptInd();
            if ind >= argc {
                return b'-' as i32;
            }
            alifRustC_osSetOptArg(*argv.offset(ind as isize));
            alifRustC_osSetOptInd(ind + 1);
        }
    }
    option
}
