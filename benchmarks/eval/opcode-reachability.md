# Eval opcode reachability, measured

Three states, and each means something different at a gate. Two sources that must agree: whether the
tree can emit the opcode at all (a real reference in `source/AlifCore/Objects/*.cpp` outside
`AlifEval.cpp`, or a quickening rename in `AlifCore_OpcodeMetaData.h`), and whether any program in this
repository executed it, counted by the Rust loop itself with `ALIF_RUST_COUNT=1 ALIF_RUST_COUNT_ALL=1`
over the whole corpus (268 programs).

| state | handlers | what a green gate proves |
|---|---|---|
| emitted and executed | 45 | equivalence: a program reaches it and the output matches the C++ binary |
| emitted, not reached by any program here | 55 | existence only: the handler builds and never runs |
| executed with no emitter in this tree | 1 | equivalence, but the bytecode comes from a frozen module |

Re-measure with `rust-port/eval/tools/opcodes-reached.sh <program> [ids...]`. Emission is settled from
the generator, never from a run: the first version of this table called five opcodes unemittable
because it only searched `Codegen.cpp`, and the metadata's quickening table is an emitter too.

## Emitted and executed

| opcode | id | C++ lines | first emitter | executions in corpus |
|---|---|---|---|---|
| `BINARY_OP` | 42 | 41 | `Codegen.cpp:3017` | 162105079 |
| `LOAD_FAST` | 81 | 9 | `Codegen.cpp:673` | 147485757 |
| `LOAD_FAST_LOAD_FAST` | 84 | 15 | `FlowGraph.cpp:1603` | 147090249 |
| `BINARY_SUBSCR` | 2 | 41 | `Codegen.cpp:5086` | 111054273 |
| `STORE_FAST` | 107 | 9 | `Codegen.cpp:3091` | 110568496 |
| `JUMP_BACKWARD` | 72 | 50 | `AlifAssemble.cpp:645` | 82216606 |
| `LOAD_SMALL_INT` | 89 | 10 | `Codegen.cpp:289` | 80578567 |
| `FOR_ITER` | 67 | 57 | `Codegen.cpp:1968` | 68465447 |
| `POP_JUMP_IF_FALSE` | 95 | 12 | `Codegen.cpp:677` | 56824162 |
| `COMPARE_OP` | 54 | 53 | `Codegen.cpp:675` | 53732764 |
| `LOAD_NAME` | 88 | 14 | `Codegen.cpp:3120` | 32883371 |
| `STORE_SUBSCR` | 36 | 41 | `Codegen.cpp:5122` | 24321594 |
| `STORE_NAME` | 111 | 31 | `Codegen.cpp:3122` | 22004671 |
| `CALL` | 49 | 145 | `ASTOpt.cpp:592` | 15661842 |
| `FORMAT_SIMPLE` | 12 | 23 | `Codegen.cpp:3915` | 15160216 |
| `LOAD_ATTR` | 77 | 62 | `Codegen.cpp:364` | 11310452 |
| `TO_BOOL` | 37 | 36 | `Codegen.cpp:1823` | 11139419 |
| `POP_JUMP_IF_TRUE` | 98 | 12 | `Codegen.cpp:1829` | 8104208 |
| `LOAD_GLOBAL` | 87 | 37 | `Codegen.cpp:3107` | 6869009 |
| `LOAD_CONST_IMMORTAL` | 207 | 11 | `Specialize.cpp:74` | 5495011 |
| `POP_TOP` | 29 | 9 | `Codegen.cpp:532` | 4132319 |
| `GET_ITER` | 16 | 16 | `Codegen.cpp:1965` | 3630578 |
| `RETURN_VALUE` | 33 | 21 | `Codegen.cpp:1088` | 2247288 |
| `RESUME_CHECK` | 212 | 11 | `quickened from RESUME` | 2198770 |
| `LIST_APPEND` | 75 | 13 | `Codegen.cpp:2588` | 1708334 |
| `POP_JUMP_IF_NOT_NONE` | 97 | 29 | `Codegen.cpp:2614` | 148552 |
| `STORE_ATTR` | 105 | 40 | `Codegen.cpp:5001` | 138165 |
| `STORE_FAST_LOAD_FAST` | 108 | 14 | `FlowGraph.cpp:1609` | 125052 |
| `NOP` | 27 | 5 | `Codegen.cpp:1973` | 104348 |
| `PUSH_NULL` | 31 | 9 | `Codegen.cpp:1392` | 98065 |
| `SWAP` | 112 | 15 | `Codegen.cpp:530` | 69017 |
| `LOAD_CONST` | 79 | 10 | `Codegen.cpp:297` | 58213 |
| `RESUME` | 149 | 63 | `CodeObject.cpp:355` | 32148 |
| `MAKE_FUNCTION` | 23 | 19 | `Codegen.cpp:831` | 12690 |
| `JUMP_FORWARD` | 74 | 6 | `AlifAssemble.cpp:645` | 8000 |
| `LOAD_DEREF` | 80 | 17 | `Codegen.cpp:819` | 6768 |
| `BUILD_LIST` | 43 | 16 | `Codegen.cpp:2522` | 6165 |
| `YIELD_VALUE` | 115 | 26 | `Codegen.cpp:481` | 3384 |
| `COPY_FREE_VARS` | 58 | 14 | `FlowGraph.cpp:2260` | 1974 |
| `RETURN_GENERATOR` | 32 | 27 | `FlowGraph.cpp:2212` | 1974 |
| `BINARY_SLICE` | 1 | 45 | `Codegen.cpp:5080` | 1628 |
| `LOAD_FAST_AND_CLEAR` | 82 | 11 | `Codegen.cpp:4376` | 777 |
| `BUILD_MAP` | 44 | 33 | `Codegen.cpp:905` | 523 |
| `CONTAINS_OP` | 55 | 41 | `Codegen.cpp:1749` | 292 |
| `DELETE_SUBSCR` | 7 | 18 | `Codegen.cpp:5276` | 250 |

