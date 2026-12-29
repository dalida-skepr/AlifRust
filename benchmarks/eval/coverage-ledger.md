# Coverage ledger: what each handler loses when the C++ loop goes

Numbers measured, not read: 8ef2c4ba, build `linuxBuild/build/alif` at 07:28 EET, USE_RUST_EVAL=1
with `-DALIF_CPP_EVAL_COUNT`, 475 conformance programs, baseline subtracted (empty program).
Regenerate with `rust-port/eval/tools/opcode-coverage.py`; the build lane's run is the recorded one.

| class | handlers | meaning |
|---|---|---|
| A. dispatched, reached by a program | 13 | a corpus program drives it and its output is pinned against the reference |
| B. dispatched only by the startup baseline | 72 | the interpreter runs it before the program under test; no program of ours drives it |
| C. dispatched by nothing | 53 | no loop on this corpus executes it |

Total defined: 138. Dispatched by the Rust loop: 85. Dispatched by the C++ loop: 0.

The C++ loop is gone from the dispatch path: after the evalFrame wiring fix (4bbfb8bd) an empty
program and the whole corpus both show zero C++-loop opcodes. That is why every row below now
belongs to one loop, and why the question for each row is no longer "which loop" but "what would
catch a mistake in this handler after the second implementation is deleted".

## A. Reached by a program: these keep their second opinion until deletion

13 handlers. A program reaches each, its output is compared against the reference binary, and a
wrong refcount or a wrong error path shows up as a diff. Deleting the C++ arm for these removes a
comparison that is currently doing work, and the gate loses it at that moment.

DELETE_SUBSCR(7), FORMAT_WITH_SPEC(13), UNARY_INVERT(38), UNARY_NEGATIVE(39), UNARY_NOT(40), WITH_EXCEPT_START(41), DELETE_FAST(61), DELETE_NAME(63), EXTENDED_ARG(66), LOAD_FAST_CHECK(83), LOAD_SUPER_ATTR(91), RERAISE(100), SET_UPDATE(104)

## B. Dispatched only by the startup baseline

72 handlers. The interpreter executes them while it builds itself - the startup module defines
classes, imports, raises - so they are exercised on every run, but not by anything a test pins.
A regression here would show up as a broken interpreter rather than a failed expectation, which is
weaker evidence than class A but far stronger than nothing: the code runs every single time.

BINARY_SUBSCR(2), CHECK_EXC_MATCH(5), FORMAT_SIMPLE(12), GET_ITER(16), INTERPRETER_EXIT(20), LOAD_BUILD_CLASS(21), LOAD_LOCALS(22), MAKE_FUNCTION(23), NOP(27), POP_EXCEPT(28), POP_TOP(29), PUSH_EXC_INFO(30), PUSH_NULL(31), RETURN_GENERATOR(32), RETURN_VALUE(33), STORE_SUBSCR(36), TO_BOOL(37), BINARY_OP(42), BUILD_LIST(43), BUILD_MAP(44), BUILD_SET(45), BUILD_STRING(47), BUILD_TUPLE(48), CALL(49), CALL_FUNCTION_EX(50), CALL_INTRINSIC_1(51), CALL_KW(53), COMPARE_OP(54), CONTAINS_OP(55), COPY(57), COPY_FREE_VARS(58), DICT_MERGE(64), FOR_ITER(67), IMPORT_FROM(69), IMPORT_NAME(70), IS_OP(71), JUMP_BACKWARD(72), JUMP_BACKWARD_NO_INTERRUPT(73), JUMP_FORWARD(74), LIST_APPEND(75), LIST_EXTEND(76), LOAD_ATTR(77), LOAD_CONST(79), LOAD_DEREF(80), LOAD_FAST(81), LOAD_FAST_AND_CLEAR(82), LOAD_FAST_LOAD_FAST(84), LOAD_GLOBAL(87), LOAD_NAME(88), LOAD_SMALL_INT(89), LOAD_SPECIAL(90), MAKE_CELL(92), POP_JUMP_IF_FALSE(95), POP_JUMP_IF_NONE(96), POP_JUMP_IF_NOT_NONE(97), POP_JUMP_IF_TRUE(98), RAISE_VARARGS(99), SET_ADD(102), SET_FUNCTION_ATTRIBUTE(103), STORE_ATTR(105), STORE_DEREF(106), STORE_FAST(107), STORE_FAST_LOAD_FAST(108), STORE_FAST_STORE_FAST(109), STORE_GLOBAL(110), STORE_NAME(111), SWAP(112), UNPACK_SEQUENCE(114), YIELD_VALUE(115), RESUME(149), LOAD_CONST_IMMORTAL(207), RESUME_CHECK(212)

