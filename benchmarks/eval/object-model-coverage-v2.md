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

## Bytes: what moved, and what the ledger keeps

The writer and the constructors are Rust now (`rust-port/objects/src/lib.rs`), each C++ body replaced
by a one-line forwarder: `_alifBytesWriter_init`, `_dealloc`, `_alloc`, `_prepare`, `_resize`,
`_finish`, `_alifBytes_fromSize`, `alifBytes_fromStringAndSize`, `alifBytes_fromString`,
`alifBytes_asStringAndSize`. `benchmarks/eval/bytes-writer-checklist.md` is the contract.

Stays in C++, with the reason:

| function | why |
|---|---|
| `_alifBytesWriter_writeBytes` | reached by no program in the corpus (0 of 794); a slice whose sabotage has nothing to break is not a slice |
| `_alifBytes_fromBuffer`, `_fromList`, `_fromTuple`, `_fromIterator`, `alifBytes_fromObject` | same: 0 programs |
| `bytes_alloc`, `bytes_subTypeNew` | subclass allocation; no program in the corpus creates a bytes subclass |
| `alifBytes_size`, `alifBytes_asString` | 0 programs; `alifBytes_size` returns `ALIF_SIZE` and nothing calls it |
| `bytes_concat`, `alifBytes_concat` | **dead in this language**: `ب + ب` raises خطأ_نوع (287) |
| the membership path (`alifSequence_contains` on bytes) | **dead in this language**: `"a" في ب` raises خطأ_نوع (287) |
| `_alifBytes_decodeEscape` | 2 programs, and it is a lexer-side escape decoder, not a bytes operation the language can reach |
| `bytes_replaceImpl` | **named deferral**: one program reaches it, and its body is `stringLib_replace` from StringLib/Transmogrify, a template library shared with the string family. A forwarder would move no logic, and a Rust rewrite of the search would be a second implementation of a library the string lane still uses. It moves when that library moves. |
| the bytearray branches of the writer | `useByteArray` is never set to 1 anywhere in the tree; kept faithfully in Rust, unreachable today |

The boundary crossing is covered from empty (`pos == 0`): 281/282 cross 512 in both directions and
would fail if the shape did not change. It is **not** covered with data already in the small buffer
(`pos > 0`): a sabotage that keeps `useSmallBuffer` set across the crossing leaves 281-288 green and
takes `tests/ustr02_hash.alif`, `objio25_large_write_visible` and `objio26_buffer_boundary` down
instead. Those three are the witnesses for that half.

**Searched, and the language cannot reach it directly**: every bytes-building surface in this language
is single-shot - `ثمانيات(n)`, `ثمانيات(نص, "ترميز")`, a slice, a repr - so each one calls `alloc`
once and then `finish`. A writer that is prepared more than once with data already written is reached
only through `_io`'s buffered writes, which is exactly where the three witnesses are. So the owed item
is not a missing bytes program; it is that the `pos > 0` half is covered by the IO family rather than
by the bytes family, and a bytes slice that touches `resize`'s copy must be measured with those three
programs, not with 281-288.

## Allocator: what the gate cannot see, and one divergence already shipped

Before the allocator slice moves, three of its behaviours have to be accounted for, because none of them
is visible to a program:

| behaviour | why no program sees it | how it can be pinned |
|---|---|---|
| `alifMem_objAlloc` increments `objNums`, `alifMem_objFree` decrements it, `dataAlloc`/`dataFree` do not | no builtin exposes the counter; grep shows `objNums` written only in `AlifMemory.cpp` and read nowhere else | a driver linked against the real objects - the gil-teardown pattern - calling the four functions and asserting the split |
| a zero-size allocation prints «محاولة حجز 0 في الذاكرة» and returns null | reachable only through `"أب".افصل("")`, and the shipped path is already Rust and raises `خطأ_قيمة` instead (see the divergence below) | nothing to pin: the reference behaviour is not the shipped behaviour |
| `_alifMem_freeDelayed` | called by `DictObject` and `CodeObject` teardown; no output, no readable state | **named deferral**: it moves with the allocator or it does not move, and the gate will not tell us if it is wrong |

### Deliberate divergence: split with an empty separator

`"أب".افصل("")` on the C++ reference prints «محاولة حجز 0 في الذاكرة» to stderr and loses the value
error it set, surfacing a system error instead. The shipped (Rust) path raises `خطأ_قيمة: لا يوجد
فاصل` and prints nothing. That is a deliberate divergence, recorded in
`defects/d15_split_empty_sep.alif`, and it is the first place where the port differs from the reference
on a reachable program by a decision: the Rust behaviour is the better one and is not a porting
accident. It belongs here as well as in the defects file, because it is the precedent for every later
"the reference prints something ugly here" question - the answer is a recorded divergence, not a
silent one.
