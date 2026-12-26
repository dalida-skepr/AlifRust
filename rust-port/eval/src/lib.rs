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

pub mod opcodes;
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

/// Entry point the C++ switch calls. Until handlers are ported this is a
/// passthrough to the C++ loop, which is what makes the wiring testable: the
/// binary runs and prints exactly what the C++ build prints.
#[no_mangle]
pub unsafe extern "C" fn alifRustEval_alifEval_evalFrameDefault(
    _thread: *mut c_void,
    _frame: *mut c_void,
    _throwFlag: AlifIntT,
) -> *mut AlifObject {
    alifEval_evalFrameDefault_cpp(_thread, _frame, _throwFlag)
}

/// Which stage of the port this crate is at. Read by the Makefile assertion so
/// a half-wired build cannot be mistaken for a working one.
#[no_mangle]
pub extern "C" fn alifRustEval_stage() -> i32 {
    0
}
