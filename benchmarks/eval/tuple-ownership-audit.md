# TupleObject ownership audit, before any Rust

The rule from the slice: audit first, port second. This is the audit for the tuple family, and it
covers the thirteen functions this slice moves, not the whole file. Numbers are programs/calls over
571 programs with the startup baseline subtracted, from `tuple-getitem-finding.md`.

## The boundary

Moves (13). Six have exported symbols and go through the switch rename; seven are statics and get a
hand-written forwarder in place of their body.

| function | kind | programs | calls | why it is in |
|---|---|---|---|---|
| `tuple_alloc` | static | 541 | 12,093 | every tuple is built through it |
| `maybe_freeListPush` | static | 541 | 10,488 | every dealloc ends in it |
| `tuple_dealloc` | static | 541 | 10,488 | the reference-release loop |
| `alifTuple_pack` | exported | 305 | 2,886 | the main constructor |
| `_alifTuple_fromArray` | exported | 290 | 5,714 | the copy constructor, and `tuple_slice`'s callee |
| `alifTuple_new` | exported | 271 | 2,424 | the empty-slot constructor |
| `_alifTuple_fromStackRefSteal` | exported | 60 | 487 | the compiler's constructor, with the failure path |
| `tuple_getEmpty` | static | 63 | 280 | the singleton, borrowed, and the source of asymmetry 1 |
| `tuple_item` | static | 48 | 150 | the subscript slot |
| `tuple_length` | static | 13 | 20 | the length slot |
| `tuple_slice` | static | 15 | 18 | clamp and copy |
| `alifTuple_getSlice` | exported | 15 | 18 | the checked entry to `tuple_slice` |
| `alifTuple_size` | exported | 1 | 1 | the checked size |

Stays in C++ this slice, with reasons: `tuple_hash` (xxhash constants and a -1 sentinel with a magic
replacement), `tuple_repr` (the writer loop and the repr re-entry guard), `tuple_iter`,
`tupleIter_next`, `tupleIter_dealloc` (a second type object), `tuple_concat` (cross-type, and it
touches the list-concat crash family's neighbourhood), `_alifTuple_resize` (raw GC resize and the
ref-tracer event), `tuple_newImpl`, `tuple_vectorCall`, `tuple_subTypeNew` (subclass allocation), and
`alifTuple_getItem` (dead: the flag it needs cannot be set by this compiler).

## Ownership at each boundary

Read this as: what goes in, what comes out, what happens on failure.

| function | consumes | returns | on failure |
|---|---|---|---|
| `tuple_alloc` | nothing | untracked tuple, slots **not** initialized | null, no error set |
| `tuple_getEmpty` | nothing | the singleton, **borrowed** | never fails |
| `alifTuple_new` | nothing | new ref, or borrowed singleton when size is 0 | null |
| `alifTuple_pack` | one reference per item (new refs taken) | new ref, or borrowed singleton when n is 0 | null |
| `_alifTuple_fromArray` | nothing (takes its own refs) | new ref, or borrowed singleton when n is 0 | null |
| `_alifTuple_fromStackRefSteal` | every stack ref (stolen) | new ref, or borrowed singleton when n is 0 | closes every stack ref, then null |
| `tuple_slice` | nothing | new ref: `a` itself when the slice is full and `a` is exact, else a copy | null |
| `alifTuple_getSlice` | nothing | same as `tuple_slice` | null **with no exception set** (the error call is commented out) |
| `tuple_item` | nothing | new ref | null, `IndexError` set |
| `tuple_length` | nothing | the size | never fails |
| `alifTuple_size` | nothing | the size | -1, no exception set |
| `tuple_dealloc` | the object's own reference, plus every item reference | nothing | never fails |
| `maybe_freeListPush` | nothing (the tuple is already empty of live refs) | 1 if it went on the freelist | 0, caller then frees |

## The five asymmetries

1. **The empty singleton is returned borrowed.** `tuple_getEmpty` does not take a reference, and four
   functions return it directly: `alifTuple_new(0)`, `alifTuple_pack(0)`, `_alifTuple_fromArray(n=0)`,
   `_alifTuple_fromStackRefSteal(n=0)`. A port that "helpfully" increfs it on the way out makes every
   empty tuple leak one reference, and the leak is invisible until something checks a count. The
   forwarders must not normalize this. It is the same shape as the slice's step argument: uniform
   looks safer and is wrong.

