# Alif (ألف): A Guide to Writing the Language

Alif is an Arabic-first programming language: its keywords and builtin names are Arabic,
and its source is written right to left like ordinary Arabic text. It looks close to
Python at a glance and it is not Python. Its keywords are spelled in Arabic, and several
constructs that a Python-trained writer produces from memory simply do not exist here.

This file is written for someone writing Alif for the first time. Every example in it is a
real program that is executed and checked against its expected output, so the document
cannot quietly drift away from the language.

Read the "Never use these" section first. Most mistakes come from writing something that
looks like Python and is not Alif.

---

## 1. Never use these

None of these forms exist in Alif. Writing them gives `خطأ_نسق` (a syntax error) at compile
time, or appears to work and produces a wrong answer. Do not try any of them:

| Do not write | Because | Write instead |
|---|---|---|
| `f"text {x}"` | there are no f-strings; the Latin `f` is not a prefix (measured: `tests/conformance/probe04_fstring.alif`, a syntax error) | `م"text {س}"` — the prefix is the Arabic letter م |
| `"{}".format(x)` or `"{}".تنسيق(x)` | the string type has no `تنسيق` method | `م"{}"` or `م"{س}"` |
| `elif` / `والا اذا` | there is no "else if" keyword (measured: `tests/conformance/probe05_elseif.alif`, a syntax error) | nest `اذا` inside `والا:` |
| `1e3` or `1.5e-3` | there is no exponent notation for decimals (measured: `tests/conformance/probe06_exponent.alif`, a syntax error) | write the number out: `1000.0` |
| `1_000` | underscores are not allowed in numbers | `1000` |
| `7 / 2`, `7 // 2`, `7 % 2` | `/`, `//` and `%` are not arithmetic operators. `/` is the **line-continuation** character, so `1.0 / 3` fails with «حرف غير متوقع بعد حرف استمرار السطر» - a message about line continuation, not about division, which sends the reader looking in the wrong place | `7 \ 2` divide, `7 \\ 2` remainder, `7 \* 2` floor-divide |
| `2 ** 3` | `**` does not exist (measured: `tests/conformance/probe07_power_star.alif`, a syntax error) | `2 ^ 3` — `^` is the power operator |
| `1 \ 0` | division by zero **crashes the interpreter** (SIGSEGV); it does not raise | check the divisor before dividing |
| `عدد(...)`, `قائمة(...)`, `مجموعة(...)`, `ترتيب(...)`, `مطلق(...)`, `جولة(...)`, `جرد(...)`, `مفتاح(...)`, `قيم(...)`, `خطأ_فهرس` | these names do not exist (measured one by one: `tests/conformance/probe01_names.alif`) | see the builtin table below |
| `غير_متزامن`, `انتظر` | no async support (measured: `tests/conformance/probe03_async.alif`, both are syntax errors because both are reserved words) | restructure synchronously; there is no substitute |
| `التالي`, `عائد`, `ارسل` | no way to advance a generator by hand, and no `عائد` / `ارسل` names | `انتج` does work: a function that contains it returns a `مولد`, consumed by `لكل … في` or a comprehension, and only once |
| `ك` as a variable name | `ك` is the keyword that binds the exception in `خلل … ك س`, so `لكل ك في س:` is a syntax error | name the loop variable something else, such as `مفتاح` |
| `اخيرا:` | no finally block (measured: `tests/conformance/probe02_absent_forms.alif`, a syntax error) | put cleanup after the `حاول`/`خلل` block |
| `خاصية` | it builds a property object and does not make attribute access call it | use a plain method: `س.قيمة()` |
| `خلل*` (exception groups) | it compiles, but running it crashes | use ordinary `خلل` |
| generics with bounds | not available in the language | write the classes out explicitly |

---

## 2. Keywords

These are the words the compiler knows, spelled as it reads them:

