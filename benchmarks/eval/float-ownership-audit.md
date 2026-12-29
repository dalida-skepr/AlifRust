# FloatObject ownership audit, before any Rust

Second family after tuple, per `object-model-order.md`. Numbers are programs/calls over 571
programs with the startup baseline subtracted, every function in the file counted.

## The boundary: the float value and its arithmetic

This family lands in two commits. The first, done, takes the value and the arithmetic - the eleven
functions whose reached counts sit on a zero baseline. The second takes repr, hash, asDouble,
fromString, pow, round, format, newImpl and vectorCall, each of which reaches further into the
runtime (string formatting, the number slot, the string-to-number callback) than the first slice
needs to. richCompare stays in C++ for both.

First commit moves (11): `alifFloat_fromDouble`, `_alifFloat_exactDealloc`, `float_dealloc`,
`convert_toDouble`, `float_add`, `float_sub`, `float_mul`, `float_div`, `float_rem`, `float_neg`,
`float_bool`.

Second commit, done, moves two more: `alifFloat_asDouble` and `float_repr`. Both reach into the
runtime through slots - the number slot with its index fallback, and the double-to-string writer -
which is why they are separate from the arithmetic.

Third commit, done, moves two: `float_vectorCall` (the calling convention - no keyword
names, zero or one positional argument - then the core) and `float___trunc__Impl` (the
integer part through the long constructor).

