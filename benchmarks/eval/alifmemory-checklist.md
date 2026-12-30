# The allocation path: effects, and what would catch each mistake

Read pass before the allocator port, in the shape of the bytes and init checklists.
`benchmarks/eval/alifmemory-census.md` says who reaches what; this says what the code promises.

## The contract nobody writes down: the size word

Every block returned by `alifMem_alloc` carries its own aligned size in the word **before** the
pointer: `*(AlifUSizeT*)_ptr - 1`. `free`, both reallocs and all four size-class routers read it back.
So the allocator's real contract is "return a pointer eight bytes past a size word", and a port that
returns the block start, or that stores an unaligned size, breaks every caller in the interpreter with
a wrong-length copy rather than a crash.

`_size` is aligned up by `ALIGNMENT` (8) before anything is stored, and the check against `BLOCK_SIZE`
is made on the **aligned** size, not on what the caller asked for.

## The counter is not where you would put it

- `alifMem_objAlloc` increments `objNums`, `alifMem_dataAlloc` does not.
- `alifMem_objFree` decrements it, `alifMem_dataFree` does not.
- **The four realloc routers increment it too** - `alif_dataToAlifMemAlloc`, `alif_objToAlifMemAlloc`,
  `alif_dataToSysAlloc`, `alif_objToSysAlloc` each do `ALIFMEM_OBJNUMS++`. So a data realloc that moves
  a buffer raises the object counter, which is the opposite of what the four public functions suggest.

`alloccheck` covers the first two lines and **not the third**: it calls the four public functions and
nothing else. The router increments are unproven until a driver grows a buffer across a size class, and
that is written here rather than discovered later.

## The branches that refuse

- `_size == 0` - prints «محاولة حجز 0 في الذاكرة» and returns null. The only language path is the
  split-with-empty-separator divergence already recorded; the shipped path does not reach it.
- `size_ > BLOCK_SIZE` - the whole block allocator is bypassed and the request goes to the system
  allocator (`alif_rawAlloc`), which is a different lifetime: `delete[]` on the size word.
- Realloc from system allocation down into a block - `alifMemError_reallocLessThan()` prints and
  returns **null**: a shrink that would cross from system memory back into a block is refused rather
  than performed. No program in the corpus has been shown to reach it; it is named here so a port does
  not "fix" it into a silent success.
- `alifMem_newBlock` failing returns null with no exception, as everywhere else in this file.

## What would catch each mistake

| line | if wrong | caught by |
|---|---|---|
| the size word | wrong-length copies, truncated or over-read buffers | objmem01 (grows a list to 50,000 and a text by concatenation) and the whole corpus |
| aligned vs requested size | a block that overlaps the next one | the corpus, as corruption; objmem01 is the dense case |
| `objNums` on alloc/free | the counter drifts | alloccheck |
| `objNums` on the realloc routers | the counter drifts only on reallocs | **nothing today** - needs a driver that grows a buffer across a size class |
| the sys-to-block refusal | a realloc that should refuse silently succeeds | **nothing**: no program reaches it, and a wrong answer there is invisible |
| zero-size print | a message appears or disappears on a path that already diverges | the recorded divergence, not the gate |

## Order for the port

1. `alifMem_alloc` itself - the alignment, the size word, the block decision - with the mirror for the
   state and bridges only for `try_alloc`, `alif_allocSeg`, `alif_freeLast`, `alif_rawAlloc`,
   `alifMem_newBlock`.
2. The four public functions, which become the counter plus a call.
3. The two reallocs and the four routers, last, because that is where the counter asymmetry and the
   refusal live.

`objmem01` is the proof for 1 and 3; `alloccheck` is the proof for 2; and the router increment stays
unproven until the driver in this file exists.