## C. Dispatched by nothing: the cost line

53 handlers. No loop on this corpus executes them. After the C++ loop is deleted they keep one
implementation and no second opinion - if that implementation is wrong, nothing in this tree says so.
This is the list the deletion plan has to carry by name, not the line count.

CACHE(0), BINARY_SLICE(1), BINARY_OP_INPLACE_ADD_UNICODE(3), CHECK_EG_MATCH(4), CLEANUP_THROW(6), END_ASYNC_FOR(8), END_FOR(9), END_SEND(10), GET_AITER(14), GET_ANEXT(15), GET_YIELD_FROM_ITER(19), STORE_SLICE(35), BUILD_SLICE(46), CALL_INTRINSIC_2(52), CONVERT_VALUE(56), DELETE_ATTR(59), DELETE_DEREF(60), DELETE_GLOBAL(62), DICT_UPDATE(65), GET_AWAITABLE(68), LOAD_COMMON_CONSTANT(78), LOAD_FROM_DICT_OR_DEREF(85), LOAD_FROM_DICT_OR_GLOBALS(86), MAP_ADD(93), MATCH_CLASS(94), SEND(101), UNPACK_EX(113), BINARY_OP_ADD_FLOAT(150), BINARY_OP_ADD_INT(151), BINARY_OP_ADD_UNICODE(152), BINARY_OP_MULTIPLY_FLOAT(153), BINARY_OP_MULTIPLY_INT(154), BINARY_OP_SUBTRACT_FLOAT(155), BINARY_OP_SUBTRACT_INT(156), CONTAINS_OP_DICT(188), CONTAINS_OP_SET(189), MIN_INSTRUMENTED_OPCODE(237), INSTRUMENTED_CALL_KW(241), INSTRUMENTED_CALL_FUNCTION_EX(242), INSTRUMENTED_INSTRUCTION(243), INSTRUMENTED_CALL(252), INSTRUMENTED_LINE(254), ENTER_EXECUTOR(255), JUMP(256), JUMP_IF_FALSE(257), JUMP_IF_TRUE(258), JUMP_NO_INTERRUPT(259), LOAD_CLOSURE(260), POP_BLOCK(261), SETUP_CLEANUP(262), SETUP_FINALLY(263), SETUP_WITH(264), STORE_FAST_MAYBE_NULL(265)

## What this changes in the S7 plan

The plan was written against a table that read 45 executed / 55 not, because it read a global counter
and counted the bootstrap as coverage. The corrected split is 85 dispatched / 53 never, with 13 of
the 85 driven by programs. So:

- S7a as "write programs for 55 handlers" is the wrong job. Writing programs for class C is worth
  doing where a construct can emit them, and the emitter table says which can; but the honest goal is
  not 138/138 coverage, it is knowing, per handler, which class it is in and what the gate stops
  catching when the second implementation goes.
- Class B is the part neither of us had: 59 handlers that run on every start and are pinned by no
  expectation. Before deletion they deserve at least one program each, because they are cheap - the
  baseline already proves the handler executes, so a program only has to pin its output.
- Class C is where "delete blind" is a real decision rather than a formality, and it is 53 rows, not 55.