| Word | Meaning | Note |
|---|---|---|
| `اذا` | if | `إذا` (with hamza) is also accepted |
| `والا` | else | `وإلا` also accepted |
| `بينما` | while | |
| `لكل` … `في` | for … in | `لكل ع في مدى(3):` |
| `توقف` | break | |
| `استمر` | continue | |
| `دالة` | def | |
| `ارجع` | return | `أرجع` also accepted |
| `صنف` | class | |
| `عند` | with | `عند مورد() ك س:` |
| `حاول` / `خلل` | try / except | `خلل` alone catches anything |
| `اطلق` | raise | |
| `من` | from (in imports, and in `اطلق … من …`) | |
| `ك` | as | |
| `استورد` | import | |
| `عام` | global | `عام س` inside a function |
| `عدم` | None | |
| `صح` / `خطأ` | True / False | `خطا` also accepted |
| `و` / `او` / `ليس` | and / or / not | |
| `هو` | is | `اذا س هو عدم:` |
| `مرر` | pass | |
| `نطاق`, `نهاية`, `نوع`, `مزامنة`, `انتج`, `انتظر`, `اذن`, `حذف` | reserved words in the compiler | some have no usable form today |

---

## 3. Operators

| Operator | Meaning | Example and result |
|---|---|---|
| `+` `-` `*` | add, subtract, multiply | `2 * 3` → `6` |
| `\` | divide (decimal result) | `7 \ 2` → `3.5` |
| `\\` | remainder | `7 \\ 2` → `1` |
| `\*` | floor division | `7 \* 2` → `3` |
| `^` | power | `2 ^ 10` → `1024` |
| `%` | **not** a remainder operator | syntax error |
| `<` `>` `<=` `>=` `==` `!=` | comparisons | `1 < 2 < 3` → `صح` |
| `و` `او` `ليس` | logic | `ليس صح` → `خطأ` |
| `في` / `ليس في` | membership | `1 في [1,2]` → `صح` |
| `هو` / `هو ليس` | identity | `س هو عدم` |
| `~` `<<` `>>` `و` `او` on integers | bitwise | `6 و 3` → `3` |
| `+=` `-=` `*=` … | augmented assignment | `س += 1` |
| `ا … اذا … والا …` | conditional expression | `1 اذا صح والا 2` → `1` |

Chained comparisons work (`1 < 2 < 3` is `صح`), and `و` binds tighter than `او`, as in
Python. Truthiness follows the same rule too: `0`, `0.0`, `""`, `[]`, `{}` and `عدم` are
false, everything else is true. `1 == 1.0` is true, `"1" == 1` is false, and `1 هو 1` is
true while `[] هو []` is false.

Division and remainder signs follow the divisor as in Python: `-7 \\ 2` → `1`, `7 \\ -2` → `-1`.
Floor division rounds down: `-7 \* 2` → `-4`. Power is right-associative: `2 ^ 3 ^ 2` → `512`.

---

## 4. Numbers and strings

- Integers and decimals: `42`, `-7`, `3.5`, `0x1F`, `0o17`, `0b101`.
- **No** exponent form: `1e3` is a syntax error. **No** underscores: `1_000` is a syntax error.
- A decimal that is printed in exponent form uses the Arabic letter `هـ` where C and Python
  use `e`: `10.0 ^ 30` prints `1هـ+30` and `10.0 ^ -30` prints `1هـ-30`. Any program that
  parses printed numbers has to accept that letter.
- Dict keys follow equality, so `صح` and `1` are the same key: `{1: "ا", صح: "ب"}` holds one
  entry, with the value `"ب"`.
- Integers are arbitrary precision: `2 ^ 100` prints all 31 digits, and
  `9223372036854775807 + 1` keeps going. Decimals are IEEE doubles, so `0.1 + 0.2` prints
  `0.30000000000000004`.
- `صحيح(...)` truncates toward zero: `صحيح(3.9)` is `3` and `صحيح(-3.9)` is `-3`.
- Arabic text is counted and indexed by code point, not by byte: `طول("مرحبا")` is `5`,
  `"مرحبا"[0]` is `م`, and iterating a string yields one letter at a time. Combining marks
  count as their own code points, so `طول("مَرْحَبًا")` is `9`. There is no normalisation:
  `"أ" == "ا"` is false.
- Strings use single or double quotes, with `\n` and `\t` escapes as in C.
- Formatted text uses the prefix `م`, the expression in `{}`, and an optional format spec
  after `:`: `م"القيمة {س}"`, `م"{س:>4}"`.

```alif
اطبع("مرحبا")
اطبع(42, -7, 3.5)
اطبع(صح, خطأ, عدم)
اطبع(2 ^ 10)
اطبع(0x1F, 0o17, 0b101)
```
Output:
```
مرحبا
42 -7 3.5
صح خطأ عدم
1024
31 15 5
```

---

## 5. Conditions and loops

`اذا` and `والا`; there is no "else if", so nest `اذا` inside `والا`. `بينما` is the while
loop and `لكل … في` iterates. `توقف` breaks and `استمر` continues.

There is no `والا` block after a loop: `لكل … : … والا:` is a syntax error, so "did it finish
without breaking" needs a flag variable. And iterating a list you modify is live - appending
inside the loop visits the appended items (`tests/conformance/ctrl06_list_mutate.alif`).

```alif
اذا 5 > 3:
	اطبع("أكبر")
