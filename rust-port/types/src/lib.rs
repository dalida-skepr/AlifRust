//! TypeObject: the first slice. Creation and allocation only - no MRO, no type
//! cache, no managed static types. Those stay in C++ until their own slice, and
//! every function here has its C++ original reachable as <name>_cpp.
//!
//! The rule that cost three attempts on the dict path applies from the first
//! line: a stack slot's bits are not always a bare pointer, and a reference that
//! comes back from C++ may be borrowed. Nothing here invents a reference.
//!
//! `layout` holds the C++ offsets this crate is allowed to read, checked against
//! the structs by layoutcheck.sh on every build. It is here for the next slice:
//! the allocation functions below it were ported, measured 1.4-4.9% slower than
//! the C++ (see NOTES), and went back to C++ until the allocator itself moves.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

mod layout;

use layout as L;

use core::ffi::c_void;

extern "C" {
    /// `type->alloc(type, nitems)`, the slot the type carries.
    fn alifRustTypes_alloc(type_: *mut c_void, nitems: isize) -> *mut c_void;
    /// `&_alifBaseObjectType_`, the root of every chain.
    fn alifRustTypes_baseObjectType() -> *mut c_void;
    fn alifRustTypes_initBuiltinCpp(interp: *mut c_void, t: *mut c_void) -> i32;
    fn alifRustTypes_bindTypeCall(fn_: *mut c_void) -> i32;
    fn alifRustTypes_isTypeType(t: *mut c_void) -> i32;
    fn alifRustTypes_thread() -> *mut c_void;
    fn alifRustTypes_inheritTable() -> *const usize;
    fn alifRustTypes_dictSize(d: *mut c_void) -> isize;
    fn alifRustTypes_newRef(o: *mut c_void) -> *mut c_void;
    fn alifRustTypes_hasNew(t: *mut c_void) -> i32;
    fn alifRustTypes_callNew(t: *mut c_void, args: *mut c_void, kwds: *mut c_void) -> *mut c_void;
    fn alifRustTypes_checkFunctionResult(thread: *mut c_void, t: *mut c_void, obj: *mut c_void) -> *mut c_void;
    fn alifRustTypes_typeCheck(obj: *mut c_void, t: *mut c_void) -> i32;
    fn alifRustTypes_hasInit(t: *mut c_void) -> i32;
    fn alifRustTypes_callInit(t: *mut c_void, obj: *mut c_void, args: *mut c_void, kwds: *mut c_void) -> i32;
    fn alifRustTypes_decrefObj(o: *mut c_void);
    fn alifRustTypes_members(t: *mut c_void) -> *mut c_void;
    fn alifRustTypes_typeNameIsNull(t: *mut c_void) -> i32;
    fn alifRustTypes_typeModule(t: *mut c_void) -> *mut c_void;
    fn alifRustTypes_typeQualname(t: *mut c_void) -> *mut c_void;
    fn alifRustTypes_isUStr(o: *mut c_void) -> i32;
    fn alifRustTypes_isBuiltins(o: *mut c_void) -> i32;
    fn alifRustTypes_errClear();
    fn alifRustTypes_errNoNew(thread: *mut c_void, t: *mut c_void) -> i32;
    fn alifRustTypes_errTypeCallArity(thread: *mut c_void) -> i32;
    fn alifRustTypes_reprOfPtr(t: *mut c_void) -> *mut c_void;
    fn alifRustTypes_reprOfModName(mod_: *mut c_void, name: *mut c_void) -> *mut c_void;
    fn alifRustTypes_reprOfName(t: *mut c_void) -> *mut c_void;
    fn alifRustTypes_typeCache() -> *mut c_void;
    fn alifRustTypes_lookupRefSlow(t: *mut c_void, name: *mut c_void, entry: *mut c_void) -> *mut c_void;
    fn alifRustTypes_tryIncRef(o: *mut c_void) -> i32;
}

/// `alifType_genericNew`: the default tp_new, which is the type's own allocator
/// with no items. The C++ is one line and so is this.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_alifType_genericNew(
    type_: *mut c_void,
    _args: *mut c_void,
    _kwds: *mut c_void,
) -> *mut c_void {
    alifRustTypes_alloc(type_, 0)
}

