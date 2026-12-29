# Eval opcode reachability, measured

Method, and it is the part that was wrong before. A histogram over a corpus run is not coverage: the
interpreter executes 72 opcodes during startup before the program under test runs, so a global read
reports 85 and calls it coverage when only 13 of them are reached by a program. This table subtracts an
empty program first. Regenerate with:

    rust-port/eval/tools/opcode-coverage.py            # coverage, baseline subtracted
    rust-port/eval/tools/opcodes-reached.sh P.alif ID  # did this program reach this opcode

Two parties: the build lane runs it and its number is the recorded one; this lane's run is the cross-check.

The `emitted by` column is the first reference to the opcode in the four emitter files, with the
enclosing function named. A reference is not proof of emission - the first match can be a read, a
switch case or a quickening entry rather than the site that builds the instruction - so treat that
column as a lead to check in the file, never as settled. The two columns that are measured are
`dispatched by` and `reached beyond baseline`; those come from counters, not from reading.

Measured on 8ef2c4ba, build `linuxBuild/build/alif` at 07:28 EET, USE_RUST_EVAL=1, with the C++ counter
compiled in (`-DALIF_CPP_EVAL_COUNT`). 475 programs.

| opcode | id | emitted by | dispatched by | reached beyond baseline |
|---|---|---|---|---|
| `CACHE` | 0 | `AlifAssemble.cpp:345` write_instr() | none | no |
| `BINARY_SLICE` | 1 | `Codegen.cpp:5080` codegen_augAssign() | none | no |
| `BINARY_SUBSCR` | 2 | `Codegen.cpp:5086` codegen_augAssign() | rust | no |
| `BINARY_OP_INPLACE_ADD_UNICODE` | 3 | `Specialize.cpp:269` _alifSpecialize_binaryOp() | none | no |
| `CHECK_EG_MATCH` | 4 | `Codegen.cpp:2527` codegen_tryStarExcept() | none | no |
| `CHECK_EXC_MATCH` | 5 | `Codegen.cpp:2345` codegen_tryExcept() | rust | no |
| `CLEANUP_THROW` | 6 | `Codegen.cpp:487` codegen_addYieldFrom() | none | no |
| `DELETE_SUBSCR` | 7 | `Codegen.cpp:5276` codegen_subScript() | rust | yes |
| `END_ASYNC_FOR` | 8 | `Codegen.cpp:4339` codegen_asyncComprehensionGenerator() | none | no |
| `END_FOR` | 9 | `Codegen.cpp:1982` codegen_for() | none | no |
| `END_SEND` | 10 | `Codegen.cpp:490` codegen_addYieldFrom() | none | no |
| `FORMAT_SIMPLE` | 12 | `Codegen.cpp:3915` codegen_formattedValue() | rust | no |
| `FORMAT_WITH_SPEC` | 13 | `Codegen.cpp:3912` codegen_formattedValue() | rust | yes |
| `GET_AITER` | 14 | `Codegen.cpp:4270` codegen_asyncComprehensionGenerator() | none | no |
| `GET_ANEXT` | 15 | `Codegen.cpp:4281` codegen_asyncComprehensionGenerator() | none | no |
| `GET_ITER` | 16 | `Codegen.cpp:1965` codegen_for() | rust | no |
| `GET_YIELD_FROM_ITER` | 19 | `Codegen.cpp:4956` codegen_visitExpr() | none | no |
| `INTERPRETER_EXIT` | 20 | `AlifCore_OpcodeMetaData.h:247` () | rust | no |
| `LOAD_BUILD_CLASS` | 21 | `Codegen.cpp:1495` codegen_classBody() | rust | no |
| `LOAD_LOCALS` | 22 | `Codegen.cpp:1438` codegen_classBody() | rust | no |
| `MAKE_FUNCTION` | 23 | `Codegen.cpp:831` codegen_makeClosure() | rust | no |
| `NOP` | 27 | `Codegen.cpp:1970` codegen_for() | rust | no |
| `POP_EXCEPT` | 28 | `Codegen.cpp:499` codegen_popExceptAndReraise() | rust | no |
| `POP_TOP` | 29 | `Codegen.cpp:532` codegen_unwindFBlock() | rust | no |
| `PUSH_EXC_INFO` | 30 | `Codegen.cpp:2201` codegen_tryFinally() | rust | no |
| `PUSH_NULL` | 31 | `Codegen.cpp:1392` codegen_function() | rust | no |
| `RETURN_GENERATOR` | 32 | `FlowGraph.cpp:2212` insert_prefixInstructions() | rust | no |
| `RETURN_VALUE` | 33 | `Codegen.cpp:1088` codegen_wrapInStopIterationHandler() | rust | no |
| `STORE_SLICE` | 35 | `Codegen.cpp:5117` codegen_augAssign() | none | no |
| `STORE_SUBSCR` | 36 | `Codegen.cpp:5122` codegen_augAssign() | rust | no |
| `TO_BOOL` | 37 | `Codegen.cpp:1823` codegen_jumpIf() | rust | no |
| `UNARY_INVERT` | 38 | `Codegen.cpp:2959` unaryop() | rust | yes |
| `UNARY_NEGATIVE` | 39 | `Codegen.cpp:2961` unaryop() | rust | yes |
| `UNARY_NOT` | 40 | `Codegen.cpp:4914` codegen_visitExpr() | rust | yes |
| `WITH_EXCEPT_START` | 41 | `Codegen.cpp:4883` codegen_with() | rust | yes |
| `BINARY_OP` | 42 | `Codegen.cpp:3017` addop_binary() | rust | no |
| `BUILD_LIST` | 43 | `Codegen.cpp:2522` codegen_tryStarExcept() | rust | no |
| `BUILD_MAP` | 44 | `Codegen.cpp:905` codegen_kwOnlyDefaults() | rust | no |
| `BUILD_SET` | 45 | `Codegen.cpp:3360` codegen_set() | rust | no |
| `BUILD_SLICE` | 46 | `Codegen.cpp:5339` codegen_slice() | none | no |
| `BUILD_STRING` | 47 | `Codegen.cpp:3875` codegen_joinedStr() | rust | no |
| `BUILD_TUPLE` | 48 | `Codegen.cpp:827` codegen_makeClosure() | rust | no |
| `CALL` | 49 | `Codegen.cpp:465` codegen_callExitWithNones() | rust | no |
| `CALL_FUNCTION_EX` | 50 | `Codegen.cpp:4076` codegen_callHelperImpl() | rust | no |
| `CALL_INTRINSIC_1` | 51 | `Codegen.cpp:1090` codegen_wrapInStopIterationHandler() | rust | no |
| `CALL_INTRINSIC_2` | 52 | `Codegen.cpp:1145` codegen_typeParams() | none | no |
| `CALL_KW` | 53 | `Codegen.cpp:3807` maybeOptimize_methodCall() | rust | no |
| `COMPARE_OP` | 54 | `Codegen.cpp:675` codegen_setupAnnotationsScope() | rust | no |
| `CONTAINS_OP` | 55 | `Codegen.cpp:1749` codegen_addCompare() | rust | no |
| `CONVERT_VALUE` | 56 | `Codegen.cpp:3907` codegen_formattedValue() | none | no |
| `COPY` | 57 | `Codegen.cpp:498` codegen_popExceptAndReraise() | rust | no |
| `COPY_FREE_VARS` | 58 | `FlowGraph.cpp:2260` insert_prefixInstructions() | rust | no |
| `DELETE_ATTR` | 59 | `Codegen.cpp:5004` codegen_visitExpr() | none | no |
| `DELETE_DEREF` | 60 | `Codegen.cpp:3085` codegen_nameOp() | none | no |
| `DELETE_FAST` | 61 | `Codegen.cpp:3092` codegen_nameOp() | rust | yes |
| `DELETE_GLOBAL` | 62 | `Codegen.cpp:3111` codegen_nameOp() | none | no |
| `DELETE_NAME` | 63 | `Codegen.cpp:3123` codegen_nameOp() | rust | yes |
| `DICT_MERGE` | 64 | `Codegen.cpp:4051` codegen_callHelperImpl() | rust | no |
| `DICT_UPDATE` | 65 | `Codegen.cpp:3413` codegen_dict() | none | no |
| `EXTENDED_ARG` | 66 | `Specialize.cpp:77` _alifCode_quicken() | rust | yes |
| `FOR_ITER` | 67 | `Codegen.cpp:1968` codegen_for() | rust | no |
| `GET_AWAITABLE` | 68 | `Codegen.cpp:576` codegen_unwindFBlock() | none | no |
| `IMPORT_FROM` | 69 | `Codegen.cpp:2678` codegen_importAs() | rust | no |
| `IMPORT_NAME` | 70 | `Codegen.cpp:2674` codegen_importAs() | rust | no |
| `IS_OP` | 71 | `Codegen.cpp:1743` codegen_addCompare() | rust | no |
| `JUMP_BACKWARD` | 72 | `Specialize.cpp:53` _alifCode_quicken() | rust | no |
| `JUMP_BACKWARD_NO_INTERRUPT` | 73 | `AlifAssemble.cpp:649` resolve_unconditionalJumps() | rust | no |
| `JUMP_FORWARD` | 74 | `AlifAssemble.cpp:645` resolve_unconditionalJumps() | rust | no |
| `LIST_APPEND` | 75 | `Codegen.cpp:2588` codegen_tryStarExcept() | rust | no |
| `LIST_EXTEND` | 76 | `Codegen.cpp:3323` codegen_list() | rust | no |
| `LOAD_ATTR` | 77 | `Codegen.cpp:364` codegen_addOpName() | rust | no |
| `LOAD_COMMON_CONSTANT` | 78 | `Codegen.cpp:678` codegen_setupAnnotationsScope() | none | no |
| `LOAD_CONST` | 79 | `Codegen.cpp:297` codegen_addOpLoadConst() | rust | no |
| `LOAD_DEREF` | 80 | `Codegen.cpp:819` codegen_makeClosure() | rust | no |
| `LOAD_FAST` | 81 | `Codegen.cpp:673` codegen_setupAnnotationsScope() | rust | no |
| `LOAD_FAST_AND_CLEAR` | 82 | `Codegen.cpp:4376` codegen_pushInlinedComprehensionLocals() | rust | no |
| `LOAD_FAST_CHECK` | 83 | `FlowGraph.cpp:1663` scanBlock_forLocals() | rust | yes |
| `LOAD_FAST_LOAD_FAST` | 84 | `FlowGraph.cpp:1603` insert_superInstructions() | rust | no |
| `LOAD_FROM_DICT_OR_DEREF` | 85 | `Codegen.cpp:3067` codegen_nameOp() | none | no |
| `LOAD_FROM_DICT_OR_GLOBALS` | 86 | `Codegen.cpp:3100` codegen_nameOp() | none | no |
| `LOAD_GLOBAL` | 87 | `Codegen.cpp:3107` codegen_nameOp() | rust | no |
| `LOAD_NAME` | 88 | `Codegen.cpp:3120` codegen_nameOp() | rust | no |
| `LOAD_SMALL_INT` | 89 | `Codegen.cpp:289` codegen_addOpLoadConst() | rust | no |
| `LOAD_SPECIAL` | 90 | `Codegen.cpp:4837` codegen_with() | rust | no |
| `LOAD_SUPER_ATTR` | 91 | `Codegen.cpp:372` codegen_addOpName() | rust | yes |
| `MAKE_CELL` | 92 | `Codegen.cpp:4379` codegen_pushInlinedComprehensionLocals() | rust | no |
| `MAP_ADD` | 93 | `Codegen.cpp:3389` codegen_subDict() | none | no |
| `MATCH_CLASS` | 94 | `AlifCore_OpcodeMetaData.h:1112` () | none | no |
| `POP_JUMP_IF_FALSE` | 95 | `Codegen.cpp:677` codegen_setupAnnotationsScope() | rust | no |
| `POP_JUMP_IF_NONE` | 96 | `Codegen.cpp:2529` codegen_tryStarExcept() | rust | no |
| `POP_JUMP_IF_NOT_NONE` | 97 | `Codegen.cpp:2614` codegen_tryStarExcept() | rust | no |
| `POP_JUMP_IF_TRUE` | 98 | `Codegen.cpp:1829` codegen_jumpIf() | rust | no |
| `RAISE_VARARGS` | 99 | `Codegen.cpp:679` codegen_setupAnnotationsScope() | rust | no |
| `RERAISE` | 100 | `Codegen.cpp:500` codegen_popExceptAndReraise() | rust | yes |
| `SEND` | 101 | `Codegen.cpp:478` codegen_addYieldFrom() | none | no |
| `SET_ADD` | 102 | `Codegen.cpp:3192` starUnpack_helperImpl() | rust | no |
| `SET_FUNCTION_ATTRIBUTE` | 103 | `Codegen.cpp:834` codegen_makeClosure() | rust | no |
| `SET_UPDATE` | 104 | `Codegen.cpp:3360` codegen_set() | rust | yes |
| `STORE_ATTR` | 105 | `Codegen.cpp:5001` codegen_visitExpr() | rust | no |
| `STORE_DEREF` | 106 | `Codegen.cpp:1443` codegen_classBody() | rust | no |
| `STORE_FAST` | 107 | `Codegen.cpp:3091` codegen_nameOp() | rust | no |
| `STORE_FAST_LOAD_FAST` | 108 | `FlowGraph.cpp:1609` insert_superInstructions() | rust | no |
| `STORE_FAST_STORE_FAST` | 109 | `FlowGraph.cpp:1612` insert_superInstructions() | rust | no |
| `STORE_GLOBAL` | 110 | `Codegen.cpp:3110` codegen_nameOp() | rust | no |
| `STORE_NAME` | 111 | `Codegen.cpp:3122` codegen_nameOp() | rust | no |
| `SWAP` | 112 | `Codegen.cpp:530` codegen_unwindFBlock() | rust | no |
| `UNPACK_EX` | 113 | `Codegen.cpp:3287` unpack_helper() | none | no |
| `UNPACK_SEQUENCE` | 114 | `Codegen.cpp:1103` codegen_typeParamBoundOrDefault() | rust | no |
| `YIELD_VALUE` | 115 | `Codegen.cpp:481` codegen_addYieldFrom() | rust | no |
| `RESUME` | 149 | `Codegen.cpp:483` codegen_addYieldFrom() | rust | no |
| `BINARY_OP_ADD_FLOAT` | 150 | `Specialize.cpp:280` _alifSpecialize_binaryOp() | none | no |
| `BINARY_OP_ADD_INT` | 151 | `Specialize.cpp:276` _alifSpecialize_binaryOp() | none | no |
| `BINARY_OP_ADD_UNICODE` | 152 | `Specialize.cpp:272` _alifSpecialize_binaryOp() | none | no |
| `BINARY_OP_MULTIPLY_FLOAT` | 153 | `Specialize.cpp:294` _alifSpecialize_binaryOp() | none | no |
| `BINARY_OP_MULTIPLY_INT` | 154 | `Specialize.cpp:290` _alifSpecialize_binaryOp() | none | no |
| `BINARY_OP_SUBTRACT_FLOAT` | 155 | `Specialize.cpp:308` _alifSpecialize_binaryOp() | none | no |
| `BINARY_OP_SUBTRACT_INT` | 156 | `Specialize.cpp:304` _alifSpecialize_binaryOp() | none | no |
| `CONTAINS_OP_DICT` | 188 | `Specialize.cpp:340` _alifSpecialize_containsOp() | none | no |
| `CONTAINS_OP_SET` | 189 | `Specialize.cpp:344` _alifSpecialize_containsOp() | none | no |
| `LOAD_CONST_IMMORTAL` | 207 | `Specialize.cpp:74` _alifCode_quicken() | rust | no |
| `RESUME_CHECK` | 212 | `AlifCore_OpcodeMetaData.h:383` () | rust | no |
| `MIN_INSTRUMENTED_OPCODE` | 237 | `Specialize.cpp:138` set_opcode() | none | no |
| `INSTRUMENTED_CALL_KW` | 241 | `AlifCore_OpcodeMetaData.h:1259` () | none | no |
| `INSTRUMENTED_CALL_FUNCTION_EX` | 242 | `AlifCore_OpcodeMetaData.h:1260` () | none | no |
| `INSTRUMENTED_INSTRUCTION` | 243 | `AlifCore_OpcodeMetaData.h:1261` () | none | no |
| `INSTRUMENTED_CALL` | 252 | `AlifCore_OpcodeMetaData.h:1270` () | none | no |
| `INSTRUMENTED_LINE` | 254 | `AlifCore_OpcodeMetaData.h:1272` () | none | no |
| `ENTER_EXECUTOR` | 255 | `AlifCore_OpcodeMetaData.h:1273` () | none | no |
| `JUMP` | 256 | `Codegen.cpp:1979` codegen_for() | none | no |
| `JUMP_IF_FALSE` | 257 | `Codegen.cpp:3153` codegen_boolOp() | none | no |
| `JUMP_IF_TRUE` | 258 | `Codegen.cpp:3155` codegen_boolOp() | none | no |
| `JUMP_NO_INTERRUPT` | 259 | `Codegen.cpp:484` codegen_addYieldFrom() | none | no |
| `LOAD_CLOSURE` | 260 | `Codegen.cpp:819` codegen_makeClosure() | none | no |
| `POP_BLOCK` | 261 | `Codegen.cpp:482` codegen_addYieldFrom() | none | no |
| `SETUP_CLEANUP` | 262 | `Codegen.cpp:1081` codegen_wrapInStopIterationHandler() | none | no |
| `SETUP_FINALLY` | 263 | `Codegen.cpp:480` codegen_addYieldFrom() | none | no |
| `SETUP_WITH` | 264 | `Codegen.cpp:4842` codegen_with() | none | no |
| `STORE_FAST_MAYBE_NULL` | 265 | `Codegen.cpp:4443` restoreInlined_comprehensionLocals() | none | no |