والا:
	اطبع("أصغر")
ع = 0
بينما ع < 3:
	اطبع(ع)
	ع += 1
لكل س في [10, 20, 30]:
	اذا س == 20:
		استمر
	اطبع(س)
```
Output:
```
أكبر
0
1
2
10
30
```

Indentation may be tabs or spaces, and mixing them in one file does not fail. The body
starts on the line after the `:` and must be indented deeper than the block header.

---

## 6. Functions

```alif
دالة جمع(ا, ب=10):
	ارجع ا + ب
اطبع(جمع(1))
اطبع(جمع(1, 2))
دالة عدد_المعاملات(*وسائط):
	ارجع طول(وسائط)
اطبع(عدد_المعاملات(1, 2, 3))
```
Output:
```
11
3
3
```

Keyword arguments work: `ج(ب=1, ا=5)`. A default value is evaluated once and shared, so a
list default accumulates across calls. Recursion works.

A nested `دالة` works, including when the enclosing function takes parameters: measured,
`دالة خارج(ع)` containing `دالة داخل()` that returns `ع` returns 5 for `خارج(5)`. A nested
function also closes over the enclosing function's locals, so `دالة داخل(): ارجع س + 1`
inside a function where `س = 10` returns 11.

Assignment is function-local: a plain `ع = 2` inside a function does not change a
module-level `ع`, which stays 1 after the call. A loop variable declared inside a function
is not scoped to the loop - it keeps the last value after the loop ends, and it shadows a
parameter of the same name.

Recursion has a depth guard at roughly a thousand frames: a function that calls itself 998
times deep returns, and 999 raises a catchable `خطأ_اثناء_التشغيل` ("تجاوز الحد الأقصى لعمق
التكرار"), so a `حاول/خلل` around it recovers instead of the process dying. Measured:
`tests/conformance/deep05_limit_exact.alif`. Anything deeper needs an explicit stack.

**The separator between parameters is the Latin comma `,`, not the Arabic `،`.** An Arabic
comma gives a syntax error. Variadic parameters use `*name`, keyword parameters `**name`.

---

## 7. Classes

The constructor is named `__تهيئة__`, and the first parameter is conventionally `هذا`.
No parentheses after the class name.

```alif
صنف نقطة:
	دالة __تهيئة__(هذا, س, ص):
		هذا.س = س
		هذا.ص = ص
	دالة مجموع(هذا):
		ارجع هذا.س + هذا.ص
ن = نقطة(2, 3)
اطبع(ن.مجموع())
```
Output:
```
5
```

Inheritance works: `صنف ابن(اب):`, and a method in the child overrides the parent's. The
parent constructor is called automatically when the child does not define `__تهيئة__`, and
you may call it explicitly to pass arguments: `اب.__تهيئة__(هذا, س)`. Class attributes work
too: `صنف ش: س = 5` then `ش.س`.

Printing an instance always shows `<كائن اسمالصنف في 0x...>`, and defining `__تمثيل__` or
`__نص__` does not change it: there is no way to customise how your object prints (measured: `tests/conformance/probe12_obj_print.alif`).

A context manager uses `__ادخل__` and `__اخرج__` with the `عند … ك …:` form. `خاصية`
does **not** work as a decorator: reading `س.قيمة` returns a property object, not the
value, so use a plain method `س.قيمة()`.

---

## 8. Exceptions

```alif
حاول:
	اطلق خطأ_قيمة("رسالة")
