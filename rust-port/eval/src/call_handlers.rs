//! The call family: CALL, CALL_KW, CALL_FUNCTION_EX and RESUME.
//!
//! Stub until the call-family branch lands. The signatures here are the
//! contract: same five pieces of state, same `Flow` return, no access to the
//! loop's locals. Nothing else in the crate needs to change when these bodies
//! are filled in.

use crate::state::{Flow, LoopState};

pub unsafe fn call(st: &mut LoopState) -> Flow {
    use crate::frame::{AlifInterpreterFrame, AlifStackRef};
    use core::ffi::c_void;

    extern "C" {
        fn alifRustC_eval_decref(object: *mut c_void);
        fn alifRustC_eval_kwCount(kw_names: *mut c_void) -> i32;
        fn alifRustC_eval_callVectorKw(
            thread: *mut c_void,
            callable: *mut c_void,
            args: *mut AlifStackRef,
            total_args: i32,
            positional_args: i32,
            kw_names: *mut c_void,
        ) -> *mut c_void;
        fn alifRustC_eval_refFromSteal(object: *mut c_void) -> usize;
        fn alifRustC_eval_qsbrQuiescent(thread: *mut c_void);
        fn alifRustC_eval_setCurrentFrame(thread: *mut c_void, frame: *mut AlifInterpreterFrame);
        fn alifRustC_eval_enterRecursiveCall(thread: *mut c_void) -> i32;
        fn alifRustC_eval_tryFramePushAndInit(
            thread: *mut c_void,
            previous: *mut AlifInterpreterFrame,
            function: AlifStackRef,
            args: *const AlifStackRef,
            total_args: i32,
            kw_names: *mut c_void,
            out_frame: *mut *mut AlifInterpreterFrame,
        ) -> i32;
        fn alifRustC_eval_isMethod(o: *mut c_void) -> i32;
        fn alifRustC_eval_methodSelf(o: *mut c_void) -> *mut c_void;
        fn alifRustC_eval_methodFunc(o: *mut c_void) -> *mut c_void;
        fn alifRustC_eval_callVector(
            thread: *mut c_void,
            callable: *mut c_void,
            args: *mut AlifStackRef,
            total_args: i32,
            kw_names: *mut c_void,
        ) -> *mut c_void;
    }

    let close_ref = |reference: AlifStackRef| {
        if reference.bits & 1 == 0 {
            unsafe { alifRustC_eval_decref(reference.asObjectBorrow()) };
        }
    };

    let this_instr = st.nextInstr;
    let frame = st.frame;
    let original_sp = st.stackPointer;
    let oparg = st.oparg as isize;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(4);

    let callable_slot = original_sp.offset(-2 - oparg);
    let self_slot = original_sp.offset(-1 - oparg);
    let callable_ref = *callable_slot;
    let self_ref = *self_slot;
    let mut args = original_sp.offset(-oparg);
    let mut total_args = st.oparg as i32;
    if !self_ref.asObjectBorrow().is_null() {
        args = args.sub(1);
        total_args += 1;
    }

    // _MAYBE_EXPAND_METHOD: a bound method with no self on the stack becomes
    // (self, func) before the call, exactly as the C++ does it.
    let mut callable_ref = callable_ref;
    if self_ref.asObjectBorrow().is_null()
        && alifRustC_eval_isMethod(callable_ref.asObjectBorrow()) != 0
    {
        let self_obj = alifRustC_eval_methodSelf(callable_ref.asObjectBorrow());
        let func_obj = alifRustC_eval_methodFunc(callable_ref.asObjectBorrow());
        if self_obj.is_null() || func_obj.is_null() {
            return Flow::Error;
        }
        *self_slot = AlifStackRef {
            bits: alifRustC_eval_refFromSteal(self_obj),
        };
        *callable_slot = AlifStackRef {
            bits: alifRustC_eval_refFromSteal(func_obj),
        };
        close_ref(callable_ref);
        callable_ref = *callable_slot;
        args = args.sub(1);
        total_args += 1;
    }

    let mut new_frame = core::ptr::null_mut();
    (*frame).stackPointer = original_sp;
    // The callee's frame takes these slots over, so an unboxed argument has to
    // become a real object first. Boxing in place is right here: the array is
    // consumed by the call.
    crate::evalLoop::boxSlotsInPlace(args, total_args);
    let inline = alifRustC_eval_tryFramePushAndInit(
        st.thread,
        frame,
        callable_ref,
        args,
        total_args,
        core::ptr::null_mut(),
        &mut new_frame,
    );
    let mut caller_sp = (*frame).stackPointer;
    (*frame).stackPointer = core::ptr::null_mut();

    if inline != 0 {
        caller_sp = caller_sp.offset(-2 - oparg);
        st.stackPointer = caller_sp;
        if inline < 0 {
            return Flow::Error;
        }
        // The depth guard the C++ runs at evalFrameDefault entry. Every frame the
        // loop pushes asks the same question, and the matching leave is on the
        // pop path in evalLoop (RETURN_VALUE).
        if crate::evalLoop::recursionPush(st) {
            return Flow::Error;
        }
        (*frame).stackPointer = caller_sp;
        (*frame).returnOffset = 4;
        alifRustC_eval_setCurrentFrame(st.thread, new_frame);
        st.frame = new_frame;
        st.nextInstr = (*new_frame).instrPtr;
        st.stackPointer = (*new_frame).stackPointer;
        return Flow::Continue;
    }

    (*frame).stackPointer = caller_sp;
    crate::evalLoop::boxSlotsInPlace(args, total_args);
    let result = alifRustC_eval_callVector(
        st.thread,
        callable_ref.asObjectBorrow(),
        args,
        total_args,
        core::ptr::null_mut(),
    );
    caller_sp = (*frame).stackPointer;
    (*frame).stackPointer = core::ptr::null_mut();

    close_ref(callable_ref);
    for index in 0..total_args {
        close_ref(*args.add(index as usize));
    }

    if result.is_null() {
        st.stackPointer = caller_sp.offset(-2 - oparg);
        return Flow::Error;
    }

    *caller_sp.offset(-2 - oparg) = AlifStackRef {
        bits: alifRustC_eval_refFromSteal(result),
    };
    st.stackPointer = caller_sp.offset(-1 - oparg);
    alifRustC_eval_qsbrQuiescent(st.thread);
    Flow::Continue
}

