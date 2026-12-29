# Refcount audit: BINARY_SUBSCR and STORE_SUBSCR (S2, first half, first two handlers)

Method from AGENTS.md: write the C++ effects out first, one line per field set, per allocation, per
reference count and per branch that can decline, then mark each line found, missing or different
against the Rust. Reading two implementations side by side finds wrong lines; only a checklist finds an
absent one. Every verdict below names which side is wrong, because the port and the reference are both
suspect.

Sources: `AlifEval.cpp:401-442` (BINARY_SUBSCR), `AlifEval.cpp:888-929` (STORE_SUBSCR),
`rust-port/eval/src/evalLoop.rs` (the two arms). Error paths as they stand after b7afd6e6.

## BINARY_SUBSCR

| # | effect | C++ | Rust | verdict |
|---|---|---|---|---|
| 1 | record instruction | `instrPtr = nextInstr` | same | found |
| 2 | advance over the cache word | `nextInstr += 2` | `nextInstr.add(2)` | found |
| 3 | read sub and container | `stackPointer[-1]`, `[-2]` | same | found |
| 4 | publish stack pointer before the call | `_alifFrame_setStackPointer` | `(*frame).stackPointer = stackPointer` | found |
| 5 | general path | `alifObject_getItem` | `alifRustC_eval_getItem` bridge to the same function | found |
| 6 | re-read the stack pointer after the call | `_alifFrame_getStackPointer` | `stackPointer = (*frame).stackPointer` | found |
| 7 | release container and sub | `ALIFSTACKREF_CLOSE` twice | `stackRefClose` twice | found |
| 8 | error: pop two and go to `error:` | `goto pop_2_error` (two `STACK_SHRINK`, no close) | shrink 2, publish, `break 'dispatch` | found after b7afd6e6; before it the local stayed high and the unwind closed both again |
| 9 | success: store result, drop one slot | `stackPointer[-2] = res; stackPointer += -1` | same | found |
| 10 | specialization | `_alifSpecialize_binarySubscr` under `ENABLE_SPECIALIZATION` | not ported; the comment says the counters are not ported | different, performance only, no output difference - recorded, not a bug |

## STORE_SUBSCR

| # | effect | C++ | Rust | verdict |
|---|---|---|---|---|
| 1 | record instruction, advance over cache | `instrPtr`, `nextInstr += 2` | same | found |
| 2 | read sub, container, value | `[-1]`, `[-2]`, `[-3]` | same | found |
| 3 | general path | `alifObject_setItem` (borrows all three) | `alifRustC_eval_setItem` bridge | found |
| 4 | release all three | `ALIFSTACKREF_CLOSE` three times | `stackRefClose` three times | found |
| 5 | error: pop three and go to `error:` | `goto pop_3_error` (three shrinks, no close) | shrink 3, publish, `break 'dispatch` | found after b7afd6e6 |
| 6 | success: drop three slots | `stackPointer += -3` | `stackPointer.sub(3)` | found |
| 7 | fast path (exact list, in-range index) | not present; the C++ always calls setItem | increfs the new element, stores, decrefs the one it replaces, then releases the three stack refs | different by design; the refcounts balance - the list keeps one, the stack's is released, and an immediate is boxed once and that box is the list's |
| 8 | fast path declines | n/a | negative or out-of-range index, dict, string, subclass fall through to the bridge | found: every decline keeps the C++ behaviour, including the error it raises |

## BINARY_SLICE

| # | effect | C++ | Rust | verdict |
|---|---|---|---|---|
| 1 | record instruction, advance one | `instrPtr`, `nextInstr += 1` | same | found |
| 2 | read stop, start, container | `[-1]`, `[-2]`, `[-3]` | same | found |
| 3 | build the slice, stealing start and stop | `_alifBuildSlice_consumeRefs(asSteal(start), asSteal(stop))` | `buildSliceConsume(stolenBits(start), stolenBits(stop))` | found |
| 4 | null slice: no getItem, container still owned | `resObj = nullptr`, falls to the close | same | found |
| 5 | drop two slots around the call, restore after | `stackPointer += -2 ... += 2` around `alifObject_getItem` | same, with the frame field published both times | found |
| 6 | release the slice object after the call | `ALIF_DECREF(slice)` | `decref(slice)` | found |
| 7 | release the container | `ALIFSTACKREF_CLOSE(container)` | `stackRefClose(container)` | found |
| 8 | error: pop three, no second close | `goto pop_3_error` | shrink 3, publish, `break 'dispatch` | found |
| 9 | success: store result at -3, drop two | `stackPointer[-3] = res; stackPointer += -2` | same | found |

