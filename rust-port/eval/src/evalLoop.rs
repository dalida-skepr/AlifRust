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
    fn alifRustC_eval_incref(o: *mut c_void);
    fn alifRustC_eval_decref(o: *mut c_void);
    fn alifRustC_eval_smallInt(i: i32) -> *mut c_void;
    fn alifRustC_eval_breaker(t: *mut c_void) -> usize;
    fn alifRustC_eval_qsbrQuiescent(t: *mut c_void);
    fn alifRustC_eval_getItem(container: *mut c_void, sub: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_binaryOp(oparg: i32, lhs: *mut c_void, rhs: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_falseBits() -> usize;
    fn alifRustC_eval_trueBits() -> usize;
    fn alifRustC_eval_refFromSteal(o: *mut c_void) -> usize;
    fn alifRustC_eval_richCompare(l: *mut c_void, r: *mut c_void, op: i32) -> *mut c_void;
    fn alifRustC_eval_isTrue(o: *mut c_void) -> i32;
}

/// `ALIF_EVAL_EVENTS_MASK` from AlifCore_Eval.h.
const ALIF_EVAL_EVENTS_MASK: usize = 0xFF;

/// `alifStackRef_dup`: a deferred (immortal) reference is copied as is,
/// anything else gets a new reference.
#[inline(always)]
unsafe fn stackRefDup(r: AlifStackRef) -> AlifStackRef {
    if r.bits & 1 == 1 {
        return r;
    }
    alifRustC_eval_incref(r.asObjectBorrow());
    r
}

/// `ALIFSTACKREF_CLOSE`.
#[inline(always)]
unsafe fn stackRefClose(r: AlifStackRef) {
    if r.bits & 1 != 1 {
        alifRustC_eval_decref(r.asObjectBorrow());
    }
}

/// `SETLOCAL`: store and drop the previous value.
#[inline(always)]
unsafe fn setLocal(frame: *mut AlifInterpreterFrame, i: usize, v: AlifStackRef) {
    let slot = (*frame).localsPlus().add(i);
    let old = *slot;
    *slot = v;
    stackRefClose(old);
}

#[cold]
fn unported(op: u8) -> ! {
    eprintln!("alif-eval: opcode {op} is not ported yet");
    std::process::abort()
}

/// Run one frame. Returns the frame's result, or null with an error set on the
/// thread.
pub unsafe fn run(thread: *mut c_void, frame: *mut AlifInterpreterFrame) -> *mut c_void {
    let mut nextInstr: *mut AlifCodeUnit = (*frame).instrPtr;
    // resume_frame: the stack pointer is taken out of the frame, which clears it
    let mut stackPointer: *mut AlifStackRef = (*frame).stackPointer;
    (*frame).stackPointer = core::ptr::null_mut();

    loop {
        let word = *nextInstr;
        let opcode = word.code();
        let oparg = word.arg() as usize;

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

            // ---- locals ---------------------------------------------------------
            opcodes::LOAD_FAST => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(1);
                let v = stackRefDup(*(*frame).localsPlus().add(oparg));
                *stackPointer = v;
                stackPointer = stackPointer.add(1);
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
                    (*frame).stackPointer = core::ptr::null_mut();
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
                (*frame).stackPointer = stackPointer;
                let res = alifRustC_eval_getItem(
                    container.asObjectBorrow(),
                    sub.asObjectBorrow(),
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = core::ptr::null_mut();
                stackRefClose(container);
                stackRefClose(sub);
                if res.is_null() {
                    (*frame).stackPointer = stackPointer.sub(2);
                    return core::ptr::null_mut();
                }
                *stackPointer.sub(2) = AlifStackRef {
                    bits: res as usize,
                };
                stackPointer = stackPointer.sub(1);
            }
            opcodes::BINARY_OP => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let rhs = *stackPointer.sub(1);
                let lhs = *stackPointer.sub(2);
                (*frame).stackPointer = stackPointer;
                let res = alifRustC_eval_binaryOp(
                    oparg as i32,
                    lhs.asObjectBorrow(),
                    rhs.asObjectBorrow(),
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = core::ptr::null_mut();
                stackRefClose(lhs);
                stackRefClose(rhs);
                if res.is_null() {
                    (*frame).stackPointer = stackPointer.sub(2);
                    return core::ptr::null_mut();
                }
                *stackPointer.sub(2) = AlifStackRef {
                    bits: res as usize,
                };
                stackPointer = stackPointer.sub(1);
            }
            opcodes::POP_JUMP_IF_FALSE => {
                (*frame).instrPtr = nextInstr;
                nextInstr = nextInstr.add(2);
                let cond = *stackPointer.sub(1);
                let flag = if cond.bits == alifRustC_eval_falseBits() {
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
                (*frame).stackPointer = stackPointer;
                let resObj = alifRustC_eval_richCompare(
                    left.asObjectBorrow(),
                    right.asObjectBorrow(),
                    (oparg >> 5) as i32,
                );
                stackPointer = (*frame).stackPointer;
                (*frame).stackPointer = core::ptr::null_mut();
                stackRefClose(left);
                stackRefClose(right);
                if resObj.is_null() {
                    (*frame).stackPointer = stackPointer.sub(2);
                    return core::ptr::null_mut();
                }
                let res: AlifStackRef;
                if oparg & 16 != 0 {
                    // the comparison result is only used as a truth value
                    stackPointer = stackPointer.sub(2);
                    (*frame).stackPointer = stackPointer;
                    let resBool = alifRustC_eval_isTrue(resObj);
                    stackPointer = (*frame).stackPointer;
                    (*frame).stackPointer = core::ptr::null_mut();
                    alifRustC_eval_decref(resObj);
                    if resBool < 0 {
                        return core::ptr::null_mut();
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

            other => unported(other),
        }
    }
}
