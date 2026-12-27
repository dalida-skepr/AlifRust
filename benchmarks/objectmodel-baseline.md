# Object model: the boundary to port (baseline before the stage)

The eval loop already runs every instruction in Rust, but every operation on an
object still goes through a bridge into C++. This file records that boundary
before anything in it changes, so the stage has a number to move and a list to
work through.

The rule from AGENTS.md applies: whatever Alif can express is written in Alif,
whatever it cannot goes to Rust, and C++ stays only as the reference
implementation to compare against.

## Measurement

- 101 bridges in `rust-port/eval/bridges.cpp`, calling 75 distinct C++ functions.
- 12 of the bridges call more than one C++ function.
- The loop itself touches no object internals directly: every object operation
  goes through one of these bridges, which makes them the single switch point.

## What is bridged, by area

### other (22 C functions)
`_alifCheck_argsIterable`, `_alifDict_fromItems`, `_alifDict_mergeEx`, `_alifFunction_setVersion`, `_alifGen_getGeneratorFromFrame`, `_alifList_extend`, `_alifList_fromStackRefSteal`, `_alifObject_getMethod`, `_alifObject_lookupSpecialMethod`, `_alifStack_unpackDict`, `_alifStack_unpackDictFree`, `_alifStack_unpackDictFreeNoDecRef`, `_alifThreadState_popFrame`, `_alifTuple_fromStackRefSteal`, `alifCell_getRef`, `alifCell_new`, `alifCell_setTakeRef`, `alifMapping_getOptionalItem`, `alifMem_dataAlloc`, `alifMem_dataFree`, `alifTraceBack_here`, `alifUStr_joinArray`

### frames and call machinery (14 C functions)
`_alifEval_frameClearAndPop`, `_alifEval_framePushAndInit`, `_alifEval_getExecutableCode`, `_alifEval_importFrom`, `_alifEval_importName`, `_alifEval_loadGlobalStackRef`, `_alifEval_loadName`, `_alifEval_unpackIterableStackRef`, `_alifFrame_copy`, `_alifFrame_getBytecode`, `_alifFrame_getCode`, `_alifFrame_getFrameObject`, `_alifFrame_isIncomplete`, `_alifFrame_stackBase`

### object protocol (11 C functions)
`alifObject_call`, `alifObject_delItem`, `alifObject_format`, `alifObject_getAttr`, `alifObject_getItem`, `alifObject_getIter`, `alifObject_isTrue`, `alifObject_richCompare`, `alifObject_setAttr`, `alifObject_setItem`, `alifObject_vectorCall`

### errors and exceptions (6 C functions)
`_alifErr_clear`, `_alifErr_exceptionMatches`, `_alifErr_format`, `_alifErr_getRaisedException`, `_alifErr_occurred`, `_alifErr_setString`

### sequences (4 C functions)
`alifList_appendTakeRef`, `alifSequence_check`, `alifSequence_contains`, `alifSequence_tuple`

### interpreter internals (4 C functions)
`_alif_enterRecursiveCallThread`, `_alif_instrument`, `_alif_leaveRecursiveCallAlif`, `_alif_makeCoro`

### thread state and atomics (3 C functions)
`alifAtomic_loadUintptrAcquire`, `alifAtomic_loadUintptrRelaxed`, `alifAtomic_storeUint8Relaxed`

### stack refs (3 C functions)
`_alifStackRef_fromAlifObjectSteal`, `alifStackRef_asAlifObjectBorrow`, `alifStackRef_asAlifObjectSteal`

### numbers (3 C functions)
`alifLong_fromLong`, `alifNumber_invert`, `alifNumber_negative`

### maps and sets (3 C functions)
`alifDict_setItem`, `alifSet_add`, `alifSet_new`

### slices (1 C functions)
`_alifBuildSlice_consumeRefs`

### functions (1 C functions)
`alifFunction_new`

total C functions bridged: 75
bridges: 101

## Order of work

1. **Object protocol (11 functions).** `alifObject_getAttr`, `getItem`, `setItem`,
   `richCompare`, `isTrue`, `call`, `vectorCall`, `format`, `getIter`, `delItem`,
   `setAttr`. This is the hot path of every program: every index, every attribute,
   every comparison and every call goes through it.
2. **Numbers (3).** `alifLong_fromLong`, `alifNumber_negative`, `alifNumber_invert`.
   Alif's integers are real C++ objects, so moving them means porting `AlifLong`
   itself - which is the right first object to write in Alif, since nearly all
   arithmetic goes through it.
3. **Sequences, maps and sets (7).** `alifList_appendTakeRef`, the `alifSequence_*`
   helpers, `alifDict_setItem`, `alifSet_new`, `alifSet_add`.
4. **Strings and formatting (2).** `alifObject_format` and `alifUStr_joinArray`;
   Arabic f-string formatting depends on both.
5. **Errors (6).** The `_alifErr_*` family: raising, matching and formatting.
6. **Frames and call machinery (14).** Last, because the loop depends on it today
   for every call and every return.

## How each step is gated

- Its own flag, with the old path still reachable, as in the previous stages.
- `benchmarks/eval/check.sh`, both phases: 30 programs, byte-identical output.
- The six benchmarks in `benchmarks/`, best of three in one session on an idle
  machine, compared against `benchmarks/eval-baseline.md` (about 190M opcodes/s).
- Every finished part lands with a runnable test (program plus expected output)
  in `tests/`.