/// `typeIsSubType_baseChain`: walk `base` until it runs out, then the answer is
/// whether the second type is the root object type.
#[inline]
unsafe fn baseChain(a: *mut c_void, b: *mut c_void) -> i32 {
    let mut a = a;
    loop {
        if a == b {
            return 1;
        }
        a = L::base(a);
        if a.is_null() {
            break;
        }
    }
    if b == alifRustTypes_baseObjectType() { 1 } else { 0 }
}

/// `isSubType_withMro`: the mro tuple decides when there is one, and the base
/// chain decides while a type is still being built.
#[inline]
unsafe fn isSubTypeWithMro(mro: *mut c_void, a: *mut c_void, b: *mut c_void) -> i32 {
    if !mro.is_null() {
        let n = L::tupleLen(mro);
        let mut i = 0;
        while i < n {
            if L::tupleItem(mro, i as usize) == b {
                return 1;
            }
            i += 1;
        }
        0
    } else {
        baseChain(a, b)
    }
}

/// `alifType_isSubType`: no allocation, no cache, one tuple walk.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_alifType_isSubType(
    a: *mut c_void,
    b: *mut c_void,
) -> i32 {
    isSubTypeWithMro(L::mro(a), a, b)
}

/// `alifStaticType_initBuiltin`: taken over because it is the one place the
/// interpreter visits every static type at startup. The C++ does the work; when
/// the type type comes past, the call slot is re-bound to the Rust `type_call`
/// and the bind proves it took.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_alifStaticType_initBuiltin(
    interp: *mut c_void,
    type_: *mut c_void,
) -> i32 {
    let res = alifRustTypes_initBuiltinCpp(interp, type_);
    if res >= 0 {
        if alifRustTypes_isTypeType(type_) != 0 {
            alifRustTypes_bindTypeCall(alifRustTypes_type_call as *mut c_void);
        }
    }
    res
}

/// `type_call`: what happens when a type is called. The checks move across; the
/// three slot calls stay calls, because a slot is an arbitrary C function.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_type_call(
    self_: *mut c_void,
    args: *mut c_void,
    kwds: *mut c_void,
) -> *mut c_void {
    let thread = alifRustTypes_thread();
    let mut type_ = self_;

    if alifRustTypes_isTypeType(type_) != 0 {
        let nargs = L::tupleLen(args);
        if nargs == 1 && (kwds.is_null() || alifRustTypes_dictSize(kwds) == 0) {
            let item = L::tupleItem(args, 0);
            return alifRustTypes_newRef(L::typeOf(item));
        }
        if nargs != 3 {
            alifRustTypes_errTypeCallArity(thread);
            return core::ptr::null_mut();
        }
    }

    if alifRustTypes_hasNew(type_) == 0 {
        alifRustTypes_errNoNew(thread, type_);
        return core::ptr::null_mut();
    }

    let mut obj = alifRustTypes_callNew(type_, args, kwds);
    obj = alifRustTypes_checkFunctionResult(thread, type_, obj);
    if obj.is_null() {
        return core::ptr::null_mut();
    }

    if alifRustTypes_typeCheck(obj, type_) == 0 {
        return obj;
    }
    type_ = L::typeOf(obj);
    if alifRustTypes_hasInit(type_) != 0 {
        if alifRustTypes_callInit(type_, obj, args, kwds) < 0 {
            alifRustTypes_decrefObj(obj);
            obj = core::ptr::null_mut();
        }
    }
    obj
}

/// `clear_slots`: drop the `T_OBJECT_EX` members a heap instance still holds.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_clear_slots_port(type_: *mut c_void, self_: *mut c_void) {
    let n = L::varCount(type_);
    let members = alifRustTypes_members(type_) as *mut u8;
    if members.is_null() {
        return;
    }
    let mut i = 0;
    while i < n {
        let mp = members.add(i as usize * L::MEMBER_SIZE);
        let ty = *mp.add(L::MEMBER_TYPE).cast::<i32>();
        let flags = *mp.add(L::MEMBER_FLAGS).cast::<i32>();
        if ty == L::T_OBJECT_EX && (flags & L::READONLY) == 0 {
            let off = *mp.add(L::MEMBER_OFFSET).cast::<isize>();
            let addr = (self_ as *mut u8).offset(off) as *mut *mut c_void;
            let obj = *addr;
            if !obj.is_null() {
                *addr = std::ptr::null_mut();
                alifRustTypes_decrefObj(obj);
            }
        }
        i += 1;
    }
}