خلل خطأ_قيمة ك خ:
	اطبع("التقطنا:", خ)
دالة افحص(ن):
	اذا ن < 0:
		اطلق خطأ_قيمة("سالب") من خطأ_نوع("سبب")
	ارجع ن
حاول:
	افحص(-1)
خلل خطأ_قيمة ك خ:
	اطبع("التقطنا الثاني")
```
Output:
```
التقطنا: رسالة
التقطنا الثاني
```

- `خلل` alone catches any exception. There is no base exception class: `استثناء`,
  `خطأ_استثناء` and `خطأ_عام` are undefined names (measured,
  `tests/conformance/exc09_no_base.alif`), so a catch-all has to be the bare form.
- `اطلق` with no exception inside a handler re-raises the current one.
- `اطلق … من …` raises with a cause.
- There is no `اخيرا:` (measured, `probe02_absent_forms.alif`) and no `خلل*` (`195_exception_group_star.alif`).

---

## 9. Collections

```alif
س = [1, 2, 3]
س.اضف(4)
اطبع(س, س[1:3], طول(س))
ق = {"ا": 1, "ب": 2}
ق["ج"] = 3
اطبع(طول(ق), ق["ب"])
اطبع({1, 2, 2, 3})
اطبع([ع * 2 لكل ع في مدى(3)])
```
Output:
```
[1, 2, 3, 4] [2, 3] 4
3 2
{1, 2, 3}
[0, 2, 4]
```

Comprehensions work for lists and sets: `[expr لكل س في source]`, with an optional
`اذا condition`. Slicing and indexing work on strings and lists: `س[0]`, `س[-1]`,
`س[1:3]`, `س[:2]`, `س[2:]`.

---

## 9b. String methods that exist

These are the string methods that actually work. Anything else gives
`خطأ_صفة: الكائن 'نص' لا يملك هذه الصفة '…'`:

| Method | Effect | Example |
|---|---|---|
| `جرد()` | strip surrounding whitespace | `"  ابج  ".جرد()` → `"ابج"` |
| `يبدا_ب(ن)` | does it start with ن | `"ابج".يبدا_ب("ا")` → `صح` |
| `ينتهي_ب(ن)` | does it end with ن | `"ابج".ينتهي_ب("ج")` → `صح` |
| `استبدل(قديم, جديد)` | replace every occurrence | `"ابج".استبدل("ب", "س")` → `"اسج"` |
| `اوجد(ن)` | index of first occurrence, or -1 | `"ابج".اوجد("ب")` → `1` |
| `هل_حرف_عدد()` | are the characters digits | `"12".هل_حرف_عدد()` → `صح` |

Missing, and commonly guessed: `عليا` and `سفلى` (no case conversion at all), `قسم`
(no split), `انضم` (no join), `بدل`, `تنسيق`.

`هل_حرف_عدد()` does not do what its name says: it tests "letter or digit", not "digit",
over Unicode code points. Measured: `"!"`, `" "` and `""` give `خطأ`, while `"ا"`, `"5"`
and `"٢"` give `صح`. There is no way in the language to test whether a character is a
digit - `isdigit` and `isdecimal` are not exposed - so write the check yourself or compare
the character explicitly against `"0"` through `"9"`.

---

## 9c. Files

Files are opened with `افتح(name, mode)`; the modes are `"ق"` read, `"ك"` write and `"ض"`
append. The handle has `اقرا()` and `اكتب(text)`, and `اغلق()`.

A handle cannot be iterated (measured: `tests/conformance/io02_lines.alif`, `خطأ_نوع`), and there is no split or join (measured: `tests/conformance/io05_read_lines.alif`)
on strings, so line handling means `اقرا()` and then a loop over the characters. Opening a
missing file raises `خطأ_نظام_تشغيل` with a raw tuple message,
`(2, 'No such file or directory')`.

```alif
س = افتح("ملف_مثال.الف", "ك")
س.اكتب("سطر اول")
س.اغلق()
س = افتح("ملف_مثال.الف", "ق")
اطبع(س.اقرا())
س.اغلق()
```
Output:
```
سطر اول
```

Opening a missing file for reading raises, and an ordinary `حاول`/`خلل` catches it.
Closing matters: a file left open is not flushed.

## 10. Formatted text

Supported specs: alignment `>` `<` `^` with a width (`{س:>4}`), zero fill and sign
(`{س:04}`, `{س:+}`), precision as `.2` with no letter (`{س:.2}` gives `3.14`), and `%`.
Type letters are **not** supported: `{س:.2f}`, `{س:e}` and `{س:g}` raise
`خطأ_قيمة: رمز تنسيق غير معروف`.

The full measured set (both builds, `tests/conf430_format_specifiers.alif`):

| specifier | result |
|---|---|
| `{255:x}`, `{255:o}`, `{255:b}` | `خطأ_قيمة: رمز تنسيق غير معروف 'x' لكائن من النوع 'صحيح'` - no hex, octal or binary |
| `{3.14159:.2f}`, `{1234567:.2e}` | `خطأ_قيمة: رمز تنسيق غير معروف 'f'` / `'e'` - no fixed or scientific notation |
| `{3.14159:.2}` | `3.14` - precision without a type letter works |
| `{5:+}`, `{-5:+}` | `+5`, `-5` |
| `{0.25:%}`, `{0.1234:.2%}` | `25.000000%`, `12.34%` |

The set is not a subset anyone would guess: `%` and `+` work while `f` does not, and `.2`
truncates a float while `.2f` is an error. The error names the character and the value's type,
which is how a reader can tell an unsupported specifier from a broken format string.

```alif
س = 5
اطبع(م"القيمة {س}")
اطبع(م"{س:>4}|")
اطبع(م"{س + 1}")
```
Output:
```
القيمة 5
   5|