pub unsafe fn call_kw(st: &mut LoopState) -> Flow {
    use crate::frame::{AlifInterpreterFrame, AlifStackRef};
    use core::ffi::c_void;

    extern "C" {
        fn alifRustC_eval_decref(object: *mut c_void);
        fn alifRustC_eval_refFromSteal(object: *mut c_void) -> usize;
        fn alifRustC_eval_kwCount(kw_names: *mut c_void) -> i32;
        fn alifRustC_eval_callVectorKw(
            thread: *mut c_void,
            callable: *mut c_void,
            args: *mut AlifStackRef,
            total_args: i32,
            positional_args: i32,
            kw_names: *mut c_void,
        ) -> *mut c_void;
        fn alifRustC_eval_setCurrentFrame(thread: *mut c_void, frame: *mut AlifInterpreterFrame);
        fn alifRustC_eval_enterRecursiveCall(thread: *mut c_void) -> i32;
        fn alifRustC_eval_tryFramePushAndInit(
            thread: *mut c_void,
            previous: *mut AlifInterpreterFrame,
            function: AlifStackRef,
            args: *const AlifStackRef,
            total_args: i32,
            kw_names: *mut c_void,
            out_frame: *mut *mut AlifInterpreterFrame,
        ) -> i32;
        fn alifRustC_eval_callVector(
            thread: *mut c_void,
            callable: *mut c_void,
            args: *mut AlifStackRef,
            total_args: i32,
            kw_names: *mut c_void,
        ) -> *mut c_void;
    }

    let close_ref = |reference: AlifStackRef| {
        if reference.bits & 1 == 0 {
            unsafe { alifRustC_eval_decref(reference.asObjectBorrow()) };
        }
    };

    let this_instr = st.nextInstr;
    let frame = st.frame;
    let original_sp = st.stackPointer;
    let oparg = st.oparg as isize;
    (*frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(4);

    let callable_slot = original_sp.offset(-3 - oparg);
    let self_slot = original_sp.offset(-2 - oparg);
    let names_slot = original_sp.offset(-1);
    let callable_ref = *callable_slot;
    let self_ref = *self_slot;
    let names_ref = *names_slot;
    let mut args = original_sp.offset(-1 - oparg);
    let mut total_args = st.oparg as i32;
    if !self_ref.asObjectBorrow().is_null() {
        args = args.sub(1);
        total_args += 1;
    }

    // CALL_KW: oparg counts the keyword values too, but the callee takes the
    // positional count and the names tuple separately, exactly as the C++ does.
    let positional_args = total_args - alifRustC_eval_kwCount(names_ref.asObjectBorrow());

    // The positional path boxes its slots before they cross; this one did not, so a
    // keyword argument whose value was computed (`ع(أ=س+1)`) arrived in the callee's
    // frame setup as a tagged immediate and the process died there - with the callee
    // ignoring the argument entirely.
    crate::evalLoop::boxSlotsInPlace(args, total_args);

    let mut new_frame = core::ptr::null_mut();
    (*frame).stackPointer = original_sp;
    // The bridge takes the TOTAL count and subtracts the keyword names itself,
    // so passing the positional count here subtracted them twice: the callee was
    // pushed with zero positional slots and every keyword argument, and then
    // reported its positional parameters missing.
    let inline = alifRustC_eval_tryFramePushAndInit(
        st.thread,
        frame,
        callable_ref,
        args,
        total_args,
        names_ref.asObjectBorrow(),
        &mut new_frame,
    );
    let mut caller_sp = (*frame).stackPointer;
    (*frame).stackPointer = core::ptr::null_mut();

    if inline != 0 {
        close_ref(names_ref);
        caller_sp = caller_sp.offset(-3 - oparg);
        st.stackPointer = caller_sp;
        if inline < 0 {
            return Flow::Error;
        }
        // The depth guard the C++ runs at evalFrameDefault entry. Every frame the
        // loop pushes asks the same question, and the matching leave is on the
        // pop path in evalLoop (RETURN_VALUE).
        if crate::evalLoop::recursionPush(st) {
            return Flow::Error;
        }
        (*frame).stackPointer = caller_sp;
        (*frame).returnOffset = 4;
        alifRustC_eval_setCurrentFrame(st.thread, new_frame);
        st.frame = new_frame;
        st.nextInstr = (*new_frame).instrPtr;
        st.stackPointer = (*new_frame).stackPointer;
        return Flow::Continue;
    }

    (*frame).stackPointer = caller_sp;
    let result = alifRustC_eval_callVectorKw(
        st.thread,
        callable_ref.asObjectBorrow(),
        args,
        total_args,
        positional_args,
        names_ref.asObjectBorrow(),
    );
    caller_sp = (*frame).stackPointer;
    (*frame).stackPointer = core::ptr::null_mut();

    close_ref(names_ref);
    close_ref(callable_ref);
    for index in 0..total_args {
        close_ref(*args.add(index as usize));
    }

    if result.is_null() {
        st.stackPointer = caller_sp.offset(-3 - oparg);
        return Flow::Error;
    }

    *caller_sp.offset(-3 - oparg) = AlifStackRef {
        bits: alifRustC_eval_refFromSteal(result),
    };
    st.stackPointer = caller_sp.offset(-2 - oparg);
    Flow::Continue
}

pub unsafe fn call_function_ex(st: &mut LoopState) -> Flow {
    use crate::frame::{AlifInterpreterFrame, AlifStackRef};
    use core::ffi::c_void;

    extern "C" {
        fn alifRustC_eval_decref(object: *mut c_void);
        fn alifRustC_eval_refFromSteal(object: *mut c_void) -> usize;
        fn alifRustC_eval_qsbrQuiescent(thread: *mut c_void);
        fn alifRustC_eval_kwCount(kw_names: *mut c_void) -> i32;
        fn alifRustC_eval_callVectorKw(
            thread: *mut c_void,
            callable: *mut c_void,
            args: *mut AlifStackRef,
            total_args: i32,
            positional_args: i32,
            kw_names: *mut c_void,
        ) -> *mut c_void;
        fn alifRustC_eval_setCurrentFrame(thread: *mut c_void, frame: *mut AlifInterpreterFrame);
        fn alifRustC_eval_enterRecursiveCall(thread: *mut c_void) -> i32;
        fn alifRustC_eval_callFunctionEx(
            thread: *mut c_void,
            frame: *mut AlifInterpreterFrame,
            function: AlifStackRef,
            callargs: AlifStackRef,
            kwargs: AlifStackRef,
            stack_pointer: *mut *mut AlifStackRef,
            out_frame: *mut *mut AlifInterpreterFrame,
            out_result: *mut *mut c_void,
        ) -> i32;
    }

    let close_ref = |reference: AlifStackRef| {
        if reference.bits & 1 == 0 {
            unsafe { alifRustC_eval_decref(reference.asObjectBorrow()) };
        }
    };

    let this_instr = st.nextInstr;
    let frame = st.frame;
    let has_kwargs = st.oparg & 1 != 0;
    let original_sp = st.stackPointer;
    (*frame).instrPtr = this_instr;
    // Per the LoopState contract, CALL_FUNCTION_EX occupies two code units.
    st.nextInstr = this_instr.add(1);

    let function_ref = *original_sp.offset(-3 - has_kwargs as isize);
    let callargs_ref = *original_sp.offset(-1 - has_kwargs as isize);
    let kwargs_ref = if has_kwargs {
        *original_sp.offset(-1)
    } else {
        AlifStackRef { bits: 1 }
    };

    let mut new_frame = core::ptr::null_mut();
    let mut result = core::ptr::null_mut();
    (*frame).stackPointer = original_sp;
    let status = alifRustC_eval_callFunctionEx(
        st.thread,
        frame,
        function_ref,
        callargs_ref,
        kwargs_ref,
        &mut st.stackPointer,
        &mut new_frame,
        &mut result,
    );

    if has_kwargs {
        close_ref(kwargs_ref);
    }
    close_ref(callargs_ref);
    close_ref(function_ref);

    if status == 1 {
        st.stackPointer = st.stackPointer.offset(-3 - has_kwargs as isize);
        (*frame).stackPointer = st.stackPointer;
        (*frame).returnOffset = 1;
        alifRustC_eval_setCurrentFrame(st.thread, new_frame);
        st.frame = new_frame;
        st.nextInstr = (*new_frame).instrPtr;
        st.stackPointer = (*new_frame).stackPointer;
        return Flow::Continue;
    }

    if status < 0 || result.is_null() {
        st.stackPointer = st.stackPointer.offset(-3 - has_kwargs as isize);
        return Flow::Error;
    }

    let output_slot = st.stackPointer.offset(-3 - has_kwargs as isize);
    *output_slot = AlifStackRef {
        bits: alifRustC_eval_refFromSteal(result),
    };
    st.stackPointer = st.stackPointer.offset(-2 - has_kwargs as isize);
    alifRustC_eval_qsbrQuiescent(st.thread);
    Flow::Continue
}

pub unsafe fn resume(st: &mut LoopState) -> Flow {
    use crate::frame::{AlifCodeUnit, AlifInterpreterFrame, AlifStackRef};
    use core::ffi::c_void;

    extern "C" {
        fn alifRustC_eval_qsbrQuiescent(thread: *mut c_void);
        fn alifRustC_eval_resume(
            thread: *mut c_void,
            frame: *mut AlifInterpreterFrame,
            this_instr: *mut AlifCodeUnit,
            next_instr: *mut *mut AlifCodeUnit,
            stack_pointer: *mut *mut AlifStackRef,
        ) -> i32;
    }

    let this_instr = st.nextInstr;
    (*st.frame).instrPtr = this_instr;
    st.nextInstr = this_instr.add(1);

    let status = alifRustC_eval_resume(
        st.thread,
        st.frame,
        this_instr,
        &mut st.nextInstr,
        &mut st.stackPointer,
    );
    if status < 0 {
        return Flow::Error;
    }
    if status == 0 && (st.oparg & 0x03) < 2 {
        alifRustC_eval_qsbrQuiescent(st.thread);
    }
    Flow::Continue
}
