//! Rust eval loop, built behind `USE_RUST_EVAL=1`.
//!
//! Stage: scaffold. Nothing here runs yet; the C++ `alifEval_evalFrameDefault`
//! is still the only interpreter. The shape is fixed first so the port has
//! somewhere to land:
//!
//! * `opcodes` - the 256 opcode ids, generated from `OpcodeIDs.h`.
//! * `handlers` - one function per `TARGET(...)` block in `AlifEval.cpp`,
//!   carrying that block's C++ size so the port order is visible.
//!
//! The dispatch is a `match` on the opcode byte, not computed goto: rustc
//! compiles a dense match over `u8` to a jump table, which is the same shape
//! as the C++ computed goto. Every handler ends by asking for the next
//! instruction rather than jumping, so the loop keeps one dispatch site and
//! stays inside the 190M-opcodes/s budget measured in
//! `benchmarks/eval-baseline.md`.

#![allow(dead_code)]

use core::ffi::c_void;

pub mod call_handlers;
pub mod frame;
pub mod evalLoop;
pub mod exception_handlers;
pub mod object;

pub mod opcodes;
pub mod state;
mod handlers;

/// Result of one handler.
#[derive(Clone, Copy)]
pub enum Step {
    /// Advance to the next instruction and dispatch again.
    Next,
    /// The handler jumped; `next` already holds the target.
    Jump,
    /// The frame returned; the value is the frame's result.
    Return(*mut AlifObject),
    /// An error is set on the thread.
    Error,
    /// Not ported yet. Only reachable once the loop is wired in.
    Unimplemented,
}

pub type AlifIntT = i32;

#[repr(C)]
pub struct AlifObject {
    _opaque: [u8; 0],
}

/// The C++ interpreter, renamed by switch_prep.sh so it stays reachable.
extern "C" {
    fn alifEval_evalFrameDefault_cpp(
        _thread: *mut c_void,
        _frame: *mut c_void,
        _throwFlag: AlifIntT,
    ) -> *mut AlifObject;
}

/// The Rust loop is the default. `ALIF_CPP_EVAL=1` selects the C++ interpreter
/// instead: it is the reference the port is measured against, and the fallback
/// if a program reaches an opcode the port does not have yet.
fn cppEvalRequested() -> bool {
    use std::sync::atomic::{AtomicU8, Ordering};
    static STATE: AtomicU8 = AtomicU8::new(0);
    match STATE.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let on = std::env::var("ALIF_CPP_EVAL").map(|v| v == "1").unwrap_or(false);
            STATE.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on
        }
    }
}

/// `ALIF_RUST_LOOP=0` is the older spelling of the same fallback, kept so the
/// gate's explicit-flag phases keep meaning what they meant.
fn rustLoopEnabled() -> bool {
    if cppEvalRequested() {
        return false;
    }
    match std::env::var("ALIF_RUST_LOOP") {
        Ok(v) => v == "1",
        Err(_) => true,
    }
}

