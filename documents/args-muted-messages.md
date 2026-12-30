# The 28 muted raises in `source/AlifCore/Objects/GetArgs.cpp`

Every branch below returns failure with no exception set, so the caller turns it
into the internal message from `Call.cpp:29-32` (`قام بالإرجاع بدون ضبط خطأ`).
The list is the census taken after the unexpected-keyword raise was restored
(`49908630`); the file holds 28 commented raises again, one of which (line 1725)
is now live.

Three kinds, counted:

| kind | count | what to do |
| --- | --- | --- |
| internal macros (`alifErr_noMemory`, `ALIFERR_BADINTERNALCALL`) | 11 | raise as-is; no user text |
| Arabic text already exists elsewhere in the same file | 12 | lift that text verbatim; do not write new wording |
| no text anywhere in the reference | 5 | needs a decision, listed at the end |

## Reuse the existing Arabic text (12 call sites)

| call site | commented text (English) | Arabic in this file | line |
| --- | --- | --- | --- |
| 1598, 1832 | `takes at most %d %sargument%s (%zd given)` | `"%.150s%s تحتاج %s %d معامل%s (%zd المعطى)"` | 225 |
| 1610, 1844 | `takes no positional arguments` | `"%.200s%s لا تحتاج إلى أي معاملات مكانية"` | 1143 |
| 1616, 1850 | `takes %s %d positional argument%s (%zd given)` | `"%.200s%s تحتاج %s %d معامل%s مكانية (المعطى %zd)"` | 1149 |
| 1673, 1862 | same, minimum branch | `"%.200s%s تحتاج %s %d معامل%s مكاني (%zd المعطى)"` | 1225 |
| 1685, 1913 | `missing required argument '%U' (pos %d)` | `"%.200s%s معامل مطلوب مفقود '%s' (الموقع %d)"` | 1200 |
| 1715, 1938 | `argument for ... given by name ('%U') and position (%d)` | `"معامل لـ %.200s%s معطى بالأسم ('%s') والموقع (%d)"` | 1256 |

The `%U` in the English takes an Alif string and the Arabic uses `%s`; keep the
Arabic conversion, not the English one, because the Arabic lines are the ones
already exercised by the slow path.

## Internal macros (11 call sites)

`184`, `817`, `852`, `1081`, `1581` are `alifErr_noMemory()`; `1009`, `1560`,
`1565`, `1795`, `1800`, `2192` are `ALIFERR_BADINTERNALCALL()`. They need no
wording and are safe to restore on their own.

## No text in the reference: a decision is needed (5 call sites)

| call site | commented text | why it is not just a lift |
| --- | --- | --- |
| 647 | `embedded null byte` | no Arabic form exists anywhere in `GetArgs.cpp`; the closest are the integer-range messages at 401-466, which are a different subject |
| 727 | `embedded null character` | same |
| 830 | `encoded string too long (%zd, maximum length %zd)` | the maximum-length wording at 401-466 is for integers, not for an encoded buffer |
| 2199 | `%.200s() takes no keyword arguments` | no Arabic form in the file; the slow path never needed one because it reaches the unexpected-keyword branch first |
| 2214 | `%s() takes no keyword arguments` | same |

Not restored, and no wording invented for them.

## What is already done

`GetArgs.cpp:1725` (unexpected keyword in the fast path) is live at `49908630`,
with the text lifted verbatim from `GetArgs.cpp:1304`, and
`tests/t18_arg_unexpected_keyword` pins it. Gate on that commit: 887 passed,
0 failed, 898 programs.

## Update, 30 December: the 12 lifts landed, the 11 macros have no macro to lift

The twelve sites whose text already existed are now live, lifted verbatim from
the slow path (`GetArgs.cpp` 225, 1143, 1149, 1225, 1200, 1256). Nothing was
written by hand for them. Gate on this commit: 887 passed, 0 failed, 898
programs; binary md5 `3067077dd7cac4ce1c85bb0b975696db`.

The eleven "internal macro" sites turned out not to be a lift at all. The names
the comments use do not exist in this tree:

- `alifErr_noMemory` is not declared. The nearest thing is
  `alifStatus_noMemory()` (`source/AlifCore/Include/Main/InitConfig.h:23`),
  which **returns** an `AlifStatus` and does not set a thread exception, so it
  cannot stand in for a raise.
- `ALIFERR_BADINTERNALCALL` is not defined anywhere in `source/`.

They are back to being commented, and they need a decision: either a real
setter (a `alifErr_noMemory()` that sets `خطأ_ذاكرة`-style exception, and a
bad-internal-call setter), or they stay muted. Restoring them by inventing a
macro name is not an option, because the build rejects it (measured: the build
fails at `GetArgs.cpp:184` with "not declared in this scope").

Three commented raises remain in `_alifArg_unpackKeywords` (1846, 1858, 1909),
the same three messages as the lifts but with a different indentation and one
different guard; they are next.

## New texts, not from the reference (written 30 December 2026)

Five branches have no wording anywhere in the reference. The owner decided the
port writes them rather than leave a user staring at an internal English
message inside an Arabic language. These are ours, not the reference's:

| call site | reference text | what the port now raises |
| --- | --- | --- |
| 647 | `embedded null byte` | `بايت صفري داخل النص` |
| 727 | `embedded null character` | `محرف صفري داخل النص` |
| 830 | `encoded string too long (%zd, maximum length %zd)` | `النص المُرمَّز أطول من الحد (%zd، والحد الأقصى %zd)` |
| 2199 | `%.200s() takes no keyword arguments` | `%.200s() لا تقبل معاملات بالكلمة المفتاحية` |
| 2214 | `%s() takes no keyword arguments` | `%s() لا تقبل معاملات بالكلمة المفتاحية` |

Recorded here so a later reviewer knows the wording is the port's, not the
reference's, and can change it without hunting for a source line that does not
exist.

## Update, 30 December: the eleven are live, and they needed two new setters

`alifErr_noMemory()` and `alifErr_badInternalCall()` did not exist, so the eleven
branches could not be restored by uncommenting them. Both now exist
(`source/AlifCore/Include/Main/AlifErrors.h`, `Errors.cpp`) and all eleven call
sites are live.

There is **no memory exception type** in this tree: the `_alifExc*` set has no
`MemoryError`. So `alifErr_noMemory()` raises `خطأ_نظام` with the wording the
tree already uses for the same state (`لا يوجد ذاكرة كافية`,
`AlifMemory.cpp:41`). Registering a separate `خطأ_ذاكرة` type is a language
addition, not a port, and stays a decision.

`alifErr_badInternalCall()` has no wording anywhere in the reference; the port
raises `خطأ_نظام` with `نداء داخلي غير صالح`. That text is the port's, not the
reference's, like the five in the section above.

Reachability: out of memory is not reachable from the language in a way this
suite can drive, so the eleven are live but unpinned by a program. Gate with them
live: 888 passed, 0 failed, 899 programs; binary md5
`54157cd21e1ce001577e496546b61ae6`.

`خطأ_ذاكرة` as a separate exception type **may** become a future addition to the
language, but it is out of scope here: adding an exception type is a decision for
the project owner, not a port step. Until then the memory setter raises
`خطأ_نظام` with the tree's own wording.
