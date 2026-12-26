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

            other => unported(other),
        }
    }
}
