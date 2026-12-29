//! Exception handlers implemented against the current LoopState and C ABI.
//!
//! This file is intentionally not wired into the dispatcher: the task scope
//! permits changes to this handler file only.

use crate::frame::{AlifCodeUnit, AlifStackRef};
use crate::state::{Flow, LoopState};
use core::ffi::c_void;

extern "C" {
    fn alifRustC_eval_asObjectSteal(bits: usize) -> *mut c_void;
    fn alifRustC_eval_bytecode(frame: *mut crate::frame::AlifInterpreterFrame)
        -> *mut AlifCodeUnit;
    fn alifRustC_eval_callVector(
        thread: *mut c_void,
        callable: *mut c_void,
        args: *mut AlifStackRef,
        total_args: i32,
        kw_names: *mut c_void,
    ) -> *mut c_void;
    fn alifRustC_eval_checkExcMatch(
        thread: *mut c_void,
        left: *mut c_void,
        right: *mut c_void,
    ) -> i32;
    fn alifRustC_eval_decref(object: *mut c_void);
    fn alifRustC_eval_doRaise(thread: *mut c_void, exc: *mut c_void, cause: *mut c_void) -> i32;
    fn alifRustC_eval_excInfoSwap(thread: *mut c_void, new_value: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_excMatchesBuiltin(exception: *mut c_void, which: i32) -> i32;
    fn alifRustC_eval_falseBits() -> usize;
    fn alifRustC_eval_getTraceback(exception: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_incref(object: *mut c_void);
    fn alifRustC_eval_isLong(object: *mut c_void) -> i32;
    fn alifRustC_eval_longAsLong(object: *mut c_void) -> i64;
    fn alifRustC_eval_noneBits() -> usize;
    fn alifRustC_eval_nullBits() -> usize;
    fn alifRustC_eval_refFromSteal(object: *mut c_void) -> usize;
    fn alifRustC_eval_setLastiTypeError(thread: *mut c_void);
    fn alifRustC_eval_setRaisedException(exception: *mut c_void);
    fn alifRustC_eval_stopIterationValue(exception: *mut c_void) -> *mut c_void;
    fn alifRustC_eval_trueBits() -> usize;
}

#[inline(always)]
unsafe fn close_ref(reference: AlifStackRef) {
    if reference.bits & 1 == 0 {
        let object = reference.asObjectBorrow();
        if !object.is_null() {
            alifRustC_eval_decref(object);
        }
    }
}

/// CHECK_EXC_MATCH: validate the proposed exception type and replace it with
/// the boolean result, leaving the active exception value below it untouched.
pub unsafe fn check_exc_match(st: &mut LoopState) -> Flow {
    let frame = st.frame;
    let this_instr = st.nextInstr;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let original_sp = st.stackPointer;
    let exception = (*original_sp.offset(-2)).asObjectBorrow();
    let match_ref = *original_sp.offset(-1);
    let match_type = match_ref.asObjectBorrow();

    (*frame).stackPointer = original_sp;
    let result = alifRustC_eval_checkExcMatch(st.thread, exception, match_type);
    let mut stack_pointer = (*frame).stackPointer;

    // Closing the right-hand stack ref can run finalizers; keep the frame's
    // current stack pointer published until that close completes.
    (*frame).stackPointer = stack_pointer;
    close_ref(match_ref);
    stack_pointer = (*frame).stackPointer;

    if result < 0 {
        st.stackPointer = stack_pointer.offset(-1);
        return Flow::Error;
    }

    *stack_pointer.offset(-1) = AlifStackRef {
        bits: if result != 0 {
            alifRustC_eval_trueBits()
        } else {
            alifRustC_eval_falseBits()
        },
    };
    st.stackPointer = stack_pointer;
    Flow::Continue
}

/// PUSH_EXC_INFO: store a new reference to the current exception in the thread,
/// then replace its stack slot with the previous handled exception and push the
/// original stack reference again.
pub unsafe fn push_exc_info(st: &mut LoopState) -> Flow {
    let frame = st.frame;
    let this_instr = st.nextInstr;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let stack_pointer = st.stackPointer;
    let exception_ref = *stack_pointer.offset(-1);
    let exception = exception_ref.asObjectBorrow();

    // excInfoSwap steals the reference it receives, so duplicate the stack's
    // ownership before handing it to the thread state.
    alifRustC_eval_incref(exception);
    let previous = alifRustC_eval_excInfoSwap(st.thread, exception);
    let previous_ref = if previous.is_null() {
        AlifStackRef {
            bits: alifRustC_eval_noneBits(),
        }
    } else {
        AlifStackRef {
            bits: alifRustC_eval_refFromSteal(previous),
        }
    };

    *stack_pointer.offset(-1) = previous_ref;
    *stack_pointer = exception_ref;
    st.stackPointer = stack_pointer.add(1);
    Flow::Continue
}

/// POP_EXCEPT: restore the saved handled exception from the top of the stack,
/// or clear it when the slot is NONE; then release the previously handled ref.
pub unsafe fn pop_except(st: &mut LoopState) -> Flow {
    let frame = st.frame;
    let this_instr = st.nextInstr;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let stack_pointer = st.stackPointer;
    let exception_ref = *stack_pointer.offset(-1);
    let new_value = if crate::evalLoop::sameObjectBits(exception_ref.bits, alifRustC_eval_noneBits()) {
        core::ptr::null_mut()
    } else {
        // This removes the stack slot's ownership and passes it to excInfoSwap,
        // which takes ownership of new_value.
        alifRustC_eval_asObjectSteal(exception_ref.bits)
    };

    (*frame).stackPointer = stack_pointer;
    let previous = alifRustC_eval_excInfoSwap(st.thread, new_value);
    let mut current_sp = (*frame).stackPointer;
    if !previous.is_null() {
        alifRustC_eval_decref(previous);
        current_sp = (*frame).stackPointer;
    }

    st.stackPointer = current_sp.offset(-1);
    Flow::Continue
}

/// RAISE_VARARGS: consume the stack arguments through do_raise, then preserve
/// the C++ distinction between its direct unwind and ordinary error paths.
pub unsafe fn raise_varargs(st: &mut LoopState) -> Flow {
    let frame = st.frame;
    let this_instr = st.nextInstr;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let original_sp = st.stackPointer;
    let args = original_sp.offset(-(st.oparg as isize));
    let cause = if st.oparg == 2 {
        alifRustC_eval_asObjectSteal((*args.add(1)).bits)
    } else {
        core::ptr::null_mut()
    };
    let exception = if st.oparg > 0 {
        alifRustC_eval_asObjectSteal((*args).bits)
    } else {
        core::ptr::null_mut()
    };
    let stack_pointer = original_sp.offset(-(st.oparg as isize));

    // do_raise consumes both references. Publish the reduced stack across the
    // call, then take back any stack-pointer changes made by nested execution.
    (*frame).stackPointer = stack_pointer;
    let err = alifRustC_eval_doRaise(st.thread, exception, cause);
    st.stackPointer = (*frame).stackPointer;

    if err != 0 {
        // A successful bare rereraise jumps directly to exception_unwind.
        st.logTraceback = false;
    }
    // err == 0 follows C++ `goto error`, which records a traceback entry.
    Flow::Error
}

/// RERAISE: transfer the top exception to the thread and optionally restore
/// the saved instruction offset before unwinding.
pub unsafe fn reraise(st: &mut LoopState) -> Flow {
    let frame = st.frame;
    let this_instr = st.nextInstr;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let original_sp = st.stackPointer;
    let exception_ref = *original_sp.offset(-1);
    let exception = alifRustC_eval_asObjectSteal(exception_ref.bits);
    let mut stack_pointer = original_sp;

    if st.oparg != 0 {
        let lasti = (*original_sp.offset(-1 - st.oparg as isize)).asObjectBorrow();
        let is_long = alifRustC_eval_isLong(lasti) != 0;
        stack_pointer = stack_pointer.offset(-1);
        (*frame).stackPointer = stack_pointer;
        if is_long {
            let offset = alifRustC_eval_longAsLong(lasti) as isize;
            (*frame).instrPtr = alifRustC_eval_bytecode(frame).offset(offset);
            stack_pointer = (*frame).stackPointer;
            stack_pointer = stack_pointer.add(1);
        } else {
            alifRustC_eval_setLastiTypeError(st.thread);
            stack_pointer = (*frame).stackPointer;
            alifRustC_eval_decref(exception);
            st.stackPointer = stack_pointer;
            // Invalid lasti follows C++ `goto error`; leave logTraceback true.
            return Flow::Error;
        }
    }

    stack_pointer = stack_pointer.offset(-1);
    (*frame).stackPointer = stack_pointer;
    alifRustC_eval_setRaisedException(exception);
    st.stackPointer = (*frame).stackPointer;
    // A valid rereraise jumps straight to exception_unwind.
    st.logTraceback = false;
    Flow::Error
}

/// CLEANUP_THROW: replace a StopIteration with its value; other exceptions are
/// re-raised and unwind without recording another traceback entry.
pub unsafe fn cleanup_throw(st: &mut LoopState) -> Flow {
    let frame = st.frame;
    let this_instr = st.nextInstr;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let stack_pointer = st.stackPointer;
    let sub_iter = *stack_pointer.offset(-3);
    let last_sent_value = *stack_pointer.offset(-2);
    let exception_ref = *stack_pointer.offset(-1);
    let exception = exception_ref.asObjectBorrow();

    (*frame).stackPointer = stack_pointer;
    let matches = alifRustC_eval_excMatchesBuiltin(exception, 1);
    let stack_pointer = (*frame).stackPointer;

    if matches != 0 {
        // A valid StopIteration always has a value (its initializer uses NONE
        // when no explicit value was supplied), matching the C++ unconditional
        // ALIFSTACKREF_FROMALIFOBJECTNEW access.
        let value = alifRustC_eval_stopIterationValue(exception);
        close_ref(sub_iter);
        close_ref(last_sent_value);
        close_ref(exception_ref);

        *stack_pointer.offset(-3) = AlifStackRef {
            bits: alifRustC_eval_noneBits(),
        };
        *stack_pointer.offset(-2) = AlifStackRef {
            bits: alifRustC_eval_refFromSteal(value),
        };
        st.stackPointer = stack_pointer.offset(-1);
        return Flow::Continue;
    }

    // Preserve the stack's reference; the thread gets a separate owned ref and
    // the unwind closes the original stack entries, as in the C++ handler.
    alifRustC_eval_incref(exception);
    (*frame).stackPointer = stack_pointer;
    alifRustC_eval_setRaisedException(exception);
    st.stackPointer = (*frame).stackPointer;
    st.logTraceback = false;
    Flow::Error
}

/// WITH_EXCEPT_START: call the exit function with (exception type, value,
/// traceback), including bound self when present, and push its NEW result.
pub unsafe fn with_except_start(st: &mut LoopState) -> Flow {
    let frame = st.frame;
    let this_instr = st.nextInstr;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let stack_pointer = st.stackPointer;
    let exit_func = (*stack_pointer.offset(-5)).asObjectBorrow();
    let exit_self_ref = *stack_pointer.offset(-4);
    let value_ref = *stack_pointer.offset(-1);
    let value = value_ref.asObjectBorrow();
    let exception_type = crate::object::typeOf(value);
    let exception_type_ref = AlifStackRef {
        bits: exception_type as usize,
    };
    let traceback = alifRustC_eval_getTraceback(value);
    let traceback_ref = if traceback.is_null() {
        AlifStackRef {
            bits: alifRustC_eval_noneBits(),
        }
    } else {
        // C++ drops the getter's NEWREF before vectorcall; the exception value
        // continues to own the traceback while this temporary array borrows it.
        alifRustC_eval_decref(traceback);
        AlifStackRef {
            bits: traceback as usize,
        }
    };

    // C++ supplies an offset slot before the arguments. callVector adds the
    // vectorcall offset flag; this array retains the same slot/order layout.
    let null_ref = AlifStackRef {
        bits: alifRustC_eval_nullBits(),
    };
    let mut args = [
        null_ref,
        exit_self_ref,
        exception_type_ref,
        value_ref,
        traceback_ref,
    ];
    let has_self = exit_self_ref.bits != alifRustC_eval_nullBits();
    let (args_ptr, total_args) = if has_self {
        (args.as_mut_ptr().add(1), 4)
    } else {
        (args.as_mut_ptr().add(2), 3)
    };

    (*frame).stackPointer = stack_pointer;
    let result = alifRustC_eval_callVector(
        st.thread,
        exit_func,
        args_ptr,
        total_args,
        core::ptr::null_mut(),
    );
    let current_sp = (*frame).stackPointer;

    if result.is_null() {
        st.stackPointer = current_sp;
        return Flow::Error;
    }

    *current_sp = AlifStackRef {
        bits: alifRustC_eval_refFromSteal(result),
    };
    st.stackPointer = current_sp.add(1);
    Flow::Continue
}

/// END_ASYNC_FOR: consume the awaitable and suppress StopAsyncIteration;
/// otherwise preserve the stack and re-raise without a new traceback entry.
pub unsafe fn end_async_for(st: &mut LoopState) -> Flow {
    let frame = st.frame;
    let this_instr = st.nextInstr;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let stack_pointer = st.stackPointer;
    let awaitable = *stack_pointer.offset(-2);
    let exception_ref = *stack_pointer.offset(-1);
    let exception = exception_ref.asObjectBorrow();

    (*frame).stackPointer = stack_pointer;
    let matches = alifRustC_eval_excMatchesBuiltin(exception, 2);
    let stack_pointer = (*frame).stackPointer;

    if matches != 0 {
        close_ref(awaitable);
        close_ref(exception_ref);
        st.stackPointer = stack_pointer.offset(-2);
        return Flow::Continue;
    }

    // Keep the stack's reference for unwind cleanup; setRaisedException takes
    // an additional reference, matching the C++ ALIF_INCREF before the transfer.
    alifRustC_eval_incref(exception);
    (*frame).stackPointer = stack_pointer;
    alifRustC_eval_setRaisedException(exception);
    st.stackPointer = (*frame).stackPointer;
    st.logTraceback = false;
    Flow::Error
}
