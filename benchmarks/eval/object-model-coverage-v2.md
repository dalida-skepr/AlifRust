# Object-model coverage, re-measured against the current corpus

The map in `object-model-coverage.md` was measured against 474 programs. The corpus has grown since,
so the ratios were stale. This is the same instrument - counters, startup baseline subtracted - run
again over 571 programs (every `.alif` under `tests/` that has an `.expected`), on 65046068's tree
with the slice port live.

## The twelve files, one characteristic function each

| file | function | startup baseline | programs above baseline |
|---|---|---|---|
| `DictObject.cpp` | `alifDict_setItem` | 2,311 | 570 |
| `UStrObject.cpp` | `alifUStr_richCompare` | 521 | 464 |
| `SetObject.cpp` | `alifSet_discard` | 182 | 402 |
| `AlifObject.cpp` | `alifObject_setAttr` | 265 | 154 |
| `ModuleObject.cpp` | `alifModule_execDef` | 4 | 28 |
| `ListObject.cpp` | `alifList_getItem` | 0 | 14 |
| `TypeObject.cpp` | `alifType_fromMetaclass` | 18 | 12 |
| `LongObject.cpp` | `alifLong_fromString` | 0 | 12 |
| `FloatObject.cpp` | `alifFloat_fromString` | 0 | 7 |
| `TupleObject.cpp` | `alifTuple_getItem` | 0 | 0 |
| `BytesObject.cpp` | `alifBytes_repr` | 0 | 0 |
| `SliceObject.cpp` | `alifSlice_adjustIndices` | 0 | 0 |

Two rows need reading carefully. `TupleObject` and `BytesObject` at zero are not "no coverage": they
are "this particular function is not on the corpus's path", and the census below shows what is.
`SliceObject` at zero is a third thing and it is good news: the C++ `alifSlice_adjustIndices` is not
called any more because the Rust port owns it, which is an independent confirmation that the port is
live - a different instrument from the sabotage test, saying the same thing.

## Census of the three smallest families, every exported function

| file | lines | functions | reached by a program | counts |
|---|---|---|---|---|
| `TupleObject.cpp` | 605 | 5 | 4 | pack 305, new 271, getSlice 15, size 1 |
| `FloatObject.cpp` | 1,088 | 6 | 3 | fromDouble 115, asDouble 33, fromString 7 |
| `ListObject.cpp` | 2,458 | 11 | 8 | append 570, new 541, setSlice 234, asTuple 130, size 129, sort 129, getItem 14, setItem 7 |

Unmeasured surface by function: Tuple 1 of 5, List 3 of 11, Float 3 of 6.

## The pick: TupleObject

605 lines, five functions, four of them reached by programs, and one - `alifTuple_getItem` - reached
by nothing. That last fact is worth the slice on its own: a tuple is subscripted by every program that
sorts or unpacks one, so if `alifTuple_getItem` is never called, something else is answering `t[i]`,
and nobody has looked at which.

It also has the property SliceObject had: zero startup baseline on the functions that matter, so a
program that reaches a tuple function meant to use one.

## What moves, and what does not

- Moves: `alifTuple_new`, `alifTuple_pack`, `alifTuple_getSlice`, `alifTuple_size`.
- Does not move: `alifTuple_getItem` (no program reaches it - it needs a corpus program first, from
  the corpus lane, before it can be gated), the tuple type object, and the freelist.
- The audit comes first, as with slice: tuple packing has an ownership asymmetry between "take these
  references" and "borrow them" that the port must keep.

## The two constraints that shape it

The crash families are out of scope: float division by zero and list concatenation with a non-list on
the right are pre-existing reference segfaults, pinned as known crashes with no `.expected`. They are
a design call (error versus IEEE inf), not a port question, and a slice must not quietly decide them.

The language has no `elif`, no tuple unpacking, no exception binding, no `finally` and no `super`, so
C++ serving those paths is dead by language, not by port. Where the tuple slice meets code that
exists only for a construct the language cannot express, that code stays in C++ and the ledger says
so - deleting it would be a language decision disguised as a port.