2. **`tuple_alloc` hands back an untracked object with garbage in its slots.** After a freelist pop the
   slots hold the pointers the previous life decref'd. Nothing may read a slot, and nothing may track
   the object, before every slot is filled. Every caller in the file fills all of them and then calls
   `ALIFOBJECT_GC_TRACK`. The port must keep the order: fill, then track. Tracking first means the GC
   walks stale pointers.

3. **`alifTuple_pack` is variadic.** Rust cannot take a `va_list`, so its forwarder is the one shim
   that is not a single line: it collects the arguments into an array and calls the Rust packer with a
   pointer and a count. The `n == 0` case returns before `va_start`, and that ordering matters on
   targets where `va_start` on an unused list is not free.

4. **`_alifTuple_fromStackRefSteal` closes its inputs on failure.** If `tuple_alloc` fails it must
   close every stack ref before returning null, or the compiler's temporaries leak. On success it
   steals them and takes no reference. A port that takes references instead of stealing leaves the
   stack refs open, which is a double free later, not a leak now.

5. **`tuple_slice` returns `a` itself for a full slice of an exact tuple.** Not a copy, not an
   incref-and-copy: the same object with one more reference. And the exactness test is on
   `ALIFTUPLE_CHECKEXACT`, so a subclass with the same length gets copied. Getting this wrong is a
   behaviour difference the gate would only see through an identity test, which is why the corpus
   needs one.

Two smaller ones, recorded because they are easy to lose in translation: `tuple_dealloc` returns early
for the empty singleton without freeing it, and `maybe_freeListPush` refuses any tuple that is not
exactly a tuple, so a subclass goes to `ALIF_TYPE(op)->free` instead of the freelist.

## Bridges

Rust cannot use the freelist macros, the GC allocator, the trashcan, the reference macros or the
singleton directly, and it should not try. The port calls these, implemented on the C++ side:

- `alifRustC_objects_tupleAlloc(n)` - the freelist pop and the GC variable-size allocation.
- `alifRustC_objects_tupleEmpty()` - the singleton, borrowed.
- `alifRustC_objects_tupleFillSlots(tuple, src, n)` - copy n references into the slots, taking one
  each; and `..._tupleNullSlots(tuple, n)` for `alifTuple_new`.
- `alifRustC_objects_tupleTrack(tuple)`, `..._tupleUntrack(tuple)`.
- `alifRustC_objects_tupleDeallocFinish(tuple)` - the trashcan, the freelist push and the type free,
  i.e. everything `tuple_dealloc` does after the loop.
- `alifRustC_objects_tupleStealSlots(tuple, src, n)`, `..._stackRefCloseAll(src, n)`.
- `alifRustC_objects_newref(o)`, `..._xdecref(o)`.
- `alifRustC_objects_indexError()`, and `..._isExactTuple(o)`, `..._isTuple(o)`, `..._size(o)`.
- `alifRustC_objects_tupleSlot(tuple, i)` - read one slot borrowed, for the slice copy.

That list is longer than the slice's three bridges because this family's logic is thinner and its
machinery is thicker. The honest reading of the numbers: in `SliceObject` the arithmetic was the work;
here the work is the reference discipline, and the discipline is what the port must own even though
the macros stay in C++.

## Gate plan

1. Write the corpus programs this slice needs before the port: identity of a full slice
   (`س[:]` is `س` for a tuple - if the language has no `is`, use a hash or a repr identity check),
   an empty tuple from each constructor, a tuple from a stack ref path (any function returning a
   literal tuple), and a subclass of tuple with `__getnewargs__`.
2. Record the C++ `.expected` for each before touching the port.
3. Gate both profiles immediately before and after; numbers must be identical.
4. Sabotage: break one ported function deliberately (return the singleton with a reference, or skip
   the bounds check), confirm the suite notices, restore, confirm the suite is green again. A port that
   cannot be caught by its own gate is not proven by it.
