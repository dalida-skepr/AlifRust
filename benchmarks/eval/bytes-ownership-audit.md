# BytesObject ownership audit, before any Rust

Fourth family in the order. 36 functions, 27 reached (75%) on 794 programs with the startup
baseline subtracted, every function counted, statics included.

The shape is unlike the others: the busiest functions are not the object's methods but the
writer, because every bytes literal and every bytes-building path goes through it.

| function | programs | calls |
|---|---|---|
| `alifBytes_asStringAndSize` | 561 | 3,562 |
| `_alifBytesWriter_init` / `_prepare` / `_alloc` | 560 | 4,791 |
| `_alifBytesWriter_finish` | 541 | 4,489 |
| `bytes_hash` | 165 | 1,149 |
| `alifBytes_fromString` | 160 | 1,423 |
| `_alifBytesWriter_dealloc` | 180 | 302 |
| `bytes_concat`, `alifBytes_concat` | 7 | 36 |
| `alifBytes_repr`, `bytes_repr` | 4 | 16 |
| `bytes_newImpl` | 4 | 8 |
| `bytes_subscript` | 3 | 14 |
| `_alifBytes_decodeEscape` | 2 | 4 |
| `bytes_compareEq`, `bytes_richCompare` | 2 | 13 |
| `bytes_length`, `bytes_replaceImpl` | 1 | 2 |

Unreached, 9 of 36: `alifBytes_size`, `_alifBytes_fromBuffer`, `_alifBytes_fromList`,
`_alifBytes_fromTuple`, `_alifBytes_fromIterator`, `alifBytes_fromObject`, `bytes_alloc`,
`bytes_subTypeNew`, `_alifBytesWriter_writeBytes`.

## The boundary

First commit: the writer lifecycle (`_alifBytesWriter_init`, `_prepare`, `_alloc`, `finish`,
`dealloc`) and the constructors that feed it (`_alifBytes_fromSize`, `alifBytes_fromStringAndSize`,
`alifBytes_fromString`), plus `alifBytes_asStringAndSize` and `alifBytes_size`. That is the
561/560/541/160 group - the path every bytes value in every program takes.

Second commit: `bytes_hash`, `bytes_concat` and `alifBytes_concat`, `bytes_richCompare` and
`bytes_compareEq`, `bytes_repr` and `alifBytes_repr`, `bytes_subscript`, `bytes_length`,
`bytes_replaceImpl`.

Stays in C++, with reasons to confirm in the audit of that commit: the `from*` family (buffer,
list, tuple, iterator - all unreached), `bytes_alloc`/`bytes_subTypeNew` (subclass allocation),
`_alifBytes_decodeEscape`, and `alifBytes_fromObject`.

## The five asymmetries

1. **The writer changes storage shape as it grows.** `AlifBytesWriter` holds either its inline
   `smallBuffer[512]`, a bytes object, or a bytearray object, selected by `useSmallBuffer` and
   `useByteArray`, with `overAllocate` and `minSize` deciding how much slack to keep. `_prepare`
   and `_alloc` are the transition, and the 512 boundary is exactly where a port drifts: the
   data has to be copied across the boundary once, and the object references have to be released
   on the way.

2. **`_alifBytes_fromSize`'s `_useCalloc` does not calloc.** Both branches call
   `alifMem_objAlloc` - the calloc is a "need review" comment in the source - and the only
   difference is that the non-calloc path writes the terminating NUL. A port that makes calloc
   mean calloc changes whether the tail of the buffer is zeroed, which nothing may depend on and
   nothing may change either.

3. **`alifBytes_asStringAndSize` has a contract hidden in a null argument.** With `_len ==
   nullptr` it refuses a bytes object that contains an embedded null ("يوجد ثمانية فارغة"),
   because the caller is about to treat the buffer as a C string. With `_len` set it accepts it.
   That is 561 programs' worth of the most-used function in the file, and the branch is easy to
   lose in translation.

4. **The empty singleton.** `_alifBytes_fromSize(0)` returns `bytes_getEmpty()` directly, so the
   borrowing question from the tuple slice applies here too and has to be answered from the call
   sites before the port, not assumed.

5. **The writer holds its buffer as an object reference**, not as raw memory: `buffer` is a bytes
   or bytearray object, and `finish` turns whatever it holds into the result. A port that keeps
   raw memory instead changes the lifetime rules of everything built through it.

## Gate plan

1. Corpus programs first, `.expected` from the C++ build: bytes of lengths 0, 1, 511, 512 and
   513 so the small-buffer boundary is crossed in both directions; a bytes value with an
   embedded null; hash and equality of equal bytes; concat across the boundary; and subscript.
2. Both gates before and after; sabotage that must move the gate: change the small-buffer size
   boundary, or drop the terminating NUL on the non-calloc path.
