# SliceObject: ownership audit before the port

The gate compares output. It cannot see a reference count, so a Rust port that returns the right slice
and leaks or double-frees passes every program in the tree. This document is the review that stands in
for the missing test, written before the port so the Rust has something to be checked against.

Read at 3e369395, `source/AlifCore/Objects/SliceObject.cpp`, all 201 lines.

## The three functions

| function | ownership in | ownership out |
|---|---|---|
| `alifSlice_new(start, stop, step)` | borrows all three; may be `nullptr`, which means `None` | returns a new reference to a slice, or `nullptr` with an exception set |
| `alifSlice_unpack(r, start, stop, step)` | borrows `r` | writes three `AlifSizeT`; returns 0 or -1 with an exception set; no reference changes at all |
| `alifSlice_adjustIndices(length, start, stop, step)` | borrows nothing, touches only the caller's `AlifSizeT` | returns the slice length; no reference changes |

## The asymmetry that has to survive the port

`alifSlice_new` calls `_alifBuildSlice_consume2(ALIF_NEWREF(_start), ALIF_NEWREF(_stop), _step)`.

- `start` and `stop` are passed as **new references and stolen** by the callee: they are stored raw in
  the object, and on the allocation-failure path the callee decrefs both of them and returns null.
- `step` is passed **borrowed** and the callee takes its own reference (`ALIF_NEWREF(_step)`).

So a port that treats the three fields uniformly is wrong in both directions: incref'ing step at the
call site leaks one reference per slice, and not incref'ing start/stop double-frees the moment the
caller drops its own. The `nullptr` case is the second trap: `alifSlice_new` substitutes `None` for a
null argument *before* taking the new reference, so the reference taken is on `None`, not on null.

`_alifBuildSlice_consumeRefs(start, stop)` is the same path with already-owned references and `None`
for step - it exists because callers that already own their references must not take a second one.

## The error paths

- `alifSlice_unpack` sets `خطأ_قيمة` ("خطوة القطعة لا يمكن أن تكون صفر") for a zero step and returns -1;
  `_alifEval_sliceIndex` failures propagate as -1 with its own exception.
- `alifSlice_adjustIndices` has no error path: it is pure arithmetic and returns 0 for an empty slice.
- Neither touches a reference count on any path, including the error paths - so a Rust port of these
  two cannot leak, but it can still get the arithmetic wrong, and that is what the corpus sees.

## The clamps, which are behaviour and not defensive code

- a step below `-ALIF_SIZET_MAX` is clamped to `-ALIF_SIZET_MAX`, so that a later `-step` cannot
  overflow;
- a `None` start becomes `ALIF_SIZET_MAX` for a negative step and `0` otherwise;
- a `None` stop becomes `ALIF_SIZET_MIN` for a negative step and `ALIF_SIZET_MAX` otherwise.

Those three lines are the ones the five new programs (256-260) exist to pin, and they are also the
lines a "cleaner" Rust rewrite is most likely to simplify away.

## Open questions for the port

1. **Where the Rust lives.** There is no object-model crate. The eval crate is the wrong home
   (it is the loop), and the types crate is not linked in the shipped profile (`nm` shows zero
   `alifRustTypes_` symbols there), so a slice port placed in it would be dead code in the build that
   runs. This needs a decision from whoever owns the build: a new crate with ustr-style wiring, or a
   home inside an existing crate that the shipped profile links.
2. **How the object is allocated.** The struct and `_alifSliceType_` stay in C++, so the Rust side
   needs a bridge that pops from the slice freelist or allocates, GC-tracks, and hands back a pointer
   - the same shape as the other lanes' bridges. Whether that bridge lives in the eval crate's
   `bridges.cpp` or a new one follows from question 1.
3. **The freelist.** `ALIF_FREELIST_POP(AlifSliceObject, slices)` and `ALIFOBJECT_GC_NEW` are both
   C++-side macros. If the Rust path allocates through a bridge, the freelist stays a C++ detail and
   the Rust never sees it - which is the simpler split, and the one I would propose.

Until 1 and 2 are answered, no Rust is written: a port that cannot be linked into the shipped profile
cannot be gated, and the audit above is what makes the port reviewable once it can.