## Emitted, not reached by any program here

The tree can emit these and no program in `tests/`, `examples/`, `benchmarks/` or `rust-port/repro/`
reaches them, so the gate can only show that the handler exists.

| opcode | id | C++ lines | first emitter |
|---|---|---|---|
| `BINARY_OP_ADD_FLOAT` | 150 | 32 | `Specialize.cpp:280` |
| `BINARY_OP_ADD_INT` | 151 | 32 | `Specialize.cpp:276` |
| `BINARY_OP_ADD_UNICODE` | 152 | 31 | `Specialize.cpp:272` |
| `BINARY_OP_INPLACE_ADD_UNICODE` | 3 | 45 | `Specialize.cpp:269` |
| `BINARY_OP_MULTIPLY_FLOAT` | 153 | 32 | `Specialize.cpp:294` |
| `BINARY_OP_MULTIPLY_INT` | 154 | 31 | `Specialize.cpp:290` |
| `BINARY_OP_SUBTRACT_FLOAT` | 155 | 32 | `Specialize.cpp:308` |
| `BINARY_OP_SUBTRACT_INT` | 156 | 33 | `Specialize.cpp:304` |
| `BUILD_SET` | 45 | 39 | `Codegen.cpp:3360` |
| `BUILD_STRING` | 47 | 30 | `Codegen.cpp:3875` |
| `BUILD_TUPLE` | 48 | 16 | `Codegen.cpp:827` |
| `CACHE` | 0 | 7 | `AlifAssemble.cpp:345` |
| `CALL_FUNCTION_EX` | 50 | 146 | `Codegen.cpp:4076` |
| `CALL_INTRINSIC_1` | 51 | 15 | `Codegen.cpp:1090` |
| `CALL_KW` | 53 | 145 | `Codegen.cpp:3807` |
| `CHECK_EG_MATCH` | 4 | 42 | `Codegen.cpp:2527` |
| `CHECK_EXC_MATCH` | 5 | 25 | `Codegen.cpp:2345` |
| `CLEANUP_THROW` | 6 | 34 | `Codegen.cpp:487` |
| `CONTAINS_OP_DICT` | 188 | 25 | `Specialize.cpp:340` |
| `CONTAINS_OP_SET` | 189 | 26 | `Specialize.cpp:344` |
| `COPY` | 57 | 11 | `Codegen.cpp:504` |
| `DELETE_FAST` | 61 | 17 | `Codegen.cpp:3092` |
| `DELETE_NAME` | 63 | 27 | `Codegen.cpp:3123` |
| `DICT_MERGE` | 64 | 26 | `Codegen.cpp:4051` |
| `END_ASYNC_FOR` | 8 | 26 | `Codegen.cpp:4339` |
| `END_FOR` | 9 | 9 | `Codegen.cpp:1986` |
| `END_SEND` | 10 | 14 | `Codegen.cpp:490` |
| `EXTENDED_ARG` | 66 | 8 | `AlifAssemble.cpp:322` |
| `FORMAT_WITH_SPEC` | 13 | 19 | `Codegen.cpp:3912` |
| `IMPORT_FROM` | 69 | 16 | `Codegen.cpp:2678` |
| `IMPORT_NAME` | 70 | 22 | `Codegen.cpp:2723` |
| `IS_OP` | 71 | 20 | `Codegen.cpp:1743` |
| `JUMP_BACKWARD_NO_INTERRUPT` | 73 | 6 | `AlifAssemble.cpp:649` |
| `LIST_EXTEND` | 76 | 33 | `Codegen.cpp:3323` |
| `LOAD_BUILD_CLASS` | 21 | 21 | `Codegen.cpp:1495` |
| `LOAD_FAST_CHECK` | 83 | 19 | `FlowGraph.cpp:1663` |
| `LOAD_LOCALS` | 22 | 17 | `Codegen.cpp:1438` |
| `LOAD_SPECIAL` | 90 | 33 | `Codegen.cpp:4837` |
| `LOAD_SUPER_ATTR` | 91 | 94 | `Codegen.cpp:372` |
| `MAKE_CELL` | 92 | 13 | `Codegen.cpp:4379` |
| `POP_EXCEPT` | 28 | 14 | `Codegen.cpp:505` |
| `POP_JUMP_IF_NONE` | 96 | 30 | `Codegen.cpp:2529` |
| `PUSH_EXC_INFO` | 30 | 21 | `Codegen.cpp:2201` |
| `RAISE_VARARGS` | 99 | 20 | `Codegen.cpp:679` |
| `RERAISE` | 100 | 34 | `Codegen.cpp:506` |
| `SET_ADD` | 102 | 17 | `Codegen.cpp:3192` |
| `SET_FUNCTION_ATTRIBUTE` | 103 | 18 | `Codegen.cpp:834` |
| `SET_UPDATE` | 104 | 16 | `Codegen.cpp:3360` |
| `STORE_DEREF` | 106 | 12 | `Codegen.cpp:1443` |
| `STORE_FAST_STORE_FAST` | 109 | 15 | `FlowGraph.cpp:1612` |
| `STORE_GLOBAL` | 110 | 14 | `Codegen.cpp:3110` |
| `UNARY_NEGATIVE` | 39 | 15 | `Codegen.cpp:2961` |
| `UNARY_NOT` | 40 | 11 | `Codegen.cpp:4914` |
| `UNPACK_SEQUENCE` | 114 | 36 | `Codegen.cpp:1103` |
| `WITH_EXCEPT_START` | 41 | 36 | `Codegen.cpp:4883` |

## Executed with no emitter in this tree

| opcode | id | C++ lines | executions | note |
|---|---|---|---|---|
| `INTERPRETER_EXIT` | 20 | 12 | 15228 | reached from frozen-module bytecode, not from this compiler |
