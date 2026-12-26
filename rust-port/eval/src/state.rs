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
    pub frame: *mut AlifInterpreterFrame,
    /// Points at the instruction being executed; handlers record it in
    /// `frame.instrPtr` and advance past their own word plus their caches.
    pub nextInstr: *mut AlifCodeUnit,
    pub stackPointer: *mut AlifStackRef,
    /// The argument byte of the current instruction, already widened.
    pub oparg: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    /// Keep dispatching.
    Continue,
    /// An error is set on the thread; the loop unwinds.
    Error,
}