## Never executed: the 53 that lose their second opinion

These are dispatched by no loop on this corpus. When the C++ loop is deleted they keep one
implementation and no second opinion to disagree with it - that is the cost line of the deletion,
not the line count.

| opcode | id | emitted by |
|---|---|---|
| `CACHE` | 0 | `AlifAssemble.cpp:345` write_instr() |
| `BINARY_SLICE` | 1 | `Codegen.cpp:5080` codegen_augAssign() |
| `BINARY_OP_INPLACE_ADD_UNICODE` | 3 | `Specialize.cpp:269` _alifSpecialize_binaryOp() |
| `CHECK_EG_MATCH` | 4 | `Codegen.cpp:2527` codegen_tryStarExcept() |
| `CLEANUP_THROW` | 6 | `Codegen.cpp:487` codegen_addYieldFrom() |
| `END_ASYNC_FOR` | 8 | `Codegen.cpp:4339` codegen_asyncComprehensionGenerator() |
| `END_FOR` | 9 | `Codegen.cpp:1982` codegen_for() |
| `END_SEND` | 10 | `Codegen.cpp:490` codegen_addYieldFrom() |
| `GET_AITER` | 14 | `Codegen.cpp:4270` codegen_asyncComprehensionGenerator() |
| `GET_ANEXT` | 15 | `Codegen.cpp:4281` codegen_asyncComprehensionGenerator() |
| `GET_YIELD_FROM_ITER` | 19 | `Codegen.cpp:4956` codegen_visitExpr() |
| `STORE_SLICE` | 35 | `Codegen.cpp:5117` codegen_augAssign() |
| `BUILD_SLICE` | 46 | `Codegen.cpp:5339` codegen_slice() |
| `CALL_INTRINSIC_2` | 52 | `Codegen.cpp:1145` codegen_typeParams() |
| `CONVERT_VALUE` | 56 | `Codegen.cpp:3907` codegen_formattedValue() |
| `DELETE_ATTR` | 59 | `Codegen.cpp:5004` codegen_visitExpr() |
| `DELETE_DEREF` | 60 | `Codegen.cpp:3085` codegen_nameOp() |
| `DELETE_GLOBAL` | 62 | `Codegen.cpp:3111` codegen_nameOp() |
| `DICT_UPDATE` | 65 | `Codegen.cpp:3413` codegen_dict() |
| `GET_AWAITABLE` | 68 | `Codegen.cpp:576` codegen_unwindFBlock() |
| `LOAD_COMMON_CONSTANT` | 78 | `Codegen.cpp:678` codegen_setupAnnotationsScope() |
| `LOAD_FROM_DICT_OR_DEREF` | 85 | `Codegen.cpp:3067` codegen_nameOp() |
| `LOAD_FROM_DICT_OR_GLOBALS` | 86 | `Codegen.cpp:3100` codegen_nameOp() |
| `MAP_ADD` | 93 | `Codegen.cpp:3389` codegen_subDict() |
| `MATCH_CLASS` | 94 | `AlifCore_OpcodeMetaData.h:1112` () |
| `SEND` | 101 | `Codegen.cpp:478` codegen_addYieldFrom() |
| `UNPACK_EX` | 113 | `Codegen.cpp:3287` unpack_helper() |
| `BINARY_OP_ADD_FLOAT` | 150 | `Specialize.cpp:280` _alifSpecialize_binaryOp() |
| `BINARY_OP_ADD_INT` | 151 | `Specialize.cpp:276` _alifSpecialize_binaryOp() |
| `BINARY_OP_ADD_UNICODE` | 152 | `Specialize.cpp:272` _alifSpecialize_binaryOp() |
| `BINARY_OP_MULTIPLY_FLOAT` | 153 | `Specialize.cpp:294` _alifSpecialize_binaryOp() |
| `BINARY_OP_MULTIPLY_INT` | 154 | `Specialize.cpp:290` _alifSpecialize_binaryOp() |
| `BINARY_OP_SUBTRACT_FLOAT` | 155 | `Specialize.cpp:308` _alifSpecialize_binaryOp() |
| `BINARY_OP_SUBTRACT_INT` | 156 | `Specialize.cpp:304` _alifSpecialize_binaryOp() |
| `CONTAINS_OP_DICT` | 188 | `Specialize.cpp:340` _alifSpecialize_containsOp() |
| `CONTAINS_OP_SET` | 189 | `Specialize.cpp:344` _alifSpecialize_containsOp() |
| `MIN_INSTRUMENTED_OPCODE` | 237 | `Specialize.cpp:138` set_opcode() |
| `INSTRUMENTED_CALL_KW` | 241 | `AlifCore_OpcodeMetaData.h:1259` () |
| `INSTRUMENTED_CALL_FUNCTION_EX` | 242 | `AlifCore_OpcodeMetaData.h:1260` () |
| `INSTRUMENTED_INSTRUCTION` | 243 | `AlifCore_OpcodeMetaData.h:1261` () |
| `INSTRUMENTED_CALL` | 252 | `AlifCore_OpcodeMetaData.h:1270` () |
| `INSTRUMENTED_LINE` | 254 | `AlifCore_OpcodeMetaData.h:1272` () |
| `ENTER_EXECUTOR` | 255 | `AlifCore_OpcodeMetaData.h:1273` () |
| `JUMP` | 256 | `Codegen.cpp:1979` codegen_for() |
| `JUMP_IF_FALSE` | 257 | `Codegen.cpp:3153` codegen_boolOp() |
| `JUMP_IF_TRUE` | 258 | `Codegen.cpp:3155` codegen_boolOp() |
| `JUMP_NO_INTERRUPT` | 259 | `Codegen.cpp:484` codegen_addYieldFrom() |
| `LOAD_CLOSURE` | 260 | `Codegen.cpp:819` codegen_makeClosure() |
| `POP_BLOCK` | 261 | `Codegen.cpp:482` codegen_addYieldFrom() |
| `SETUP_CLEANUP` | 262 | `Codegen.cpp:1081` codegen_wrapInStopIterationHandler() |
| `SETUP_FINALLY` | 263 | `Codegen.cpp:480` codegen_addYieldFrom() |
| `SETUP_WITH` | 264 | `Codegen.cpp:4842` codegen_with() |
| `STORE_FAST_MAYBE_NULL` | 265 | `Codegen.cpp:4443` restoreInlined_comprehensionLocals() |