/// `type_repr`: "<صنف 'mod.name'>", the module dropped when it is builtins.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_type_repr_port(self_: *mut c_void) -> *mut c_void {
    let type_ = self_;
    if alifRustTypes_typeNameIsNull(type_) != 0 {
        return alifRustTypes_reprOfPtr(type_);
    }
    let mut mod_ = alifRustTypes_typeModule(type_);
    if mod_.is_null() {
        alifRustTypes_errClear();
    } else if alifRustTypes_isUStr(mod_) == 0 {
        alifRustTypes_decrefObj(mod_);
        mod_ = std::ptr::null_mut();
    }
    let name = alifRustTypes_typeQualname(type_);
    if name.is_null() {
        if !mod_.is_null() {
            alifRustTypes_decrefObj(mod_);
        }
        return std::ptr::null_mut();
    }
    let result = if !mod_.is_null() && alifRustTypes_isBuiltins(mod_) == 0 {
        alifRustTypes_reprOfModName(mod_, name)
    } else {
        alifRustTypes_reprOfName(type_)
    };
    if !mod_.is_null() {
        alifRustTypes_decrefObj(mod_);
    }
    alifRustTypes_decrefObj(name);
    result
}

/// `_alifType_lookupRef`: the attribute cache probe, with the seqlock inline.
/// The C++ calls `_alifSeqLock_beginRead`/`endRead` out of line, two calls per
/// lookup; here the protocol is a load, a spin and a fence. A miss hands the
/// type lock and the MRO walk to the C++ half.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes__alifType_lookupRef(
    type_: *mut c_void,
    name: *mut c_void,
) -> *mut c_void {
    use core::sync::atomic::{fence, AtomicPtr, AtomicU32, Ordering};

    let versionTag = AtomicU32::from_ptr((type_ as *mut u8).add(L::TYPE_VERSION_TAG) as *mut u32);
    let tag = versionTag.load(Ordering::Relaxed);
    let h = ((tag as usize) ^ ((name as isize >> 3) as usize)) & ((1usize << L::MCACHE_SIZE_EXP) - 1);
    let entry = (alifRustTypes_typeCache() as *mut u8).add(h * L::CACHE_ENTRY_SIZE);

    let seq = AtomicU32::from_ptr(entry.add(L::CACHE_ENTRY_SEQUENCE) as *mut u32);
    let ver = AtomicU32::from_ptr(entry.add(L::CACHE_ENTRY_VERSION) as *mut u32);
    let nm = AtomicPtr::<c_void>::from_ptr(entry.add(L::CACHE_ENTRY_NAME) as *mut *mut c_void);
    let val = AtomicPtr::<c_void>::from_ptr(entry.add(L::CACHE_ENTRY_VALUE) as *mut *mut c_void);

    loop {
        let mut s = seq.load(Ordering::Acquire);
        while s & 1 != 0 {
            std::thread::yield_now();
            s = seq.load(Ordering::Acquire);
        }
        if ver.load(Ordering::Relaxed) == versionTag.load(Ordering::Acquire)
            && nm.load(Ordering::Relaxed) == name
        {
            let value = val.load(Ordering::Relaxed);
            if value.is_null() || alifRustTypes_tryIncRef(value) != 0 {
                // endRead: fence, then the sequence must be the one we began with.
                fence(Ordering::Acquire);
                if seq.load(Ordering::Relaxed) == s {
                    return value;
                }
                if !value.is_null() {
                    alifRustTypes_decrefObj(value);
                }
                continue;
            }
        }
        break;
    }
    alifRustTypes_lookupRefSlow(type_, name, entry as *mut c_void)
}

/// The same probe for the five call sites inside TypeObject.cpp, which cannot be
/// redirected by the link-time rename. Exported under the port name so the
/// switch can override the weak forwarder with it.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes__alifType_lookupRef_port(
    type_: *mut c_void,
    name: *mut c_void,
) -> *mut c_void {
    alifRustTypes__alifType_lookupRef(type_, name)
}

