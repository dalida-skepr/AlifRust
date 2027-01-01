//! The Rust dispatch loop.
//!
//! Structure follows `alifEval_evalFrameDefault` line for line: `nextInstr`
//! points at the instruction being executed, each handler records it in
//! `frame.instrPtr` and then advances, and the loop re-reads the opcode. The
//! C++ uses computed goto; here it is one `match` on the opcode byte, which
//! rustc compiles to a jump table, so the dispatch cost is the same shape.
//!
//! Ported so far: the jump family, the cache/no-op family and the local
//! load/store family - the handlers that touch no object model beyond a
//! reference count. Every other opcode aborts with a message naming it, so a
//! half-ported loop can never silently produce a wrong answer.
//!
//! NOT wired into the interpreter yet: `alifRustEval_alifEval_evalFrameDefault`
//! still forwards to the C++ loop until the handlers the benchmarks need are
//! all in.

use crate::frame::{AlifCodeUnit, AlifInterpreterFrame, AlifStackRef};
use crate::opcodes;
use core::ffi::c_void;

extern "C" {
    // BUILD_SLICE's builder, through the eval crate's own bridge: naming the objects
    // crate's symbol here would make every link target carry that crate, and the
    // freezemodule one does not.
    fn alifRustC_eval_buildSlice(
        start: *mut c_void,
        stop: *mut c_void,
        step: *mut c_void,
    ) -> *mut c_void;
    fn alifRustC_eval_incref(o: *mut c_void);
    fn alifRustC_eval_decref(o: *mut c_void);
    fn alifRustC_eval_smallInt(i: i32) -> *mut c_void;
    fn alifRustC_eval_rangeIterType() -> *mut c_void;
    fn alifRustC_eval_breaker(t: *mut c_void) -> usize;
    fn alifRustC_eval_qsbrQuiescent(t: *mut c_void);
    fn alifRustC_eval_getItem(container: *mut c_void, sub: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_binaryOp(oparg: i32, lhs: *mut c_void, rhs: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_falseBits() -> usize;
    fn alifRustC_eval_numberNegative(v: *mut c_void) -> usize;
    fn alifRustC_eval_numberInvert(v: *mut c_void) -> usize;
    fn alifRustC_eval_buildSliceConsume(startBits: usize, stopBits: usize) -> *mut c_void;
    fn alifRustC_eval_delItem(container: *mut c_void, sub: *mut c_void) -> i32;
    fn alifRustC_eval_deleteName(
        thread: *mut c_void,
        frame: *mut AlifInterpreterFrame,
        oparg: i32,
    ) -> i32;

    fn alifRustC_eval_deleteGlobal(
        thread: *mut c_void,
        frame: *mut AlifInterpreterFrame,
        oparg: i32,
    ) -> i32;    fn alifRustC_eval_trueBits() -> usize;
    fn alifRustC_eval_refFromSteal(o: *mut c_void) -> usize;
    fn alifRustC_eval_richCompare(l: *mut c_void, r: *mut c_void, op: i32) -> *mut c_void;
    fn alifRustC_eval_isTrue(o: *mut c_void) -> i32;
    fn alifRustC_eval_iterNext(o: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_excMatchesStopIter(t: *mut c_void) -> i32;
    fn alifRustC_eval_errClear(t: *mut c_void);
    fn alifRustC_eval_codeName(frame: *mut AlifInterpreterFrame, i: i32) -> *mut c_void;
    fn alifRustC_eval_listAppendTakeRef(list: *mut c_void, v: *mut c_void) -> i32;
    fn alifRustC_eval_asObjectSteal(bits: usize) -> *mut c_void;
    fn alifRustC_eval_isExactDict(o: *mut c_void) -> i32;
    fn alifRustC_eval_dictLoadGlobalStackRef(g: *mut c_void, b: *mut c_void, name: *mut c_void, writeto: *mut c_void);
    fn alifRustC_eval_errOccurred(t: *mut c_void) -> i32;
    fn alifRustC_eval_bumpLgsrFast();
    fn alifRustC_eval_bumpLgsrGeneric();
    fn alifRustC_eval_nullBits() -> usize;
    fn alifRustC_eval_getMethod(o: *mut c_void, name: *mut c_void, out: *mut *mut c_void) -> i32;
    fn alifRustC_eval_getAttr(o: *mut c_void, name: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_callSuper(t: *mut c_void, callable: *mut c_void, class_: *mut c_void, self_: *mut c_void, argCount: i32) -> *mut c_void;
    fn alifRustC_eval_setItem(container: *mut c_void, sub: *mut c_void, v: *mut c_void) -> i32;
    fn alifRustC_eval_getIter(o: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_buildList(values: *mut AlifStackRef, n: i32) -> *mut c_void;
    fn alifRustC_eval_buildTuple(values: *mut AlifStackRef, n: i32) -> *mut c_void;
    fn alifRustC_eval_const(frame: *mut AlifInterpreterFrame, i: i32) -> *mut c_void;
    fn alifRustC_eval_refFromNew(o: *mut c_void) -> usize;
    fn alifRustC_eval_is(a: *mut c_void, b: *mut c_void) -> i32;
    fn alifRustC_eval_setCurrentFrame(t: *mut c_void, frame: *mut AlifInterpreterFrame);
    fn alifRustC_eval_previousFrame(frame: *mut AlifInterpreterFrame) -> *mut c_void;
    fn alifRustC_eval_leaveRecursiveCall(t: *mut c_void);
    fn alifRustC_eval_enterRecursiveCall(t: *mut c_void) -> i32;
    fn alifRustC_eval_recursionRemaining(t: *mut c_void) -> i64;
    fn alifRustC_eval_setRecursionRemaining(t: *mut c_void, v: i64);
    fn alifRustC_eval_bumpCppRecursion(t: *mut c_void);
    fn alifRustC_eval_defaultsLen(func: *mut c_void) -> i64;
    fn alifRustC_eval_stackRefIsNull(localsPlus: *mut c_void, idx: i64) -> i32;
    fn alifRustC_eval_stackRefBorrowIsNull(localsPlus: *mut c_void, idx: i64) -> i32;
    fn alifRustC_eval_missingArguments(
        t: *mut c_void,
        func: *mut c_void,
        localsPlus: *mut c_void,
        missing: i64,
        defcount: i64,
    );
    fn alifRustC_eval_copyDefaultAt(func: *mut c_void, localsPlus: *mut c_void, m: i64, i: i64);
    fn alifRustC_eval_isVarArgs(co: *mut c_void) -> i32;
    fn alifRustC_eval_tupleEmptySingleton() -> *mut c_void;
    fn alifRustC_eval_buildTupleAt(args: *mut c_void, offset: i64, n: i64) -> *mut c_void;
    fn alifRustC_eval_setStackRefAt(localsPlus: *mut c_void, idx: i64, bits: usize);
    fn alifRustC_eval_closeStackRefAt(args: *mut c_void, idx: i64);
    fn alifRustC_eval_isVarKeywords(co: *mut c_void) -> i32;
    fn alifRustC_eval_dictNew() -> *mut c_void;
    fn alifRustC_eval_dictSetItemAndClose(dict: *mut c_void, key: *mut c_void, bits: usize) -> i32;
    fn alifRustC_eval_recursionCounterAddr(t: *mut c_void) -> *mut i32;
    fn alifRustC_eval_namesBase(f: *mut AlifInterpreterFrame, len: *mut i64) -> *mut *mut c_void;
    fn alifRustC_eval_checkExceptStarTypeValid(t: *mut c_void, ty: *mut c_void) -> i32;
    fn alifRustC_eval_exceptionGroupMatch(
        exc: *mut c_void,
        ty: *mut c_void,
        matchOut: *mut *mut c_void,
        restOut: *mut *mut c_void,
    ) -> i32;
    fn alifRustC_eval_isNone(o: *mut c_void) -> i32;
    fn alifRustC_eval_setHandledException(o: *mut c_void);
    fn alifRustC_eval_frameClearAndPop(t: *mut c_void, frame: *mut AlifInterpreterFrame);
    fn alifRustC_eval_loadIp(frame: *mut AlifInterpreterFrame) -> *mut AlifCodeUnit;
    fn alifRustC_eval_bytecode(frame: *mut AlifInterpreterFrame) -> *mut AlifCodeUnit;
    fn alifRustC_eval_dbg(tag: *const core::ffi::c_char, a: *mut c_void, b: *mut c_void);
    fn alifRustC_eval_stackBase(frame: *mut AlifInterpreterFrame) -> *mut AlifStackRef;
    fn alifRustC_eval_exceptionHandler(
        code: *mut c_void,
        index: i32,
        level: *mut i32,
        handler: *mut i32,
        lasti: *mut i32,
    ) -> i32;
    fn alifRustC_eval_frameCode(frame: *mut AlifInterpreterFrame) -> *mut c_void;
    fn alifRustC_eval_frameIncomplete(frame: *mut AlifInterpreterFrame) -> i32;
    fn alifRustC_eval_tracebackHere(frame: *mut AlifInterpreterFrame);
    fn alifRustC_eval_longFromLong(v: i32) -> *mut c_void;
    fn alifRustC_eval_longFromSizeT(v: usize) -> *mut c_void;
    fn alifRustC_eval_getRaisedException(t: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_isExactUStr(o: *mut c_void) -> i32;
    fn alifRustC_eval_format(o: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_formatWithSpec(value: *mut c_void, spec: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_setUpdate(set: *mut c_void, iterable: *mut c_void) -> i32;
    fn alifRustC_eval_isLong(o: *mut c_void) -> i32;
    fn alifRustC_eval_longAsLong(o: *mut c_void) -> i64;
    fn alifRustC_eval_setLastiTypeError(t: *mut c_void);
    fn alifRustC_eval_setRaisedException(exc: *mut c_void);
    fn alifRustC_eval_noneBits() -> usize;
    fn alifRustC_eval_excInfoSwap(t: *mut c_void, newValue: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_doRaise(t: *mut c_void, exc: *mut c_void, cause: *mut c_void) -> i32;
    fn alifRustC_eval_checkExcMatch(t: *mut c_void, left: *mut c_void, right: *mut c_void) -> i32;
    fn alifRustC_eval_buildClass(frame: *mut AlifInterpreterFrame) -> *mut c_void;
    fn alifRustC_eval_genFromFrame(frame: *mut AlifInterpreterFrame) -> *mut c_void;
    fn alifRustC_eval_genSetFrameState(gen: *mut c_void, state: i32);
    fn alifRustC_eval_genSwapExcState(t: *mut c_void, gen: *mut c_void);
    fn alifRustC_eval_makeCoro(func: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_genFrame(gen: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_frameCopy(src: *mut AlifInterpreterFrame, dst: *mut AlifInterpreterFrame);
    fn alifRustC_eval_setFrameOwnerGenerator(frame: *mut c_void);
    fn alifRustC_eval_popFrame(t: *mut c_void, frame: *mut AlifInterpreterFrame);
    fn alifRustC_eval_setFramePrevious(frame: *mut c_void, prev: *mut c_void);
    fn alifRustC_eval_loadIpAt(frame: *mut AlifInterpreterFrame, offset: i32) -> *mut AlifCodeUnit;
    fn alifRustC_eval_inlineCacheEntriesSend() -> i32;
    fn alifRustC_eval_frameFunc(frame: *mut AlifInterpreterFrame, out: *mut *mut c_void);
    fn alifRustC_eval_ipDelta(frame: *mut AlifInterpreterFrame) -> core::ffi::c_long;
    fn alifRustC_eval_peekOpcode(frame: *mut AlifInterpreterFrame) -> i32;
    fn alifRustC_eval_instrPtr(frame: *mut AlifInterpreterFrame) -> *mut AlifCodeUnit;
    fn alifRustC_eval_stackPointerOf(frame: *mut AlifInterpreterFrame) -> *mut AlifStackRef;
    fn alifRustC_eval_intrinsic1(t: *mut c_void, oparg: i32, value: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_intrinsic2(t: *mut c_void, oparg: i32, a: *mut c_void, b: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_lookupSpecial(
        t: *mut c_void,
        owner: *mut c_void,
        oparg: i32,
        self_: *mut *mut c_void,
    ) -> *mut c_void;
    fn alifRustC_eval_dictMergeEx(dict: *mut c_void, update: *mut c_void, override_: i32) -> i32;
    fn alifRustC_eval_importName(
        t: *mut c_void,
        frame: *mut AlifInterpreterFrame,
        name: *mut c_void,
        fromList: *mut c_void,
        level: *mut c_void,
    ) -> *mut c_void;
    fn alifRustC_eval_importFrom(t: *mut c_void, from: *mut c_void, name: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_setFunctionAttribute(func: *mut c_void, attr: *mut c_void, oparg: i32);
    fn alifRustC_eval_buildMap(values: *mut AlifStackRef, n: i32) -> *mut c_void;
    fn alifRustC_eval_buildSet(values: *mut AlifStackRef, n: i32) -> *mut c_void;
    fn alifRustC_eval_copyFreeVars(frame: *mut AlifInterpreterFrame, n: i32);
    fn alifRustC_eval_cellGetRef(cell: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_cellNew(initial: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_loadFromDictOrDeref(
        thread: *mut c_void,
        frame: *mut AlifInterpreterFrame,
        mapping: *mut c_void,
        oparg: i32,
    ) -> *mut c_void;

    fn alifRustC_eval_cellSetTakeRef(cell: *mut c_void, vBits: usize);
    fn alifRustC_eval_emptyLocalsError(t: *mut c_void) -> i32;
    fn alifRustC_eval_buildString(pieces: *mut AlifStackRef, n: i32) -> *mut c_void;
    fn alifRustC_eval_dictSetItem(dict: *mut c_void, key: *mut c_void, v: *mut c_void) -> i32;
    fn alifRustC_eval_setAdd(set: *mut c_void, v: *mut c_void) -> i32;
    fn alifRustC_eval_newFunction(code: *mut c_void, globals: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_setFunctionVersion(func: *mut c_void, code: *mut c_void);
    fn alifRustC_eval_contains(right: *mut c_void, left: *mut c_void) -> i32;
    fn alifRustC_eval_listExtend(t: *mut c_void, list: *mut c_void, iterable: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_setAttr(owner: *mut c_void, name: *mut c_void, v: *mut c_void) -> i32;
    fn alifRustC_eval_unpackSequence(
        t: *mut c_void,
        seqBits: usize,
        n: i32,
        top: *mut AlifStackRef,
    ) -> i32;
    fn alifRustC_eval_unpackEx(
        thread: *mut c_void,
        seqBits: usize,
        before: i32,
        after: i32,
        top: *mut AlifStackRef,
    ) -> i32;
    fn alifRustC_eval_storeName(
        t: *mut c_void,
        frame: *mut AlifInterpreterFrame,
        name: *mut c_void,
        v: *mut c_void,
    ) -> i32;
    fn alifRustC_eval_mappingGetOptional(mapping: *mut c_void, name: *mut c_void, value: *mut *mut c_void) -> i32;
    fn alifRustC_eval_dictGetItemRef(dict: *mut c_void, name: *mut c_void, value: *mut *mut c_void) -> i32;
    fn alifRustC_eval_nameError(t: *mut c_void, name: *mut c_void);
    fn alifRustC_eval_nullLocalsError(t: *mut c_void) -> i32;
}

/// Raw stderr write for tracing: no formatting, no locks, nothing that can
/// allocate while the interpreter state is half-built.
pub fn trace(msg: &[u8]) {
    extern "C" {
        fn write(fd: i32, buf: *const u8, n: usize) -> isize;
    }
    unsafe {
        write(2, msg.as_ptr(), msg.len());
    }
}

/// `ALIF_EVAL_EVENTS_MASK` from AlifCore_Eval.h.
const ALIF_EVAL_EVENTS_MASK: usize = 0xFF;

/// `alifStackRef_dup`: a deferred (immortal) reference is copied as is,
/// anything else gets a new reference.
#[inline(always)]
unsafe fn stackRefDup(r: AlifStackRef) -> AlifStackRef {
    if isImmediate(r.bits) || r.bits & 1 == 1 {
        return r;
    }
    let object = r.asObjectBorrow();
    if object.is_null() {
        // A null slot holds no object: there is nothing to own.
        return r;
    }
    increfFast(object);
    r
}

/// Compare two stack-ref bit patterns as object pointers.
///
/// Bit 0 of a stack ref is a tag: it marks an object that is immortal, so the
/// reference it holds is deferred. The same object therefore reaches the loop
/// tagged from one producer (a dict lookup hands back an immortal ref) and
/// untagged from another (a constant). Comparing raw bits against a singleton's
/// pointer reads the tagged form as a different object - that is the bug that
/// made `اذا الموجد هو ليس عدم:` run its body for a None out of the import
/// path cache. Compare through here, never on raw bits.
#[inline(always)]
pub(crate) fn sameObjectBits(a: usize, b: usize) -> bool {
    a & !1 == b & !1
}

/// `ALIFSTACKREF_CLOSE`.
#[inline(always)]
unsafe fn stackRefClose(r: AlifStackRef) {
    if isImmediate(r.bits) {
        // An unboxed integer is not an object: there is nothing to release.
        return;
    }
    if r.bits & 1 != 1 {
        let object = r.asObjectBorrow();
        if object.is_null() {
            return;
        }
        decrefFast(object);
    }
}

// ---- the refcount fast path ------------------------------------------------
// The C++ increments and decrements with relaxed atomics on two fields of the
// object header, and the common case is an object owned by this thread. Calling
// across the bridge for that costs a function call per stack push and pop, which
// is what the loop does most. The offsets below are checked against the C++
// compiler by layoutcheck.sh; the slow paths (not owned by this thread, and the
// decrement that reaches zero) still go through the bridge, so the dealloc and
// merge logic stays in one place.
const OBJ_THREAD_ID: usize = 0;
const OBJ_REF_LOCAL: usize = 12;
const IMMORTAL_REFCNT_LOCAL: u32 = u32::MAX;

/// The current thread's pointer, read the way the C++ reads it: `fs:0` on x86_64
/// except Windows, which reads `gs:[48]`; `tpidr_el0` on aarch64 except Windows,
/// which reads x18. It has to be the same value the C++ stored in the object
/// header, or the fast path compares two different identities.
///
/// Not runtime-tested on aarch64 here: the Android job is compile-and-link only,
/// and no emulator run exercises this. What breaks if the value is wrong is quiet
/// rather than loud: the comparison in `increfFast`/`decrefFast` fails for an
/// object this thread does own, every local increment goes through the bridge's
/// slow path instead, and the cost is a function call per stack push and pop -
/// correct, but the reason the fast path exists is gone. Worse, if the value
/// collided with another thread's, the fast path would take an object it does not
/// own, which is a refcount corruption rather than a slowdown.
#[inline(always)]
unsafe fn currentThreadId() -> usize {
    // The segment is a property of the operating system, not of the architecture.
    // Windows x64 keeps the TEB on GS and leaves the FS base unset, so an fs:0
    // read there is a read of address 0 - which is exactly how the Windows build
    // died at startup: 0xC0000005, no output, the faulting instruction a
    // `mov rdx, fs:[0]` inlined into every eval-loop monomorphization.
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
        let v: usize;
        core::arch::asm!("mov {}, gs:[48]", out(reg) v, options(nostack, preserves_flags, readonly));
        v
    }
    #[cfg(all(target_arch = "x86_64", not(target_os = "windows")))]
    {
        let v: usize;
        core::arch::asm!("mov {}, fs:0", out(reg) v, options(nostack, preserves_flags));
        v
    }
    // Windows ARM64 keeps the TEB in x18, the way the C++ reads it with
    // __getReg(18); every other aarch64 target uses tpidr_el0.
    #[cfg(all(target_arch = "aarch64", target_os = "windows"))]
    {
        let v: usize;
        core::arch::asm!("mov {}, x18", out(reg) v, options(nostack, preserves_flags, readonly));
        v
    }
    #[cfg(all(target_arch = "aarch64", not(target_os = "windows")))]
    {
        let v: usize;
        core::arch::asm!("mrs {}, tpidr_el0", out(reg) v, options(nostack, preserves_flags));
        v
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        compile_error!(
            "currentThreadId: no thread-pointer read for this target. x86_64 reads fs:0 and              aarch64 reads tpidr_el0; add this target's form and check it against the value the              C++ stores in the object header before trusting the refcount fast path."
        );
    }
}

#[inline(always)]
unsafe fn increfFast(o: *mut c_void) {
    let base = o as *mut u8;
    let local = core::ptr::read_volatile(base.add(OBJ_REF_LOCAL) as *const u32);
    let newLocal = local.wrapping_add(1);
    if newLocal == 0 {
        // Immortal (local is u32::MAX) or a wrap: the C++ does nothing either way.
        return;
    }
    if core::ptr::read_volatile(base.add(OBJ_THREAD_ID) as *const usize) == currentThreadId() {
        core::ptr::write_volatile(base.add(OBJ_REF_LOCAL) as *mut u32, newLocal);
    } else {
        alifRustC_eval_incref(o);
    }
}

#[inline(always)]
unsafe fn decrefFast(o: *mut c_void) {
    let base = o as *mut u8;
    let local = core::ptr::read_volatile(base.add(OBJ_REF_LOCAL) as *const u32);
    if local == IMMORTAL_REFCNT_LOCAL {
        return;
    }
    if core::ptr::read_volatile(base.add(OBJ_THREAD_ID) as *const usize) != currentThreadId() {
        alifRustC_eval_decref(o);
        return;
    }
    if local == 1 {
        // Reaching zero runs the merge and maybe the deallocator: leave it to the
        // bridge, with the count still at one, so the C++ does exactly what it
        // does for any other decref.
        alifRustC_eval_decref(o);
        return;
    }
    core::ptr::write_volatile(base.add(OBJ_REF_LOCAL) as *mut u32, local - 1);
}

/// `SETLOCAL`: store and drop the previous value.
#[inline(always)]
unsafe fn setLocal(frame: *mut AlifInterpreterFrame, i: usize, v: AlifStackRef) {
    let slot = (*frame).localsPlus().add(i);
    let old = *slot;
    // A local is a boundary: the C++ frame teardown walks localsPlus and decrefs
    // every slot as a pointer, so an unboxed integer must never be written here.
    *slot = boxSlot(v.bits);
    stackRefClose(old);
}

/// A stack ref that is safe to store where C++ may walk it: an immediate is
/// boxed into a real object the slot then owns.
#[inline(always)]
unsafe fn boxSlot(bits: usize) -> AlifStackRef {
    if isImmediate(bits) {
        AlifStackRef {
            bits: alifRustC_eval_refFromSteal(stolen(bits)),
        }
    } else {
        AlifStackRef { bits }
    }
}

#[cold]
fn unported(op: u8) -> ! {
    eprintln!("alif-eval: opcode {op} is not ported yet");
    std::process::abort()
}


/// `ALIF_RUST_OBJ=1` runs the Rust object-protocol code paths instead of the
/// C++ bridges. Off by default, so the C++ implementation stays the reference.
fn rustObjectEnabled() -> bool {
    use std::sync::atomic::{AtomicU8, Ordering};
    static STATE: AtomicU8 = AtomicU8::new(0);
    match STATE.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let on = std::env::var("ALIF_RUST_OBJ").map(|v| v == "1").unwrap_or(false);
            STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on
        }
    }
}

/// `ALIF_RUST_COUNT=1` counts every dispatched opcode and prints the top twenty
/// when the outermost frame returns. Off by default: with the flag unset the
/// loop does one predictable branch per instruction and touches no counter.
static mut OPCOUNTS: [u64; 256] = [0; 256];
/// Integers the loop built: cached small ones (no allocation) and new long
/// objects (one allocation each). The representation work starts from these.
static mut SMALL_INTS: u64 = 0;
static mut ALLOCATED_INTS: u64 = 0;
/// Integer results that stayed unboxed on the stack. Counted separately from the
/// two boxing counters, because an immediate is neither: reading small=0
/// allocated=0 as "the fast path never ran" is exactly the wrong conclusion.
static mut IMMEDIATE_INTS: u64 = 0;
/// Frames entered through run(). A call that stays inside one loop does not
/// count here; a nested run() does.
static mut FRAMES: u64 = 0;
static COUNT_DEPTH: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

fn countEnabled() -> bool {
    use std::sync::atomic::{AtomicU8, Ordering};
    static STATE: AtomicU8 = AtomicU8::new(0);
    match STATE.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let on = std::env::var("ALIF_RUST_COUNT").map(|v| v == "1").unwrap_or(false);
            STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on
        }
    }
}

struct CountGuard;

impl Drop for CountGuard {
    fn drop(&mut self) {
        use core::sync::atomic::Ordering;
        if COUNT_DEPTH.fetch_sub(1, Ordering::Relaxed) != 1 {
            return;
        }
        unsafe {
            let mut order: [usize; 256] = [0; 256];
            for i in 0..256 {
                order[i] = i;
            }
            order.sort_by_key(|&i| core::cmp::Reverse(OPCOUNTS[i]));
            eprintln!(
                "[opcount] ints unboxed={} small={} allocated={}",
                IMMEDIATE_INTS, SMALL_INTS, ALLOCATED_INTS
            );
            eprintln!("[opcount] frames entered={}", FRAMES);
            eprintln!("[opcount] ints unboxed={} small={} allocated={}",
                IMMEDIATE_INTS, SMALL_INTS, ALLOCATED_INTS
            );
            eprintln!("[opcount] opcode count");
            // 20 is enough for a profile; a slice gate needs every opcode a test
            // actually reaches, or it cannot tell "not executed" from "not in the
            // top 20". ALIF_RUST_COUNT_ALL=1 prints the whole histogram.
            let top = if std::env::var("ALIF_RUST_COUNT_ALL").is_ok() { 256 } else { 20 };
            for k in 0..top {
                let i = order[k];
                if OPCOUNTS[i] == 0 {
                    break;
                }
                eprintln!("[opcount] {} {}", i, OPCOUNTS[i]);
            }
        }
    }
}

// ---- the unboxed-integer boundary ------------------------------------------
// A stack slot is a `usize`. Today every one of them is either a pointer with
// bit 0 clear or an immortal reference with bit 0 set. The representation stage
// adds a third form: an integer kept in the slot itself, tagged in the two low
// bits so it can never be mistaken for either. Objects are allocated 8-byte
// aligned, so the three patterns are disjoint:
//
//   0b...000  pointer, owned (refcounted)
//   0b...001  pointer, immortal (obj | 1)
//   0b...010  immediate integer, value in the top 61 bits
//
// Every crossing into a bridge or a container goes through `boundary`, which in
// assertion mode refuses an immediate: the loop may hold one, but nothing
// outside it may ever see one.
const IMMEDIATE_TAG: usize = 0b010;
/// The range an immediate can carry: 61 bits, sign included.
const IMMEDIATE_MAX: isize = (1isize << 60) - 1;
const IMMEDIATE_MIN: isize = -(1isize << 60);
const IMMEDIATE_MASK: usize = 0b111;

#[inline(always)]
fn isImmediate(bits: usize) -> bool {
    bits & IMMEDIATE_MASK == IMMEDIATE_TAG
}

#[inline(always)]
fn immediateBits(v: isize) -> usize {
    (((v as usize) << 3) & !IMMEDIATE_MASK) | IMMEDIATE_TAG
}

#[inline(always)]
fn immediateValue(bits: usize) -> isize {
    (bits as isize) >> 3
}

fn assertSelfTest() -> bool {
    use std::sync::atomic::{AtomicU8, Ordering};
    static STATE: AtomicU8 = AtomicU8::new(0);
    match STATE.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let on = std::env::var("ALIF_RUST_ASSERT_SELFTEST").map(|v| v == "1").unwrap_or(false);
            STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on
        }
    }
}

pub(crate) fn assertEnabled() -> bool {
    use std::sync::atomic::{AtomicU8, Ordering};
    static STATE: AtomicU8 = AtomicU8::new(0);
    match STATE.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let on = std::env::var("ALIF_RUST_ASSERT").map(|v| v == "1").unwrap_or(false);
            STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on
        }
    }
}

#[cold]
fn boundaryViolation(bits: usize, opcode: u8) -> ! {
    eprintln!(
        "alif-eval: ASSERT an unboxed value reached a boundary (opcode {opcode}, bits {bits:#x})"
    );
    std::process::abort()
}

/// The object a slot holds, after refusing an unboxed value in assertion mode.
/// Every bridge call and every container store goes through here, so the one
/// rule the representation depends on is checked in one place.
#[inline(always)]
pub(crate) unsafe fn boundary(bits: usize, opcode: u8) -> *mut c_void {
    if assertEnabled() && isImmediate(bits) {
        boundaryViolation(bits, opcode);
    }
    if assertSelfTest() {
        // Proves the check itself works: a build that cannot report a violation
        // is worse than no check, because it reads as a pass.
        boundaryViolation(immediateBits(7), opcode);
    }
    (bits & !1) as *mut c_void
}

/// The integer a slot holds, immediate or boxed, without crossing a bridge.
#[inline(always)]
/// The exact range-iterator type, resolved once.
#[inline(always)]
unsafe fn rangeIterType() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static TY: AtomicUsize = AtomicUsize::new(0);
    let v = TY.load(Ordering::Relaxed);
    if v != 0 {
        return v;
    }
    let v = alifRustC_eval_rangeIterType() as usize;
    TY.store(v, Ordering::Relaxed);
    v
}

unsafe fn slotInt(bits: usize) -> Option<isize> {
    if isImmediate(bits) {
        return Some(immediateValue(bits));
    }
    crate::object::compactValueFast((bits & !1) as *mut c_void)
}

/// An argument on its way to C++: boxes an immediate into a real object, exposes
/// that object to the bridge, and releases the temporary when the guard drops.
/// One integer object per crossing, freed exactly once, and no arm has to
/// remember either half.
pub(crate) struct Boundary {
    ptr: *mut c_void,
    boxed: bool,
}

impl Boundary {
    #[inline(always)]
    pub(crate) unsafe fn new(bits: usize, opcode: u8) -> Boundary {
        if isImmediate(bits) {
            let v = immediateValue(bits) as usize;
            let o = alifRustC_eval_longFromSizeT(v);
            if o.is_null() {
                boundaryViolation(bits, opcode);
            }
            Boundary { ptr: o, boxed: true }
        } else {
            Boundary {
                ptr: boundary(bits, opcode),
                boxed: false,
            }
        }
    }

    #[inline(always)]
    pub(crate) fn ptr(&self) -> *mut c_void {
        self.ptr
    }
}

impl Drop for Boundary {
    #[inline(always)]
    fn drop(&mut self) {
        if self.boxed && !self.ptr.is_null() {
            unsafe { alifRustC_eval_decref(self.ptr) };
        }
    }
}

/// A slot the callee STEALS: an immediate is boxed first and the box becomes the
/// callee's, so there is no release here. A site that steals must use this, not
/// `Boundary`: the guard would free an object the callee now owns.
#[inline(always)]
pub(crate) unsafe fn stolen(bits: usize) -> *mut c_void {
    if isImmediate(bits) {
        let o = alifRustC_eval_longFromSizeT(immediateValue(bits) as usize);
        if o.is_null() {
            boundaryViolation(bits, 0);
        }
        o
    } else {
        alifRustC_eval_asObjectSteal(bits)
    }
}

/// The bits form for a bridge that STEALS a raw stack ref: an immediate is boxed
/// and the bits of that new object are handed over, so the callee's steal is the
/// only release.
#[inline(always)]
pub(crate) unsafe fn stolenBits(bits: usize) -> usize {
    if isImmediate(bits) {
        alifRustC_eval_refFromSteal(stolen(bits))
    } else {
        bits
    }
}

/// Replaces every immediate in a slot array with a boxed object, in place. The
/// bridge that receives the array steals it, so the boxes become its own.
#[inline(always)]
pub(crate) unsafe fn boxSlotsInPlace(values: *mut AlifStackRef, count: i32) {
    if !assertEnabled() && !values.is_null() {
        // Cheap path: with no immediates in play this is one pass that never fires.
    }
    for i in 0..count.max(0) {
        let slot = values.add(i as usize);
        if isImmediate((*slot).bits) {
            (*slot) = AlifStackRef {
                bits: alifRustC_eval_refFromSteal(stolen((*slot).bits)),
            };
        }
    }
}

/// Checks a run of argument slots before they cross into a callee. A call is the
/// one place an unboxed value could leave this frame and appear in someone
/// else's, so the whole array is checked, not just the first slot.
#[inline(always)]
pub(crate) unsafe fn checkArgSlots(args: *const AlifStackRef, count: i32, opcode: u8) {
    if !assertEnabled() {
        return;
    }
    for i in 0..count.max(0) {
        boundary((*args.add(i as usize)).bits, opcode);
    }
}

/// The True/False/None singletons as plain object pointers, fetched once.
unsafe fn singletons() -> (usize, usize, usize) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static T: AtomicUsize = AtomicUsize::new(0);
    if T.load(Ordering::Relaxed) == 0 {
        T.store(alifRustC_eval_trueBits() & !1, Ordering::Relaxed);
        F.store(alifRustC_eval_falseBits() & !1, Ordering::Relaxed);
        N.store(alifRustC_eval_noneBits() & !1, Ordering::Relaxed);
    }
    (
        T.load(Ordering::Relaxed),
        F.load(Ordering::Relaxed),
        N.load(Ordering::Relaxed),
    )
}

/// Stack-ref bits for an integer: the cached small-int table when it fits
/// (immortal, so the deferred tag stands in for a refcount), a new object
/// otherwise. 0 means the construction failed.
unsafe fn intBits(v: isize) -> usize {
    if crate::object::isSmallInt(v) {
        if countEnabled() {
            SMALL_INTS += 1;
        }
        (alifRustC_eval_smallInt(v as i32) as usize) | 1
    } else {
        if countEnabled() {
            ALLOCATED_INTS += 1;
        }
        let o = alifRustC_eval_longFromSizeT(v as usize);
        if o.is_null() {
            0
        } else {
            alifRustC_eval_refFromSteal(o)
        }
    }
}

/// `alifObject_isTrue`, from Rust or from C++ depending on `ALIF_RUST_OBJ`.
unsafe fn objIsTrue(o: *mut c_void) -> i32 {
    if rustObjectEnabled() {
        let (t, f, n) = singletons();
        crate::object::isTrue(o, t, f, n)
    } else {
        alifRustC_eval_isTrue(o)
    }
}

static mut TRACE_N: u32 = 0;

static F: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Run one frame. Returns the frame's result, or null with an error set on the
/// thread.
pub unsafe fn run(
    thread: *mut c_void,
    frame: *mut AlifInterpreterFrame,
    entryFrame: *mut AlifInterpreterFrame,
    tracing: bool,
) -> *mut c_void {
    // The counting and tracing checks sit at the top of the dispatch loop, so
    // they are paid once per instruction. They are loop-invariant, but the
    // compiler cannot hoist them out of a loop whose body is the whole
    // interpreter. Specialising the loop on both flags costs four copies of the
    // code and removes the two branches from the run that ships, where both are
    // off.
    match (countEnabled(), tracing) {
        (false, false) => runInner::<false, false, false>(thread, frame, entryFrame, false, false),
        (true, false) => runInner::<true, false, false>(thread, frame, entryFrame, false, false),
        (false, true) => runInner::<false, true, false>(thread, frame, entryFrame, true, false),
        (true, true) => runInner::<true, true, false>(thread, frame, entryFrame, true, false),
    }
}

/// Build-time switch for attributing the depth guard's cost: with this true the
/// loop does no depth bookkeeping at all, so a ten-round A/B against the normal
/// build prices the guard exactly. Never ship it true - the corpus recursion
/// programs are what catches that.
pub const GUARD_ELIDED: bool = false;

/// Push one Alif frame's depth. Returns true when the guard rejects the frame
/// (the error is already set on the thread).
#[inline(always)]
pub unsafe fn recursionPush(st: &mut crate::state::LoopState) -> bool {
    if GUARD_ELIDED {
        return false;
    }
    let counter = st.recursionCounter;
    let remaining = *counter - 1;
    *counter = remaining;
    if remaining < 0 {
        // Mirror the C++ exactly: it decrements first and checks the old value,
        // and on rejection the counter keeps that decrement. Undo ours and let
        // the bridge do the decrement and the raise together.
        *counter = remaining + 1;
        return alifRustC_eval_enterRecursiveCall(st.thread) != 0;
    }
    false
}

/// Pop one Alif frame's depth.
#[inline(always)]
pub unsafe fn recursionPop(counter: *mut i32) {
    if !GUARD_ELIDED {
        *counter += 1;
    }
}

/// The entry frame counts too: the C++ runs the Alif depth guard at
/// evalFrameDefault entry, which is this function once the hook is installed.
/// The Drop makes the matching leave cover every return path, so a leak cannot
/// hide in one of them.
struct RecursionGuard(*mut c_void);

impl Drop for RecursionGuard {
    fn drop(&mut self) {
        unsafe { alifRustC_eval_leaveRecursiveCall(self.0) };
    }
}

/// LOAD_NAME: البحث الثلاثي (محلي ← عام ← مدمج) هنا، لا في ++C. الرسالة وحدها
/// تُصاغ هناك. الترتيب هو القرار: أول طبقة تجد الاسم تفوز، وغيابه في الثلاث
/// يرفع خطأ_اسم باسمه.
unsafe fn loadName(
    thread: *mut c_void,
    frame: *mut AlifInterpreterFrame,
    name: *mut c_void,
) -> *mut c_void {
    let locals = (*frame).locals;
    if locals.is_null() {
        alifRustC_eval_nullLocalsError(thread);
        return core::ptr::null_mut();
    }
    let mut value: *mut c_void = core::ptr::null_mut();
    if alifRustC_eval_mappingGetOptional(locals, name, &mut value) < 0 {
        return core::ptr::null_mut();
    }
    if !value.is_null() {
        return value;
    }
    if alifRustC_eval_dictGetItemRef((*frame).globals, name, &mut value) < 0 {
        return core::ptr::null_mut();
    }
    if !value.is_null() {
        return value;
    }
    if alifRustC_eval_mappingGetOptional((*frame).builtins, name, &mut value) < 0 {
        return core::ptr::null_mut();
    }
    if value.is_null() {
        alifRustC_eval_nameError(thread, name);
    }
    value
}

/// LOAD_GLOBAL: التفريع هنا. قاموسان بالضبط (العام والمدمج) ← المسار السريع،
/// وإلا المسار العام عبر التعيين. الرسالة تبقى في ++C.
unsafe fn loadGlobalStackRef(
    thread: *mut c_void,
    globals: *mut c_void,
    builtins: *mut c_void,
    name: *mut c_void,
    writeto: *mut usize,
) {
    if alifRustC_eval_isExactDict(globals) != 0 && alifRustC_eval_isExactDict(builtins) != 0 {
        alifRustC_eval_bumpLgsrFast();
        alifRustC_eval_dictLoadGlobalStackRef(globals, builtins, name, writeto as *mut c_void);
        if *writeto == alifRustC_eval_nullBits() && alifRustC_eval_errOccurred(thread) == 0 {
            alifRustC_eval_nameError(thread, name);
        }
        return;
    }
    alifRustC_eval_bumpLgsrGeneric();
    let mut res: *mut c_void = core::ptr::null_mut();
    if alifRustC_eval_mappingGetOptional(globals, name, &mut res) < 0 {
        *writeto = alifRustC_eval_nullBits();
        return;
    }
    if res.is_null() {
        if alifRustC_eval_mappingGetOptional(builtins, name, &mut res) < 0 {
            *writeto = alifRustC_eval_nullBits();
            return;
        }
        if res.is_null() {
            alifRustC_eval_nameError(thread, name);
        }
    }
    *writeto = alifRustC_eval_refFromSteal(res);
}

/// المرحلة ٧ من `initialize_locals`: عدّ الناقص من الوسائط الموضعية، ثم نسخ
/// القيم الافتراضية في أماكن الإطار. القرار هنا، والرسالة تفضل في ++C.
///
/// `coArgCount` يُمرَّر من القشرة لأن `co` ملكها؛ و`n` هو عدد ما نُسخ فعلًا.
/// ترجع ٠ عند النجاح و-1 عند الفشل، زي جسم ++C بالحرف.
#[no_mangle]
pub unsafe extern "C" fn alifRustEval_initializeLocalsDefaults(
    thread: *mut c_void,
    func: *mut c_void,
    localsPlus: *mut c_void,
    argCount: i64,
    n: i64,
    coArgCount: i64,
) -> i32 {
    let defcount = alifRustC_eval_defaultsLen(func);
    let m = coArgCount - defcount;
    let mut missing: i64 = 0;
    let mut i = argCount;
    while i < m {
        if alifRustC_eval_stackRefIsNull(localsPlus, i) != 0 {
            missing += 1;
        }
        i += 1;
    }
    if missing != 0 {
        alifRustC_eval_missingArguments(thread, func, localsPlus, missing, defcount);
        return -1;
    }
    let mut i = if n > m { n - m } else { 0 };
    if defcount != 0 {
        while i < defcount {
            if alifRustC_eval_stackRefBorrowIsNull(localsPlus, m + i) != 0 {
                alifRustC_eval_copyDefaultAt(func, localsPlus, m, i);
            }
            i += 1;
        }
    }
    0
}

/// المرحلة ٣ من `initialize_locals`: `*args`. القرار هنا، والعدّ والتقليم في ++C
/// عبر الجسور: tuple من الزيادة، أو `tupleEmpty` لما مفيش زيادة.
#[no_mangle]
pub unsafe extern "C" fn alifRustEval_initializeLocalsVarArgs(
    co: *mut c_void,
    localsPlus: *mut c_void,
    args: *mut c_void,
    argCount: i64,
    n: i64,
    totalArgs: i64,
) -> i32 {
    if alifRustC_eval_isVarArgs(co) != 0 {
        let u = if argCount == n {
            alifRustC_eval_tupleEmptySingleton()
        } else {
            alifRustC_eval_buildTupleAt(args, n, argCount - n)
        };
        if u.is_null() {
            return -1;
        }
        alifRustC_eval_setStackRefAt(localsPlus, totalArgs, alifRustC_eval_refFromSteal(u));
    } else if argCount > n {
        // زيادة موضعية بلا `*args`: الخطأ يتأجل، والمراجع الزيادة تتقفل هنا.
        let mut j = n;
        while j < argCount {
            alifRustC_eval_closeStackRefAt(args, j);
            j += 1;
        }
    }
    0
}

/// المرحلة ١ من `initialize_locals`: `**kwargs`. ترجع ١ لو أنشأت dict، ٠ لو الدالة
/// بلا `CO_VARKEYWORDS`، و-1 عند فشل التخصيص (مسار `failPrePositional`).
#[no_mangle]
pub unsafe extern "C" fn alifRustEval_initializeLocalsKwDict(
    co: *mut c_void,
    localsPlus: *mut c_void,
    totalArgs: i64,
) -> i32 {
    if alifRustC_eval_isVarKeywords(co) == 0 {
        return 0;
    }
    let kwdict = alifRustC_eval_dictNew();
    if kwdict.is_null() {
        return -1;
    }
    let slot = if alifRustC_eval_isVarArgs(co) != 0 {
        totalArgs + 1
    } else {
        totalArgs
    };
    alifRustC_eval_setStackRefAt(localsPlus, slot, alifRustC_eval_refFromSteal(kwdict));
    1
}

/// المرحلة ٥و: إدخال كلمة مفتاحية في `kwdict` وإغلاق مرجع القيمة. 0 نجاح، -1 فشل.
#[no_mangle]
pub unsafe extern "C" fn alifRustEval_initializeLocalsKwInsert(
    kwdict: *mut c_void,
    keyword: *mut c_void,
    valueBits: usize,
) -> i32 {
    alifRustC_eval_dictSetItemAndClose(kwdict, keyword, valueBits)
}

/// المرحلة ٥ز: هل الموضع `j` مشغول أصلًا؟ (كلمة مكررة). القرار هنا، والرسالة في ++C.
#[no_mangle]
pub unsafe extern "C" fn alifRustEval_initializeLocalsKwIsDuplicate(
    localsPlus: *mut c_void,
    j: i64,
) -> i32 {
    if alifRustC_eval_stackRefBorrowIsNull(localsPlus, j) != 0 {
        0
    } else {
        1
    }
}

unsafe fn runInner<const COUNTING: bool, const TRACING: bool, const WIDE: bool>(
    thread: *mut c_void,
    frame: *mut AlifInterpreterFrame,
    entryFrame: *mut AlifInterpreterFrame,
    tracing: bool,
    // A re-entry continues a frame this function was already running, so the
    // depth guard was entered once already and must not be entered again.
    reentry: bool,
) -> *mut c_void {
    let limit = alifRustC_eval_recursionRemaining(thread);
    if !reentry && alifRustC_eval_enterRecursiveCall(thread) != 0 {
        return core::ptr::null_mut();
    }
    // The depth counter itself, so the per-frame push and pop below are a load,
    // an add and a compare instead of two calls across the bridge.
    let recursionCounter = alifRustC_eval_recursionCounterAddr(thread);
    // The names array of the frame being executed. Inline frames reuse the frame
    // struct, so the cache is keyed on the frame AND its code object: a hit needs
    // both to match, which is exactly when the array is the right one.
    let mut namesFrame: *mut AlifInterpreterFrame = core::ptr::null_mut();
    let mut namesCode: usize = 0;
    let mut namesBase: *mut *mut c_void = core::ptr::null_mut();
    let mut namesLen: i64 = 0;
    // No matching leave here: the C++ frame that called into this loop leaves
    // the depth counter when it unwinds (AlifEval.cpp:3260), and the inline
    // frames have their own leave at the pop in this loop. A Drop here would be
    // a second leave per frame, which is what made the guard fire 69 frames late.
    let _ = &RecursionGuard;
    let tracing = TRACING;
    if tracing {
        trace(b"[run] entered\n");
    }
    if COUNTING {
        FRAMES += 1;
    }
    let counting = COUNTING;
    let _countGuard = if counting {
        COUNT_DEPTH.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        Some(CountGuard)
    } else {
        None
    };
    let mut frame = frame;
    if tracing {
        trace(b"[run] frame local\n");
    }
    let mut nextInstr: *mut AlifCodeUnit = alifRustC_eval_instrPtr(frame);
    if tracing {
        alifRustC_eval_dbg(
            c"[pre-read]".as_ptr(),
            nextInstr as *mut c_void,
            frame as *mut c_void,
        );
    }
    let mut stackPointer: *mut AlifStackRef = alifRustC_eval_stackPointerOf(frame);
    // Keep the frame's own stack pointer in step with the local one: the C++ side
    // reads it whenever the loop calls out, and a null there means "stack base",
    // which silently moves the stack pointer down to the bottom of the frame.
    (*frame).stackPointer = stackPointer;

    // The C++ logs a traceback entry on the way out of `error:` and then falls
    // into the unwind. RERAISE, CLEANUP_THROW and a completed bare reraise jump
    // straight to `exception_unwind` and add no entry; this flag carries that
    // difference across the dispatch loop.
    let mut logTraceback = true;

    'run: loop {
        'dispatch: loop {
        logTraceback = true;
        let word = *nextInstr;
        // EXTENDED_ARG carries the high bytes of the next instruction's operand,
        // and the assembler emits it whenever an operand does not fit in one byte
        // (instr_size in AlifAssemble.cpp), so any function with more than 256
        // constants reaches it. Folding costs a compare per instruction, which is
        // why it lives in a specialised copy of the loop: code without a wide
        // operand runs the variant where the fold does not exist at all.
        let (opcode, oparg) = if WIDE {
            let mut code = word.code();
            let mut arg = word.arg() as usize;
            while code == opcodes::EXTENDED_ARG {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                arg = (arg << 8) | (*nextInstr).arg() as usize;
                code = (*nextInstr).code();
            }
            (code, arg)
        } else {
            (word.code(), word.arg() as usize)
        };
        if counting {
            OPCOUNTS[opcode as usize] += 1;
        }
        if tracing {
            unsafe {
                TRACE_N += 1;
                if TRACE_N <= 4000 {
                    let unit = core::mem::size_of::<AlifCodeUnit>() as isize;
                    let off = (nextInstr as isize
                        - alifRustC_eval_bytecode(frame) as isize) / unit;
                    eprintln!("[op] {:p} off={} code={} arg={}", nextInstr, off, opcode, oparg);
                }
            }
        }

        match opcode {
            // ---- cache / no-ops -------------------------------------------------
            opcodes::CACHE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
            }
            opcodes::NOP => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
            }

            // ---- stack pops -----------------------------------------------------
            opcodes::POP_TOP | opcodes::END_FOR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                stackPointer = stackPointer.sub(1);
                stackRefClose(*stackPointer);
            }

            // LOAD_SUPER_ATTR: build `super(class, self)`, then read the attribute
            // named by the oparg out of it. Two code units, one cache.
            opcodes::LOAD_SUPER_ATTR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let selfRef = *stackPointer.sub(1);
                let classRef = *stackPointer.sub(2);
                let globalSuperRef = *stackPointer.sub(3);
                (*frame).stackPointer = stackPointer;
                let sup = alifRustC_eval_callSuper(
                    thread,
                    globalSuperRef.asObjectBorrow(),
                    classRef.asObjectBorrow(),
                    selfRef.asObjectBorrow(),
                    (oparg & 2) as i32,
                );
                stackPointer = (*frame).stackPointer;
                stackRefClose(globalSuperRef);
                stackRefClose(classRef);
                stackRefClose(selfRef);
                if sup.is_null() {
                    stackPointer = stackPointer.sub(3);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                let name = alifRustC_eval_codeName(frame, (oparg >> 2) as i32);
                stackPointer = stackPointer.sub(3);
                (*frame).stackPointer = stackPointer;
                let attrO = alifRustC_eval_getAttr(sup, name);
                stackPointer = (*frame).stackPointer;
                alifRustC_eval_decref(sup);
                if attrO.is_null() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(attrO),
                };
                if oparg & 1 != 0 {
                    *stackPointer.add(1) = AlifStackRef {
                        bits: alifRustC_eval_nullBits(),
                    };
                    stackPointer = stackPointer.add(2);
                } else {
                    stackPointer = stackPointer.add(1);
                }
            }

            // SET_UPDATE: add every element of the iterable on top of the stack
            // into the set below it, then drop the iterable.
            opcodes::SET_UPDATE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let iterable = *stackPointer.sub(1);
                let set = *stackPointer.sub(1 + oparg);
                (*frame).stackPointer = stackPointer;
                let setArg = Boundary::new(set.bits, opcode);
                let iterableArg = Boundary::new(iterable.bits, opcode);
                let err = alifRustC_eval_setUpdate(setArg.ptr(), iterableArg.ptr());
                stackPointer = (*frame).stackPointer;
                stackRefClose(iterable);
                if err < 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(1);
            }

            // FORMAT_WITH_SPEC: format the value with the format spec below it.
            opcodes::FORMAT_WITH_SPEC => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let fmtSpec = *stackPointer.sub(1);
                let value = *stackPointer.sub(2);
                (*frame).stackPointer = stackPointer;
                let valueArg = Boundary::new(value.bits, opcode);
                let fmtArg = Boundary::new(fmtSpec.bits, opcode);
                let resObj = alifRustC_eval_formatWithSpec(valueArg.ptr(), fmtArg.ptr());
                stackPointer = (*frame).stackPointer;
                stackRefClose(value);
                stackRefClose(fmtSpec);
                if resObj.is_null() {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(2) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(resObj),
                };
                stackPointer = stackPointer.sub(1);
            }

            // ---- exceptions ------------------------------------------------------
            // The whole exception family lives in exception_handlers.rs now, one
            // handler per opcode, so a handler in its own file can be added without
            // editing this loop. The traceback routing flag travels with it.
            opcodes::PUSH_EXC_INFO
            | opcodes::RERAISE
            | opcodes::RAISE_VARARGS
            | opcodes::POP_EXCEPT
            | opcodes::CHECK_EXC_MATCH
            | opcodes::CLEANUP_THROW
            | opcodes::WITH_EXCEPT_START
            | opcodes::END_ASYNC_FOR => {
                let mut st = crate::state::LoopState {
                    thread,
                    recursionCounter,
                    frame,
                    nextInstr,
                    stackPointer,
                    oparg,
                    logTraceback,
                };
                let flow = match opcode {
                    opcodes::PUSH_EXC_INFO => crate::exception_handlers::push_exc_info(&mut st),
                    opcodes::RERAISE => crate::exception_handlers::reraise(&mut st),
                    opcodes::RAISE_VARARGS => crate::exception_handlers::raise_varargs(&mut st),
                    opcodes::POP_EXCEPT => crate::exception_handlers::pop_except(&mut st),
                    opcodes::CHECK_EXC_MATCH => crate::exception_handlers::check_exc_match(&mut st),
                    opcodes::CLEANUP_THROW => crate::exception_handlers::cleanup_throw(&mut st),
                    opcodes::WITH_EXCEPT_START => crate::exception_handlers::with_except_start(&mut st),
                    _ => crate::exception_handlers::end_async_for(&mut st),
                };
                nextInstr = st.nextInstr;
                stackPointer = st.stackPointer;
                frame = st.frame;
                logTraceback = st.logTraceback;
                if flow == crate::state::Flow::Error {
                    break 'dispatch;
                }
            }

            // ---- locals ---------------------------------------------------------
            opcodes::LOAD_FAST => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let v = stackRefDup(*(*frame).localsPlus().add(oparg));
                *stackPointer = v;
                stackPointer = stackPointer.add(1);
            }
            opcodes::LOAD_FAST_CHECK => {
                // Same as LOAD_FAST, but a null local is an error instead of a
                // null on the stack. The C++ comments out the UnboundLocalError
                // formatting and jumps to `error:` with nothing set, so the
                // message that reaches the user is the internal one; that is a
                // defect in the reference, recorded in the defects file, and the
                // port has to reproduce the control flow, not the intention.
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let local = *(*frame).localsPlus().add(oparg);
                if local.bits == 0 {
                    (*frame).stackPointer = stackPointer;
                    stackPointer = (*frame).stackPointer;
                    break 'dispatch;
                }
                let v = stackRefDup(local);
                *stackPointer = v;
                stackPointer = stackPointer.add(1);
            }
            opcodes::BINARY_OP_INPLACE_ADD_UNICODE => {
                // Fused with the STORE_FAST that follows it: the sum goes straight
                // into the local and both stack slots are consumed, so the next
                // instruction is skipped.
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let target = (*nextInstr).arg() as usize;
                nextInstr = nextInstr.add(1);
                let rhs = *stackPointer.sub(1);
                let lhs = *stackPointer.sub(2);
                (*frame).stackPointer = stackPointer;
                let lhsArg = Boundary::new(lhs.bits, opcode);
                let rhsArg = Boundary::new(rhs.bits, opcode);
                let res =
                    alifRustC_eval_binaryOp(crate::object::NB_ADD, lhsArg.ptr(), rhsArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(lhs);
                stackRefClose(rhs);
                if res.is_null() {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                setLocal(frame, target, AlifStackRef { bits: res as usize });
                stackPointer = stackPointer.sub(2);
            }
            opcodes::END_SEND => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let value = *stackPointer.sub(1);
                let receiver = *stackPointer.sub(2);
                stackRefClose(receiver);
                *stackPointer.sub(2) = value;
                stackPointer = stackPointer.sub(1);
            }
            opcodes::CHECK_EG_MATCH => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let matchTypeSt = *stackPointer.sub(1);
                let excValueSt = *stackPointer.sub(2);
                (*frame).stackPointer = stackPointer;
                let err = alifRustC_eval_checkExceptStarTypeValid(
                    thread,
                    Boundary::new(matchTypeSt.bits, opcode).ptr(),
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if err < 0 {
                    stackRefClose(excValueSt);
                    stackRefClose(matchTypeSt);
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                let mut matchObj: *mut c_void = core::ptr::null_mut();
                let mut restObj: *mut c_void = core::ptr::null_mut();
                (*frame).stackPointer = stackPointer;
                let res = alifRustC_eval_exceptionGroupMatch(
                    Boundary::new(excValueSt.bits, opcode).ptr(),
                    Boundary::new(matchTypeSt.bits, opcode).ptr(),
                    &mut matchObj,
                    &mut restObj,
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(excValueSt);
                stackRefClose(matchTypeSt);
                if res < 0 || matchObj.is_null() {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                if alifRustC_eval_isNone(matchObj) == 0 {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    alifRustC_eval_setHandledException(matchObj);
                    stackPointer = (*frame).stackPointer;
                    stackPointer = stackPointer.add(2);
                }
                *stackPointer.sub(2) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(restObj),
                };
                *stackPointer.sub(1) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(matchObj),
                };
            }
            opcodes::EXTENDED_ARG => {
                // Only reachable in the non-wide variant, which means a frame with
                // wide operands was pushed into this run. Hand the frame to the
                // wide copy of the loop, resuming at this instruction; the depth
                // guard is not entered again because this is the same frame.
                (*frame).instrPtr = nextInstr;
                (*frame).stackPointer = stackPointer;
                return runInner::<COUNTING, TRACING, true>(thread, frame, entryFrame, tracing, true);
            }
            opcodes::STORE_FAST => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                stackPointer = stackPointer.sub(1);
                let v = *stackPointer;
                setLocal(frame, oparg, v);
            }
            opcodes::LOAD_FAST_LOAD_FAST => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let i1 = oparg >> 4;
                let i2 = oparg & 15;
                let v1 = stackRefDup(*(*frame).localsPlus().add(i1));
                let v2 = stackRefDup(*(*frame).localsPlus().add(i2));
                *stackPointer = v1;
                *stackPointer.add(1) = v2;
                stackPointer = stackPointer.add(2);
            }
            opcodes::LOAD_SMALL_INT => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let obj = alifRustC_eval_smallInt(oparg as i32);
                // ALIFSTACKREF_FROMALIFOBJECTIMMORTAL: tag the low bit
                *stackPointer = AlifStackRef {
                    bits: obj as usize | 1,
                };
                stackPointer = stackPointer.add(1);
            }

            // ---- jumps ----------------------------------------------------------
            opcodes::JUMP_FORWARD => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1 + oparg);
            }
            opcodes::JUMP_BACKWARD => {
                // _frame->instrPtr = nextInstr; nextInstr += 2 - oparg
                let thisInstr = nextInstr;
                (*frame).instrPtr = thisInstr;
                // _CHECK_PERIODIC: the C++ only handles the eval breaker here;
                // _alif_handlePending is commented out, so the stack pointer is
                // parked and taken back unchanged.
                alifRustC_eval_qsbrQuiescent(thread);
                if alifRustC_eval_breaker(thread) & ALIF_EVAL_EVENTS_MASK != 0 {
                    (*frame).stackPointer = stackPointer;
                    stackPointer = (*frame).stackPointer;
                    (*frame).stackPointer = stackPointer;
                }
                nextInstr = thisInstr.add(2).sub(oparg);
            }

            // ---- subscript and binary operators ---------------------------------
            // The specialization counters are not ported yet: the loop never
            // rewrites the bytecode, so a program stays on the generic opcode.
            // That is a speed gap, never a wrong answer, and it is what the
            // value-representation stage has to close.
            opcodes::BINARY_SUBSCR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let sub = *stackPointer.sub(1);
                let container = *stackPointer.sub(2);
                // A list indexed by a non-negative compact int is the whole of
                // what a benchmark does with this opcode. Anything else - a
                // negative index, an out-of-range one, a dict, a string, a
                // subclass - falls through to the C++ so the error it raises is
                // the same one it always raised.
                if let Some(idx) = slotInt(sub.bits) {
                    let listObj = boundary(container.bits, opcode);
                    if idx >= 0 && crate::object::isExactList(listObj) {
                        let len = crate::object::word(listObj, crate::object::VAR_SIZE) as isize;
                        if idx < len {
                            let items = crate::object::word(listObj, crate::object::LIST_ITEM)
                                as *const *mut c_void;
                            let element = *items.add(idx as usize);
                            if !element.is_null() {
                                increfFast(element);
                                stackRefClose(container);
                                stackRefClose(sub);
                                *stackPointer.sub(2) = AlifStackRef {
                                    bits: element as usize,
                                };
                                stackPointer = stackPointer.sub(1);
                                continue;
                            }
                        }
                    }
                }
                // A dict indexed by any key: one direct lookup instead of the
                // abstract mapping protocol, which searches the type for
                // __getitem__ and calls it before the dict itself is searched.
                // The reference does the same single lookup inside its own
                // handler. A miss falls through to the generic call so the
                // KeyError text stays the one the C++ raises.
                {
                    let dictObj = boundary(container.bits, opcode);
                    if alifRustC_eval_isExactDict(dictObj) != 0 {
                        let subObj = boundary(sub.bits, opcode);
                        let mut value: *mut c_void = core::ptr::null_mut();
                        let rc = alifRustC_eval_dictGetItemRef(dictObj, subObj, &mut value);
                        if rc < 0 {
                            stackRefClose(container);
                            stackRefClose(sub);
                            stackPointer = stackPointer.sub(2);
                            (*frame).stackPointer = stackPointer;
                            break 'dispatch;
                        }
                        if !value.is_null() {
                            stackRefClose(container);
                            stackRefClose(sub);
                            *stackPointer.sub(2) = AlifStackRef {
                                bits: value as usize,
                            };
                            stackPointer = stackPointer.sub(1);
                            continue;
                        }
                    }
                }
                (*frame).stackPointer = stackPointer;
                let containerArg = Boundary::new(container.bits, opcode);
                let subArg = Boundary::new(sub.bits, opcode);
                let res = alifRustC_eval_getItem(containerArg.ptr(), subArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(container);
                stackRefClose(sub);
                if res.is_null() {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(2) = AlifStackRef {
                    bits: res as usize,
                };
                stackPointer = stackPointer.sub(1);
            }
            opcodes::BINARY_OP
            | opcodes::BINARY_OP_ADD_INT
            | opcodes::BINARY_OP_SUBTRACT_INT
            | opcodes::BINARY_OP_MULTIPLY_INT
            | opcodes::BINARY_OP_ADD_FLOAT
            | opcodes::BINARY_OP_SUBTRACT_FLOAT
            | opcodes::BINARY_OP_MULTIPLY_FLOAT
            | opcodes::BINARY_OP_ADD_UNICODE => {
                // The specialised variants are BINARY_OP with the operation fixed
                // by the opcode instead of by oparg. The C++ deopts to BINARY_OP
                // when a guard fails, so executing the generic body here is the
                // same answer by a slower route; the port has no specialisation.
                // One predictable compare on the hot path: the generic opcode is
                // what nearly every arithmetic instruction is, and only the
                // specialised forms pay for the match.
                let nbop = if opcode == opcodes::BINARY_OP {
                    oparg as i32
                } else {
                    match opcode {
                        opcodes::BINARY_OP_ADD_INT
                        | opcodes::BINARY_OP_ADD_FLOAT
                        | opcodes::BINARY_OP_ADD_UNICODE => crate::object::NB_ADD,
                        opcodes::BINARY_OP_SUBTRACT_INT | opcodes::BINARY_OP_SUBTRACT_FLOAT => {
                            crate::object::NB_SUBTRACT
                        }
                        opcodes::BINARY_OP_MULTIPLY_INT | opcodes::BINARY_OP_MULTIPLY_FLOAT => {
                            crate::object::NB_MULTIPLY
                        }
                        _ => oparg as i32,
                    }
                };
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let rhs = *stackPointer.sub(1);
                let lhs = *stackPointer.sub(2);
                // Integer fast path: both operands compact and the result
                // cannot overflow. Everything else - big integers, strings,
                // sequences - falls through to the C++ type slots.
                let mut done = false;
                {
                    if let (Some(a), Some(b)) = (
                        slotInt(lhs.bits),
                        slotInt(rhs.bits),
                    ) {
                        let r = match nbop {
                            crate::object::NB_ADD => a.checked_add(b),
                            crate::object::NB_MULTIPLY => a.checked_mul(b),
                            crate::object::NB_SUBTRACT => a.checked_sub(b),
                            crate::object::NB_REMAINDER => {
                                // Floored modulo, the way the C++ l_mod does it:
                                // the truncated remainder, then moved into the
                                // divisor's sign. A zero divisor falls through so
                                // the C++ raises its own error.
                                if b == 0 {
                                    None
                                } else {
                                    let mut m = a % b;
                                    if m != 0 && ((m < 0) != (b < 0)) {
                                        m += b;
                                    }
                                    Some(m)
                                }
                            }
                            _ => None,
                        };
                        if let Some(v) = r {
                            let bits = if v <= IMMEDIATE_MAX && v >= IMMEDIATE_MIN {
                                if countEnabled() {
                                    IMMEDIATE_INTS += 1;
                                }
                                immediateBits(v)
                            } else {
                                intBits(v)
                            };
                            if bits != 0 {
                                stackRefClose(lhs);
                                stackRefClose(rhs);
                                *stackPointer.sub(2) = AlifStackRef { bits };
                                stackPointer = stackPointer.sub(1);
                                done = true;
                            }
                        }
                    }
                }
                if done {
                    continue;
                }
                (*frame).stackPointer = stackPointer;
                let lhsArg = Boundary::new(lhs.bits, opcode);
                let rhsArg = Boundary::new(rhs.bits, opcode);
                let res = alifRustC_eval_binaryOp(nbop, lhsArg.ptr(), rhsArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(lhs);
                stackRefClose(rhs);
                if res.is_null() {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(2) = AlifStackRef {
                    bits: res as usize,
                };
                stackPointer = stackPointer.sub(1);
            }
            // ---- deletion -------------------------------------------------------
            opcodes::DELETE_FAST => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let slot = (*frame).localsPlus().add(oparg);
                // The empty slot is the NULL stack ref, not zero bits: the frame
                // teardown reads every slot and zero is not a stack ref at all.
                if (*slot).bits == alifRustC_eval_nullBits() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                setLocal(frame, oparg, AlifStackRef {
                    bits: alifRustC_eval_nullBits(),
                });
            }
            opcodes::DELETE_NAME => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                (*frame).stackPointer = stackPointer;
                let err = alifRustC_eval_deleteName(thread, frame, oparg as i32);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if err != 0 {
                    break 'dispatch;
                }
            }

            opcodes::DELETE_GLOBAL => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                (*frame).stackPointer = stackPointer;
                let err = alifRustC_eval_deleteGlobal(thread, frame, oparg as i32);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if err != 0 {
                    break 'dispatch;
                }
            }
            // ---- slicing and deletion -------------------------------------------
            opcodes::BINARY_SLICE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let stop = *stackPointer.sub(1);
                let start = *stackPointer.sub(2);
                let container = *stackPointer.sub(3);
                (*frame).stackPointer = stackPointer;
                let slice = alifRustC_eval_buildSliceConsume(
                    stolenBits(start.bits),
                    stolenBits(stop.bits),
                );
                stackPointer = (*frame).stackPointer;
                let resObj = if slice.is_null() {
                    core::ptr::null_mut()
                } else {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    let containerArg = Boundary::new(container.bits, opcode);
                    let r = alifRustC_eval_getItem(containerArg.ptr(), slice);
                    stackPointer = (*frame).stackPointer;
                    alifRustC_eval_decref(slice);
                    stackPointer = stackPointer.add(2);
                    r
                };
                stackRefClose(container);
                if resObj.is_null() {
                    stackPointer = stackPointer.sub(3);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(3) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(resObj),
                };
                stackPointer = stackPointer.sub(2);
            }
            opcodes::DELETE_SUBSCR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let sub = *stackPointer.sub(1);
                let container = *stackPointer.sub(2);
                (*frame).stackPointer = stackPointer;
                let containerArg = Boundary::new(container.bits, opcode);
                let subArg = Boundary::new(sub.bits, opcode);
                let err = alifRustC_eval_delItem(containerArg.ptr(), subArg.ptr());
                stackPointer = (*frame).stackPointer;
                stackRefClose(container);
                stackRefClose(sub);
                if err != 0 {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(2);
            }

            // ---- unary ----------------------------------------------------------
            opcodes::UNARY_NEGATIVE | opcodes::UNARY_INVERT => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let value = *stackPointer.sub(1);
                (*frame).stackPointer = stackPointer;
                // The pass-through branch hands the same bits back to the stack slot,
                // so the slot still owns the reference: closing it there freed a value
                // that was still reachable, and `س = 2 ^ 70; اطبع(~س); اطبع(س)` died
                // on the second print. The C++ has no handler for opcode 38 and never
                // decrefs; this matches it.
                let mut passThrough = false;
                let res = if opcode == opcodes::UNARY_NEGATIVE && rustObjectEnabled() {
                    match crate::object::compactValue(value.asObjectBorrow()) {
                        Some(v) => {
                            let nv = -v;
                            if crate::object::isSmallInt(nv) {
                                // Cached small integers are immortal: the stack
                                // ref carries the deferred tag instead of a count.
                                (alifRustC_eval_smallInt(nv as i32) as usize) | 1
                            } else {
                                let o = alifRustC_eval_longFromSizeT(nv as usize);
                                if o.is_null() {
                                    0
                                } else {
                                    alifRustC_eval_refFromSteal(o)
                                }
                            }
                        }
                        None => {
                            let valueArg = Boundary::new(value.bits, opcode);
                            alifRustC_eval_numberNegative(valueArg.ptr())
                        }
                    }
                } else if opcode == opcodes::UNARY_NEGATIVE {
                    let valueArg = Boundary::new(value.bits, opcode);
                    alifRustC_eval_numberNegative(valueArg.ptr())
                } else {
                    // Opcode 38 has no handler in the C++ interpreter at all: a
                    // folded literal is inverted at compile time, but a value
                    // loaded at run time passes through untouched. The port
                    // matches the reference here on purpose, and the defect is
                    // recorded in عيوب-الـ-C++-الأصلية.md; the fix is a language
                    // decision, not a port decision.
                    passThrough = true;
                    value.bits
                };
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if !passThrough {
                    stackRefClose(value);
                }
                if res == 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(1) = AlifStackRef { bits: res };
            }
            opcodes::UNARY_NOT => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let value = *stackPointer.sub(1);
                let res = if sameObjectBits(value.bits, alifRustC_eval_falseBits()) {
                    alifRustC_eval_trueBits()
                } else {
                    alifRustC_eval_falseBits()
                };
                *stackPointer.sub(1) = AlifStackRef { bits: res };
            }
            opcodes::POP_JUMP_IF_FALSE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let cond = *stackPointer.sub(1);
                let flag = if sameObjectBits(cond.bits, alifRustC_eval_falseBits()) {
                    1
                } else {
                    0
                };
                if flag != 0 {
                    nextInstr = nextInstr.add(oparg);
                }
                stackPointer = stackPointer.sub(1);
            }

            opcodes::COMPARE_OP => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let right = *stackPointer.sub(1);
                let left = *stackPointer.sub(2);
                // Two compact ints compare here, with no call: the type pointer
                // is compared against the exact long type first. Anything else
                // still goes to the C++ type slots below.
                if let (Some(a), Some(b)) = (
                    slotInt(left.bits),
                    slotInt(right.bits),
                ) {
                    let truth = match oparg >> 5 {
                        0 => a < b,
                        1 => a <= b,
                        2 => a == b,
                        3 => a != b,
                        4 => a > b,
                        _ => a >= b,
                    };
                    stackRefClose(left);
                    stackRefClose(right);
                    stackPointer = stackPointer.sub(2);
                    *stackPointer = AlifStackRef {
                        bits: if truth {
                            alifRustC_eval_trueBits()
                        } else {
                            alifRustC_eval_falseBits()
                        },
                    };
                    stackPointer = stackPointer.add(1);
                    continue;
                }
                (*frame).stackPointer = stackPointer;
                let leftArg = Boundary::new(left.bits, opcode);
                let rightArg = Boundary::new(right.bits, opcode);
                let resObj = alifRustC_eval_richCompare(
                    leftArg.ptr(),
                    rightArg.ptr(),
                    (oparg >> 5) as i32,
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(left);
                stackRefClose(right);
                if resObj.is_null() {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                let res: AlifStackRef;
                if oparg & 16 != 0 {
                    // the comparison result is only used as a truth value
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    let resBool = objIsTrue(resObj);
                    stackPointer = (*frame).stackPointer;
                    (*frame).stackPointer = stackPointer;
                    alifRustC_eval_decref(resObj);
                    if resBool < 0 {
                        break 'dispatch;
                    }
                    res = AlifStackRef {
                        bits: if resBool != 0 {
                            alifRustC_eval_trueBits()
                        } else {
                            alifRustC_eval_falseBits()
                        },
                    };
                } else {
                    res = AlifStackRef {
                        bits: alifRustC_eval_refFromSteal(resObj),
                    };
                    stackPointer = stackPointer.sub(2);
                }
                *stackPointer = res;
                stackPointer = stackPointer.add(1);
            }

            opcodes::FOR_ITER => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let iter = *stackPointer.sub(1);
                // A range iterator yields its own index, so the whole step stays
                // in the loop: read start/step/len, hand out the immortal small
                // int the C++ would have returned, and never call out. Anything
                // else - another iterator, an index too large for the small
                // table, an exhausted one - falls through untouched.
                if !isImmediate(iter.bits) {
                    let o = (iter.bits & !1) as *mut c_void;
                    if !o.is_null()
                        && crate::object::word(o, crate::object::TYPE_OFFSET) == rangeIterType()
                    {
                        let len = crate::object::word(o, crate::object::RANGE_LEN) as isize;
                        let start = crate::object::word(o, crate::object::RANGE_START) as isize;
                        if len > 0 && crate::object::isSmallInt(start) {
                            let step =
                                crate::object::word(o, crate::object::RANGE_STEP) as isize;
                            *((o as *mut u8).add(crate::object::RANGE_START) as *mut isize) =
                                start + step;
                            *((o as *mut u8).add(crate::object::RANGE_LEN) as *mut isize) = len - 1;
                            *stackPointer = AlifStackRef {
                                bits: alifRustC_eval_smallInt(start as i32) as usize | 1,
                            };
                            stackPointer = stackPointer.add(1);
                            continue;
                        }
                    }
                }
                (*frame).stackPointer = stackPointer;
                let iterArg = Boundary::new(iter.bits, opcode);
                let nextObj = alifRustC_eval_iterNext(iterArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if nextObj.is_null() {
                    if alifRustC_eval_errOccurred(thread) != 0 {
                        (*frame).stackPointer = stackPointer;
                        let matches = alifRustC_eval_excMatchesStopIter(thread);
                        stackPointer = (*frame).stackPointer;
                        (*frame).stackPointer = stackPointer;
                        if matches == 0 {
                            (*frame).stackPointer = stackPointer;
                            break 'dispatch;
                        }
                        (*frame).stackPointer = stackPointer;
                        alifRustC_eval_errClear(thread);
                        stackPointer = (*frame).stackPointer;
                        (*frame).stackPointer = stackPointer;
                    }
                    // iterator ended: drop it and jump over END_FOR and POP_TOP
                    stackRefClose(iter);
                    stackPointer = stackPointer.sub(1);
                    nextInstr = nextInstr.add(oparg + 2);
                } else {
                    *stackPointer = AlifStackRef {
                        bits: alifRustC_eval_refFromSteal(nextObj),
                    };
                    stackPointer = stackPointer.add(1);
                }
            }
            opcodes::LOAD_NAME => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                if frame != namesFrame || (*frame).executable.bits != namesCode {
                    namesBase = alifRustC_eval_namesBase(frame, &mut namesLen);
                    namesFrame = frame;
                    namesCode = (*frame).executable.bits;
                }
                let name = if (oparg as i64) < namesLen {
                    *namesBase.add(oparg)
                } else {
                    alifRustC_eval_codeName(frame, oparg as i32)
                };
                (*frame).stackPointer = stackPointer;
                let vObj = loadName(thread, frame, name);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if vObj.is_null() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(vObj),
                };
                stackPointer = stackPointer.add(1);
            }

            opcodes::LIST_APPEND => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let v = *stackPointer.sub(1);
                let list = *stackPointer.sub(2 + (oparg - 1));
                let listArg = Boundary::new(list.bits, opcode);
                let err = alifRustC_eval_listAppendTakeRef(listArg.ptr(), stolen(v.bits));
                if err < 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(1);
            }
            opcodes::LOAD_GLOBAL => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(5);
                let name = alifRustC_eval_codeName(frame, (oparg >> 1) as i32);
                let mut res = alifRustC_eval_nullBits();
                (*frame).stackPointer = stackPointer;
                loadGlobalStackRef(
                    thread,
                    (*frame).globals,
                    (*frame).builtins,
                    name,
                    &mut res,
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if res == alifRustC_eval_nullBits() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer = AlifStackRef { bits: res };
                if oparg & 1 != 0 {
                    *stackPointer.add(1) = AlifStackRef {
                        bits: alifRustC_eval_nullBits(),
                    };
                }
                stackPointer = stackPointer.add(1 + (oparg & 1));
            }

            opcodes::LOAD_ATTR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(10);
                let owner = *stackPointer.sub(1);
                let name = alifRustC_eval_codeName(frame, (oparg >> 1) as i32);
                let mut selfOrNull = AlifStackRef {
                    bits: alifRustC_eval_nullBits(),
                };
                let attrObj: *mut c_void;
                if oparg & 1 != 0 {
                    let mut out: *mut c_void = core::ptr::null_mut();
                    (*frame).stackPointer = stackPointer;
                    let ownerArg = Boundary::new(owner.bits, opcode);
                    let isMeth = alifRustC_eval_getMethod(ownerArg.ptr(), name, &mut out);
                    stackPointer = (*frame).stackPointer;
                    (*frame).stackPointer = stackPointer;
                    attrObj = out;
                    if isMeth != 0 {
                        selfOrNull = owner; // ownership moves to the stack slot
                    } else {
                        stackRefClose(owner);
                        if attrObj.is_null() {
                            stackPointer = stackPointer.sub(1);
                            (*frame).stackPointer = stackPointer;
                            break 'dispatch;
                        }
                        selfOrNull = AlifStackRef {
                            bits: alifRustC_eval_nullBits(),
                        };
                    }
                } else {
                    (*frame).stackPointer = stackPointer;
                    attrObj = alifRustC_eval_getAttr(owner.asObjectBorrow(), name);
                    stackPointer = (*frame).stackPointer;
                    (*frame).stackPointer = stackPointer;
                    stackRefClose(owner);
                    if attrObj.is_null() {
                        stackPointer = stackPointer.sub(1);
                        (*frame).stackPointer = stackPointer;
                        break 'dispatch;
                    }
                }
                *stackPointer.sub(1) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(attrObj),
                };
                if oparg & 1 != 0 {
                    *stackPointer = selfOrNull;
                }
                stackPointer = stackPointer.add(oparg & 1);
            }

            opcodes::STORE_SUBSCR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let sub = *stackPointer.sub(1);
                let container = *stackPointer.sub(2);
                let v = *stackPointer.sub(3);
                // An exact list with a non-negative index in range: the store is a
                // pointer swap. The list takes the new element and releases the one
                // it replaces, so the new ref is taken first; an immediate becomes
                // the cached immortal object when it fits. Anything else - a
                // negative or out-of-range index, a dict, a string, a subclass -
                // stays with C++ so the error it raises is the same one.
                if !isImmediate(container.bits) {
                    let listObj = (container.bits & !1) as *mut c_void;
                    if !listObj.is_null() && crate::object::isExactList(listObj) {
                        if let Some(idx) = slotInt(sub.bits) {
                            let len = crate::object::word(listObj, crate::object::VAR_SIZE) as isize;
                            if idx >= 0 && idx < len {
                                let items = crate::object::word(listObj, crate::object::LIST_ITEM)
                                    as *mut *mut c_void;
                                let slot = items.add(idx as usize);
                                let old = *slot;
                                // The list keeps its own reference: an immediate is
                                // boxed once and that box is the list's, while a real
                                // object is increfed here and the stack's reference is
                                // released with the others below. Stealing the stack
                                // ref and closing it as well would drop it twice.
                                let newObj = if isImmediate(v.bits) {
                                    stolen(v.bits)
                                } else {
                                    let o = (v.bits & !1) as *mut c_void;
                                    increfFast(o);
                                    o
                                };
                                if !newObj.is_null() {
                                    *slot = newObj;
                                    if !old.is_null() {
                                        decrefFast(old);
                                    }
                                    stackRefClose(v);
                                    stackRefClose(container);
                                    stackRefClose(sub);
                                    stackPointer = stackPointer.sub(3);
                                    continue;
                                }
                            }
                        }
                    }
                }
                (*frame).stackPointer = stackPointer;
                let containerArg = Boundary::new(container.bits, opcode);
                let subArg = Boundary::new(sub.bits, opcode);
                let valueArg = Boundary::new(v.bits, opcode);
                let err = alifRustC_eval_setItem(containerArg.ptr(), subArg.ptr(), valueArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(v);
                stackRefClose(container);
                stackRefClose(sub);
                if err != 0 {
                    stackPointer = stackPointer.sub(3);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(3);
            }
            opcodes::TO_BOOL => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(4);
                let value = *stackPointer.sub(1);
                (*frame).stackPointer = stackPointer;
                let valueArg = Boundary::new(value.bits, opcode);
                let err = objIsTrue(valueArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(value);
                if err < 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(1) = AlifStackRef {
                    bits: if err != 0 {
                        alifRustC_eval_trueBits()
                    } else {
                        alifRustC_eval_falseBits()
                    },
                };
            }
            opcodes::POP_JUMP_IF_TRUE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let cond = *stackPointer.sub(1);
                if sameObjectBits(cond.bits, alifRustC_eval_trueBits()) {
                    nextInstr = nextInstr.add(oparg);
                }
                stackPointer = stackPointer.sub(1);
            }

            opcodes::LOAD_CONST => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let obj = alifRustC_eval_const(frame, oparg as i32);
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromNew(obj),
                };
                stackPointer = stackPointer.add(1);
            }
            opcodes::LOAD_CONST_IMMORTAL => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let obj = alifRustC_eval_const(frame, oparg as i32);
                *stackPointer = AlifStackRef {
                    bits: obj as usize | 1,
                };
                stackPointer = stackPointer.add(1);
            }
            opcodes::GET_ITER => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let iterable = *stackPointer.sub(1);
                (*frame).stackPointer = stackPointer;
                let iterableArg = Boundary::new(iterable.bits, opcode);
                let iterObj = alifRustC_eval_getIter(iterableArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(iterable);
                if iterObj.is_null() {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(1) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(iterObj),
                };
            }
            opcodes::BUILD_LIST | opcodes::BUILD_TUPLE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let values = stackPointer.sub(oparg);
                let obj = if opcode == opcodes::BUILD_LIST {
                    {
                        boxSlotsInPlace(values, oparg as i32);
                        alifRustC_eval_buildList(values, oparg as i32)
                    }
                } else {
                    {
                        boxSlotsInPlace(values, oparg as i32);
                        alifRustC_eval_buildTuple(values, oparg as i32)
                    }
                };
                if obj.is_null() {
                    stackPointer = stackPointer.sub(oparg);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *values = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(obj),
                };
                stackPointer = stackPointer.add(1 - oparg);
            }
            // BUILD_SLICE: `ق[أ:ب]` and `ق[أ:ب:ج]` when the operands are not all
            // constants - constant ones are folded into a constant slice object by
            // the compiler, which is why the corpus never reached this opcode.
            //
            // Two or three entries on the stack, start at the bottom, step on top.
            // The reference mishandles the three-part form with a variable step: it
            // builds the slice with None where the step was and then raises a type
            // error, so `ق[::خ]` fails there. This arm passes the value that is
            // actually on the stack, which makes it work. That is a deliberate
            // divergence from the reference and it is recorded as such in
            // scripts/conformance_known_diffs.txt.
            opcodes::BUILD_SLICE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let n = oparg as usize;
                let base = stackPointer.sub(n);
                let start = *base;
                let stop = *base.add(1);
                let step = if n == 3 {
                    *base.add(2)
                } else {
                    AlifStackRef {
                        bits: alifRustC_eval_nullBits(),
                    }
                };
                let slice = alifRustC_eval_buildSlice(
                    start.asObjectBorrow(),
                    stop.asObjectBorrow(),
                    if n == 3 {
                        step.asObjectBorrow()
                    } else {
                        core::ptr::null_mut()
                    },
                );
                for i in 0..n {
                    stackRefClose(*base.add(i));
                }
                if slice.is_null() {
                    stackPointer = base;
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *base = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(slice),
                };
                stackPointer = base.add(1);
            }

            opcodes::COPY => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let bottom = *stackPointer.sub(1 + (oparg - 1));
                *stackPointer = stackRefDup(bottom);
                stackPointer = stackPointer.add(1);
            }
            opcodes::SWAP => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let top = *stackPointer.sub(1);
                let bottom = *stackPointer.sub(2 + (oparg - 2));
                *stackPointer.sub(2 + (oparg - 2)) = top;
                *stackPointer.sub(1) = bottom;
            }
            opcodes::IS_OP => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let right = *stackPointer.sub(1);
                let left = *stackPointer.sub(2);
                let leftArg = Boundary::new(left.bits, opcode);
                let rightArg = Boundary::new(right.bits, opcode);
                let res = alifRustC_eval_is(leftArg.ptr(), rightArg.ptr()) ^ (oparg as i32);
                stackRefClose(left);
                stackRefClose(right);
                *stackPointer.sub(2) = AlifStackRef {
                    bits: if res != 0 {
                        alifRustC_eval_trueBits()
                    } else {
                        alifRustC_eval_falseBits()
                    },
                };
                stackPointer = stackPointer.sub(1);
            }
            opcodes::STORE_NAME => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let v = *stackPointer.sub(1);
                if frame != namesFrame || (*frame).executable.bits != namesCode {
                    namesBase = alifRustC_eval_namesBase(frame, &mut namesLen);
                    namesFrame = frame;
                    namesCode = (*frame).executable.bits;
                }
                let name = if (oparg as i64) < namesLen {
                    *namesBase.add(oparg)
                } else {
                    alifRustC_eval_codeName(frame, oparg as i32)
                };
                (*frame).stackPointer = stackPointer;
                let valueArg = Boundary::new(v.bits, opcode);
                let err = alifRustC_eval_storeName(thread, frame, name, valueArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(v);
                if err != 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(1);
            }

            opcodes::RETURN_VALUE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let retval = *stackPointer.sub(1);
                stackPointer = stackPointer.sub(1);
                (*frame).stackPointer = stackPointer;
                recursionPop(recursionCounter);
                let dying = frame;
                frame = alifRustC_eval_previousFrame(dying) as *mut AlifInterpreterFrame;
                alifRustC_eval_setCurrentFrame(thread, frame);
                alifRustC_eval_frameClearAndPop(thread, dying);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                nextInstr = alifRustC_eval_loadIp(frame);
                *stackPointer = retval;
                stackPointer = stackPointer.add(1);
            }
            opcodes::INTERPRETER_EXIT => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let retval = *stackPointer.sub(1);
                let prev = alifRustC_eval_previousFrame(frame);
                alifRustC_eval_setCurrentFrame(thread, prev as *mut AlifInterpreterFrame);
                alifRustC_eval_bumpCppRecursion(thread);
                return stolen(retval.bits);
            }

            opcodes::CONTAINS_OP | opcodes::CONTAINS_OP_DICT | opcodes::CONTAINS_OP_SET => {
                // The specialised forms deopt to CONTAINS_OP when the container is
                // not the type they expect, so the generic call is the same answer.
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let right = *stackPointer.sub(1);
                let left = *stackPointer.sub(2);
                (*frame).stackPointer = stackPointer;
                let leftArg = Boundary::new(left.bits, opcode);
                let rightArg = Boundary::new(right.bits, opcode);
                let res = alifRustC_eval_contains(rightArg.ptr(), leftArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(left);
                stackRefClose(right);
                if res < 0 {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                let truth = (res as usize ^ oparg) != 0;
                *stackPointer.sub(2) = AlifStackRef {
                    bits: if truth {
                        alifRustC_eval_trueBits()
                    } else {
                        alifRustC_eval_falseBits()
                    },
                };
                stackPointer = stackPointer.sub(1);
            }
            opcodes::LIST_EXTEND => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let iterableSt = *stackPointer.sub(1);
                let listSt = *stackPointer.sub(2 + (oparg - 1));
                (*frame).stackPointer = stackPointer;
                let noneVal = alifRustC_eval_listExtend(
                    thread,
                    listSt.asObjectBorrow(),
                    iterableSt.asObjectBorrow(),
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(iterableSt);
                if noneVal.is_null() {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(1);
            }
            opcodes::STORE_ATTR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(5);
                let owner = *stackPointer.sub(1);
                let v = *stackPointer.sub(2);
                let name = alifRustC_eval_codeName(frame, oparg as i32);
                (*frame).stackPointer = stackPointer;
                let ownerArg = Boundary::new(owner.bits, opcode);
                let valueArg = Boundary::new(v.bits, opcode);
                let err = alifRustC_eval_setAttr(ownerArg.ptr(), name, valueArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(v);
                stackRefClose(owner);
                if err != 0 {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(2);
            }
            opcodes::UNPACK_SEQUENCE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let seq = *stackPointer.sub(1);
                let output = stackPointer.sub(1);
                let top = output.add(oparg);
                (*frame).stackPointer = stackPointer;
                let res =
                    alifRustC_eval_unpackSequence(thread, stolenBits(seq.bits), oparg as i32, top);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(seq);
                if res == 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.add(oparg - 1);
            }

            opcodes::UNPACK_EX => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                // oparg packs two counts: the number of names before the starred one
                // in the low byte, the number after it in the high byte.
                let before = (oparg & 0xFF) as i32;
                let after = (oparg >> 8) as i32;
                let seq = *stackPointer.sub(1);
                let output = stackPointer.sub(1);
                let top = output.add((before + after + 1) as usize);
                (*frame).stackPointer = stackPointer;
                let res = alifRustC_eval_unpackEx(thread, stolenBits(seq.bits), before, after, top);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(seq);
                if res == 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.add((before + after) as usize);
            }

            opcodes::SET_ADD => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let v = *stackPointer.sub(1);
                let set = *stackPointer.sub(2 + (oparg - 1));
                (*frame).stackPointer = stackPointer;
                let setArg = Boundary::new(set.bits, opcode);
                let valueArg = Boundary::new(v.bits, opcode);
                let err = alifRustC_eval_setAdd(setArg.ptr(), valueArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(v);
                if err != 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(1);
            }
            opcodes::MAP_ADD => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                // MAP_ADD: the dict sits `oparg` deep under the key and the value. The
                // compiler emits it instead of BUILD_MAP n once 2n passes
                // STACK_USE_GUIDELINE (Codegen.cpp 3391 and 3938, guideline 30), so every
                // dict literal, keyword dict and dict comprehension of sixteen entries or
                // more arrives here. The reference has no arm for it at all: the opcode
                // does nothing, the dict is never built, and the name binds to a leftover
                // value. This arm is a deliberate divergence - the port runs the language,
                // the reference is broken - recorded in documents/opcode-gaps.md.
                let v = *stackPointer.sub(1);
                let k = *stackPointer.sub(2);
                let dict = *stackPointer.sub(oparg + 2);
                (*frame).stackPointer = stackPointer;
                let dictArg = Boundary::new(dict.bits, opcode);
                let keyArg = Boundary::new(k.bits, opcode);
                let valueArg = Boundary::new(v.bits, opcode);
                let err = alifRustC_eval_dictSetItem(dictArg.ptr(), keyArg.ptr(), valueArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(k);
                stackRefClose(v);
                stackPointer = stackPointer.sub(2);
                if err != 0 {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
            }
            opcodes::MAKE_FUNCTION => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let codeObjSt = *stackPointer.sub(1);
                let codeobj = codeObjSt.asObjectBorrow();
                (*frame).stackPointer = stackPointer;
                let funcObj = alifRustC_eval_newFunction(codeobj, (*frame).globals);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(codeObjSt);
                if funcObj.is_null() {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                alifRustC_eval_setFunctionVersion(funcObj, codeobj);
                *stackPointer.sub(1) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(funcObj),
                };
            }

            opcodes::PUSH_NULL => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_nullBits(),
                };
                stackPointer = stackPointer.add(1);
            }
            opcodes::FORMAT_SIMPLE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let value = *stackPointer.sub(1);
                let res: AlifStackRef;
                let valueArg = Boundary::new(value.bits, opcode);
                if alifRustC_eval_isExactUStr(valueArg.ptr()) == 0 {
                    (*frame).stackPointer = stackPointer;
                    let resObj = alifRustC_eval_format(valueArg.ptr());
                    stackPointer = (*frame).stackPointer;
                    (*frame).stackPointer = stackPointer;
                    stackRefClose(value);
                    if resObj.is_null() {
                        stackPointer = stackPointer.sub(1);
                        (*frame).stackPointer = stackPointer;
                        break 'dispatch;
                    }
                    res = AlifStackRef {
                        bits: alifRustC_eval_refFromSteal(resObj),
                    };
                } else {
                    res = value;
                }
                *stackPointer.sub(1) = res;
            }

            opcodes::CALL
            | opcodes::CALL_KW
            | opcodes::CALL_FUNCTION_EX
            | opcodes::RESUME
            | opcodes::RESUME_CHECK => {
                // Ported in call_handlers.rs against the LoopState contract.
                let mut st = crate::state::LoopState {
                    thread,
                    recursionCounter,
                    frame,
                    nextInstr,
                    stackPointer,
                    oparg,
                    logTraceback,
                };
                let flow = match opcode {
                    opcodes::CALL => crate::call_handlers::call(&mut st),
                    opcodes::CALL_KW => crate::call_handlers::call_kw(&mut st),
                    opcodes::CALL_FUNCTION_EX => crate::call_handlers::call_function_ex(&mut st),
                    _ => crate::call_handlers::resume(&mut st),
                };
                nextInstr = st.nextInstr;
                stackPointer = st.stackPointer;
                frame = st.frame;
                logTraceback = st.logTraceback;
                if flow == crate::state::Flow::Error {
                    break 'dispatch;
                }
            }

            opcodes::JUMP_BACKWARD_NO_INTERRUPT => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1).sub(oparg);
            }
            opcodes::POP_JUMP_IF_NONE | opcodes::POP_JUMP_IF_NOT_NONE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let value = *stackPointer.sub(1);
                // The stack ref is tagged: bit 0 marks an object that is
                // immortal, so its reference is deferred. None arrives tagged
                // from a subscript (a dict lookup hands back an immortal ref)
                // and untagged from a constant, so comparing raw bits said
                // "not None" for a None that came out of a dict, and the
                // guard ran its body. Compare the object pointer, not the tag.
                let isNone = sameObjectBits(value.bits, alifRustC_eval_noneBits());
                if !isNone {
                    stackRefClose(value);
                }
                // jump when the test is true: NONE jumps if it is none,
                // NOT_NONE jumps if it is not
                let jump = if opcode == opcodes::POP_JUMP_IF_NONE { isNone } else { !isNone };
                if jump {
                    nextInstr = nextInstr.add(oparg);
                }
                stackPointer = stackPointer.sub(1);
            }
            opcodes::STORE_GLOBAL => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let v = *stackPointer.sub(1);
                let name = alifRustC_eval_codeName(frame, oparg as i32);
                (*frame).stackPointer = stackPointer;
                let err = alifRustC_eval_dictSetItem((*frame).globals, name, v.asObjectBorrow());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(v);
                if err != 0 {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackPointer = stackPointer.sub(1);
            }
            opcodes::LOAD_LOCALS => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let l = (*frame).locals;
                if l.is_null() {
                    (*frame).stackPointer = stackPointer;
                    alifRustC_eval_emptyLocalsError(thread);
                    stackPointer = (*frame).stackPointer;
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromNew(l),
                };
                stackPointer = stackPointer.add(1);
            }
            opcodes::BUILD_STRING => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let pieces = stackPointer.sub(oparg);
                let strO = alifRustC_eval_buildString(pieces, oparg as i32);
                if strO.is_null() {
                    stackPointer = stackPointer.sub(oparg);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *pieces = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(strO),
                };
                stackPointer = stackPointer.add(1 - oparg);
            }

            opcodes::COPY_FREE_VARS => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                alifRustC_eval_copyFreeVars(frame, oparg as i32);
            }
            opcodes::LOAD_DEREF => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let cell = (*(*frame).localsPlus().add(oparg)).asObjectBorrow();
                let valueO = alifRustC_eval_cellGetRef(cell);
                if valueO.is_null() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(valueO),
                };
                stackPointer = stackPointer.add(1);
            }
            opcodes::LOAD_FROM_DICT_OR_DEREF => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let mapping = *stackPointer.sub(1);
                let valueO = alifRustC_eval_loadFromDictOrDeref(
                    thread,
                    frame,
                    mapping.asObjectBorrow(),
                    oparg as i32,
                );
                stackRefClose(mapping);
                if valueO.is_null() {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(1) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(valueO),
                };
            }
            opcodes::STORE_DEREF => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let v = *stackPointer.sub(1);
                let cell = (*(*frame).localsPlus().add(oparg)).asObjectBorrow();
                (*frame).stackPointer = stackPointer;
                // The value is stolen: box it here and hand the box over.
                if isImmediate(v.bits) {
                    alifRustC_eval_cellSetTakeRef(cell, alifRustC_eval_refFromSteal(stolen(v.bits)));
                } else {
                    alifRustC_eval_cellSetTakeRef(cell, v.bits);
                }
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackPointer = stackPointer.sub(1);
            }
            opcodes::MAKE_CELL => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let initial = (*(*frame).localsPlus().add(oparg)).asObjectBorrow();
                let cell = alifRustC_eval_cellNew(initial);
                if cell.is_null() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                setLocal(frame, oparg, AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(cell),
                });
            }

            opcodes::BUILD_MAP => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let values = stackPointer.sub(oparg * 2);
                let mapObj = alifRustC_eval_buildMap(values, oparg as i32);
                if mapObj.is_null() {
                    stackPointer = stackPointer.sub(oparg * 2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *values = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(mapObj),
                };
                stackPointer = stackPointer.add(1 - oparg * 2);
            }
            opcodes::BUILD_SET => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let values = stackPointer.sub(oparg);
                let setObj = alifRustC_eval_buildSet(values, oparg as i32);
                if setObj.is_null() {
                    stackPointer = stackPointer.sub(oparg);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *values = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(setObj),
                };
                stackPointer = stackPointer.add(1 - oparg);
            }

            opcodes::LOAD_FAST_AND_CLEAR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let slot = (*frame).localsPlus().add(oparg);
                let value = *slot;
                // not SETLOCAL: the value moves to the stack, nothing is closed
                *slot = AlifStackRef {
                    bits: alifRustC_eval_nullBits(),
                };
                *stackPointer = value;
                stackPointer = stackPointer.add(1);
            }
            opcodes::STORE_FAST_LOAD_FAST => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let i1 = oparg >> 4;
                let i2 = oparg & 15;
                let v1 = *stackPointer.sub(1);
                setLocal(frame, i1, v1);
                let v2 = stackRefDup(*(*frame).localsPlus().add(i2));
                *stackPointer.sub(1) = v2;
            }
            opcodes::STORE_FAST_STORE_FAST => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let i1 = oparg >> 4;
                let i2 = oparg & 15;
                let v1 = *stackPointer.sub(1);
                let v2 = *stackPointer.sub(2);
                setLocal(frame, i1, v1);
                setLocal(frame, i2, v2);
                stackPointer = stackPointer.sub(2);
            }
            opcodes::SET_FUNCTION_ATTRIBUTE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let funcIn = *stackPointer.sub(1);
                let attrSt = *stackPointer.sub(2);
                alifRustC_eval_setFunctionAttribute(
                    funcIn.asObjectBorrow(),
                    stolen(attrSt.bits),
                    oparg as i32,
                );
                *stackPointer.sub(2) = funcIn;
                stackPointer = stackPointer.sub(1);
            }

            opcodes::DICT_MERGE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let update = *stackPointer.sub(1);
                let dict = *stackPointer.sub(2 + (oparg - 1));
                (*frame).stackPointer = stackPointer;
                let dictArg = Boundary::new(dict.bits, opcode);
                let updateArg = Boundary::new(update.bits, opcode);
                let err = alifRustC_eval_dictMergeEx(dictArg.ptr(), updateArg.ptr(), 2);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if err < 0 {
                    stackRefClose(update);
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                stackRefClose(update);
                stackPointer = stackPointer.sub(1);
            }
            opcodes::IMPORT_NAME => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let fromList = *stackPointer.sub(1);
                let level = *stackPointer.sub(2);
                let name = alifRustC_eval_codeName(frame, oparg as i32);
                (*frame).stackPointer = stackPointer;
                let fromArg = Boundary::new(fromList.bits, opcode);
                let levelArg = Boundary::new(level.bits, opcode);
                let resObj =
                    alifRustC_eval_importName(thread, frame, name, fromArg.ptr(), levelArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(level);
                stackRefClose(fromList);
                if resObj.is_null() {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(2) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(resObj),
                };
                stackPointer = stackPointer.sub(1);
            }
            opcodes::IMPORT_FROM => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let from = *stackPointer.sub(1);
                let name = alifRustC_eval_codeName(frame, oparg as i32);
                (*frame).stackPointer = stackPointer;
                let resObj = alifRustC_eval_importFrom(thread, from.asObjectBorrow(), name);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if resObj.is_null() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(resObj),
                };
                stackPointer = stackPointer.add(1);
            }

            opcodes::LOAD_BUILD_CLASS => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                (*frame).stackPointer = stackPointer;
                let bcO = alifRustC_eval_buildClass(frame);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if bcO.is_null() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(bcO),
                };
                stackPointer = stackPointer.add(1);
            }
            opcodes::CALL_INTRINSIC_1 => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let value = *stackPointer.sub(1);
                (*frame).stackPointer = stackPointer;
                let valueArg = Boundary::new(value.bits, opcode);
                let resObj = alifRustC_eval_intrinsic1(thread, oparg as i32, valueArg.ptr());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(value);
                if resObj.is_null() {
                    stackPointer = stackPointer.sub(1);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(1) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(resObj),
                };
            }
            opcodes::CALL_INTRINSIC_2 => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let bSt = *stackPointer.sub(1);
                let aSt = *stackPointer.sub(2);
                (*frame).stackPointer = stackPointer;
                let resObj = alifRustC_eval_intrinsic2(
                    thread,
                    oparg as i32,
                    Boundary::new(aSt.bits, opcode).ptr(),
                    Boundary::new(bSt.bits, opcode).ptr(),
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                stackRefClose(bSt);
                stackRefClose(aSt);
                if resObj.is_null() {
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer.sub(2) = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(resObj),
                };
                stackPointer = stackPointer.sub(1);
            }
            opcodes::LOAD_SPECIAL => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let owner = *stackPointer.sub(1);
                let ownerObj = stolen(owner.bits);
                stackPointer = stackPointer.sub(1);
                let mut selfObj: *mut c_void = core::ptr::null_mut();
                (*frame).stackPointer = stackPointer;
                let attrObj = alifRustC_eval_lookupSpecial(thread, ownerObj, oparg as i32, &mut selfObj);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                if attrObj.is_null() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(attrObj),
                };
                *stackPointer.add(1) = if selfObj.is_null() {
                    AlifStackRef {
                        bits: alifRustC_eval_nullBits(),
                    }
                } else {
                    AlifStackRef {
                        bits: alifRustC_eval_refFromSteal(selfObj),
                    }
                };
                stackPointer = stackPointer.add(2);
            }

            opcodes::YIELD_VALUE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let retval = *stackPointer.sub(1);
                (*frame).instrPtr = (*frame).instrPtr.add(1);
                let gen = alifRustC_eval_genFromFrame(frame);
                // Frame_Suspended (-2) + oparg
                alifRustC_eval_genSetFrameState(gen, -2 + oparg as i32);
                stackPointer = stackPointer.sub(1);
                (*frame).stackPointer = stackPointer;
                alifRustC_eval_genSwapExcState(thread, gen);
                recursionPop(recursionCounter);
                let genFrame = frame;
                let prev = alifRustC_eval_previousFrame(genFrame);
                frame = prev as *mut AlifInterpreterFrame;
                alifRustC_eval_setCurrentFrame(thread, frame);
                alifRustC_eval_setFramePrevious(genFrame as *mut c_void, core::ptr::null_mut());
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                nextInstr = alifRustC_eval_loadIpAt(frame, 1 + alifRustC_eval_inlineCacheEntriesSend());
                *stackPointer = retval;
                stackPointer = stackPointer.add(1);
            }
            opcodes::RETURN_GENERATOR => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let mut func: *mut c_void = core::ptr::null_mut();
                alifRustC_eval_frameFunc(frame, &mut func);
                (*frame).stackPointer = stackPointer;
                let gen = alifRustC_eval_makeCoro(func);
                stackPointer = (*frame).stackPointer;
                // Keep the field valid: _alifFrame_copy reads it while copying.
                (*frame).stackPointer = stackPointer;
                if gen.is_null() {
                    (*frame).stackPointer = stackPointer;
                    break 'dispatch;
                }
                let genFrame = alifRustC_eval_genFrame(gen);
                (*frame).instrPtr = (*frame).instrPtr.add(1);
                alifRustC_eval_frameCopy(frame, genFrame as *mut AlifInterpreterFrame);
                // Frame_Created (-3)
                alifRustC_eval_genSetFrameState(gen, -3);
                alifRustC_eval_setFrameOwnerGenerator(genFrame);
                recursionPop(recursionCounter);
                let prev = alifRustC_eval_previousFrame(frame);
                alifRustC_eval_popFrame(thread, frame);
                frame = prev as *mut AlifInterpreterFrame;
                alifRustC_eval_setCurrentFrame(thread, frame);
                nextInstr = alifRustC_eval_loadIp(frame);
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(gen),
                };
                stackPointer = stackPointer.add(1);
            }

            opcodes::DELETE_ATTR => {
                // المرجع لا يملك حالة لهذا الأوبكود (101 TARGET بلا واحد له)،
                // ونهاية switch عنده `ALIF_UNREACHABLE()` أي سلوك غير معرّف في
                // الإصدار: الثنائي المشحون يتجاوزه ولا يمسّ المكدس. النقل ينقل
                // ذلك: تقديم التعليمات وحده. عيب المرجع مسجَّل في defects/.
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
            }
            opcodes::DICT_UPDATE => {
                // كما فوق: يتخطّاه المرجع، فيبقى القاموس المصدر على القمة
                // ويصير `{**أ}` هو `أ` نفسه.
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
            }
            other => unported(other),
        }
        }

        // ---- error: -> exception_unwind -------------------------------------
        // The C++ logs the traceback once on the way out of the error path
        // (`error:` -> `exception_unwind`), never inside the unwind loop:
        // `resume_with_error` jumps straight back to the unwind, so a caller
        // reached that way does not get a second entry for the same frame.
        if logTraceback && alifRustC_eval_frameIncomplete(frame) == 0 {
            alifRustC_eval_tracebackHere(frame);
        }
        'unwind: loop {
            let bytecode = alifRustC_eval_bytecode(frame);
            let unit = core::mem::size_of::<AlifCodeUnit>() as isize;
            let offset = ((nextInstr as isize - bytecode as isize) / unit) as i32 - 1;
            let mut level = 0i32;
            let mut handler = 0i32;
            let mut lasti = 0i32;
            let code = alifRustC_eval_frameCode(frame);
            let found = alifRustC_eval_exceptionHandler(code, offset, &mut level, &mut handler, &mut lasti);
            if tracing {
                eprintln!(
                    "[unwind] frame={:p} offset={} found={} level={} handler={} lasti={}",
                    frame, offset, found, level, handler, lasti
                );
            }
            if found == 0 {
                // no handler here: drop the rest of the stack and unwind the frame
                let base = alifRustC_eval_stackBase(frame);
                while stackPointer > base {
                    stackPointer = stackPointer.sub(1);
                    stackRefClose(*stackPointer);
                }
                (*frame).stackPointer = stackPointer;
                recursionPop(recursionCounter);
                let dying = frame;
                frame = alifRustC_eval_previousFrame(dying) as *mut AlifInterpreterFrame;
                alifRustC_eval_setCurrentFrame(thread, frame);
                alifRustC_eval_frameClearAndPop(thread, dying);
                (*frame).returnOffset = 0;
                if frame == entryFrame {
                    let prev = alifRustC_eval_previousFrame(frame);
                    alifRustC_eval_setCurrentFrame(thread, prev as *mut AlifInterpreterFrame);
                    alifRustC_eval_bumpCppRecursion(thread);
                    return core::ptr::null_mut();
                }
                // resume_with_error in the C++ jumps back to `error:`, which records
                // a traceback entry for the frame it lands in. Inline frames all run
                // in this one loop, so that entry has to be recorded here or the
                // chain stops at the innermost frame.
                if alifRustC_eval_frameIncomplete(frame) == 0 {
                    alifRustC_eval_tracebackHere(frame);
                }
                // resume_with_error: carry on unwinding in the caller
                nextInstr = (*frame).instrPtr;
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = stackPointer;
                continue 'unwind;
            }
            // A handler takes over here, so the depth counter is set from the
            // frame chain rather than left to the unwinding arithmetic: frames
            // pop in an order that does not match the order their enters
            // arrived in, and the next legal call would otherwise fail.
            {
                let mut d: i64 = 0;
                let mut f = frame;
                while f != entryFrame && !f.is_null() {
                    d += 1;
                    f = alifRustC_eval_previousFrame(f) as *mut AlifInterpreterFrame;
                }
                alifRustC_eval_setRecursionRemaining(thread, limit - d);
            }
            // a handler was found: cut the stack back to it and enter it
            let newTop = alifRustC_eval_stackBase(frame).add(level as usize);
            while stackPointer > newTop {
                stackPointer = stackPointer.sub(1);
                stackRefClose(*stackPointer);
            }
            if lasti != 0 {
                let frameLasti = ((nextInstr as isize - alifRustC_eval_bytecode(frame) as isize) / unit) as i32;
                let obj = alifRustC_eval_longFromLong(frameLasti);
                if obj.is_null() {
                    continue 'unwind;
                }
                *stackPointer = AlifStackRef {
                    bits: alifRustC_eval_refFromSteal(obj),
                };
                stackPointer = stackPointer.add(1);
            }
            let exc = alifRustC_eval_getRaisedException(thread);
            if exc.is_null() {
                // The C++ always has an exception here; a null means the port lost
                // it earlier. Say so instead of building a stack ref from null.
                if tracing {
                    eprintln!("[unwind] no raised exception at handler {}", handler);
                }
                continue 'unwind;
            }
            *stackPointer = AlifStackRef {
                bits: alifRustC_eval_refFromSteal(exc),
            };
            stackPointer = stackPointer.add(1);
            nextInstr = alifRustC_eval_bytecode(frame).add(handler as usize);
            continue 'run;
        }
    }
}