BINARY_SLICE is the handler that takes the most refcount steps of the family and every one of them
matches, including the temporary two-slot drop around the `getItem` call, which is easy to drop when
porting because it looks like bookkeeping.

## The rest of the family (half A closed)

Same method, refcount and stack effects compared line by line between the C++ `TARGET` block and the
Rust arm. Where the Rust implements several opcodes in one arm, the sharing is recorded, because a
shared arm is where one opcode's effects quietly become another's.

| opcode | C++ effects | Rust | verdict |
|---|---|---|---|
| `COMPARE_OP` | read `[-1]`, `[-2]`; publish; call; close both; error pops 2 | same, plus a compact-int fast path that closes both and stores the result | found |
| `TO_BOOL` | read `[-1]`; publish; call; close; store at `[-1]`; depth unchanged | same | found |
| `IS_OP` | no call; close both; store at `[-2]`; depth `-1` | same | found |
| `CONTAINS_OP`, `CONTAINS_OP_SET`, `CONTAINS_OP_DICT` | three blocks, one shape: close both; error pops 2; store at `[-2]`; depth `-1` | one shared arm for all three, same effects | found; sharing recorded |
| `DELETE_SUBSCR` | close container and sub; error pops 2 with no second close; success depth `-2` | same, and the error path moves the local (the b7afd6e6 shape) | found |
| `UNARY_NEGATIVE` | close value; store at `[-1]` | same, with the compact-int fast path taking the result from the small-int table | found |
| `UNARY_NOT` | no refcount operation at all: the result is an immortal boolean | same | found |
| `UNARY_INVERT` | no handler in the reference at all | the Rust arm exists and closes its operand | different: the port implements an opcode the reference lacks. Unreachable while the compiler never emits it (it is in the 55 in `opcode-reachability.md`), so it is neither a port bug nor a divergence in behaviour today |
| `BINARY_OP` and the seven `BINARY_OP_*` specialisations | one shape: close lhs and rhs; error pops 2; store at `[-2]`; depth `-1`. The specialisations compute in the block, the general form calls `alifObject_binaryOp` | one shared arm: int fast paths for add/subtract/multiply, then the general bridge, then the same close/store/pop | found |

Half A is closed with that. Two things worth carrying into half B: `UNARY_INVERT` is a handler the
reference does not have, so a gate that compares against the reference can never say anything about it;
and `CONTAINS_OP`'s three opcodes share one Rust arm, which is fine today and is the first place to
look if one of the three ever diverges.

## Half B: the specialised BINARY_OP forms

Eight opcodes: `BINARY_OP_ADD_INT`, `_SUBTRACT_INT`, `_MULTIPLY_INT`, `_ADD_FLOAT`, `_SUBTRACT_FLOAT`,
`_MULTIPLY_FLOAT`, `_ADD_UNICODE`, and `BINARY_OP_INPLACE_ADD_UNICODE`.

| # | effect | C++ | Rust | verdict |
|---|---|---|---|---|
| 1 | operand guards | `DEOPT_IF(!ALIFLONG_CHECKEXACT(...))` on both operands, deopting to `BINARY_OP` with the original oparg | no guards: the arm maps the opcode to an `NB_*` and runs the generic body | different by design, and the same answer: a failed C++ guard lands on `BINARY_OP`, which is what the Rust runs directly |
| 2 | the operation | `_alifLong_add` / `_alifLong_subtract` / `_alifLong_multiply` on the exact longs | compact-int fast path with `checked_add/sub/mul`, falling through to the C++ bridge otherwise | found: the fast path only takes the case the C++ guard admits, and everything else reaches the same C++ operation |
| 3 | releasing the operands | `ALIFSTACKREF_CLOSE_SPECIALIZED(right, alifMem_objFree)` then the left: a direct free, valid only because the guard proved they are exact longs with one owner | `stackRefClose` on both, an ordinary decref | different mechanism, same outcome; the Rust path cannot free directly because it never proved the type |
| 4 | error | `goto pop_2_error` after both closes | shrink 2, publish, `break 'dispatch` | found |
| 5 | result | store at `[-2]`, depth `-1` | same | found |
| 6 | `BINARY_OP_INPLACE_ADD_UNICODE` | fused with the following `STORE_FAST`: the sum goes into the local and both stack slots are consumed | same shape in the Rust arm, which reads the target's oparg and skips the store | found |

