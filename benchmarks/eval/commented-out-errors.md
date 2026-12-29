# Commented-out error calls: where the reference chooses a null over an exception

The class: a C++ path whose error call is commented out, so the function returns null with no exception
set and the caller either dereferences it or reports nothing. Every instance changes what the user
sees, and every one is a decision the port must not take silently.

This file carries the instances measured from this lane. The corpus lane keeps its own list of the
same class; the two must be merged into one before either is treated as complete.

| # | site | what the reference does | what the user sees | record |
|---|---|---|---|---|
| 1 | `float_div`, `FloatObject.cpp` | `ZeroDivisionError` commented out; returns null | `1 / 0` segfaults | `scripts/conformance_known_crashes.txt` (`28_try`, `65_div_by_zero`) |
| 2 | `float_rem`, `FloatObject.cpp` | same, and the function does not even return on the zero path | the same crash through `%` | same |
| 3 | `alifTuple_getSlice`, `TupleObject.cpp` | `BADINTERNALCALL` commented out; returns null | a non-tuple slice request fails with no message | `benchmarks/eval/tuple-ownership-audit.md` |
| 4 | `alifFloat_fromDouble`, `FloatObject.cpp` | `alifErr_noMemory` commented out; returns null | an allocation failure surfaces as a null the caller may not check | this file |

Instances 1 and 2 are the reason the float slice reproduces the null instead of raising: setting the
error would turn two pinned crashes into two ordinary errors, which is a language change and not a
port. Instances 3 and 4 are the same class and are treated the same way - recorded, reproduced, and
left for the user to decide.
