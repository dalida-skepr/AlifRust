//! The call family: CALL, CALL_KW, CALL_FUNCTION_EX and RESUME.
//!
//! Stub until the call-family branch lands.
//!
//! Contract details taken from AlifEval.cpp, not from memory:
//! * CALL advances `nextInstr` by 4 and sets `frame.returnOffset = 4`.
//! * CALL_FUNCTION_EX advances by 1 and sets `frame.returnOffset = 1`.
//! * CALL_KW and RESUME each advance by 1 (RESUME has no returnOffset). The signatures here are the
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