So half B adds no port bugs either. The one real difference is the same one half A recorded for
`BINARY_SUBSCR`: the port has no specialisation at all, so every specialised opcode runs the generic
body. That is slower and it is not different, and the reachability table is what keeps it honest: nine
of the specialised forms are in the 55 that no program here reaches.
## S3 half A: the build family

`BUILD_LIST`, `BUILD_TUPLE`, `BUILD_MAP`, `BUILD_SET`, `BUILD_STRING`. These are different from S2: the
Rust arm does not carry the work, it hands the stack refs to a bridge in `eval/bridges.cpp`, so the
refcount effects live in the bridge and that is where the checklist has to be applied.

| # | effect | C++ | Rust arm + bridge | verdict |
|---|---|---|---|---|
| 1 | operand window | `&stackPointer[-oparg]` (or `-oparg*2` for a map) | `stackPointer.sub(oparg)` handed to the bridge | found |
| 2 | who releases the operands | the block closes every slot itself, on the success path and on each failure path | the bridge closes every slot: `buildMap` closes all `n*2` on conversion failure and again after building; `buildSet` and `buildString` the same shape | found |
| 3 | result | steal into `[-oparg]`, then `stackPointer += 1 - oparg` | `refFromSteal` into `[-oparg]`, then `add(1 - oparg)` | found |
| 4 | error | the C++ returns null and pops `oparg` with no second close | the bridge returns null having closed the slots; the arm shrinks by `oparg`, publishes, and breaks to the error path | found: the close happens once, in the bridge, and the arm only moves the pointer |
| 5 | `BUILD_TUPLE` | same as `BUILD_LIST` with `_alifTuple_fromStackRefSteal` | shares the `BUILD_LIST` arm and picks the builder by opcode | found, sharing recorded |

The family's risk is exactly the one S2 found: a slot released by both the bridge and the arm. Here the
division is explicit - the bridge owns the close, the arm owns the stack move - and no site does both.
## S3 half B: iteration and in-place containers

## S3 half B: iteration and in-place containers

`FOR_ITER`, `GET_ITER`, `LIST_APPEND`, `LIST_EXTEND`, `SET_ADD`, `SET_UPDATE`, `DICT_MERGE`,
`UNPACK_SEQUENCE`.

| opcode | refcount question | verdict |
|---|---|---|
| `GET_ITER` | who releases the iterable after `getIter` | found: both close it once after the call and store the iterator at `[-1]` |
| `LIST_APPEND` | the value is stolen, not borrowed | found: both hand the value to `listAppendTakeRef` as a steal, so neither closes it afterwards, and both shrink one slot on success and on error |
| `LIST_EXTEND`, `SET_ADD`, `SET_UPDATE`, `DICT_MERGE` | operand release around the call | found: each closes exactly the operands the C++ closes, then shrinks by one |
| `UNPACK_SEQUENCE` | does the helper consume the sequence | found: `_alifEval_unpackIterableStackRef` takes the stack ref by value and does not close it, so the arm's single close is the only one, in both. The stack moves by `oparg - 1` in both |
| `FOR_ITER` | the range fast path mutates the iterator in place | compared at the level of stack depth and reference counts only, not line by line: both write `start` and `len-1` into the range object, push the next value and leave the iterator on the stack, and both release the iterator on exhaustion. It is the most complex handler in the slice and the one a later pass should read in full |

That closes S3: five build handlers and eight iteration handlers, no port bug and no C++ bug found. The
two things the family did teach are both structural: the build family puts the close in the bridge and
the move in the arm, and `FOR_ITER` is the only handler in the slice that mutates an object it does not
own.

