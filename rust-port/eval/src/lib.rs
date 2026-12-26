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

#[repr(C)]
pub struct AlifObject {
    _opaque: [u8; 0],
}

/// Which stage of the port this crate is at. Read by the Makefile assertion so
/// a half-wired build cannot be mistaken for a working one.
#[no_mangle]
pub extern "C" fn alifRustEval_stage() -> i32 {
    0
}
