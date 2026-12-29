# Object-model coverage map, by poisoning

Method. In the shipped profile (`USE_RUST_EVAL=1`, the build that runs), insert `abort();` as the
first statement of one function, rebuild `build/alif`, run every conformance program that has an
`.expected` (474 of them), and compare each program's (exit code, stdout, stderr) hash against a
baseline captured from a clean binary. A program "dies" when its output changes.

Two traps this harness fell into before it produced anything, both worth knowing: a baseline taken
while a poisoned binary was still on disk reads 474/474 dead, and counting `rc != 0` as death
miscounts every error test in the corpus, whose `.expected` carries a non-zero exit.

## Results

| file | poisoned function | programs that die | reading |
|---|---|---|---|
| `TypeObject.cpp` | `alifType_isSubType` | 474 | startup path - cannot discriminate |
| `LongObject.cpp` | `alifLong_fromString` | 19 | program-specific |
| `DictObject.cpp` | `alifDict_getItem` | 474 | startup path - cannot discriminate |
| `ListObject.cpp` | `alifList_getItem` | 19 | program-specific |
| `UStrObject.cpp` | `alifUStr_append` | 474 | startup path - cannot discriminate |
| `TupleObject.cpp` | `alifTuple_getItem` | 8 | program-specific |
| `SetObject.cpp` | `alifSet_add` | 474 | startup path - cannot discriminate |
| `BytesObject.cpp` | `alifBytes_repr` | 8 | program-specific |
| `FloatObject.cpp` | `alifFloat_fromString` | 14 | program-specific |
| `AlifObject.cpp` | `alifObject_getAttr` | 474 | startup path - cannot discriminate |
| `ModuleObject.cpp` | `alifModule_newObject` | 474 | startup path - cannot discriminate |
| `SliceObject.cpp` | `alifSlice_new` | 31 | program-specific |

**No file killed zero.** Every one of the twelve is live in the shipped profile, which is the
sabotage pass result again, now per function rather than per file.

**But six of them cannot discriminate at all.** `alifType_isSubType`, `alifDict_getItem`,
`alifUStr_append`, `alifSet_add`, `alifObject_getAttr` and `alifModule_newObject` each kill all 474
programs, which means the interpreter reaches them while building itself - the startup module uses
dicts, strings, sets, attributes and modules before the first line of any test. A poison there says
"this code runs", not "this program exercises it".

The six that do discriminate, with the programs that die:

| file | programs that die | which |
|---|---|---|
| `LongObject.cpp` | 19 | 100_format_big.alif, 119_class_property.alif, 122_class_repr.alif, 12_list.alif, 140_int_str_roundtrip.alif, 159_huge_int_parse.alif ... |
| `ListObject.cpp` | 19 | 117_nested_comp.alif, 119_class_property.alif, 122_class_repr.alif, 12_list.alif, 14_list_comp.alif, 15_nested.alif ... |
| `TupleObject.cpp` | 8 | 119_class_property.alif, 122_class_repr.alif, 12_list.alif, fmt09_bool_none.alif, lib02_math_names.alif, probe09_init.alif ... |
| `BytesObject.cpp` | 8 | 119_class_property.alif, 122_class_repr.alif, 12_list.alif, fmt09_bool_none.alif, lib02_math_names.alif, probe09_init.alif ... |
| `FloatObject.cpp` | 14 | 119_class_property.alif, 122_class_repr.alif, 12_list.alif, 38_builtins.alif, 41_convert.alif, 63_float_parse.alif ... |
| `SliceObject.cpp` | 31 | 09_strings.alif, 10_string_slice.alif, 114_slice_step.alif, 115_slice_string_step.alif, 116_slice_empty.alif, 119_class_property.alif ... |

## What the corpus lane should write

The gap is not "no programs" anywhere; it is that the discriminating counts are small and clustered:
TupleObject 8, BytesObject 8, FloatObject 14, LongObject 19, ListObject 19, SliceObject 31. Those are
the surfaces where a slice would be gated by a handful of programs that happen to touch them.
Programs to add, in this order:

1. Numbers: integer formatting and parsing, float arithmetic and comparison, big-int edges - they
   currently reach LongObject and FloatObject only through 19 and 14 programs.
2. Bytes: repr, concat, indexing, decode paths - 8 programs.
3. Tuple and slicing: tuple packing/unpacking beyond the class tests, slice with step and negative
   bounds - 8 and 31.
4. Containers: list mutation beyond comprehension, dict methods beyond subscript.
The six startup-path files need a second pass with different functions before anyone claims they are
covered: poisoning a function the bootstrap uses proves nothing about the corpus, so the map for
those files is still unwritten, and that is a finding rather than a blank.


## Second pass on the six, and why the poison method has a ceiling

The six files that read 474/474 were re-measured with a sharper function each - the behaviour a user
program could plausibly get wrong and the bootstrap could not: `alifType_fromMetaclass` (class creation
with a metaclass), `alifDict_setItem` (mutation), `alifUStr_richCompare` (comparison), `alifSet_discard`,
`alifObject_setAttr` (attribute write), `alifModule_execDef` (module definition execution).

All six still kill 474 of 474.

That is a result about the instrument, not about the corpus. The interpreter's startup module is itself
a large Alif program: it creates classes with metaclasses, mutates dicts, compares strings, discards
from sets, sets attributes and executes module definitions before any test runs. So for these files
there is no function whose poison separates "the bootstrap used it" from "this program used it" -
a bomb cannot express "how much".

The instrument for these six is therefore a counter, not a bomb: count calls per process, subtract the
startup baseline (an empty program), and attribute the rest to the program. That is exactly the
correction the opcode table needed one stage ago, and it is worth writing down that the same mistake -
reading a global signal as coverage - has now appeared twice in this lane in two different instruments.

So the honest state of the map: six files measured per program (LongObject 19, ListObject 19,
FloatObject 14, TupleObject 8, BytesObject 8, SliceObject 31), six files measured only as "live and
exercised by the bootstrap" with the per-program map still unwritten. The corpus lane can start on the
first six now; the second six need the counter before anyone claims they are covered.


## Counter pass: the six, measured per program

Same six files, same functions, instrumented with a call counter instead of a bomb: the count is
printed at exit under a build flag (`-DALIF_OM_COUNT`, absent from every gate build), an empty program
gives the startup baseline, and a program counts as reaching the function only when its count exceeds
that baseline.

| file | function | startup baseline (empty program) | programs above baseline |
|---|---|---|---|
| `TypeObject.cpp` | `alifType_fromMetaclass` | 18 | 8 |
| `DictObject.cpp` | `alifDict_setItem` | 2,311 | 473 |
| `UStrObject.cpp` | `alifUStr_richCompare` | 521 | 377 |
| `SetObject.cpp` | `alifSet_discard` | 182 | 322 |
| `AlifObject.cpp` | `alifObject_setAttr` | 265 | 132 |
| `ModuleObject.cpp` | `alifModule_execDef` | 4 | 22 |

The baseline column is the point of the table: the interpreter calls `alifDict_setItem` 2,311 times
and `alifUStr_richCompare` 521 times before a test runs, which is why poisoning them said 474/474 and
told us nothing. Subtracting that, the map separates: metaclass creation is exercised by 8 programs,
module definition execution by 22, attribute writes by 132, set discards by 322.

`alifDict_setItem` still reads 473 of 474 - every program that builds any dict at all adds to it - so
for that file the counter confirms what the poison suggested: dict mutation is on nearly every
program's path, and a slice touching it is gated by almost the whole corpus rather than by a handful.

The full per-program lists are in the measurement run; the counts above are the summary the corpus
lane needs, and the acceptance rule stays: a new program is accepted when it moves one of these
counts, and it must be a program a person would write - a construct invented to trip one function
closes a gap on paper and proves nothing about users.

## What this map is not

It measures reachability from the corpus, not correctness. A file with 474 deaths has one kind of
evidence (the code runs every time); a file with 8 has another (eight programs pin its behaviour).
Neither says the Rust version, once it exists, agrees with the C++ - that is what the recorded
expectations are for, and why the coverage comes before the port.
