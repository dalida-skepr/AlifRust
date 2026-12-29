# Object model after eval: scope, not a start

Written before any code moves, the way the S7 plan was. Three questions decide whether this is a
normal slice or another architecture job, and the answers below are measured on this box, not read
off the Makefile.

## 1. What the stage owns

The object model is the core object types. Sizes are `wc -l` on `source/AlifCore/Objects/`, taken on
3e369395:

| file | lines |
|---|---|
| `UStrObject.cpp` | 7,164 |
| `TypeObject.cpp` | 5,349 |
| `LongObject.cpp` | 4,729 |
| `DictObject.cpp` | 3,594 |
| `ListObject.cpp` | 2,458 |
| `AlifObject.cpp` | 1,394 |
| `BytesObject.cpp` | 1,279 |
| `FloatObject.cpp` | 1,088 |
| `SetObject.cpp` | 1,058 |
| `ModuleObject.cpp` | 896 |
| `TupleObject.cpp` | 605 |
| `GenObject.cpp` | 352 |
| `SliceObject.cpp` | 201 |
| **total** | **30,167** |

That is about ten times the eval loop. It is not one slice; it is a stage of at least four, and the
split should follow the type families (strings, numbers, containers, the type object itself), not the
file list.

## 2. Does the shipped profile already run Rust for these? Measured by sabotage

Method: for each file, insert `abort();` as the first statement of one hot function, rebuild the
shipped profile, and run a one-line program. If the program dies, the C++ function is on the live
path; if it runs, the Rust version owns it. The build itself is also a probe: the freeze step runs the
interpreter, so a hot enough function aborts the build before any test runs.

Results (shipped profile: `USE_RUST_EVAL=1`, `USE_RUST_RUNTIME=1`, ustr always; `nm` shows 36
`alifRustUStr_`, 5 `alifRustEval_`, 4 `alifRustRuntime_`, 1 `alifRustParser_` and **zero**
`alifRustTypes_` symbols):

| file | sabotaged function | result |
|---|---|---|
| `TypeObject.cpp` | `alifType_genericNew` | aborted at runtime |
| `LongObject.cpp` | `alifLong_fromLong` | aborted during build |
| `DictObject.cpp` | `alifDict_new` | aborted during build |
| `ListObject.cpp` | `alifList_new` | aborted during build |
| `UStrObject.cpp` | `alifUStr_new` | aborted at runtime |
| `TupleObject.cpp` | `alifTuple_new` | aborted during build |
| `SetObject.cpp` | `alifSet_new` | aborted during build |
| `BytesObject.cpp` | `alifBytes_fromStringAndSize` | aborted during build |
| `FloatObject.cpp` | `alifFloat_fromDouble` | aborted at runtime |

So the answer is unambiguous and it is the expensive one: **every object-model file tested still runs
C++ in the shipped profile.** The `ustr` crate's 36 symbols do not displace the C++ entry points that
the rest of the interpreter calls - `alifUStr_new` is C++ and it is on the hot path. The `types` crate
is not linked at all in this profile.

Not tested, and to be treated as C++ until measured: `AlifObject.cpp`, `ModuleObject.cpp`,
`GenObject.cpp`, `SliceObject.cpp`.

Consequence for planning: there is no "already ported" surface to lean on. The object-model stage
starts from zero live Rust on these files, unlike eval, which started with handlers moving one at a
time behind a working loop.

## 3. What the gate compares against now that the eval loop is gone

The eval deletion removed the ability to build a second implementation of the loop. The reference is
frozen at `d4d5688c`, and the corpus expectations are files recorded from that reference. So after the
deletion a slice is gated by:

- the corpus: 568 programs, each compared to its recorded `.expected`, plus 4 known diffs and 2 known
  crashes that can only shrink;
- the benchmark checksums in `benchmarks/eval/`;
- and nothing else.

That is a real gate and it is weaker in one specific way: **it can only catch behaviour a recorded
program exercises.** For eval this was fine because the loop's behaviour was pinned by every program
in the corpus. For the object model it is not fine by default, because a type's behaviour includes
things no conformance program touches - the representation, the allocation path, the refcount
transitions, the error objects.

So the honest position, stated before the work rather than after: an object-model slice is measurable
only where the corpus already looks, and the first job of the stage is therefore not porting but
coverage - the same lesson S7a taught, one level down. Concretely, before any file moves:

1. For each file, list which corpus programs exercise it (the sabotage harness can do this: poison a
   function, run the corpus, record which programs die).
2. Any file whose coverage is thin gets programs first, written against the frozen reference, with
   `.expected` recorded from it.
3. A slice is only opened for a file whose coverage is thick enough that "no expectation moved" means
   something.

What cannot be done any more, and should be said plainly: a divergence found after a slice cannot be
settled by rebuilding the C++ and diffing. It is settled against the frozen binary, which means the
question has to be asked as a program - run it on both and compare - and a behaviour nobody wrote a
program for has no second opinion at all. That is the cost of deleting eval first, and it is paid per
file, in coverage, before the port.

## Shape, in one line

Not a normal slice. It is four or five slices with a coverage campaign in front of them, and the
campaign is the part that decides whether the rest is safe.
