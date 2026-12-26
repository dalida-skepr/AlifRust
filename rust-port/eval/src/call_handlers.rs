//! The call family: CALL, CALL_KW, CALL_FUNCTION_EX and RESUME.
//!
//! Stub until the call-family branch lands. The signatures here are the
//! contract: same five pieces of state, same `Flow` return, no access to the
//! loop's locals. Nothing else in the crate needs to change when these bodies
//! are filled in.

use crate::state::{Flow, LoopState};

pub unsafe fn call(_st: &mut LoopState) -> Flow {
    unimplemented!("CALL is not ported yet")
}

pub unsafe fn call_kw(_st: &mut LoopState) -> Flow {
    unimplemented!("CALL_KW is not ported yet")
}

pub unsafe fn call_function_ex(_st: &mut LoopState) -> Flow {
    unimplemented!("CALL_FUNCTION_EX is not ported yet")
}

pub unsafe fn resume(_st: &mut LoopState) -> Flow {
    unimplemented!("RESUME is not ported yet")
}
