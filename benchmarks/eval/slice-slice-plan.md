# Object-model slice 1: SliceObject

Plan only. No code until main picks the family; this is the case for one, written the way the S7 plan
was, with the measurements that decide it.

## Why this file

Measured on f87127ef, shipped profile, counters with the startup baseline subtracted:

| function | lines | startup baseline | programs that reach it |
|---|---|---|---|
| `alifSlice_new` | 34 | 0 | 23 |
| `alifSlice_unpack` | 44 | 0 | 20 |
| `alifSlice_adjustIndices` | 44 | 0 | 20 |

Three exported functions, 201 lines in the file, and no startup dependence at all - an empty program
calls none of them. That is the property that makes it the least unmeasured surface in the map: every
program that reaches it is a program whose author meant to slice something, and the corpus already
has a slice family (`09_strings`, `10_string_slice`, `114_slice_step`, `115_slice_string_step`,
`116_slice_empty`, `150_negative_step_string`, `163_huge_slice`, and 16 more).

Compare the other candidates: LongObject 4,729 lines and 19 programs, ListObject 2,458 and 19,
FloatObject 1,088 and 14. Slice is two orders of magnitude smaller with more programs per line.

## What moves

- `alifSlice_new`, `alifSlice_unpack`, `alifSlice_adjustIndices`: C++ out, Rust in, in one commit.
- The `AlifSliceObject` struct and `_alifSliceType_` stay in C++. The type object belongs to the type
  machinery, which is a later stage; this slice ports the operations, not the type.

## What the gate compares against

The reference is archived at d4d5688c (see `reference-archive.md`), so a slice is gated by recorded
expectations, not by a second implementation:

- 474 conformance programs with `.expected`, compared byte for byte on stdout, stderr and exit code;
- the benchmark checksums;
- the 4 known diffs and 2 known crashes, which may only shrink.

"No expectation moved" for this file means specifically: the 20-23 programs that call these functions
produce identical output, and no other program changes either - a slice implementation that gets the
index arithmetic wrong shows up in `10_string_slice`, `114_slice_step`, `150_negative_step_string` or
`163_huge_slice` immediately, because those exist to pin exactly that.

## Behaviours with no program behind them

From the corpus, these slice behaviours are not pinned by any program today, and the counter cannot
see them because they are error paths rather than calls:

- step zero (`خطأ_قيمة`) - no program slices with a step of 0;
- a non-integer index inside a slice (`خطأ_نوع`) - no program passes a float or string as start/stop/step;
- slice of an object that is not subscriptable - the error path is untested;
- `alifSlice_unpack` on a slice whose fields are not integers;
- very large negative indices beyond the length, as opposed to the `163_huge_slice` positive case.

Each of these is a candidate for the corpus lane before the slice opens, and the acceptance rule
applies: a program a person would write, not a construct invented to trip one function.


## Provenance of the five slice programs (256-260)

The five were recorded from the C++-only build at `d4d5688c` (7,805,648 bytes, md5 `7ec2ace6`), not
from the archived reference `c6b7d52a`, because the archived binary could not be rebuilt on this box:
the current Makefile refuses `USE_RUST_EVAL=0` by design and the `d4d5688c` Makefile lacks the
directory rules fixed in `639689b6`. They pass identically on today's build, so they are not
artifact-specific, but they still **await confirmation against the archived reference**: when a box
holds `c6b7d52a`, run all five and confirm byte-identical output, then delete this note.

## What the gate stops catching for this file

The corpus compares outputs. It cannot see reference counts, so a Rust implementation that returns the
right slice and leaks or double-frees would pass every program in the tree. The mitigation is not a
better gate - it is the discipline the eval slices used: compare the refcount and ownership behaviour
line by line against the C++ in the audit document, and label it as such rather than claiming the
gate covered it.

That is the honest limit of this slice: output equivalence is fully measurable, ownership equivalence
is reviewed rather than tested.