Fourth commit, done: `float_pow`. Every special case is a decision - zero to a negative
power returns null with no exception (the reference's ZeroDivisionError is commented out),
a negative base with a fractional exponent falls through to the magnitude because the
complex path is commented out, an infinite exponent reduces by comparing the base with 1,
and the sign of a negative base comes from `DOUBLE_IS_ODD_INTEGER`. libm's `pow` and the
errno adjustment stay in a bridge because errno is a C object; the decisions are in Rust.

Fifth commit, done: the decision layer of `__round__`. The tie rule (`2.5` to `2`, `3.5` to
`4`, `-2.5` to `-2`), the non-finite and out-of-range cases and the ndigits bounds are in
Rust; `double_round` stays in C++ behind a one-line wrapper, because it is the dtoa path and
that is the named deferral in `documents/port-gaps.md` - one bridge, not a second front.

Still in C++ after the third commit, with reasons: `double_round` alone
(the dtoa machinery, deferred by name), `float___format___impl` (the
formatter lane owns format semantics), and `alifFloat_fromString` (the buffer protocol:
ustr to ASCII, bytes, bytearray and the generic buffer, with a C callback into the
string-to-number parser).

Older note, kept for the record: `float_hash` is one call to `_alif_hashDouble`
and porting it would add a bridge to change nothing; `alifFloat_fromString` goes through
`_alifString_toNumberWithUnderscores` with a C callback, which is a shape the Rust side cannot
express without an adapter nobody needs yet; `float_newImpl`/`float_vectorCall` are the constructor
path and belong with the type object; `float_pow`, `float___round__Impl`/`double_round` and
`float___format___impl` are the third commit.

Measured surface of the whole family (16, as audited below):

| function | programs | calls | note |
|---|---|---|---|
| `alifFloat_fromDouble` | 115 | 1,189 | freelist pop, then the value |
| `float_hash` | 68 | 1,814 | delegates to `_alif_hashDouble` |
| `float_repr` | 53 | 228 | delegates to `alifOS_doubleToString` |
| `alifFloat_asDouble` | 33 | 122 | the `as_number` slot |
| `_alifFloat_exactDealloc` | 93 | 654 | freelist push |
| `float_dealloc` | 93 | 654 | exact versus subclass |
| `float_richCompare` | 28 | 78 | **stays in C++** (see below) |
| `float_neg` | 22 | 34 | |
| `convert_toDouble` | 19 | 67 | long to double, or NotImplemented |
| `float_add` | 13 | 16 | |
| `float_newImpl` | 13 | 27 | |
| `float_vectorCall` | 13 | 27 | |
| `float_mul` | 11 | 50 | |
| `float_pow` | 8 | 24 | stays this slice |
| `float_fromStringInner`, `alifFloat_fromString` | 7 | 13 | string to double |
| `float_div` | 14 | 25 | **the crash family lives here** |
| `float___trunc__Impl` | 5 | 17 | |
| `float_rem` | 4 | 11 | |
| `float_sub` | 2 | 2 | |
| `_float_divMod` | 1 | 2 | |
| `float_floorDiv` | 1 | 2 | |
| `float_bool` | 1 | 1 | |
| `float___round__Impl` | 1 | 3 | stays this slice |
| `float___format___impl` | 18 | 74 | stays: the formatter lane owns format semantics |

Stays in C++ this slice, with reasons: `float_richCompare` (a 130-line long/float comparison with
sign, bit-count and frexp paths, and `_alifSwappedOp_` rewriting; it deserves its own audit), the
type object and its number-methods table, `alifFloat_initTypes`, and `alifFloat_pack8`/`unpack8`
(struct packing, no program reaches them).

## Ownership at each boundary

| function | consumes | returns | on failure |
|---|---|---|---|
| `alifFloat_fromDouble` | nothing | new ref (freelist or fresh alloc) | null, **no exception set** |
| `alifFloat_asDouble` | nothing | a double | 0.0 if the slot is missing |
| `convert_toDouble` | a borrowed `AlifObject**` | 0 | -1 with `*_v` replaced by a **new reference to NotImplemented** |
| `float_dealloc` | the object's own reference | nothing | never fails |
| `_alifFloat_exactDealloc` | same | nothing | never fails |
| `float_repr` | nothing | new ref to a string | null |
| `float_hash` | nothing | hash | never fails |
| arithmetic | borrowed operands | new ref to a float | null |

## The four asymmetries

1. **`convert_toDouble` replaces the caller's pointer with a new reference to NotImplemented.**
   The operands are borrowed, so this does not leak the caller's reference - but the value the
   caller sees on failure is a live object, not null, and the arithmetic wrappers return it
   directly. A port that returns null there turns "unsupported operand" into a null dereference
   at the call site.

2. **`alifFloat_fromDouble` takes the freelist path without re-initializing the type.** A popped
   float keeps its type and its reference from the push; only `val` is written. The fresh-alloc
   path calls `_alifObject_init`. A port that re-initializes on both paths is not wrong in
   behaviour, but it is not the reference either, and it would hide a freelist bug behind an
   init call.

3. **`float_dealloc` sends exact floats to the freelist and subclasses to their own `free`.** The
   test is `ALIFFLOAT_CHECKEXACT`. Getting it wrong puts a subclass on the float freelist, where
   the next float allocation hands out an object whose type is a subclass.

4. **Division by zero returns null with no exception set.** In the reference, the
   `ZeroDivisionError` call is commented out in both `float_div` and `float_rem`. The caller then
   dereferences null: that is the documented `1 / 0` segfault (`28_try`, `65_div_by_zero` in
   `scripts/conformance_known_crashes.txt`). **The port reproduces it.** Setting the error instead
   would turn two pinned crashes into two ordinary errors and change the language's behaviour
   without anyone deciding to - that is a decision for the user, not a slice.

## Bridges

Rust cannot pop the float freelist, call `alifMem_objAlloc`, or reach `_alifObject_init`:
`alifRustC_objects_floatAlloc()` (freelist pop or fresh alloc plus init, returning an object with
its type set), `..._floatFreeExact(o)`, `..._isExactFloat(o)`, `..._floatValue(o)` /
`..._setFloatValue(o, v)`, `..._typeFree(o)`, `..._newref(o)`, `..._notImplemented()`,
`..._doubleToString(v, flags)` and `..._uStrFromASCII(s)` for repr, `..._hashDouble(o, v)` for
hash, `..._stringToDouble(s, len, out)` for fromString.

## Gate plan

1. Corpus programs first, `.expected` from the C++ build: arithmetic across int and float operands
   (`2 + 3.5`, `3.5 + 2`), a float that must come back from the freelist (allocate and drop in a
   loop, then check identity is not the point - check the value), `0.0` and `-0.0` repr and
   comparison, hash of two equal floats, and `1 / 0` left to the known-crash list untouched.
2. Gate both profiles before and after; identical numbers.
3. Sabotage in the shipped profile: break `alifFloat_fromDouble` to write the value without
   popping correctly, or `float_dealloc` to skip the freelist, and confirm the gate moves.