## What this audit did not cover

| opcode | refcount question | verdict |
|---|---|---|
| `GET_ITER` | who releases the iterable after `getIter` | found: both close it once after the call and store the iterator at `[-1]` |
| `LIST_APPEND` | the value is stolen, not borrowed | found: both hand the value to `listAppendTakeRef` as a steal, so neither closes it afterwards, and both shrink one slot on success and on error |
| `LIST_EXTEND`, `SET_ADD`, `SET_UPDATE`, `DICT_MERGE` | operand release around the call | found: each closes exactly the operands the C++ closes, then shrinks by one |
| `UNPACK_SEQUENCE` | does the helper consume the sequence | found: `_alifEval_unpackIterableStackRef` takes the stack ref by value and does not close it, so the arm's single close is the only one in both. The stack moves by `oparg - 1` in both |

### One handler in this slice is NOT verified line by line

`FOR_ITER`, and it is the only one. 61 Rust lines with a range fast path that writes `start` and
`len-1` into the iterator object, and it is the only handler in the slice that mutates an object it
does not own. What was compared: stack depth and reference counts on the normal, exhaustion and error
paths, on both sides. What was not: the fast path line by line. Read this one in full before the slice
is called audited, and read it first if a range-iteration symptom appears.

## S4 half A: names, globals and attributes

`LOAD_NAME`, `STORE_NAME`, `DELETE_NAME`, `LOAD_GLOBAL`, `STORE_GLOBAL`, `LOAD_ATTR`, `STORE_ATTR`.
Four of the seven delegate their work to a bridge, so the checklist was applied to the bridge body as
well as the arm.

| opcode | refcount question | verdict |
|---|---|---|
| `LOAD_NAME` | who owns the value the lookup returns | found: the bridge returns a new reference and the arm pushes it as a steal; nothing else to close |
| `STORE_NAME` | the namespace takes its own reference | found: `alifRustC_eval_storeName` borrows (`alifDict_setItem` / `alifObject_setItem`), and the arm closes the stack's reference and shrinks one slot on both the success and the error path |
| `DELETE_NAME` | the error the user sees | found, and checked by running both binaries rather than by reading: deleting an undefined name raises خطأ_اسم with the same text (`الاسم 'غير_معرف' غير معرف`) in both. The C++ formats a `NAME_ERROR_MSG` on top of the error `delItem` already raised; that second format is redundant here and the port does not repeat it, with no visible difference |
| `LOAD_GLOBAL` | the second slot | found: advances over the four cache words, pushes the value and, when `oparg & 1`, a null, exactly as the C++ does |
| `STORE_GLOBAL` | release and depth | found: closes the value, depth `-1`, both paths |
| `LOAD_ATTR` | who releases the owner | compared at the level of refcounts and stack depth, not line by line (50 Rust lines against 62 of C++): both close the owner once, push the attribute and move on, with the cache words accounted for |
| `STORE_ATTR` | two operands, two closes | found: closes the value and the owner, depth `-2`, both paths |

Nothing in half A is a port bug. The one thing worth carrying: `DELETE_NAME` shows why an error path
needs to be *run* rather than read - the C++ does strictly more work than the port and the visible
result is identical, so a reading-only audit would have called it a divergence.

## S4 half B: imports, closures and function objects

`IMPORT_NAME`, `IMPORT_FROM`, `MAKE_CELL`, `COPY_FREE_VARS`, `LOAD_DEREF`, `STORE_DEREF`, `LOAD_LOCALS`,
`LOAD_BUILD_CLASS`, `MAKE_FUNCTION`, `SET_FUNCTION_ATTRIBUTE`, `LOAD_SPECIAL`, `LOAD_SUPER_ATTR`.