6
```

---

## 11. Imports

```alif
استورد الرياضيات
اطبع(الرياضيات.جذر(16))
من الرياضيات استورد جذر ك ج
اطبع(ج(25))
```
Output:
```
4.0
5.0
```

Search order: a module file sitting beside the program is found first, then the standard
library. There is no environment variable that adds a path, so a module in any other
directory is simply unreachable and the fix is to move the file, not to configure anything.

A module can export functions, variables and classes. A name starting with `_` is skipped by
`من وحدة استورد *` but is still reachable as `وحدة._اسم`; there is no other privacy rule, so
treat the underscore as the only convention.

The file extension must be the Latin `.alif` or `.aliflib`: `وحدة_مهارة.alif` is importable as `وحدة_مهارة`, while
`وحدة_مهارة.الف` is not found (`خطأ_مكتبة_غير_موجودة`). There is no environment-variable
search path. A module's top-level names are reached with a dot: `وحدة_مهارة.س`.

### 10a. Container methods that exist

Measured by reading each attribute and catching `خطأ_صفة`, on both builds
(`tests/conformance/lib05_list_methods.alif`, `lib06_dict_methods.alif`,
`lib07_set_methods.alif`).

| Type | Methods that exist | Missing |
|---|---|---|
| list | `اضف` (append), `ادرج` (insert), `رتب` (sort in place) | `ازل`, `فهرس`, `عد`, `افرغ`, `اقلب`, `انسخ`, `مد`, `وسع` |
| dict | `مفاتيح`, `قيم`, `عناصر` (only `عناصر` is iterable; `مفاتيح` and `قيم` print but cannot be looped over) | `احصل` (no get), `حدث`, `ازل`, `افرغ`, `انسخ`, `اضف`, `مد` |
| set | `اضف` | `ازل`, `اتحاد`, `تقاطع`, `فرق`, `انسخ`, `افرغ`, `مد` |

The practical consequences, because these are the holes that change how a program is
written: a dict key cannot be removed at all, a set element cannot be removed, a list cannot
remove an item or report an index, and there is no `get`, so every read of a possibly missing
key needs a membership test first (`اذا "ك" في ق:`).

`حذف` is reserved but has no usable form (`حذف ق["ا"]` is a syntax error), and there are no
dict comprehensions (`{ك: ق[ك] لكل ك في ق}` parses today and then crashes on both builds: SIGSEGV on the C++ reference, abort with `alif-eval: opcode 93 is not ported yet` on the Rust loop - measured in `tests/conformance/210_dict_comprehension.alif`). To drop a key, build a
new dict, which is measured in `tests/conformance/dict03_remove_workaround.alif`:

```alif
ج = {}
لكل مفتاح, قيمة في ق.عناصر():
	اذا مفتاح != "ا":
		ج[مفتاح] = قيمة