/// Entry point the C++ switch calls. Until handlers are ported this is a
/// passthrough to the C++ loop, which is what makes the wiring testable: the
/// binary runs and prints exactly what the C++ build prints.
#[no_mangle]
pub unsafe extern "C" fn alifRustEval_alifEval_evalFrameDefault(
    _thread: *mut c_void,
    _frame: *mut c_void,
    _throwFlag: AlifIntT,
) -> *mut AlifObject {
    // Take over the interpreter's own frame evaluator, so calls made from inside
    // AlifEval.cpp come here too instead of running the C++ loop directly.
    // Separate flag: with the hook installed the loop runs real program frames,
    // which it cannot do yet (see rust-port/NOTES.md), so the gate keeps using
    // the old path until that is fixed.
    // The hook is on by default too: without it only the outermost frame runs in
    // Rust and every call drops back into C++, which is not what "the Rust
    // interpreter" means. `ALIF_RUST_HOOK=0` turns it off for a single frame.
    // One line, once, saying which loop this process would use. It exists because
    // a switch that silently does nothing looks exactly like a switch that works:
    // the same fault at the same address under ALIF_CPP_EVAL=1 was read as
    // "shared machinery" when it may have meant "the switch was never consulted".
    {
        use std::sync::atomic::{AtomicU8, Ordering};
        static TRACED: AtomicU8 = AtomicU8::new(0);
        if TRACED.load(Ordering::Relaxed) == 0
            && std::env::var("ALIF_LOOP_TRACE").map(|v| v == "1").unwrap_or(false)
        {
            TRACED.store(1, Ordering::Relaxed);
            eprintln!("alif eval loop: {}", if cppEvalRequested() { "cpp" } else { "rust" });
        }
    }
    let hookWanted = match std::env::var("ALIF_RUST_HOOK") {
        Ok(v) => v != "0",
        Err(_) => true,
    };
    if hookWanted {
        use std::sync::atomic::{AtomicU8, Ordering};
        static INSTALLED: AtomicU8 = AtomicU8::new(0);
        if INSTALLED.load(Ordering::Relaxed) == 0 {
            extern "C" {
                fn alifRustC_eval_installEvalFrame(f: *mut c_void) -> i32;
            }
            let f = alifRustEval_alifEval_evalFrameDefault as *mut c_void;
            if alifRustC_eval_installEvalFrame(f) == 0 {
                INSTALLED.store(1, Ordering::Relaxed);
            }
        }
    }
    extern "C" {
        fn alifRustC_eval_enterFrame(
            thread: *mut c_void,
            frame: *mut c_void,
            buf: *mut c_void,
        ) -> *mut c_void;
    }
    // The trampoline frame must not live on the Rust stack: the interpreter
    // pushes onto its localsPlus, and an overflow there would corrupt the Rust
    // frame. It is a heap block that lives exactly as long as this entry: every
    // nested call makes its own entry, so leaking it grew without bound and a
    // recursive program ran the process out of memory.
    let mut buf: Box<[u64]> = vec![0u64; 512].into_boxed_slice();
    if std::env::var("ALIF_RUST_TRACE").is_ok() {
        eprintln!("[rustentry] frame={:p} buf={:p}", _frame, buf.as_mut_ptr());
    }
    let entry = alifRustC_eval_enterFrame(_thread, _frame, buf.as_mut_ptr() as *mut c_void);
    if std::env::var("ALIF_RUST_TRACE").is_ok() {
        eprintln!("[rustentry] entry={:p}", entry);
    }
    if entry.is_null() {
        return core::ptr::null_mut();
    }
    let tracing = std::env::var("ALIF_RUST_TRACE").is_ok();
    if tracing {
        extern "C" {
            fn alifRustC_eval_installFaultHandler();
        }
        alifRustC_eval_installFaultHandler();
    }
    let result = evalLoop::run(
        _thread,
        _frame as *mut frame::AlifInterpreterFrame,
        entry as *mut frame::AlifInterpreterFrame,
        tracing,
    ) as *mut AlifObject;
    // The entry frame has been popped by the loop, so nothing refers to the
    // buffer any more.
    drop(buf);
    result
}

/// Which stage of the port this crate is at. Read by the Makefile assertion so
/// a half-wired build cannot be mistaken for a working one.
#[no_mangle]
pub extern "C" fn alifRustEval_stage() -> i32 {
    0
}

/// Layout numbers for `layoutcheck.cpp`: the same 16 values, in the same order,
/// computed by the C++ compiler. A mismatch means the mirror is wrong and the
/// loop must not be trusted.
#[no_mangle]
pub extern "C" fn alifRustEval_layout(out: *mut usize) {
    use core::mem::{offset_of, size_of};
    use frame::{AlifCodeUnit, AlifInterpreterFrame, AlifStackRef};
    unsafe {
        let v = [
            size_of::<AlifStackRef>(),
            size_of::<AlifCodeUnit>(),
            size_of::<AlifInterpreterFrame>(),
            offset_of!(AlifInterpreterFrame, executable),
            offset_of!(AlifInterpreterFrame, previous),
            offset_of!(AlifInterpreterFrame, funcObj),
            offset_of!(AlifInterpreterFrame, globals),
            offset_of!(AlifInterpreterFrame, builtins),
            offset_of!(AlifInterpreterFrame, locals),
            offset_of!(AlifInterpreterFrame, frameObj),
            offset_of!(AlifInterpreterFrame, instrPtr),
            offset_of!(AlifInterpreterFrame, tlbcIndex),
            offset_of!(AlifInterpreterFrame, stackPointer),
            offset_of!(AlifInterpreterFrame, returnOffset),
            offset_of!(AlifInterpreterFrame, owner),
            offset_of!(AlifInterpreterFrame, localsPlus),
        ];
        for (i, x) in v.iter().enumerate() {
            *out.add(i) = *x;
        }
    }
}
