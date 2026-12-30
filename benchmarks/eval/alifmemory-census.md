# The allocator's surface, measured: what a program reaches, and what it would notice

Tick instrument, one per function in `AlifMemory.cpp`, statics included, dumped at exit, the empty
program's counts subtracted, over 864 programs. 53 definitions instrumented, 33 reached above baseline.

Read the counts as "programs whose own work reached it", not "programs that use the allocator": every
program allocates, and the baseline subtraction removes exactly that.

## The public entry points this slice changes

| function | programs | calls | what a program must do to reach it | what visibly changes if it breaks |
|---|---|---|---|---|
| `alifMem_objAlloc` | 853 | 598,219 | create any object at all - `اطبع(1)` is enough | everything: null instead of an object is a crash on the next line |
| `alifMem_objFree` | 853 | 281,629 | drop any object - every program's teardown does | a double free crashes; a missed free leaks and the gate never sees it |
| `alifMem_dataAlloc` | 836 | 169,804 | compile or run anything that holds a raw buffer (bytecode, code object, AST) | a bad pointer crashes on first use |
| `alifMem_dataFree` | 836 | 242,308 | the same, on the way out | use-after-free crashes; a missed free leaks |
| `alifMem_objRealloc` | 853 | 10,498 | grow something that holds objects - a list, a bytes, a dict | truncated or aliased data, visible as wrong output |
| `alifMem_dataRealloc` | 853 | 9,507 | the same for raw buffers | the same |
| `alifMem_strDup` | 6 | 8 | a config path that duplicates a C string | a config value read as garbage; 6 programs can see it |

## Reached, but internal - they move with the above or they do not move

`alifMem_alloc` (853, 777,564 - the shared body), `try_alloc` / `not_empty` / `push_` / `try_allocFreeSeg` /
`freeSeg_alloc` / `get_` / `dealloc_` / `freeSeg_dealloc` / `block_alloc` / `toNext_block` / `fSeg_alloc` /
`alif_allocSeg` (the free-list and block machinery), `alif_new` (809), `alif_rawAlloc` (809),
`block_new` (710), `alif_freeLast` (161), `alifMem_newBlock` (68), `block_free` (14),
`alifASTMem_*` (14-853), `alif_dataToAlifMemAlloc` / `alif_objToAlifMemAlloc` / `alif_dataToSysAlloc` /
`alif_objToSysAlloc` (the size-class routers), `fSeg_newBlock` (51).

## Unreached above baseline, and why that is not a coverage claim

- `alif_mainMemoryInit`, `alif_memoryInit`, `alifInterpreterMem_init` - **always called**, so the empty
  program's baseline subtracts them to zero. They are the most-reached functions in the file, not gaps.
- `alifMemError_noMemory`, `alifMemError_tryAllocZero`, `alifMemError_reallocLessThan` - the three
  printers. Only the zero-size one has a language path, and that path is the deliberate divergence
  recorded in `object-model-coverage-v2.md` (the shipped string code raises instead of printing).
- `alif_rawDelete`, `alif_rawRealloc`, `alifMem_wcsDup` - no caller in this tree.
- `objects_count`, `freeBlocks_count`, `currentSeg_size`, `alifMem_sizeAllocated`,
  `fragment_sizeAllocated`, `rawMem_sizeAllocated`, `alif_getMemState`, `get_arr`, `convert_`,
  `return_freeSegs` - introspection, reached by nothing. If the allocator port breaks one, no program
  and no gate will say so; that is what `alloccheck` and the driver list are for.

## What this means for the first commit

The four functions every program uses are `objAlloc`, `objFree`, `dataAlloc`, `dataFree`; the two
reallocs are reached by nearly every program but only ten thousand times; `strDup` is the only one whose
breakage is a wrong value rather than a crash, and only six programs can see it. A corpus program for
this slice should therefore do something that allocates, grows and frees: a loop that appends to a list
and a bytes until both realloc, then drops them - which is what the corpus lane needs in order to shape
its program, and what `alloccheck` cannot cover because it counts rather than exercises.
