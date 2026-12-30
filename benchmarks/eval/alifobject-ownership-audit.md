# AlifObject ownership audit, before any Rust

Fifth family in the order, and the first one whose functions are on *every* program's path: this is
the refcount and attribute machinery, not a type's methods.

Measured with the tuple instrument: one tick in every function in the file, statics included, dumped
at exit, the empty program's counts subtracted, over 863 programs. 54 definitions instrumented, 43
reached.

| function | programs | calls |
|---|---|---|
| `alifObject_init` | 852 | 326,782 |
| `alifObject_initVar` | 852 | 76,949 |
| `_alifObject_computedDictPointer` | 852 | 84,847 |
| `_alifObject_getMethod` | 852 | 57,330 |
| `alifObject_getAttr` | 852 | 29,352 |
| `_alifObject_genericGetAttrWithDict` | 852 | 34,166 |
| `alifObject_genericGetAttr` | 852 | 22,172 |
| `alifObject_str` | 852 | 16,250 |
| `alif_newReferenceNoTotal` | 852 | 10,481 |
| `new_reference` | 851 | 608,458 |
| `_alif_newReference` | 847 | 597,993 |
| `alif_mergeZeroLocalRefcount` | 844 | 344,239 |
| `alif_dealloc` | 844 | 344,055 |
| `alifObject_hash` | 823 | 230,052 |
| `_alif_setImmortalUntracked` / `_alif_setImmortal` | 797 | 6,710 each |
| `alifObject_repr` | 577 | 3,814 |
| `alifObject_getOptionalAttr` | 245 | 6,875 |
| `alifObject_new` | 231 | 1,135 |
| `alifObject_setAttr` / `_alifObject_genericSetAttrWithDict` / `alifObject_genericSetAttr` | 228 | 4,804 each |
| `alifObject_setDeferredRefcount` | 212 | 1,721 |
| `alifObject_isTrue` | 210 | 12,857 |
| `do_richCompare` / `alifObject_richCompare` | 205 | 339,213 |
| `alifObject_richCompareBool` | 202 | 338,806 |
| `alif_reprEnter` / `alif_reprLeave` | 184 | 655 / 654 |
| `alifObject_hasAttrWithError` | 140 | 3,730 |
| `alifCallable_check` | 85 | 2,249 |
| `alif_decRefSharedDebug` / `alif_decRefShared` | 83 | 85 |
| `alif_getConstant` | 82 | 253 |
| `alifObject_selfIter` | 71 | 603 |
| `alifObject_callFinalizer` / `...FromDealloc` | 46 | 95 |
| `alifObject_getAttrString` | 40 | 98 |
| `_alifObject_setAttributeErrorContext` | 40 | 244 |
| `alifObject_setAttrString` | 34 | 378 |
| `none_repr` | 16 | 32 |
| `alifObject_hashNotImplemented` | 5 | 5 |
| `_alifObject_functionStr` | 2 | 4 |

## Unreached, 11 by the tick, 8 in truth

`alifObject_print`, `alifObject_delAttr`, `_alifObject_getDictPtr`, `_alifObject_nextNotImplemented`,
`alifObject_genericSetDict`, `alifTypes_initTypes`, `_alifTrashThread_depositObject`,
`_alifTrashThread_destroyChain`.

Three of the eleven the instrument reports are not functions at all: `ALIF_TYPE`, `ALIF_REFCNT` and
`_alif_getConstantInit` are macros whose definition line the tick inserter mistook for a definition.
They are named here rather than deleted from the count, because the next person to run this instrument
will meet them again.

## What this measurement says about the boundary

The first four rows are the same four functions on 852 of 863 programs, and the reference-count pair
below them runs six hundred thousand times per corpus. That is a different shape from Bytes, where the
busiest function was a constructor on 561 programs: here the cost is spread over every object in the
language, and a mistake is not a wrong answer in one program but a double free everywhere.

So the first commit is not the hottest function; it is the smallest closed set that can be moved
without splitting a lifetime rule across two languages:

- `alifObject_init`, `alifObject_initVar`, `alifObject_new` - initialisation, no refcount decision.
- `new_reference`, `_alif_newReference`, `alif_newReferenceNoTotal` - the increment side only.
- `alif_dealloc`, `alif_mergeZeroLocalRefcount` - **last**, and only with the trash thread and the
  finaliser path written out as a checklist first, because that is where the decrement, the trashcan
  and the weakref/GC hooks meet.

`alifObject_hash`, `alifObject_repr`, `alifObject_str` and the attribute family are separate commits;
the attribute path alone touches the type's `getAttr` slot, the method cache and the computed dict
pointer, and it is the one place where "port the function" and "port the protocol" are the same
question.

## Before the port

A read pass over each function in the chosen set, written out as a checklist the way
`bytes-writer-checklist.md` does it: every field set, every allocation, every reference count, every
branch that can decline. The census says where the cost is; it does not say what a function promises,
and this file will not pretend it does.
