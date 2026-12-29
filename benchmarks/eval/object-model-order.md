# Object-model slice order, measured

The campaign had a rule but no written order, so every window re-derived it. This is the order, with
the numbers it came from, so the next window takes the first line and does not re-measure.

Rule, unchanged: the family with the least unmeasured surface goes first, provided its reached
functions carry a near-zero startup baseline (so "a program reached this" means the program meant to)
and enough programs stand behind it that "no expectation moved" is evidence. An ownership audit comes
before any Rust.

## The order

1. `TupleObject` - **done** (b605fb0 slice, 13 functions, 24 of 25 reached, 1 dead by compiler).
2. `FloatObject` - next.
3. `SetObject`
4. `BytesObject`
5. `AlifObject`
6. `ListObject`
7. `DictObject`
8. `LongObject`
9. `TypeObject`
10. `UStrObject`
11. `ModuleObject`, `GenObject` (small, do them when a slice touches them)

## Why Float before Set, when Set scores higher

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
