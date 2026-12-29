# SetObject ownership audit, before any Rust

Third family, and the one the order file puts second because it is the riskiest: 46 functions, 36
reached, and a probe loop where a subtle port bug survives a green suite and surfaces later as a
wrong answer. Numbers are programs/calls over 571 programs with the startup baseline subtracted.

## The boundary: the table

First commit (10): `set_lookKey`, `set_addEntry`, `set_insertClean`, `set_tableResize`,
`set_containsEntry`, `set_discardEntry`, `set_addKey`, `set_containsKey`, `set_discardKey`,
`set_dealloc`.

Second commit: the public wrappers (`alifSet_add`, `alifSet_contains`, `alifSet_discard`,
`alifSet_size`, `alifSet_new`, `make_newSet`), `set_len`, `set_next`, `_alifSet_nextEntry`.

Stays in C++: `set_iter` and the iterator type, `set_repr`, `set_popImpl`, `setMerge_lockHeld`,
the update family, `set_ior`, the frozen-set family (4 unreached functions), and the type objects.

## What changed after the first programs were written

Three facts measured from the language, not the source: sets have no length (`طول(س)` raises), set
difference is not implemented, and a user class cannot be a set member because instances are
unhashable. The last one matters most: with no hashable user type, `set_lookKey`'s comparison can
never run user code, so asymmetry 1 below has no reachable trigger today. It is kept in the port
because it is correct and cheap, and it is recorded as dead by the language rather than defended with
a sabotage the gate could not exercise. See `benchmarks/eval/eq-gap.md`.

## The six asymmetries

1. **`set_lookKey` recurses when the table moves under it.** A key comparison calls
   `alifObject_richCompareBool`, which runs user code, and that code can add to or delete from the
   set being searched. The reference saves `table` and `startKey`, re-checks
   `table != _so->table or entry->key != startKey`, and starts the search again if either moved.
   `set_addEntry` does the same with `goto restart`. A port that keeps the entry pointer across the
   comparison reads freed memory the first time a user `__eq__` touches the set.

2. **The linear probe runs `LINEAR_PROBES + 1` times, not `LINEAR_PROBES`.** The loop is
   `probes = (i + LINEAR_PROBES <= mask) ? LINEAR_PROBES : 0; do { ... } while (probes--);`. A
   `do`/`while` with 9 runs ten iterations; with 0 it runs once. `set_insertClean` walks the same
   cluster with `for (j = 0; j < LINEAR_PROBES; j++) { entry++; ... }`, which checks one entry and
   then nine more, so the two agree. A port that "fixes" the off-by-one changes which slot a key
   lands in, which is invisible until a resize happens to place a collision differently.

3. **`set_addEntry` takes a reference on the key before it knows the outcome.** `ALIF_INCREF(_key)`
   is the first statement, and the three exits differ: `foundActive` and `comparisonError` release
   it, `foundUnused` and the dummy path transfer it into the table. A port that takes the reference
   at the point of storing leaks one per duplicate insert.

4. **A dummy slot is `key == DUMMY` and `hash == -1`, and reusing one does not increment `fill`.**
   `freesLot` remembers the first dummy seen so an insert reuses it; only `foundUnused` increments
   `fill`. The resize trigger is `fill * 5 < mask * 3`, so getting `fill` wrong changes when the
   table grows, and the table growing at a different moment changes iteration order.

5. **`set_dealloc` walks until `used` keys are released, not until the table ends.** Then it frees
   the table only if it is not `smallTable`, and calls `ALIF_TYPE(so)->free(so)` - sets have no
   freelist, unlike floats and tuples.

6. **`set_discardEntry` marks the slot before releasing the key.** `entry->key = DUMMY;
   entry->hash = -1; used--; ALIF_DECREF(oldKey);`. Releasing first and marking afterwards would let
   the key's destructor see itself still present in the set.

## What the sabotages showed about the gate

