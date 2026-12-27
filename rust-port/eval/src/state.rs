//! The handler interface.
//!
//! Every handler in the Rust loop works on the same five pieces of state, so
//! they travel together in `LoopState` and a handler mutates it in place. This
//! is the contract a separate handler file (for example the call family) codes
//! against: it takes `&mut LoopState` and returns `Flow`.
//!
//! `Flow::Error` means "an error is set on the thread, go to `error:`" - the
//! loop then runs the exception unwind. A handler that jumps or pushes leaves
//! `nextInstr` / `stackPointer` where the next instruction should start.

use crate::frame::{AlifCodeUnit, AlifInterpreterFrame, AlifStackRef};
use core::ffi::c_void;

pub struct LoopState {
    pub thread: *mut c_void,
    /// `&thread->alifRecursionRemaining`: the Alif depth counter, written in
    /// place by the loop. One counter for C++ and Rust frames alike.
    pub recursionCounter: *mut i32,
    pub frame: *mut AlifInterpreterFrame,
    /// Points at the instruction being executed; handlers record it in
    /// `frame.instrPtr` and advance past their own word plus their caches.
    pub nextInstr: *mut AlifCodeUnit,
    pub stackPointer: *mut AlifStackRef,
    /// The argument byte of the current instruction, already widened.
    pub oparg: usize,
    /// Whether the loop records a traceback entry for the error this handler is
    /// reporting. The C++ does two different things on an error: a handler that
    /// fails goes to `error:`, which logs the entry and then unwinds, while
    /// RERAISE, CLEANUP_THROW and a completed bare reraise jump straight to
    /// `exception_unwind` and add nothing. This is that difference.
    ///
    /// Default `true`, and the dispatcher sets it back to `true` on every
    /// instruction, so a handler can never leak it into the next one. A handler
    /// that wants the silent route sets it to `false` *before* returning
    /// `Flow::Error`. A handler that forgets gets the logged route, which is the
    /// common case and the safe one: an extra entry is visible in the output,
    /// where a missing one is silent.
    pub logTraceback: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Keep dispatching.
    Continue,
    /// An error is set on the thread; the loop unwinds.
    Error,
}
