# What answers `t[i]`, and why `alifTuple_getItem` is dead

The re-measurement reported `alifTuple_getItem` reached by no program. That was reported as a gap. It
is not a gap, it is two facts, and one of them corrects the measurement that found it.

## The instrument, and its blind spot

The census counted every symbol starting with `alif`. `TupleObject.cpp` has twenty-five functions and
only eleven of them are named `alif*`; the rest are statics, including every function the tuple type's
slot table points at. So the census was measuring the exported half of the file and calling it the
file. That is the same mistake as reading the startup baseline as coverage, in a third shape: the
instrument was blind to the half of the surface that the language actually uses.

This pass instruments every function in the file, static or not, one tick each, dumped at exit, with
the empty program's counts subtracted. Sources restored afterwards; the build was rebuilt clean and
the gate re-run before this was committed.

## The answer: `tuple_item` answers `t[i]`

`_alifTupleType_.asSequence` points at `tupleAsSequence`, whose `item` slot is `tuple_item` - a static
function. `alifObject_getItem` takes the mapping path when a type has one, otherwise the sequence path:
it checks the key is an index and calls `alifSequence_getItem`, which calls `ms->item(_s, _i)`. That is
`tuple_item`. `alifTuple_getItem` is a separate raw accessor in the same file, with the same bounds
check and no new reference.

Confirmed both by structure and by probe: a program that does `س = (1, 2, 3)` then `اطبع(س[1])` shows
exactly one `alifObject_getItem` and one `tuple_item` above baseline, and no `alifTuple_getItem`.

## The full surface of `TupleObject.cpp`, 571 programs, baseline subtracted

| function | programs | calls |
|---|---|---|
| `tuple_alloc` | 541 | 12,093 |
| `maybe_freeListPush` | 541 | 10,488 |
| `tuple_dealloc` | 541 | 10,488 |
| `alifTuple_pack` | 305 | 2,886 |
| `_alifTuple_fromArray` | 290 | 5,714 |
| `tuple_hash` | 290 | 7,378 |
| `alifTuple_new` | 271 | 2,424 |
| `tupleIter_dealloc` | 72 | 566 |
| `tupleIter_next` | 72 | 1,793 |
| `tuple_iter` | 72 | 566 |
| `tuple_getEmpty` | 63 | 280 |
| `_alifTuple_fromStackRefSteal` | 60 | 487 |
| `tuple_item` | 48 | 150 |
| `tuple_repr` | 43 | 102 |
| `_alifTuple_resize` | 16 | 20 |
| `tuple_slice` | 15 | 18 |
| `alifTuple_getSlice` | 15 | 18 |
| `tuple_length` | 13 | 20 |
| `tuple_newImpl` | 2 | 2 |
| `tuple_vectorCall` | 2 | 2 |
| `tuple_concat` | 1 | 1 |
| `alifTuple_size` | 1 | 1 |
| `alifTuple_getItem` | 0 | 0 |

Twenty-four of twenty-five functions are reached. The unmeasured surface of this file is one function,
and that function is dead rather than untested.

## Why it is dead, not untested

`alifTuple_getItem` has one caller in the tree: `FuncObject.cpp`, which reads the docstring out of the
code object's constants when `CO_HAS_DOCSTRING` is set. That flag is copied from `ste->hasDocstring`
in `AlifCompile.cpp`, and `hasDocstring` is written in exactly two places: `SymTable.cpp` for a module
body and `SymTable.cpp` for a class body. A function body never sets it. Module code objects are not
function objects, and class bodies here do not become function objects either, so the flag never
reaches a `FuncObject`.

Checked by running all three docstring forms - function, class, module - through the instrumented
binary. All three compile, run and print. None calls `alifTuple_getItem`.

So the honest label is: dead by compiler, not dead by language. A language that set the flag on
function bodies would reach it. It stays in C++ and the ledger says why, which is the standing rule for
code serving a path no program can reach.

## A second finding, from the same pass: tuple slicing errors

`س[0:2]` on a tuple raises. It goes through `alifObject_getItem` with a slice key, the sequence path
rejects a non-index key, and no slice machinery is consulted. `alifTuple_getSlice`'s eighteen calls
come from C++ internals - `TypeObject.cpp` slicing exception args, `Exceptions.cpp` slicing args - not
from user syntax. That is worth knowing before a port that would "cover slicing": the only thing that
would be covered is the internal callers, and the syntax does not exist.

## What this does to the slice

The reachable tuple surface is in statics. The symbol-switch bridge works by renaming a symbol in the
C++ object and supplying the Rust body under the same name; a static has no symbol to rename. Two ways
out:

1. Export the statics under `alif*` names and bridge them. Touches the type object's slot table and
   renames eight functions that nothing outside the file references.
2. Keep the statics as the slot targets and make their bodies thin shims into Rust. No rename, the
   slot table stays exactly as it is, and the C++ that remains is a call and a return.

Option 2 is the smaller change and the one that keeps the type object untouched. It also means the
slice's diff is Rust plus shims rather than Rust plus a C++ rename, which is what the last slice's
audit found easiest to check.

The measured surface says the slice should cover: the alloc/free path (`tuple_alloc`,
`maybe_freeListPush`, `tuple_dealloc`), packing and construction (`alifTuple_pack`, `alifTuple_new`,
`_alifTuple_fromArray`, `_alifTuple_fromStackRefSteal`, `tuple_getEmpty`), subscript (`tuple_item`),
hash (`tuple_hash`), repr, iteration, and the resize path. That is most of the file, which is what the
numbers say: this file is nearly all live.

## Provenance

Instrumented builds were local only; sources restored and the binary rebuilt from clean sources
before this was committed. Gate on 2dba4bb8, C++ reference profile (`USE_RUST_EVAL=1`), build
15:28 EET, binary md5 862a3852ccb4d6952e667cb64b68b018: 574 passed, 0 failed, 4 known diffs, 2 known
crashes - identical to the numbers before the measurement.
