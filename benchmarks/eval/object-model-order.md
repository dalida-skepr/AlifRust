# Object-model slice order, measured

The campaign had a rule but no written order, so every window re-derived it. This is the order, with
the numbers it came from, so the next window takes the first line and does not re-measure.

Rule, unchanged: the family with the least unmeasured surface goes first, provided its reached
functions carry a near-zero startup baseline (so "a program reached this" means the program meant to)
and enough programs stand behind it that "no expectation moved" is evidence. An ownership audit comes
before any Rust.

## The order

Ranked by risk-adjusted reach, not by percentage. The percentage is one input; the reason each entry
sits where it does is written next to it, so the next person can disagree with the order and see what
the disagreement is about.

1. `TupleObject` - **done**. 24 of 25 functions reached, the one gap dead by compiler, and its hottest
   functions sit on a zero baseline.
2. `FloatObject` - 25 of 34 reached (74%), every reached function at a zero baseline, so a program that
   reached one meant to. The cleanest evidence per function in the list, and the smallest contract per
   function: arithmetic, comparison, repr, conversion. **First commit done** (11 functions), second
   commit done (asDouble, repr), third still to come (fromString, newImpl/vectorCall, pow, round,
   format).
3. `SetObject` - 36 of 46 reached (78%). **Revised down from second place after measuring.** The
   original argument was risk: a probe loop with resize and cleanup is where a subtle port bug
   survives a green suite. The measurement does not support it. Sets have no length, no difference and
   no discard in the language; the user-facing API is construction, `اضف`, `اسحب`, membership and
   repr. Most of `alifSet_discard`'s 407 programs are the runtime's own calls, not user code. And
   because user classes are unhashable, `set_lookKey`'s comparison can never run user code, so the
   table-move re-check is unreachable (`benchmarks/eval/eq-gap.md`). The file is still the biggest
   probe loop in the list, which is why it is not demoted further - but it is not the riskiest thing
   left, and the order should not keep saying so.
4. `BytesObject` - **measured**: 36 functions, 27 reached (75%), and the busiest are the writer's,
   not the object's methods (`alifBytes_asStringAndSize` 561 programs, the writer lifecycle 560,
   `finish` 541). Its earlier zero was one function, not the file. Audit in
   `benchmarks/eval/bytes-ownership-audit.md`.
5. `AlifObject`
6. `ListObject`
7. `DictObject`
8. `LongObject`
9. `TypeObject`
10. `UStrObject`
11. `ModuleObject`, `GenObject` - small; take them when a slice touches them.

Entries 4 to 10 are ordered by size and by how much of each is already covered by an existing slice,
not by a fresh measurement. They get their own measurement before they get taken, and this file gets
corrected then.

## Why the percentage is not the ranking

Measured on 571 programs with the startup baseline subtracted, every function in the file, statics
included - the instrument from `tuple-getitem-finding.md`, not the `alif*`-only census that missed
half of each file:

| file | functions | reached | reached % | hottest function |
|---|---|---|---|---|
| `FloatObject.cpp` | 34 | 25 | 74% | `alifFloat_fromDouble` 115 programs / 1,189 calls |
| `SetObject.cpp` | 46 | 36 | 78% | `set_lookKey` 547 programs / 7,556 calls |

Set looks better and is not. Its counts are dominated by the interpreter's own startup: `set_lookKey`
is called 464 times by an empty program, `alifSet_contains` 282, `alifSet_new` 309. So 547 programs
"above baseline" is nearly every program in the corpus, because the runtime builds sets before it runs
anything. Float's reached functions sit at zero baseline: `float_hash` 0, `float_repr` 0,
`alifFloat_asDouble` 0, and `alifFloat_fromDouble` only 27. A program that reached a float function
did it on purpose, which is what makes "no expectation moved" mean something per function.

Set also carries the harder correctness: `set_lookKey` is a probe loop over a hash table with resize
and cleanup paths, where a subtle port bug survives a green suite and shows up as a wrong answer much
later. Float is arithmetic, comparison, repr and conversion - each function's contract fits in a
sentence, and the gate can see a difference immediately.

## What the float slice must not decide

`float_div` is in this family, and float division by zero is one of the two documented reference
segfaults (`28_try`, `65_div_by_zero` are in the known-crash list). The port keeps the reference
behaviour for it or the slice records a deliberate divergence with its own test - the slice does not
get to quietly pick IEEE inf, because that is a language decision, not a port.

## Unreached functions in the two candidates, for the next window's census

Float, 9 of 34: `_alifFloat_fromDoubleConsumeInputs`, `float_divmod`, `float_abs`, `double_round`,
`float_float`, `float_subTypeNew`, `alifFloat_initTypes`, `alifFloat_pack8`, `alifFloat_unpack8`.
Set, 10 of 46: `_shuffle_bits`, `frozenSet_hashImpl`, `setUpdateDict_lockHeld`, `setUpdate_lockHeld`,
`make_newFrozenSet`, `frozenSet_new`, `frozenSet_vectorCall`, `set_new`, `set_containsLockHeld`,
`_alifSet_contains`.

Two of Float's are structural rather than missing: `alifFloat_initTypes` and the pack/unpack pair look
like they exist for a float type object that is registered elsewhere, and the slice's audit should say
whether they are dead by design before anyone calls them gaps.

The other files in the order have not been re-measured with the corrected instrument. `BytesObject`
and `AlifObject` are the next two to measure; the four large ones are far enough away that measuring
them now would be measuring twice.
