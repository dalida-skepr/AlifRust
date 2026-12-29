# Class C: the handlers nothing executes

Permanent list. These 53 opcodes are dispatched by no loop on the 475-program corpus, measured on
d4d5688c with `rust-port/eval/tools/opcode-coverage.py`. After the C++ loop is deleted each one has a
single implementation and no second opinion: if that implementation is wrong, nothing in this tree
says so. This file is the record of that cost, and it is why the reference binary in
`reference-archive.md` is kept reproducible.

**The list shrinks only by measurement.** If a future program - in the corpus or written by hand -
starts executing one of these, that is worth noticing and worth a line here: it means a handler that
had no coverage now has some, and the entry should move out of this file with the program that
reaches it named. Do not remove an entry because it "should be covered" by some construct; run it and
look at the counter.

| opcode | id | first emitter reference |
|---|---|---|
| `CACHE` | 0 | `AlifAssemble.cpp:345` |
| `BINARY_SLICE` | 1 | `Codegen.cpp:5080` |
| `BINARY_OP_INPLACE_ADD_UNICODE` | 3 | `Specialize.cpp:269` |
| `CHECK_EG_MATCH` | 4 | `Codegen.cpp:2527` |
| `CLEANUP_THROW` | 6 | `Codegen.cpp:487` |
| `END_ASYNC_FOR` | 8 | `Codegen.cpp:4339` |
| `END_FOR` | 9 | `Codegen.cpp:1982` |
| `END_SEND` | 10 | `Codegen.cpp:490` |
| `GET_AITER` | 14 | `Codegen.cpp:4270` |
| `GET_ANEXT` | 15 | `Codegen.cpp:4281` |
| `GET_YIELD_FROM_ITER` | 19 | `Codegen.cpp:4956` |
| `STORE_SLICE` | 35 | `Codegen.cpp:5117` |
| `BUILD_SLICE` | 46 | `Codegen.cpp:5339` |
| `CALL_INTRINSIC_2` | 52 | `Codegen.cpp:1145` |
| `CONVERT_VALUE` | 56 | `Codegen.cpp:3907` |
| `DELETE_ATTR` | 59 | `Codegen.cpp:5004` |
| `DELETE_DEREF` | 60 | `Codegen.cpp:3085` |
| `DELETE_GLOBAL` | 62 | `Codegen.cpp:3111` |
| `DICT_UPDATE` | 65 | `Codegen.cpp:3413` |
| `GET_AWAITABLE` | 68 | `Codegen.cpp:576` |
| `LOAD_COMMON_CONSTANT` | 78 | `Codegen.cpp:678` |
| `LOAD_FROM_DICT_OR_DEREF` | 85 | `Codegen.cpp:3067` |
| `LOAD_FROM_DICT_OR_GLOBALS` | 86 | `Codegen.cpp:3100` |
| `MAP_ADD` | 93 | `Codegen.cpp:3389` |
| `MATCH_CLASS` | 94 | - |
| `SEND` | 101 | `Codegen.cpp:478` |
| `UNPACK_EX` | 113 | `Codegen.cpp:3287` |
| `BINARY_OP_ADD_FLOAT` | 150 | `Specialize.cpp:280` |
| `BINARY_OP_ADD_INT` | 151 | `Specialize.cpp:276` |
| `BINARY_OP_ADD_UNICODE` | 152 | `Specialize.cpp:272` |
| `BINARY_OP_MULTIPLY_FLOAT` | 153 | `Specialize.cpp:294` |
| `BINARY_OP_MULTIPLY_INT` | 154 | `Specialize.cpp:290` |
| `BINARY_OP_SUBTRACT_FLOAT` | 155 | `Specialize.cpp:308` |
| `BINARY_OP_SUBTRACT_INT` | 156 | `Specialize.cpp:304` |
| `CONTAINS_OP_DICT` | 188 | `Specialize.cpp:340` |
| `CONTAINS_OP_SET` | 189 | `Specialize.cpp:344` |
| `MIN_INSTRUMENTED_OPCODE` | 237 | `Specialize.cpp:138` |
| `INSTRUMENTED_CALL_KW` | 241 | - |
| `INSTRUMENTED_CALL_FUNCTION_EX` | 242 | - |
| `INSTRUMENTED_INSTRUCTION` | 243 | - |
| `INSTRUMENTED_CALL` | 252 | - |
| `INSTRUMENTED_LINE` | 254 | - |
| `ENTER_EXECUTOR` | 255 | - |
| `JUMP` | 256 | `Codegen.cpp:1979` |
| `JUMP_IF_FALSE` | 257 | `Codegen.cpp:3153` |
| `JUMP_IF_TRUE` | 258 | `Codegen.cpp:3155` |
| `JUMP_NO_INTERRUPT` | 259 | `Codegen.cpp:484` |
| `LOAD_CLOSURE` | 260 | `Codegen.cpp:819` |
| `POP_BLOCK` | 261 | `Codegen.cpp:482` |
| `SETUP_CLEANUP` | 262 | `Codegen.cpp:1081` |
| `SETUP_FINALLY` | 263 | `Codegen.cpp:480` |
| `SETUP_WITH` | 264 | `Codegen.cpp:4842` |
| `STORE_FAST_MAYBE_NULL` | 265 | `Codegen.cpp:4443` |
