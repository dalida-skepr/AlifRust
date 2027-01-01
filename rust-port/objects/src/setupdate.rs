//! Set merge: `setMerge_lockHeld`, the body behind `|=`.
//!
//! Kept in its own module because three lanes append to `lib.rs`; one `mod` line
//! there is cheaper to merge than another block.
//!
//! Read `benchmarks/eval/set-ownership-audit.md` first. The two fast paths are not
//! optimisations to be tidied away: they are the only place a merge copies slots
//! *without* probing, so a port that drops them still passes every program while
//! changing which slot a key lands in, and therefore the iteration order.

use core::ffi::c_void;

use crate::{alifRustObjects_setAddEntry, alifRustObjects_setInsertClean};

type AlifIntT = i32;
type AlifSizeT = i64;

extern "C" {
    fn alifRustC_objects_setUsed(so: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setUsedSet(so: *mut c_void, v: AlifSizeT);
    fn alifRustC_objects_setFill(so: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setFillSet(so: *mut c_void, v: AlifSizeT);
    fn alifRustC_objects_setMask(so: *mut c_void) -> usize;
    fn alifRustC_objects_setTable(so: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setEntry(table: *mut c_void, i: usize) -> *mut c_void;
    fn alifRustC_objects_setEntryKey(e: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setEntrySetKey(e: *mut c_void, k: *mut c_void);
    fn alifRustC_objects_setEntryHash(e: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_setEntrySetHash(e: *mut c_void, h: AlifSizeT);
    fn alifRustC_objects_setDummy() -> *mut c_void;
    fn alifRustC_objects_setResize(so: *mut c_void, minUsed: AlifSizeT) -> AlifIntT;
    fn alifRustC_objects_newref(o: *mut c_void) -> *mut c_void;
}

/// Merge `otherSet` into `so`. Both are sets, both are locked by the caller; the
/// self-merge check is a pointer comparison, exactly as the C++ did it.
///
/// The resize trigger is `(fill + other.used) * 5 >= mask * 3`, which is the same
/// expression `set_addEntry` uses, so a merge can grow the target before any key is
/// placed. That is why the tables are read *after* the resize, not before.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setMergeLockHeld(
    so: *mut c_void,
    otherSet: *mut c_void,
) -> AlifIntT {
    if so == otherSet {
        return 0;
    }
    let otherUsed = alifRustC_objects_setUsed(otherSet);
    if otherUsed == 0 {
        return 0;
    }
    if (alifRustC_objects_setFill(so) + otherUsed) * 5
        >= (alifRustC_objects_setMask(so) as AlifSizeT) * 3
    {
        let soUsed = alifRustC_objects_setUsed(so);
        if alifRustC_objects_setResize(so, (soUsed + otherUsed) * 2) != 0 {
            return -1;
        }
    }

    let soFill = alifRustC_objects_setFill(so);
    let soMask = alifRustC_objects_setMask(so);
    let otherMask = alifRustC_objects_setMask(otherSet);
    let otherFill = alifRustC_objects_setFill(otherSet);
    let dummy = alifRustC_objects_setDummy();

    // Fast path 1: the target is empty and the tables have the same geometry, so
    // every live slot can be copied into the same index with no probe at all.
    // `other.fill == other.used` is what makes "key is not null" mean "key is live".
    if soFill == 0 && soMask == otherMask && otherFill == otherUsed {
        let soTable = alifRustC_objects_setTable(so);
        let otherTable = alifRustC_objects_setTable(otherSet);
        let mut i = 0usize;
        while i <= otherMask {
            let oe = alifRustC_objects_setEntry(otherTable, i);
            let key = alifRustC_objects_setEntryKey(oe);
            if !key.is_null() {
                let se = alifRustC_objects_setEntry(soTable, i);
                alifRustC_objects_setEntrySetKey(se, alifRustC_objects_newref(key));
                alifRustC_objects_setEntrySetHash(se, alifRustC_objects_setEntryHash(oe));
            }
            i += 1;
        }
        alifRustC_objects_setFillSet(so, otherFill);
        alifRustC_objects_setUsedSet(so, otherUsed);
        return 0;
    }

    // Fast path 2: the target is empty but the geometry differs, so each live key is
    // inserted into the new table without probing the target.
    if soFill == 0 {
        let newTable = alifRustC_objects_setTable(so);
        let newMask = soMask;
        alifRustC_objects_setFillSet(so, otherUsed);
        alifRustC_objects_setUsedSet(so, otherUsed);
        let otherTable = alifRustC_objects_setTable(otherSet);
        let mut i = 0usize;
        while i <= otherMask {
            let oe = alifRustC_objects_setEntry(otherTable, i);
            let key = alifRustC_objects_setEntryKey(oe);
            if !key.is_null() && key != dummy {
                alifRustObjects_setInsertClean(
                    newTable,
                    newMask,
                    alifRustC_objects_newref(key),
                    alifRustC_objects_setEntryHash(oe),
                );
            }
            i += 1;
        }
        return 0;
    }

    // General case: add each live key, which takes its own reference and can still
    // trigger a resize inside `set_addEntry`.
    let otherTable = alifRustC_objects_setTable(otherSet);
    let mut i = 0usize;
    while i <= otherMask {
        let oe = alifRustC_objects_setEntry(otherTable, i);
        let key = alifRustC_objects_setEntryKey(oe);
        if !key.is_null() && key != dummy {
            if alifRustObjects_setAddEntry(so, key, alifRustC_objects_setEntryHash(oe)) != 0 {
                return -1;
            }
        }
        i += 1;
    }
    0
}

// ---- the two update bodies --------------------------------------------------
//
// The three dispatchers (`setUpdate_lockHeld`, `set_updateLocal`,
// `set_updateInternal`) and `set_ior` stay in C++: their bodies are a branch and a
// critical-section macro, and the macro is the lock. What moves is the work each
// branch does.
//
// `setUpdateDict_lockHeld` reads the dict's size and walks it with `_alifDict_next`.
// That is a call, not dict internals - no dict field is read here - but it is the one
// place this lane touches the dict family, and it is recorded as such.

extern "C" {
    fn alifRustC_objects_dictGetSize(o: *mut c_void) -> AlifSizeT;
    fn alifRustC_objects_dictNext(
        d: *mut c_void,
        pos: *mut AlifSizeT,
        key: *mut *mut c_void,
        value: *mut *mut c_void,
        hash: *mut AlifSizeT,
    ) -> AlifIntT;
    fn alifRustC_objects_objectGetIter(o: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_iterNext(it: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_decref(o: *mut c_void);
    fn alifRustC_objects_hashFast(o: *mut c_void) -> AlifSizeT;
}

/// `set_addKey`: the hash, then the insert. A key that cannot be hashed returns -1
/// with the exception already set by the hash function.
unsafe fn setAddKey(so: *mut c_void, key: *mut c_void) -> AlifIntT {
    let hash = alifRustC_objects_hashFast(key);
    if hash == -1 {
        return -1;
    }
    alifRustObjects_setAddEntry(so, key, hash)
}

/// Same resize trigger as the merge and the insert: `(fill + n) * 5 >= mask * 3`.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setUpdateDictLockHeld(
    so: *mut c_void,
    other: *mut c_void,
) -> AlifIntT {
    let dictSize = alifRustC_objects_dictGetSize(other);
    if (alifRustC_objects_setFill(so) + dictSize) * 5
        >= (alifRustC_objects_setMask(so) as AlifSizeT) * 3
    {
        let soUsed = alifRustC_objects_setUsed(so);
        if alifRustC_objects_setResize(so, (soUsed + dictSize) * 2) != 0 {
            return -1;
        }
    }

    let mut pos: AlifSizeT = 0;
    loop {
        let mut key: *mut c_void = core::ptr::null_mut();
        let mut value: *mut c_void = core::ptr::null_mut();
        let mut hash: AlifSizeT = 0;
        // The C++ ignored the dict walker's own error return; so does this.
        if alifRustC_objects_dictNext(other, &mut pos, &mut key, &mut value, &mut hash) == 0 {
            break;
        }
        if alifRustObjects_setAddEntry(so, key, hash) != 0 {
            return -1;
        }
    }
    0
}

/// The iterable path, and the one every `مميزة([...])` goes through: `make_newSet`
/// calls `set_updateLocal`, which lands here for anything that is not a set or a dict.
/// Both references are released on every exit, including the failure exit - the C++
/// closed the iterator before returning -1 and the key after each step.
#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setUpdateIterableLockHeld(
    so: *mut c_void,
    other: *mut c_void,
) -> AlifIntT {
    let it = alifRustC_objects_objectGetIter(other);
    if it.is_null() {
        return -1;
    }
    loop {
        let key = alifRustC_objects_iterNext(it);
        if key.is_null() {
            break;
        }
        if setAddKey(so, key) != 0 {
            alifRustC_objects_decref(it);
            alifRustC_objects_decref(key);
            return -1;
        }
        alifRustC_objects_decref(key);
    }
    alifRustC_objects_decref(it);
    0
}

// ---- set_updateLocal ----------------------------------------------------------
//
// The dispatch behind `مميزة(س)` and `س.تحديث(...)`: another set merges, an exact dict
// contributes its keys, anything else is iterated. Only the first two take the lock,
// and they take it on the *other* object — the target is already held by the caller.
// The iterable path takes no lock at all, exactly as the C++ left it.

extern "C" {
    fn alifRustC_objects_anySetCheck(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_dictCheckExact(o: *mut c_void) -> AlifIntT;
    fn alifRustC_objects_setLockBegin(storage: *mut c_void, o: *mut c_void);
    fn alifRustC_objects_setLockEnd(storage: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setUpdateLocal(
    so: *mut c_void,
    other: *mut c_void,
) -> AlifIntT {
    let mut cs = [0usize; 2];
    let csPtr = cs.as_mut_ptr() as *mut c_void;
    if alifRustC_objects_anySetCheck(other) != 0 {
        alifRustC_objects_setLockBegin(csPtr, other);
        let rv = alifRustObjects_setMergeLockHeld(so, other);
        alifRustC_objects_setLockEnd(csPtr);
        return rv;
    } else if alifRustC_objects_dictCheckExact(other) != 0 {
        alifRustC_objects_setLockBegin(csPtr, other);
        let rv = alifRustObjects_setUpdateDictLockHeld(so, other);
        alifRustC_objects_setLockEnd(csPtr);
        return rv;
    }
    alifRustObjects_setUpdateIterableLockHeld(so, other)
}

// ---- set_updateInternal -------------------------------------------------------
//
// Same three-way dispatch as `set_updateLocal`, with two differences that are why both
// exist: a self-merge is a no-op here, and only the iterable branch takes the target's
// lock. The two `CRITICAL_SECTION2` spans around the merge and dict paths are empty in
// the reference — `alifCriticalSection2_begin/end` are commented out in
// `CriticalSection.h`, so those braces never locked anything. Reproducing that is
// deliberate: inventing a lock here would change behaviour the reference never had.

extern "C" {
    fn alifRustC_objects_isSame(a: *mut c_void, b: *mut c_void) -> AlifIntT;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setUpdateInternal(
    so: *mut c_void,
    other: *mut c_void,
) -> AlifIntT {
    if alifRustC_objects_anySetCheck(other) != 0 {
        if alifRustC_objects_isSame(so, other) != 0 {
            return 0;
        }
        return alifRustObjects_setMergeLockHeld(so, other);
    } else if alifRustC_objects_dictCheckExact(other) != 0 {
        return alifRustObjects_setUpdateDictLockHeld(so, other);
    }
    let mut cs = [0usize; 2];
    let csPtr = cs.as_mut_ptr() as *mut c_void;
    alifRustC_objects_setLockBegin(csPtr, so);
    let rv = alifRustObjects_setUpdateIterableLockHeld(so, other);
    alifRustC_objects_setLockEnd(csPtr);
    rv
}

// ---- make_newSet --------------------------------------------------------------
//
// The constructor's initial state, in the reference's order: a zero-fill table on the
// object's own `smallTable`, mask = ALIFSET_MINSIZE - 1, hash -1, finger 0, no weakrefs,
// and only then the iterable. The iterable is filled through `set_updateLocal`, so a
// `مميزة(قاموس)` takes the dict path there and not a second, different one here.

extern "C" {
    fn alifRustC_objects_typeAlloc(tp: *mut c_void, n: AlifSizeT) -> *mut c_void;
    fn alifRustC_objects_setMinSize() -> AlifSizeT;
    fn alifRustC_objects_setMaskSet(so: *mut c_void, v: AlifSizeT);
    fn alifRustC_objects_setTableSet(so: *mut c_void, t: *mut c_void);
    fn alifRustC_objects_setSmallTable(so: *mut c_void) -> *mut c_void;
    fn alifRustC_objects_setHashSet(so: *mut c_void, h: AlifSizeT);
    fn alifRustC_objects_setFingerSet(so: *mut c_void, v: usize);
    fn alifRustC_objects_setWeakRefListSet(so: *mut c_void, w: *mut c_void);
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_makeNewSet(
    tp: *mut c_void,
    iterable: *mut c_void,
) -> *mut c_void {
    let so = alifRustC_objects_typeAlloc(tp, 0);
    if so.is_null() {
        return core::ptr::null_mut();
    }
    alifRustC_objects_setFillSet(so, 0);
    alifRustC_objects_setUsedSet(so, 0);
    alifRustC_objects_setMaskSet(so, alifRustC_objects_setMinSize() - 1);
    alifRustC_objects_setTableSet(so, alifRustC_objects_setSmallTable(so));
    alifRustC_objects_setHashSet(so, -1);
    alifRustC_objects_setFingerSet(so, 0);
    alifRustC_objects_setWeakRefListSet(so, core::ptr::null_mut());

    if !iterable.is_null() {
        if alifRustObjects_setUpdateLocal(so, iterable) != 0 {
            alifRustC_objects_decref(so);
            return core::ptr::null_mut();
        }
    }
    so
}

// ---- set_ior ------------------------------------------------------------------
//
// `|=` itself. A non-set right-hand side is NotImplemented, not an error: the operator
// protocol turns that into the reference's "عملية غير مدعومة" message. The update is
// the same `setUpdateInternal` the C-API uses, and the result is a new reference to the
// left operand.

extern "C" {
    fn alifRustC_objects_notImplemented() -> *mut c_void;
}

#[no_mangle]
pub unsafe extern "C" fn alifRustObjects_setIor(
    self_: *mut c_void,
    other: *mut c_void,
) -> *mut c_void {
    if alifRustC_objects_anySetCheck(other) == 0 {
        return alifRustC_objects_notImplemented();
    }
    if alifRustObjects_setUpdateInternal(self_, other) != 0 {
        return core::ptr::null_mut();
    }
    alifRustC_objects_newref(self_)
}