/// `inherit_special`, instrumented: prints the fields before and after, so two
/// configurations can be diffed mechanically instead of compared by reading.
#[no_mangle]
pub unsafe extern "C" fn alifRustTypes_inherit_special_port(
    type_: *mut c_void,
    base: *mut c_void,
) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    unsafe fn flags(t: *mut c_void) -> u64 { *(t as *mut u8).add(L::FLAGS).cast::<u64>() }
    unsafe fn setFlags(t: *mut c_void, v: u64) { *(t as *mut u8).add(L::FLAGS).cast::<u64>() = v; }
    unsafe fn trav(t: *mut c_void) -> *mut c_void {
        *(t as *mut u8).add(L::TYPE_TRAVERSE).cast::<*mut c_void>()
    }
    unsafe fn slot(t: *mut c_void, off: usize) -> isize { *(t as *mut u8).add(off).cast::<isize>() }
    unsafe fn setSlot(t: *mut c_void, off: usize, v: isize) { *(t as *mut u8).add(off).cast::<isize>() = v; }

    let n = CALLS.fetch_add(1, Ordering::Relaxed);
    let show = false;
    let (bf, bs, bi, bw, bd, bt) = (
        flags(type_), slot(type_, L::BASIC_SIZE), slot(type_, L::ITEM_SIZE),
        slot(type_, L::TYPE_WEAK_LIST_OFFSET), slot(type_, L::TYPE_DICT_OFFSET), trav(type_),
    );
    if show {
        eprintln!("[P {}] in  flags={:x} basic={} item={} weak={} dict={} trav={:p}",
            n, bf, bs, bi, bw, bd, bt);
    }

    if flags(type_) & L::TPFLAGS_HAVE_GC == 0
        && flags(base) & L::TPFLAGS_HAVE_GC != 0
        && trav(type_).is_null()
    {
        setFlags(type_, flags(type_) | L::TPFLAGS_HAVE_GC);
        if trav(type_).is_null() {
            *(type_ as *mut u8).add(L::TYPE_TRAVERSE).cast::<*mut c_void>() = trav(base);
        }
    }
    setFlags(type_, flags(type_) | (flags(base) & L::TPFLAGS_PREHEADER));
    if slot(type_, L::BASIC_SIZE) == 0 { setSlot(type_, L::BASIC_SIZE, slot(base, L::BASIC_SIZE)); }
    for off in [L::ITEM_SIZE, L::TYPE_WEAK_LIST_OFFSET, L::TYPE_DICT_OFFSET] {
        if slot(type_, off) == 0 { setSlot(type_, off, slot(base, off)); }
    }
    // The ladder: first match wins, and it stops the ladder only. The two feature
    // flags below are NOT part of it - in the C++ they are checked after the
    // if/else chain, unconditionally. Running them inside the same loop meant a
    // type that matched a subclass flag never got MATCH_SELF: the probe caught it
    // as one missing 0x400000 bit on one type out of sixty.
    let mro = *(base as *mut u8).add(L::MRO).cast::<*mut c_void>();
    let table = alifRustTypes_inheritTable();
    let mut i = 0usize;
    while *table.add(i + 1) != 0 {
        let target = *table.add(i) as *mut c_void;
        let flag = *table.add(i + 1) as u64;
        if *table.add(i + 2) != 0 {
            if flags(base) & flag != 0 { setFlags(type_, flags(type_) | flag); }
        } else if isSubTypeWithMro(mro, base, target) != 0 {
            setFlags(type_, flags(type_) | flag);
            break;
        }
        i += 3;
    }
    if flags(base) & L::TPFLAGS_MATCH_SELF != 0 {
        setFlags(type_, flags(type_) | L::TPFLAGS_MATCH_SELF);
    }
    if flags(base) & L::TPFLAGS_ITEMS_AT_END != 0 {
        setFlags(type_, flags(type_) | L::TPFLAGS_ITEMS_AT_END);
    }

    if show {
        eprintln!("[P {}] out flags={:x} basic={} item={} weak={} dict={} trav={:p}",
            n, flags(type_), slot(type_, L::BASIC_SIZE), slot(type_, L::ITEM_SIZE),
            slot(type_, L::TYPE_WEAK_LIST_OFFSET), slot(type_, L::TYPE_DICT_OFFSET), trav(type_));
    }
}
