# The bridges.cpp ABI for the Rust side

Every symbol below is exported with C linkage from the eval side: `rust-port/eval/bridges.cpp`, plus `alifRustC_eval_doRaise`, which is a call-through to the static `do_raise` at the end of `source/AlifCore/Objects/AlifEval.cpp`. All of them are linked into the `alif` binary today. Declare it plainly, exactly as written, with no `#[link_name]` and no mangled names. If a function you need is not on this list, ask us for it; do not add your own wrapper and do not touch bridges.cpp.

Reference rule that holds for every entry unless its note says otherwise: object arguments are BORROWED (the bridge never steals them and never decrefs them), and a returned object pointer is a NEW reference you own. Entries that break either half of that rule say so.

## The exception block you are writing now

These are the ones that matter for the exception family, with their exact ownership:

| symbol | Rust declaration | ownership |
|---|---|---|
| `alifRustC_eval_doRaise` | `fn alifRustC_eval_doRaise(thread: *mut c_void, exc: *mut c_void, cause: *mut c_void) -> i32` | **exc and cause are STOLEN** (do_raise decrefs each on every branch, and the bare-reraise branch never touches them); returns **1 = reraise done**, **0 = error set**. Never -1. Do not incref before the call. |
| `alifRustC_eval_excInfoSwap` | `fn alifRustC_eval_excInfoSwap(t: *mut c_void, newValue: *mut c_void) -> *mut c_void` | STEALS newValue (the thread owns it afterwards); returns the previous exception as a reference you own, or null; decref the returned value if it is not null |
| `alifRustC_eval_stopIterationValue` | `fn alifRustC_eval_stopIterationValue(exc: *mut c_void) -> *mut c_void` | returns a NEW reference to the exception value, or null; you own it |
| `alifRustC_eval_getRaisedException` | `fn alifRustC_eval_getRaisedException(t: *mut c_void) -> *mut c_void` | returns a NEW reference, or null; you own it |
| `alifRustC_eval_setRaisedException` | `fn alifRustC_eval_setRaisedException(exc: *mut c_void)` | STEALS exc; do not decref it after the call |
| `alifRustC_eval_errOccurred` | `fn alifRustC_eval_errOccurred(t: *mut c_void) -> i32` | no ownership; 1 when an error is set |
| `alifRustC_eval_errClear` | `fn alifRustC_eval_errClear(t: *mut c_void)` | no reference involvement (drops the error state) |
| `alifRustC_eval_exceptionMatches` | `fn alifRustC_eval_exceptionMatches(type_: *mut c_void) -> i32` | no reference involvement (0/1) |
| `alifRustC_eval_givenExceptionMatches` | `fn alifRustC_eval_givenExceptionMatches(exc: *mut c_void, type_: *mut c_void) -> i32` | no reference involvement (0/1, -1 only on a broken type) |
| `alifRustC_eval_checkExcMatch` | `fn alifRustC_eval_checkExcMatch(t: *mut c_void, left: *mut c_void, right: *mut c_void) -> i32` | no reference involvement (1 match, 0 no match, -1 raised; the type check inside may raise) |
| `alifRustC_eval_setString` | `fn alifRustC_eval_setString(exc: *mut c_void, message: *const c_char)` | exc borrowed, message copied; sets the error state |
| `alifRustC_eval_setObject` | `fn alifRustC_eval_setObject(exc: *mut c_void, value: *mut c_void)` | both args borrowed; sets the error state |
| `alifRustC_eval_tracebackHere` | `fn alifRustC_eval_tracebackHere(frame: *mut AlifInterpreterFrame)` | no reference involvement (attaches a traceback entry to the frame) |
| `alifRustC_eval_callVector` | `fn alifRustC_eval_callVector(thread: *mut c_void, callable: *mut c_void, args: *mut AlifStackRef, total_args: i32, kw_names: *mut c_void,) -> *mut c_void` | callable and the stack-ref array borrowed; the result is a NEW reference, or null with an error set |
| `alifRustC_eval_callVectorKw` | `fn alifRustC_eval_callVectorKw(thread: *mut c_void, callable: *mut c_void, args: *mut AlifStackRef, total_args: i32, positional_args: i32, kw_names: *mut c_void,) -> *mut c_void` | same as callVector, but total_args covers the keyword values while positional_args is what the callee receives |
| `alifRustC_eval_tryFramePushAndInit` | `fn alifRustC_eval_tryFramePushAndInit(thread: *mut c_void, previous: *mut AlifInterpreterFrame, function: AlifStackRef, args: *const AlifStackRef, total_args: i32, kw_names: *mut c_void, out_frame: *mut *mut AlifInterpreterFrame,) -> i32` | borrowed args; returns 1 when the frame was pushed (out_frame owns the args), 0 when the caller must use callVector, -1 on error |
| `alifRustC_eval_excMatchesStopIter` | `fn alifRustC_eval_excMatchesStopIter(t: *mut c_void) -> i32` | no reference involvement (0/1) |
| `alifRustC_eval_exceptionHandler` | `fn alifRustC_eval_exceptionHandler(code: *mut c_void, index: i32, level: *mut i32, handler: *mut i32, lasti: *mut i32,) -> i32` | no ownership; fills the out-params and returns 1/0/-1 |
| `alifRustC_eval_kwCount` | `fn alifRustC_eval_kwCount(kw_names: *mut c_void) -> i32` | no ownership; the number of keyword names, 0 for null |