```

### 11a. What the standard modules actually contain

Measured by asking each module for the name and catching the error, on both builds. A name
that is not listed here was tried and is missing.

| Module | Names that exist | Names that are missing |
|---|---|---|
| `الرياضيات` | `جذر`, `لوغ`, `جيب`, `ظل`, `درجة`, `راديان` | `مطلق`, `تاو`, `جتا`, `تمام`, `اس`, `اس10`, `تقريب`, `اقصى`, `ادنى`, `جمع`, `متبقي`, `عشوائي` |
| `الوقت` | `وقت` | `نوم`, `تاريخ`, `ساعة`, `عداد` |
| `النظام` | `مسار` (list of search paths), `منصة` (`"لينكس"`) | `وسائط`, `خروج`, `اصدار`, `بيئة` |
| `عشوائي` (native) | `عشوائية` class with `عشوائي()`, `بذرة` | `اختيار`, `خلط`, `منتظم` — those are in `library/العشوائي.aliflib`, a different import |

The random generator is bit-compatible with CPython's Mersenne Twister: `عشوائي.عشوائية(42)`
then `عشوائي()` gives `0.6394267984578837`, then `0.025010755222666936`; seed 7 gives
`0.32383276483316237` then `0.15084917392450192`. Two instances with the same seed agree,
and drawing from one advances only that one. This is a guarantee, not an accident: someone
"improving" the generator breaks every program that ever seeded it, and
`tests/conf428_random_seed.alif` fails if they do. The compatibility stops at `random()`:
`خلط` is **not** Python's shuffle algorithm - it is bit-compatible on `random()` and not on
`shuffle` - so its permutation differs from `random.shuffle`. Anyone who assumes otherwise
will get a different list and blame the port. Pinned as it is in
`tests/conf429_random_shuffle.alif`.

Two traps around module attributes:
- There is no inline lambda: `دالة(): تعبير` as an argument is a syntax error at the
  colon (measured while writing `tests/conformance/222_math_surface.alif`). A probe that
  wants to try several calls has to write them out as separate حاول/خلل blocks.
- The name after the dot has to be an Arabic identifier. `النظام.stdin` is a syntax error, and
  so is `النظام.خطأ` because `خطأ` is a keyword.
- `من الرياضيات استورد لا_يوجد` and the same with `الوقت` or `النظام` used to crash the
  process with SIGSEGV; since main 7ae2e254 they raise `خطأ_استيراد` with the name and the
  module in the message, so a wrong name in an import line is a catchable error now
  (measured: `tests/conformance/106_import_missing_name.alif`).

---

## 12. Builtins that exist

| Name | Effect | Note |
|---|---|---|
| `اطبع` | print arguments, joined by one space and ended with a newline | no separator or terminator argument: `فصل=` raises a vague system error, `نهاية=` is a syntax error because `نهاية` is reserved |
| `ادخل` | read a line of input | |
| `طول` | length of a string, list or dict | fails on a set today (measured: `tests/conformance/probe10_set_len.alif`) |
| `مدى` | range of numbers | returns a range object; wrap in `[...]` or use in `لكل` |
| `نص` | convert to string | |
| `صحيح` | convert to integer; also parses a string, trimming spaces, and rejects `"12.5"` and `"abc"` with a catchable error (measured: `tests/conformance/conv01_str_int.alif`) | |
| `عشري` | convert to decimal; parses `عشري("1.5")` (measured: `tests/conformance/conv02_float_parse.alif`) | |
| `قاموس` | build a dict | unusable in every form: `قاموس([("ا", 1)])`, `قاموس([])` and bare `قاموس()` all raise «خطأ_نظام: <صنف 'فهرس'> قام بالإرجاع بدون ضبط خطأ», and the traceback names line 1 instead of the call site (measured: `tests/conformance/dict02_ctor_forms.alif`); use `{}` |
| `مميزة` | build a set | |
| `اقصى` / `ادنى` | largest / smallest | |
| `مرتب` | sorted copy | |
| `تعداد` | enumerate | |
| `نوع` | type of an object | |
| `خطأ_قيمة`, `خطأ_نوع`, `خطأ_اسم`, `خطأ_نظام`, `خطأ_نسق`, `خطأ_مؤشر`, `خطأ_اثناء_التشغيل`, `خطأ_صفة`, `خطأ_فائض`, `خطأ_مفتاح`, `خطأ_استيراد`, `خطأ_نظام_تشغيل` | the exception types that exist (each was raised and caught) | |

Names a Python-trained reader expects and that do **not** exist: `عدد`, `قائمة`,
`مجموعة`, `ترتيب`, `مطلق`, `جولة`, `جرد`, `اقلب`, `مفتاح`, `قيم`, `عناصر`, `حد_اقصى`,
`حد_ادنى`, `جمع`, `اي`, `كل`, `نقطي`, `خطأ_فهرس`.

---

## 13. Error message shapes

| Situation | Message as printed |
|---|---|
| syntax error | `خطأ_نسق: ('خطأ في النسق', ('file name', line, column, source line, ...))` |
| unknown name | `خطأ_اسم: الاسم 'س' غير معرف` |
| missing attribute | `خطأ_صفة: الكائن 'نص' لا يملك هذه الصفة 'تنسيق'` |
| uncaught exception | `خطأ_اثناء_التشغيل: …` followed by a traceback with file and line |
| division by zero | no message: the process crashes |

---

## 14. Ten mistakes a model makes when writing Alif from memory

1. **The `f` prefix instead of `م`** in formatted strings: `f"…"` is a syntax error. The
   correct form is `م"…"`.
2. **Division and remainder**: `/`, `//` and `%` do not exist (measured: `tests/conformance/probe08_slash.alif` - `/` is the line-continuation character, so it fails as a syntax error); the correct forms are `\`,
   `\\` and `\*`.