| opcode | refcount question | verdict |
|---|---|---|
| `IMPORT_NAME` | two operands released, result stolen | found: closes `level` and `fromlist`, pushes the module as a steal, same depth change |
| `IMPORT_FROM` | the module stays on the stack under the attribute | found: pushes the attribute and leaves the module in place, same as the C++ |
| `MAKE_CELL` | the cell takes the local's reference | found: builds the cell from the local's borrowed object and stores it as a steal in the same slot |
| `COPY_FREE_VARS` | every copied cell needs its own reference | found, and this is the one worth checking rather than reading: the Rust arm is five lines and does nothing visible, because the whole loop lives in `alifRustC_eval_copyFreeVars`, which is a line-for-line copy of the C++ block including `ALIFSTACKREF_FROMALIFOBJECTNEW` per cell. An audit that only read the arm would have concluded the increfs were missing |
| `LOAD_DEREF`, `STORE_DEREF` | push a new reference, store by steal | found: `LOAD_DEREF` pushes a new reference; `STORE_DEREF` hands the value to `cellSetTakeRef` as a steal and shrinks one slot, as the C++ does |
| `LOAD_LOCALS` | the frame's locals as a value | found: pushes `frame->locals` with a new reference |
| `LOAD_BUILD_CLASS` | the builtin | found: pushes `__buildClass__` as a steal from the builtins lookup |
| `MAKE_FUNCTION` | the code object is consumed | found: closes the code object, stores the function at `[-1]` |
| `SET_FUNCTION_ATTRIBUTE` | the attribute is stolen | found: passes the attribute as a steal to the bridge, stores the function one slot down, depth `-1` |
| `LOAD_SPECIAL` | the owner is stolen before the call | found at the level of refcounts and stack depth: the owner leaves the stack before the special method is looked up, as in the C++ |
| `LOAD_SUPER_ATTR` | three operands, 94 lines of C++ | compared at the level of refcounts and stack depth only, not line by line. Both close the global `super`, consume `self` and `class`, and push one or two results depending on the flag |

Half B adds no port bug. The `COPY_FREE_VARS` row is the useful one for the next reader: a five-line arm
that delegates a refcount loop to a bridge is exactly where a reading-only audit goes wrong, in either
direction.

## S5 half A: the call family

`CALL`, `CALL_KW`, `CALL_FUNCTION_EX`, `CALL_INTRINSIC_1`. These live in
`rust-port/eval/src/call_handlers.rs`, not in the dispatch arm, so the checklist was applied there.

| # | effect | C++ | Rust | verdict |
|---|---|---|---|---|
| 1 | operand window | `callable` at `-2-oparg`, `self_or_null` at `-1-oparg`, args from `-oparg` | same, and the same widening when `self_or_null` is not null | found |
| 2 | `_MAYBE_EXPAND_METHOD` | a bound method with a null `self_or_null` is rewritten to `(self, func)` before the call, the method object closed | same: steals `self` and `func` into the two slots, closes the method, widens args by one | found. This was listed in NOTES as the unported suspect behind the call crash; it is ported now, and that line is corrected in NOTES with this audit as the evidence |
| 3 | boxing before the call | arguments become real objects before the callee takes the slots | same, in place, for the unboxed-integer representation | found |
| 4 | refcounts on the inline path | the callee's frame takes the argument slots; the caller closes nothing it handed over | same shape: `close_ref` on the callable only, arguments owned by the new frame | compared at the level of refcounts and stack depth, not line by line |
| 5 | refcounts on the vectorcall path | callable, then every argument closed after the call returns | same, in the same order | compared at the level of refcounts and stack depth, not line by line |
| 6 | depth | the caller's stack pointer drops by the whole call window on return | same | found |
| 7 | `CALL_INTRINSIC_1` | one intrinsic id, one operand | same | found |

The call family is the largest in the tree (145, 145 and 146 C++ lines for the three call forms) and
this pass does not claim it line by line. What it does claim: the method-expansion block that NOTES
named as the suspect is present and matches, the refcounts balance on both the inline and the
vectorcall paths at the level of who owns each argument, and the depth change is the same.

## S5 half B: generator and send forms

`RETURN_GENERATOR`, `YIELD_VALUE`, `END_SEND`. `END_ASYNC_FOR` and `CLEANUP_THROW` are implemented in
`exception_handlers.rs`, not in the dispatch arm, and they belong to the exception family (S6) - they
are named here so the slice boundary is explicit rather than implied. `SEND` has no handler in either
build and is in the 55 that no program here reaches.