## Your three questions

1. **The traceback getter.** `alifRustC_eval_tracebackHere(frame)` returns nothing: it attaches a traceback entry to the frame it is given and takes no reference. It is not a getter of a traceback object, and there is no exported function that hands you one. If you need the traceback object itself, ask us and we will add one with a stated ownership rule.

2. **`exception_type` inside vectorCall.** `alifRustC_eval_callVector` and `alifRustC_eval_callVectorKw` do not expose it. What they do: the callable and the stack-ref array are borrowed, and the result is a NEW reference, or null with the error set. A raised exception is then read with `alifRustC_eval_getRaisedException`, which returns a NEW reference. There is no separate exception_type accessor and you do not need one: the type comes from the exception object you already hold (`ALIF_TYPE`), which is the same rule the C++ uses.

3. **`#[link_name]`.** Not needed for anything here, and not wanted: every symbol is plain C linkage.

## The complete list

| symbol | Rust declaration | ownership |
|---|---|---|
| `alifRustC_eval_asObjectSteal` | `fn alifRustC_eval_asObjectSteal(bits: usize) -> *mut c_void` | consumes the stack ref you pass and returns the bare object pointer you now own |
| `alifRustC_eval_binaryOp` | `fn alifRustC_eval_binaryOp(oparg: i32, lhs: *mut c_void, rhs: *mut c_void) -> *mut c_void` | borrowed args; returns tagged stack-ref bits (0 means the operation raised) |
| `alifRustC_eval_breaker` | `fn alifRustC_eval_breaker(t: *mut c_void) -> usize` | no ownership; returns the raw eval-breaker word |
| `alifRustC_eval_buildClass` | `fn alifRustC_eval_buildClass(frame: *mut AlifInterpreterFrame) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_buildList` | `fn alifRustC_eval_buildList(values: *mut AlifStackRef, n: i32) -> *mut c_void` | STEALS the stack-ref array; result NEW |
| `alifRustC_eval_buildMap` | `fn alifRustC_eval_buildMap(values: *mut AlifStackRef, n: i32) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_buildSet` | `fn alifRustC_eval_buildSet(values: *mut AlifStackRef, n: i32) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_buildSliceConsume` | `fn alifRustC_eval_buildSliceConsume(startBits: usize, stopBits: usize) -> *mut c_void` | STEALS all three stack refs; result NEW |
| `alifRustC_eval_buildString` | `fn alifRustC_eval_buildString(pieces: *mut AlifStackRef, n: i32) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_buildTuple` | `fn alifRustC_eval_buildTuple(values: *mut AlifStackRef, n: i32) -> *mut c_void` | STEALS the stack-ref array; result NEW |
| `alifRustC_eval_bumpCppRecursion` | `fn alifRustC_eval_bumpCppRecursion(t: *mut c_void)` | no reference involvement |
| `alifRustC_eval_bytecode` | `fn alifRustC_eval_bytecode(frame: *mut AlifInterpreterFrame) -> *mut AlifCodeUnit` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_callFunctionEx` | `fn alifRustC_eval_callFunctionEx(thread: *mut c_void, frame: *mut AlifInterpreterFrame, function: AlifStackRef, callargs: AlifStackRef, kwargs: AlifStackRef, stack_pointer: *mut *mut AlifStackRef, out_frame: *mut *mut AlifInterpreterFrame, out_result: *mut *mut c_void,) -> i32` | borrowed refs; result NEW or null with an error set |
| `alifRustC_eval_callVector` | `fn alifRustC_eval_callVector(thread: *mut c_void, callable: *mut c_void, args: *mut AlifStackRef, total_args: i32, kw_names: *mut c_void,) -> *mut c_void` | callable and the stack-ref array borrowed; the result is a NEW reference, or null with an error set |
| `alifRustC_eval_callVectorKw` | `fn alifRustC_eval_callVectorKw(thread: *mut c_void, callable: *mut c_void, args: *mut AlifStackRef, total_args: i32, positional_args: i32, kw_names: *mut c_void,) -> *mut c_void` | same as callVector, but total_args covers the keyword values while positional_args is what the callee receives |
| `alifRustC_eval_cellGetRef` | `fn alifRustC_eval_cellGetRef(cell: *mut c_void) -> *mut c_void` | returns a BORROWED reference held by the cell |
| `alifRustC_eval_cellNew` | `fn alifRustC_eval_cellNew(initial: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_cellSetTakeRef` | `fn alifRustC_eval_cellSetTakeRef(cell: *mut c_void, vBits: usize)` | STEALS the value; no result reference |
| `alifRustC_eval_checkExcMatch` | `fn alifRustC_eval_checkExcMatch(t: *mut c_void, left: *mut c_void, right: *mut c_void) -> i32` | no reference involvement (1 match, 0 no match, -1 raised; the type check inside may raise) |
| `alifRustC_eval_codeName` | `fn alifRustC_eval_codeName(frame: *mut AlifInterpreterFrame, i: i32) -> *mut c_void` | args borrowed; result is BORROWED (do not decref) (points into the code object names) |
| `alifRustC_eval_const` | `fn alifRustC_eval_const(frame: *mut AlifInterpreterFrame, i: i32) -> *mut c_void` | args borrowed; result is BORROWED (do not decref) (points into the code object) |
| `alifRustC_eval_contains` | `fn alifRustC_eval_contains(right: *mut c_void, left: *mut c_void) -> i32` | no reference involvement (0/1/-1) |
| `alifRustC_eval_copyFreeVars` | `fn alifRustC_eval_copyFreeVars(frame: *mut AlifInterpreterFrame, n: i32)` | no reference involvement |
| `alifRustC_eval_dbg` | `fn alifRustC_eval_dbg(tag: *const core::ffi::c_char, a: *mut c_void, b: *mut c_void)` | no reference involvement |
| `alifRustC_eval_decref` | `fn alifRustC_eval_decref(object: *mut c_void)` | no reference involvement (drops one reference) |
| `alifRustC_eval_delItem` | `fn alifRustC_eval_delItem(container: *mut c_void, sub: *mut c_void) -> i32` | no ownership; 0/-1 |
| `alifRustC_eval_deleteName` | `fn alifRustC_eval_deleteName(thread: *mut c_void, frame: *mut AlifInterpreterFrame, oparg: i32,) -> i32` | no ownership; 0/-1 |
| `alifRustC_eval_dictMergeEx` | `fn alifRustC_eval_dictMergeEx(dict: *mut c_void, update: *mut c_void, override_: i32) -> i32` | no ownership; 0/-1 |
| `alifRustC_eval_dictSetItem` | `fn alifRustC_eval_dictSetItem(dict: *mut c_void, key: *mut c_void, v: *mut c_void) -> i32` | no ownership; 0/-1 |
| `alifRustC_eval_doRaise` | `fn alifRustC_eval_doRaise(thread: *mut c_void, exc: *mut c_void, cause: *mut c_void) -> i32` | exc and cause borrowed; returns 0 or -1 with the error set |
| `alifRustC_eval_emptyLocalsError` | `fn alifRustC_eval_emptyLocalsError(t: *mut c_void) -> i32` | no ownership; sets an error and returns -1 |
| `alifRustC_eval_enterFrame` | `fn alifRustC_eval_enterFrame(thread: *mut c_void, frame: *mut c_void, buf: *mut c_void,) -> *mut c_void` | no reference involvement |
| `alifRustC_eval_errClear` | `fn alifRustC_eval_errClear(t: *mut c_void)` | no reference involvement (drops the error state) |
| `alifRustC_eval_errOccurred` | `fn alifRustC_eval_errOccurred(t: *mut c_void) -> i32` | no ownership; 1 when an error is set |
| `alifRustC_eval_excInfoSwap` | `fn alifRustC_eval_excInfoSwap(t: *mut c_void, newValue: *mut c_void) -> *mut c_void` | STEALS newValue (the thread owns it afterwards); returns the previous exception as a reference you own, or null; decref the returned value if it is not null |
| `alifRustC_eval_excMatchesStopIter` | `fn alifRustC_eval_excMatchesStopIter(t: *mut c_void) -> i32` | no reference involvement (0/1) |
| `alifRustC_eval_exceptionHandler` | `fn alifRustC_eval_exceptionHandler(code: *mut c_void, index: i32, level: *mut i32, handler: *mut i32, lasti: *mut i32,) -> i32` | no ownership; fills the out-params and returns 1/0/-1 |
| `alifRustC_eval_exceptionMatches` | `fn alifRustC_eval_exceptionMatches(type_: *mut c_void) -> i32` | no reference involvement (0/1) |
| `alifRustC_eval_falseBits` | `fn alifRustC_eval_falseBits() -> usize` | no ownership; the bits of the FALSE stack ref (immortal) |
| `alifRustC_eval_format` | `fn alifRustC_eval_format(o: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_frameBufferBytes` | `fn alifRustC_eval_frameBufferBytes() -> i32` | no ownership; the byte size the Rust side must reserve |
| `alifRustC_eval_frameClearAndPop` | `fn alifRustC_eval_frameClearAndPop(t: *mut c_void, frame: *mut AlifInterpreterFrame)` | no reference involvement |
| `alifRustC_eval_frameCode` | `fn alifRustC_eval_frameCode(frame: *mut AlifInterpreterFrame) -> *mut c_void` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_frameCopy` | `fn alifRustC_eval_frameCopy(src: *mut AlifInterpreterFrame, dst: *mut AlifInterpreterFrame)` | no reference involvement |
| `alifRustC_eval_frameFunc` | `fn alifRustC_eval_frameFunc(frame: *mut AlifInterpreterFrame, out: *mut *mut c_void)` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_frameIncomplete` | `fn alifRustC_eval_frameIncomplete(frame: *mut AlifInterpreterFrame) -> i32` | no ownership; 0/1 |
| `alifRustC_eval_genFrame` | `fn alifRustC_eval_genFrame(gen: *mut c_void) -> *mut c_void` | args borrowed; result is BORROWED (do not decref) (points into the generator) |
| `alifRustC_eval_genFromFrame` | `fn alifRustC_eval_genFromFrame(frame: *mut AlifInterpreterFrame) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_genSetFrameState` | `fn alifRustC_eval_genSetFrameState(gen: *mut c_void, state: i32)` | no reference involvement |
| `alifRustC_eval_genSwapExcState` | `fn alifRustC_eval_genSwapExcState(t: *mut c_void, gen: *mut c_void)` | no reference involvement |
| `alifRustC_eval_getAttr` | `fn alifRustC_eval_getAttr(o: *mut c_void, name: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_getItem` | `fn alifRustC_eval_getItem(container: *mut c_void, sub: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_getIter` | `fn alifRustC_eval_getIter(o: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_getMethod` | `fn alifRustC_eval_getMethod(o: *mut c_void, name: *mut c_void, out: *mut *mut c_void) -> i32` | no ownership; writes the method or null into the out param |
| `alifRustC_eval_getRaisedException` | `fn alifRustC_eval_getRaisedException(t: *mut c_void) -> *mut c_void` | returns a NEW reference, or null; you own it |
| `alifRustC_eval_givenExceptionMatches` | `fn alifRustC_eval_givenExceptionMatches(exc: *mut c_void, type_: *mut c_void) -> i32` | no reference involvement (0/1, -1 only on a broken type) |
| `alifRustC_eval_importFrom` | `fn alifRustC_eval_importFrom(t: *mut c_void, from: *mut c_void, name: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_importName` | `fn alifRustC_eval_importName(t: *mut c_void, frame: *mut AlifInterpreterFrame, name: *mut c_void, fromList: *mut c_void, level: *mut c_void,) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_incref` | `fn alifRustC_eval_incref(o: *mut c_void)` | no reference involvement (takes the reference it is given as borrowed, adds one) |
| `alifRustC_eval_inlineCacheEntriesSend` | `fn alifRustC_eval_inlineCacheEntriesSend() -> i32` | no ownership |
| `alifRustC_eval_installEvalFrame` | `fn alifRustC_eval_installEvalFrame(f: *mut c_void) -> i32` | no reference involvement (0 ok, -1 refused) |
| `alifRustC_eval_installFaultHandler` | `fn alifRustC_eval_installFaultHandler()` | no reference involvement |
| `alifRustC_eval_instrPtr` | `fn alifRustC_eval_instrPtr(frame: *mut AlifInterpreterFrame) -> *mut AlifCodeUnit` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_intrinsic1` | `fn alifRustC_eval_intrinsic1(t: *mut c_void, oparg: i32, value: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_ipDelta` | `fn alifRustC_eval_ipDelta(frame: *mut AlifInterpreterFrame) -> core::ffi::c_long` | no ownership; byte offset from the start of the bytecode |
| `alifRustC_eval_is` | `fn alifRustC_eval_is(a: *mut c_void, b: *mut c_void) -> i32` | no reference involvement |
| `alifRustC_eval_isExactUStr` | `fn alifRustC_eval_isExactUStr(o: *mut c_void) -> i32` | no reference involvement (0/1) |
| `alifRustC_eval_isMethod` | `fn alifRustC_eval_isMethod(o: *mut c_void) -> i32` | no reference involvement (0/1) |
| `alifRustC_eval_isTrue` | `fn alifRustC_eval_isTrue(o: *mut c_void) -> i32` | borrowed arg; returns 0/1, -1 on error |
| `alifRustC_eval_iterNext` | `fn alifRustC_eval_iterNext(o: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) (or null with an error set) |
| `alifRustC_eval_kwCount` | `fn alifRustC_eval_kwCount(kw_names: *mut c_void) -> i32` | no ownership; the number of keyword names, 0 for null |
| `alifRustC_eval_leaveRecursiveCall` | `fn alifRustC_eval_leaveRecursiveCall(t: *mut c_void)` | no reference involvement |
| `alifRustC_eval_listAppendTakeRef` | `fn alifRustC_eval_listAppendTakeRef(list: *mut c_void, v: *mut c_void) -> i32` | STEALS the value; no result reference |
| `alifRustC_eval_listExtend` | `fn alifRustC_eval_listExtend(t: *mut c_void, list: *mut c_void, iterable: *mut c_void) -> *mut c_void` | borrowed args; result is a NEW reference to NONE |
| `alifRustC_eval_loadGlobalStackRef` | `fn alifRustC_eval_loadGlobalStackRef(globals: *mut c_void, builtins: *mut c_void, name: *mut c_void, out: *mut usize,)` | borrowed; fills the out stack ref (the caller owns what is written) |
| `alifRustC_eval_loadIp` | `fn alifRustC_eval_loadIp(frame: *mut AlifInterpreterFrame) -> *mut AlifCodeUnit` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_loadIpAt` | `fn alifRustC_eval_loadIpAt(frame: *mut AlifInterpreterFrame, offset: i32) -> *mut AlifCodeUnit` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_loadName` | `fn alifRustC_eval_loadName(t: *mut c_void, frame: *mut AlifInterpreterFrame, name: *mut c_void,) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_longFromLong` | `fn alifRustC_eval_longFromLong(v: i32) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_longFromSizeT` | `fn alifRustC_eval_longFromSizeT(v: usize) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_lookupSpecial` | `fn alifRustC_eval_lookupSpecial(t: *mut c_void, owner: *mut c_void, oparg: i32, self_: *mut *mut c_void,) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_makeCoro` | `fn alifRustC_eval_makeCoro(func: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_methodFunc` | `fn alifRustC_eval_methodFunc(o: *mut c_void) -> *mut c_void` | returns a NEW reference (increfs the method func) |
| `alifRustC_eval_methodSelf` | `fn alifRustC_eval_methodSelf(o: *mut c_void) -> *mut c_void` | returns a NEW reference (increfs the method self) |
| `alifRustC_eval_newFunction` | `fn alifRustC_eval_newFunction(code: *mut c_void, globals: *mut c_void) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_noneBits` | `fn alifRustC_eval_noneBits() -> usize` | no ownership; the bits of the NONE stack ref (immortal) |
| `alifRustC_eval_nullBits` | `fn alifRustC_eval_nullBits() -> usize` | no ownership; the bits of the NULL stack ref |
| `alifRustC_eval_numberInvert` | `fn alifRustC_eval_numberInvert(v: *mut c_void) -> usize` | borrowed arg; returns tagged stack-ref bits (0 means it raised) |
| `alifRustC_eval_numberNegative` | `fn alifRustC_eval_numberNegative(v: *mut c_void) -> usize` | borrowed arg; returns tagged stack-ref bits (0 means it raised) |
| `alifRustC_eval_peekOpcode` | `fn alifRustC_eval_peekOpcode(frame: *mut AlifInterpreterFrame) -> i32` | no ownership; the opcode number |
| `alifRustC_eval_popFrame` | `fn alifRustC_eval_popFrame(t: *mut c_void, frame: *mut AlifInterpreterFrame)` | no reference involvement |
| `alifRustC_eval_previousFrame` | `fn alifRustC_eval_previousFrame(frame: *mut AlifInterpreterFrame) -> *mut c_void` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_qsbrQuiescent` | `fn alifRustC_eval_qsbrQuiescent(thread: *mut c_void)` | no reference involvement |
| `alifRustC_eval_refFromNew` | `fn alifRustC_eval_refFromNew(o: *mut c_void) -> usize` | takes ownership of a NEW reference and returns the tagged bits; do not close it again |
| `alifRustC_eval_refFromSteal` | `fn alifRustC_eval_refFromSteal(object: *mut c_void) -> usize` | takes ownership of the object you pass and returns the tagged stack-ref bits; do not close it again |
| `alifRustC_eval_resume` | `fn alifRustC_eval_resume(thread: *mut c_void, frame: *mut AlifInterpreterFrame, this_instr: *mut AlifCodeUnit, next_instr: *mut *mut AlifCodeUnit, stack_pointer: *mut *mut AlifStackRef,) -> i32` | borrowed; returns 1 when the frame was set up, 0 when the opcode is not a resume point, -1 on error |
| `alifRustC_eval_richCompare` | `fn alifRustC_eval_richCompare(l: *mut c_void, r: *mut c_void, op: i32) -> *mut c_void` | args borrowed; result is a NEW reference (caller decrefs) |
| `alifRustC_eval_setAdd` | `fn alifRustC_eval_setAdd(set: *mut c_void, v: *mut c_void) -> i32` | no ownership; 0/-1 |
| `alifRustC_eval_setAttr` | `fn alifRustC_eval_setAttr(owner: *mut c_void, name: *mut c_void, v: *mut c_void) -> i32` | no ownership; 0/-1 |
| `alifRustC_eval_setCurrentFrame` | `fn alifRustC_eval_setCurrentFrame(thread: *mut c_void, frame: *mut AlifInterpreterFrame)` | no reference involvement |
| `alifRustC_eval_setFrameOwnerGenerator` | `fn alifRustC_eval_setFrameOwnerGenerator(frame: *mut c_void)` | no reference involvement |
| `alifRustC_eval_setFramePrevious` | `fn alifRustC_eval_setFramePrevious(frame: *mut c_void, prev: *mut c_void)` | no reference involvement |
| `alifRustC_eval_setFunctionAttribute` | `fn alifRustC_eval_setFunctionAttribute(func: *mut c_void, attr: *mut c_void, oparg: i32)` | no reference involvement |
| `alifRustC_eval_setFunctionVersion` | `fn alifRustC_eval_setFunctionVersion(func: *mut c_void, code: *mut c_void)` | no reference involvement |
| `alifRustC_eval_setItem` | `fn alifRustC_eval_setItem(container: *mut c_void, sub: *mut c_void, v: *mut c_void) -> i32` | no ownership; 0/-1 |
| `alifRustC_eval_setObject` | `fn alifRustC_eval_setObject(exc: *mut c_void, value: *mut c_void)` | both args borrowed; sets the error state |
| `alifRustC_eval_setRaisedException` | `fn alifRustC_eval_setRaisedException(exc: *mut c_void)` | STEALS exc; do not decref it after the call |
| `alifRustC_eval_setString` | `fn alifRustC_eval_setString(exc: *mut c_void, message: *const c_char)` | exc borrowed, message copied; sets the error state |
| `alifRustC_eval_smallInt` | `fn alifRustC_eval_smallInt(i: i32) -> *mut c_void` | args borrowed; result is BORROWED (do not decref) (immortal small int) |
| `alifRustC_eval_stackBase` | `fn alifRustC_eval_stackBase(frame: *mut AlifInterpreterFrame) -> *mut AlifStackRef` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_stackPointerOf` | `fn alifRustC_eval_stackPointerOf(frame: *mut AlifInterpreterFrame) -> *mut AlifStackRef` | args borrowed; result is BORROWED (do not decref) |
| `alifRustC_eval_stopIterationValue` | `fn alifRustC_eval_stopIterationValue(exc: *mut c_void) -> *mut c_void` | returns a NEW reference to the exception value, or null; you own it |
| `alifRustC_eval_storeName` | `fn alifRustC_eval_storeName(t: *mut c_void, frame: *mut AlifInterpreterFrame, name: *mut c_void, v: *mut c_void,) -> i32` | no ownership; 0/-1 |
| `alifRustC_eval_tracebackHere` | `fn alifRustC_eval_tracebackHere(frame: *mut AlifInterpreterFrame)` | no reference involvement (attaches a traceback entry to the frame) |
| `alifRustC_eval_trueBits` | `fn alifRustC_eval_trueBits() -> usize` | no ownership; the bits of the TRUE stack ref (immortal) |
| `alifRustC_eval_tryFramePushAndInit` | `fn alifRustC_eval_tryFramePushAndInit(thread: *mut c_void, previous: *mut AlifInterpreterFrame, function: AlifStackRef, args: *const AlifStackRef, total_args: i32, kw_names: *mut c_void, out_frame: *mut *mut AlifInterpreterFrame,) -> i32` | borrowed args; returns 1 when the frame was pushed (out_frame owns the args), 0 when the caller must use callVector, -1 on error |
| `alifRustC_eval_unpackSequence` | `fn alifRustC_eval_unpackSequence(t: *mut c_void, seqBits: usize, n: i32, top: *mut AlifStackRef,) -> i32` | STEALS the sequence stack ref; returns 0 or -1 with the error set |
| `alifRustC_eval_formatWithSpec` | `fn alifRustC_eval_formatWithSpec(value: *mut c_void, spec: *mut c_void) -> *mut c_void` | both borrowed; result is a NEW reference |
| `alifRustC_eval_setUpdate` | `fn alifRustC_eval_setUpdate(set: *mut c_void, iterable: *mut c_void) -> i32` | both borrowed; no result reference; 0 ok, -1 with the error set |
| `alifRustC_eval_isLong` | `fn alifRustC_eval_isLong(o: *mut c_void) -> i32` | no ownership; 0/1 |
| `alifRustC_eval_longAsLong` | `fn alifRustC_eval_longAsLong(o: *mut c_void) -> i64` | borrowed; no reference involved |
| `alifRustC_eval_setLastiTypeError` | `fn alifRustC_eval_setLastiTypeError(t: *mut c_void)` | no ownership; sets the SystemError the C++ uses |
| `alifRustTraceOn` | `fn alifRustTraceOn() -> i32` | no ownership; 1 when `ALIF_RUST_TRACE` is set |
| `alifRustC_eval_getTraceback` | `fn alifRustC_eval_getTraceback(exc: *mut c_void) -> *mut c_void` | exc borrowed; result is a NEW reference to the traceback, or null with no error set when the exception has none. You own the result. |
| `alifRustC_eval_excMatchesBuiltin` | `fn alifRustC_eval_excMatchesBuiltin(exc: *mut c_void, which: i32) -> i32` | both borrowed; 0/1. `which`: 1 = StopIteration, 2 = StopAsyncIteration, 3 = SystemError. Use this rather than reading a type by hand. |
