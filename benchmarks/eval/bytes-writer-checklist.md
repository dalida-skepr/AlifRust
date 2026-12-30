# Bytes writer and constructors: the C++ effects, one line each

Written before the port, as AGENTS.md requires: comparing two implementations by reading them
side by side finds wrong lines, only a checklist finds an absent one. Every line below is a field
set, an allocation, a reference count, or a branch that can decline. The port is checked against
this file, not against its own reading of the C++.

`AlifBytesWriter` (AlifCore_BytesObject.h): `buffer` (object or null), `allocated`, `minSize`,
`useByteArray`, `overAllocate`, `useSmallBuffer`, `smallBuffer[512]`. `offsetof(smallBuffer)` is
36 on x86_64 and `sizeof` is 552; the Rust mirror is `#[repr(C)]` with the same field order.

## _alifBytesWriter_init
- `memset(writer, 0, offsetof(AlifBytesWriter, smallBuffer))` - the header only. **`smallBuffer`
  is not zeroed**, and that is not an oversight to clean up: it costs nothing and nothing reads it
  before writing. No allocation, no reference count.

## _alifBytesWriter_dealloc
- `ALIF_CLEAR(buffer)`: decref `buffer` if non-null, then set it to null. No allocation.
- It does not reset the flags or `allocated`, so a writer that is deallocated and reused keeps its
  shape. Nothing in the tree reuses one.

## _alifBytesWriter_alloc
- sets `useSmallBuffer = 1`, `allocated = sizeof(smallBuffer)` (512), then delegates to
  `prepare(smallBuffer, size)`. It never allocates by itself.

## _alifBytesWriter_prepare
- `size == 0` returns `str` unchanged: no state change at all, so a zero-size write cannot cross
  the boundary.
- `minSize + size` overflowing `ALIF_SIZET_MAX` - dealloc and return null.
- `newMinSize > allocated` - one call to `resize(newMinSize)`; its result becomes the return value.
- **`minSize` is set to `newMinSize` even when `resize` failed** and returned null. The writer is
  already deallocated at that point, so the write is dead, but a port that skips the assignment on
  the failure path is not the reference.

## _alifBytesWriter_resize
- `allocated = size`; if `overAllocate`, `allocated += allocated / OVERALLOCATE_FACTOR`
  (overflow-guarded).
- `pos = str - asString()`, taken **before** the shape changes, because it is the offset inside the
  old storage.
- `useSmallBuffer == 0` - resize the existing object in place (`_alifBytes_resize` for bytes,
  `alifByteArray_resize` for bytearray). Failure deallocs the writer and returns null.
- `useSmallBuffer == 1` - **the boundary crossing**: create a bytes or bytearray object of
  `allocated` bytes (null - dealloc, return null), `memcpy` `pos` bytes from `smallBuffer` into it,
  then `useSmallBuffer = 0`. The new object is owned by `buffer` and carries no extra reference;
  `smallBuffer` is inline and is not freed.
- sets `writer->allocated = allocated` in both paths and returns `asString() + pos`.

## _alifBytesWriter_finish
- `size = str - asString()`.
- `size == 0 && !useByteArray` - clears `buffer` and returns the **empty singleton, borrowed**:
  `alifBytes_fromStringAndSize(nullptr, 0)` returns it without taking a reference. Every other
  return from `finish` is a new reference, so this one path hands back an object the caller must
  not decref. It is the same borrowing question the tuple slice had, answered here.
- `useSmallBuffer` - returns `fromStringAndSize(smallBuffer, size)`, a new reference; the writer
  keeps its small buffer.
- otherwise - takes `buffer`, sets `buffer = nullptr` (ownership transfer), and if `size !=
  allocated` shrinks the object to `size` (`_alifBytes_resize`, or `alifByteArray_resize` which
  decrefs the result on failure).

## _alifBytes_fromSize(size, useCalloc)
- `size == 0` - the empty singleton, borrowed, before any allocation.
- `size > ALIF_SIZET_MAX - ALIFBYTESOBJECT_SIZE` - overflow error, null.
- **Both `useCalloc` branches call `alifMem_objAlloc`.** The calloc is a "need review" comment in
  the source; the only difference is that the non-calloc path writes `val[size] = 0`. A port that
  makes calloc mean calloc changes whether the tail is zeroed, which nothing may depend on.
- allocation failure returns null with no exception set (the `alifErr_noMemory` call is commented
  out) - kept as is.
- `alifObject_initVar(..., &_alifBytesType_, size)` and `hash = -1`.

## alifBytes_fromStringAndSize(str, size)
- `size < 0` - SystemError, null.
- `size == 1 && str != nullptr` - the one-byte singleton from `bytesCharacters`, **borrowed**.
- `size == 0` - the empty singleton, borrowed.
- else `_alifBytes_fromSize(size, 0)`; a null `str` returns the object as allocated (uninitialised
  contents, NUL-terminated); otherwise `memcpy` of exactly `size` bytes.

## alifBytes_fromString(str)
- `strlen`, overflow check, `size == 0` - empty singleton (borrowed), `size == 1` - singleton
  (borrowed).
- else allocates directly (not through `_alifBytes_fromSize`) and copies **`size + 1`** bytes, so
  the terminator comes from the source.

## alifBytes_asStringAndSize(obj, &str, len)
- `_str == nullptr` - returns -1 with **no exception set** (the BADINTERNALCALL is commented out).
- not bytes - TypeError naming the type.
- `_len != nullptr` - sets the length and accepts an embedded null.
- `_len == nullptr` - requires `strlen(str) == size`, else ValueError "يوجد ثمانية فارغة": the
  caller is about to treat the buffer as a C string.

## What the corpus can reach, and what it cannot
Reached by tests/conformance/281-288: all of the above except `_alifBytesWriter_writeBytes` and
the `from*` family (`fromBuffer`, `fromList`, `fromTuple`, `fromIterator`, `fromObject`), which
stay in C++ and go into the coverage table. `bytes_concat` and the membership path are dead in
this language - `ب + ب` and `"a" في ب` both raise خطأ_نوع (287) - so they are not a slice and get
no sabotage.