3. **`**` for power**: the correct operator is `^`, and `**` is a syntax error.
4. **The Arabic comma `،` between function parameters**: it must be the Latin `,`.
5. **`elif` or `والا اذا`**: neither exists; nest `اذا` inside `والا`.
6. **`__init__` in Latin letters**: the constructor is `__تهيئة__`, and `__ادخل__` /
   `__اخرج__` are the context-manager pair. Defining `__init__` is accepted but it is never
   called, so attributes set there do not exist (measured: `tests/conformance/probe09_init.alif`).
7. **`None` / `True` / `False`**: the language uses `عدم`, `صح`, `خطأ`.
8. **`raise` / `try` / `except` / `import` in Latin**: use `اطلق`, `حاول`, `خلل`, `استورد`.
9. **Invented builtins** (`قائمة`, `عدد`, `مطلق`): they do not exist; see the table above.
10. **Assuming `خلل` alone is an error**: `خلل` with no type catches anything, and `اطلق`
    with no exception inside a handler re-raises the current one.

---

## 15. What not to assume

Every item in this section was measured on both builds unless it says otherwise.

- No generics with bounds, no async. Generators do exist (`انتج`), see the generator row in
  the table of section 2.
- No `اخيرا:` block (measured, `probe02_absent_forms.alif`) and no `خلل*` (`195_exception_group_star.alif`).
- `خاصية` does not work: reading the attribute returns a property object.
- Division by zero crashes the whole process: check before dividing.
- A call with more positional arguments than the function takes raises `خطأ_نوع` in the C++
  reference but kills the Rust build outright, so check argument counts before a call rather
  than relying on the error.
- `+` with a string or list on the left and an incompatible right operand crashes the
  process with no message (`"ا" + 5`, `"ا" + [1]`, `[1] + "ا"`). The same mix with an int
  on the left raises `خطأ_نوع` cleanly. Check the types before concatenating.
- The index error is `خطأ_مؤشر`, not `خطأ_فهرس`.
- `طول` on a set or on a `مدى` fails today (measured: `tests/conformance/probe10_set_len.alif`): use `مميزة([...])`, print it directly, or
  convert it to a list with a comprehension.
