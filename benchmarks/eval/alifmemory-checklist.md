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

## Attempt 1 at `alifMem_alloc`: 69 crashes, cause not found (2026-12-30)

The port was written twice and both times the gate went from 884 passed / 0 failed to
**815 passed / 69 failed**, every failure a segfault (`rc=139`), concentrated in programs
that allocate and free hard: deep recursion (crashes at depth 1000, not only 5000),
circular imports, big output.

What was ruled out:

- **Not the segment writer.** The second attempt kept `alif_allocSeg` in C++ and called it
  through a bridge; the 69 crashes were identical. So the break is in the flow or in the
  state reads, not in the size word or the index arithmetic.
- **Not the offsets.** The startup check covers `AlifMemory` (entries 1-10) and
  `AlifMemBlock` (19-22) and passed in both builds; a mismatch aborts init, and init ran.
- **Not the logic.** The translated flow was compared line by line against `HEAD` and is
  identical: zero check, align, block decision, freed-segment reuse, fit, `freeLast`,
  `newBlock`, `toNext_block`, `allocSeg`.

What is left, in the order worth testing: a state field read through the mirror that C++
also writes on a path this port does not model; the `currentBlock->next_` write when a
block fills; or a call into C++ that re-enters `alifMem_alloc` while the Rust frame holds a
stale `m`/`b`. The next attempt should print the allocator state (head block, free-list
pointer, block count, `curSegIdx`) after each of the first N allocations and diff the two
builds - comparing state, not code, is what this attempt did not do.

Both attempts were reverted; the tree went back to 884 / 0 / 0 with 11 known crashes.