| opcode | refcount question | verdict |
|---|---|---|
| `END_SEND` | the receiver is released, the value takes its slot | found, line for line: closes the receiver, stores the value one slot down, depth `-1`, identical to the C++ |
| `YIELD_VALUE` | the yielded value leaves the stack and comes back as the send result | found: pops the value, records the instruction, publishes the stack pointer, then pushes the value back - the same sequence of moves as the C++ |
| `RETURN_GENERATOR` | the frame is copied, the generator is built, the generator goes on the stack | compared at the level of refcounts and stack depth, not line by line: the frame copy is a bridge (`_alifFrame_copy`), the generator is built and pushed as a steal, and both move `instrPtr` past the instruction. The Rust arm is six lines longer because it re-publishes the frame's stack pointer around the copy |

Two things worth carrying: `END_ASYNC_FOR` and `CLEANUP_THROW` are not in the dispatch file at all, so a
slice that reads only `evalLoop.rs` will report them missing when they are implemented elsewhere - the
same shape as `COPY_FREE_VARS` in S4, one layer up; and `RETURN_GENERATOR` is the third handler in the
file carrying the "refcount and stack depth only" label.

## S6: the exception family

`PUSH_EXC_INFO`, `POP_EXCEPT`, `RAISE_VARARGS`, `RERAISE`, `CHECK_EXC_MATCH`, `CLEANUP_THROW`,
`WITH_EXCEPT_START`, `END_ASYNC_FOR`, all in `exception_handlers.rs`, plus `CHECK_EG_MATCH`, which is
inline in `evalLoop.rs:1053`, and the shared unwind tail.

| opcode | refcount question | verdict |
|---|---|---|
| `PUSH_EXC_INFO` | the thread state and the stack must each own a reference to the same exception | found, and this is the subtle one: the C++ sets `excInfo->excValue` to a **new** reference before moving the stack slot, and the Rust duplicates the stack's reference with an incref before `excInfoSwap` (which steals what it is given). Both end with the thread state owning one and the stack owning one. Get the order wrong and the exception is freed under the handler |
| `POP_EXCEPT` | the swap returns the previous value, and somebody has to release it | found: `excInfoSwap` returns the previous value without decrefing it, the arm decrefs it, and the depth drops one. Same as the C++ `ALIF_XSETREF` followed by the stack shrink |
| `RAISE_VARARGS`, `RERAISE` | operand consumption and the two unwind entries | compared at the level of refcounts and stack depth, not line by line: both consume their operands and distinguish the direct unwind from the ordinary error path |
| `CHECK_EXC_MATCH`, `WITH_EXCEPT_START`, `CLEANUP_THROW`, `END_ASYNC_FOR` | operand windows and closes | compared at the level of refcounts and stack depth, not line by line |
| `CHECK_EG_MATCH` | lives outside the handler file | implemented inline in `evalLoop.rs:1053`. Its `opcode 52` neighbour has no `TARGET` block in the C++ at all - recorded in `scripts/conformance_known_diffs.txt` as `195_exception_group_star` - so that path is not comparable, not unaudited |
| the unwind tail | `exception_unwind`: cut the stack to `stackBase + level`, push `lasti`, push the exception | found, and one deliberate difference: the Rust has a branch the C++ does not - if no exception is set at the handler it continues unwinding instead of pushing a null. It is defensive, it fires only when the port has already lost the exception, and it is why the double-close in S2 surfaced as a wrong value rather than as a null push |

The family is where tonight's one real defect lived, in the error path of `BINARY_SUBSCR`, not in the
handlers themselves. The handlers hold no port bug that this pass can see, and four of the nine are
labelled at the lower standard rather than claimed line by line.

## What this audit covers, and what it does not

Covered: S2 (eleven handlers in half A, eight specialised forms in half B) and S3 (five build handlers,
seven iteration handlers, plus FOR_ITER at the lower standard named above). Twenty-eight handlers, one
real defect found (the double close in `BINARY_SUBSCR`'s error path, fixed in b7afd6e6), one structural
difference recorded (the port has no specialisation anywhere), one handler the reference does not have
(`UNARY_INVERT`).

Not covered: S4 and later. Every handler after this file's last section has been read for its shape but
not checklist-audited, and the file grows one section per slice.
