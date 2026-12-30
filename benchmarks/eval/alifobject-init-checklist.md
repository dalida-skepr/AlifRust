# AlifObject, first set: init, initVar, new. Effects and how each mistake would be caught

`benchmarks/eval/alifobject-ownership-audit.md` says where the cost is; this file says what the three
functions promise and, for each line, what would catch it if the port got it wrong. That second column
is the point: a wrong refcount usually does not fail a program, it frees something early and crashes
later, or leaks and never crashes at all.

## The three, and the inline they are wrappers around

`alifObject_init(op, tp)` - null check, then `_alifObject_init`, then return `op`.
`alifObject_initVar(op, tp, size)` - null check, `alifObject_init`, then `ALIF_SET_SIZE(op, size)`.
`alifObject_new(tp)` - `alifMem_objAlloc(_alifObject_size(tp))`, then `_alifObject_init`, then return.

The work is in the header inline, so a port that only moves the three bodies moves three null checks
and an allocation and leaves the semantics behind. `_alifObject_init` is:

1. `ALIF_SET_TYPE(op, tp)` - the type pointer.
2. `_alif_incRefType(tp)` - **increments the type's own reference count**, and only when the type has
   `ALIF_TPFLAGS_HEAPTYPE`. For a static builtin type it returns immediately. This increment is
   invisible at every call site: a port that drops it leaks a class object per instance created.
3. `_alif_newReference(op)` - six field writes: `threadID = alif_threadID()`, `padding = 0`,
   `mutex.bits = 0`, `gcBits = 0`, `refLocal = 1`, `refShared = 0`, then the tracer hook
   `_ALIFREFTRACERTRACK(op, Create)`, which calls `_alifRuntime_.refTracer.tracerFunc` when one is
   installed and does nothing when none is.

`ALIF_SET_SIZE` writes the var-object size, after the reference count is already 1.

## Each line, and what would catch it

| line | if the port gets it wrong | caught by |
|---|---|---|
| type pointer written | every isinstance and every slot lookup | the gate, immediately and loudly |
| type refcount incremented | a heap type freed while its instances live: crash or corruption later, and only for programs that create classes | **not the gate on its own.** Needs a program that creates a class, makes instances, and keeps using the class; or a leak counter; or an ASAN build. Treat as unproven until one of those exists |
| `refLocal = 1` | the object is freed on its first decref: double free | the gate, usually as a crash |
| `threadID` / ownership | refcounts land in the wrong owner's counter; a decref from another thread queues to the trash instead of freeing | **not the gate.** This tree has no second thread (`no pthread_create` anywhere), so the gate cannot see it at all |
| `gcBits = 0` | a fresh object inherits tracking bits: collected while reachable | the gate, as a crash, but only for GC-tracked types |
| `mutex.bits = 0` | a lock word carried over from reused memory | nothing in this tree: the GIL is disabled by a commented-out line, so no mutex is ever taken |
| tracer hook | nothing in this build | nothing: no tracer is installed, so the call is a no-op here. It must still be called, because the hook is part of the contract |
| `ALIF_SET_SIZE` after the refcount | wrong `len()` on tuples and bytes | the gate, immediately (281-288 and the tuple programs) |
| allocation failure returns null with no exception | a null dereference at the caller instead of a MemoryError | nothing: the reference does the same, and `alifErr_noMemory` is commented out. Kept identical on purpose |

Two of those - the type refcount and the thread ID - are the ones the gate cannot see, and they are the
two that decide whether this port is real. So the first commit ships with the gate plus one new
program: a class created in Alif, instances made in a loop, the class used afterwards, and the
instance count printed. If that program does not move under a sabotage of the type-refcount line, the
line is unproven and the commit says so.

## Why the increment side is a separate window

`new_reference` and its two public aliases run about 600,000 times per corpus. They write six fields
and call the tracer; there is no branch to hide in, and no output to compare. A port that is wrong
there is a corrupted heap that surfaces in an unrelated program, so it gets its own window, its own
instrument (a counter around the call sites, compared before and after), and the same table above
before any code is written.