Three sabotages were tried against the ported table, and the result is more precise than "the probe
walk is not proven".

- **Membership always false**: caught, and harder than a test would be - the runtime's own path
  configuration builds and queries a set before any program runs, so every program died with
  `_alifConfig_initPathConfig: error evaluating path`. The whole corpus is downstream of set
  correctness.
- **Not marking a discarded slot**: not caught while `set_popImpl` was C++. Pop has now moved and the
  sabotage is caught by the program that was already written: with the marking removed, `274` reports
  the popped element as still present (`صح` instead of `خطأ`) and its repr loses an element. The
  prediction held, which is the useful part of writing it down when it was still untestable.
- **Breaking the probe walk**: not caught by the old collision test, because a set resizes while it
  grows and the keys spread out. `276_set_colliding_cluster` fixes the test rather than the claim: the
  initial table is `ALIFSET_MINSIZE` = 8 and the resize trigger is `fill * 5 < mask * 3`, so four
  elements do not resize, and with mask 7 the keys 0, 8, 16 and 24 all start at slot 0. The walk is
  exercised with the mask it started with.

Two more sabotages were tried after `set_addEntry` moved, and both were invisible:

- Halving the resize target: the repr of 50 integer keys is identical, because an integer
  key hashes to itself and lands in its own slot whatever the table size.
- Removing the `startKey == key` fast path for a duplicate: identical output, because the
  comparison path catches the duplicate anyway. That fast path is an optimisation, not a
  correctness step, and its removal being invisible is the correct behaviour.

String keys answer it, and the answer took a search rather than a guess. The repr prints in **slot
order, not insertion order** - the same ten strings inserted in reverse print identically - so the
repr reads the table. What was missing was keys whose relative order changes when the mask grows.

`278_set_geometry_witness` is that search's result. Forty two-letter strings were generated, each
quartet inserted twice: once alone (mask 7, four elements never resize) and once with a fifth key that
forces the resize, reading the order back from the repr both times. The quartet `حج`, `هي`, `جص`, `دح`
prints as `دح هي حج جص` at mask 7 and as `حج جص هي دح` after the resize. Two layouts, two different
readouts, no hash function needed.

That makes the geometry observable and the resize sabotage visible: halving the resize target turns
the second line into `دح فع حج جص هي` instead of `فع حج جص هي دح`. So the earlier claim that no program
could witness geometry was wrong, and the way it was wrong is worth keeping - the limit was in the ten
strings that were tried, not in the language.

What is still not observable: the probe *window* size (`LINEAR_PROBES`).

## Bridges

The table is a C array of `SetEntry` with `key`/`hash`, and Rust cannot walk it without the layout,
so the port asks for entries by index and for the counters: `..._setEntry(so, i)` returning a
pointer, `..._setEntryKey/SetKey/EntryHash/SetHash`, `..._setMask/Used/Fill` and their setters,
`..._setTable/SetTable`, `..._setSmallTable(so)`, `..._dummy()`, `..._hashFast(o)`,
`..._richCompareBool(a, b, op)`, `..._incref/_decref`, `..._gcUnTrack`, `..._typeFree`,
`..._dataAlloc/_dataFree`, and the trashcan begin/end pair from the tuple slice.

`SetEntry` is a struct of two pointers; exposing it as an opaque pointer with accessors keeps the
layout in one place.

## Gate plan

1. Corpus programs before the port, `.expected` from the C++ build: insert and lookup over strings
   and integers, growth past the initial eight entries so a resize runs, delete then reinsert so a
   dummy slot is reused, a set built from an iterable, `طول` after each step, and membership after
   deletion.
2. A program with a user class whose equality is defined, used as a set member, so the comparison
   path runs user code - the recursion in asymmetry 1 is the one that matters most and the corpus
   has no program that exercises it today.
3. Both gates before and after; sabotage that must move the gate: skip the `fill` increment on
   insert (resize timing) or drop the mutation re-check in `set_lookKey`.
