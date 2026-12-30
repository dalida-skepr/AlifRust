# alifObject_repr and alifObject_str: effects, and the branches the corpus cannot see

Read pass before the port, in the shape of `alifobject-init-checklist.md`. These two are the next
commit in the family; they are on 577 and 852 programs respectively.

## alifObject_repr

1. `USE_STACKCHECK` block: an OS stack check that raises MemoryError. **Not compiled in this build** -
   the macro is not defined by the Makefile - so it is not part of the port's behaviour and must not be
   added as "missing".
2. `_v == nullptr` - returns the string `<nullptr>`. A new reference from `alifUStr_fromString`.
3. The type has no `repr` slot - returns `alifUStr_fromFormat("<كائن %s في %p>", name, _v)`. **This
   output contains the object's address**, so a program that prints it produces different text on every
   run. The gate normalises addresses only when both sides print the same number of them, which is why
   this branch is safe to port but unsafe to pin with an exact `.expected`.
4. `_alif_enterRecursiveCallThread(thread, "...")` - a recursion guard. A port that drops it turns a
   recursive repr into a stack overflow instead of a RecursionError. This tree has no second thread, so
   the guard is per-thread bookkeeping that only this function and its sibling use.
5. Call the slot, then `_alif_leaveRecursiveCallThread`.
6. Null result - returned as null, **with the recursion guard already left**: the order matters, or the
   depth counter stays raised and every later call in that thread fails.
7. Non-text result - TypeError naming the returned type, then decref the result. A port that forgets the
   decref leaks one string per bad `__عرض__`.

## alifObject_str

Same shape, three differences that are behaviour:

- an exact text returns **itself with a new reference**, before any slot is consulted;
- no `str` slot - falls back to `alifObject_repr`, not to a formatted placeholder;
- the recursive-call message differs ("أثناء الحصول على نص الكائن" vs "بينما يقوم بجلب دالة العرض
  التابعة للكائن"), and so does the TypeError text ("__نص__" vs "__عرض__"). Message text is output in
  this project; it is not a comment to paraphrase.

## What would catch a mistake, and what would not

| line | if wrong | caught by |
|---|---|---|
| null-object branch | a null deref instead of the text `<nullptr>` | the gate, if any program reaches it - none does today |
| missing-slot placeholder | different text, address-normalised | the gate only if a program prints an object of a type with no repr slot |
| recursion guard entered/left | RecursionError becomes a segfault, or a depth counter stays raised | a program that recurses through repr; **none in the corpus today**, so unproven until one exists |
| guard left before the null return | later calls in the same thread fail | same: unproven |
| decref of a bad slot result | a leak, not a wrong answer | a leak counter; the gate cannot see it |
| exact-text shortcut in `str` | an extra copy, or a wrong reference count | the gate, as a crash, if the reference is wrong |

The two lines this family cannot prove are the recursion guard and the leak. Both need an instrument
that does not exist yet, and both are named here rather than discovered later.
