# What the language does not have

**A user class is a bag of attributes and methods.** Nothing in the builtin layer dispatches to a
user dunder: length, iteration, indexing, membership, equality, `نص`, dict key and set member are all
answered by the builtin type of the object and never by the class. `__طول__`, `__تكرار__`, `__فهرس__`
and `__احتواء__` on a class are never consulted (objabs01_protocol_gap); `__eq__` is ignored and
`in` is an identity scan (dunder02, dunder03); `__نص__` is ignored and printing an instance yields an
address; an instance cannot be a dict key or a set member at all (dunder04, dunder06). A class can
therefore not be made sequence-like, sized, iterable, comparable or hashable in this language.

That one sentence decides what in the Abstract layer is even reachable from the language, and it is
the reason the object-model lane should read this page before porting that file.

**Arabic-Indic digits are refused.** `صحيح("١٢٣")` raises خطأ_قيمة: the language declines its own
script's numerals. For an Arabic-first language whose users type Arabic numerals, that is met on a
first program rather than in a corner - a user cannot parse a number written the way they write
numbers (objnum20_int_boundaries). Between this and the sentence above, the two say what a user
cannot do without being taught.

**A generator is loop-only.** Its type is `مولد` and it has no methods: `التالي`, `ارسال`, `اغلاق`, `ارم`,
`عنصر` and `قيمة` are all خطأ_صفة, so a generator can be consumed by `لكل` and in no other way - no next
item, no send, no early close (objgen13_surface). The word every other language teaches for this is the
one that fails here.

Measured, with the program behind each line. This is the list a reader needs when asking "can I do X
here", as opposed to `documents/disabled-calls.md`, which is about code that exists and is disabled.

## Statements and control flow

- **No `اخيرا`.** A `حاول` with `اخيرا` is a syntax error at the keyword, so there is no finally clause
  and therefore no guaranteed cleanup on an exception. A user who opens a file inside a `حاول` and
  hits an error leaks the handle: `objio28_closed_handle` shows that close is the only thing that
  releases the buffer, and `objio24`/`objio26` show the buffer holds up to 4096 characters before it
  flushes. Nothing in the corpus can close a file on the error path except a handler that chooses to.
- **No `elif`.** Nested `اذا` is the only form.
- **No keyword or default arguments**, so no function can be called in a named or partial way.
- **No `ك` binding on a bare handler** - the `ك` form needs a specific exception class.
- **No tuple unpacking** in assignment or in a `لكل` target.

## Operations that do not exist on containers

- **Slice assignment.** `م[1:2] = [7, 8, 9]` raises خطأ_نوع "مؤشر التكرار يجب أن يكون عدد صحيح,
  وليس 'قطع'" - the slice object reaches a path that only accepts an integer. A list cannot be
  assigned through a slice at all (objlist38_raise_paths), which makes it a different data structure
  from the one the surrounding C++ assumes.
- **Slicing a tuple.** The same error for `ت[1:]` (objset01_methods_and_ops); lists slice, tuples do
  not.
- **Set algebra.** `|`, `&` and `-` are all خطأ_نوع "عملية غير مدعومة" on sets, and there are no
  methods for union, intersection or difference (objset01_methods_and_ops).
- **Dict merge.** `د | {...}` is خطأ_نوع "عملية غير مدعومة" (objerr01_classb_shortlist).

## Two module namespaces, and the builtin one is half empty

The same capability is reachable under two names, and they do not agree:

- `عشوائي` is the builtin module. It imports, and every function is absent, because its module
  definition carries no method table (`rust-port/modules/random_def.cpp:68` - `.base`, `.name`, `.size`,
  `.slots`, and no `.methods`, while `_alifRustRandomMethods_` sits directly above it, unused).
  `العشوائي`, the library package in `library/العشوائي.aliflib`, works: `العشوائي.عشوائي()` returns a
  float.
- `الترميزات` is a library package that exposes only its own Alif functions - `تسوية_الترميز` exists,
  `سجل` does not. The builtin `سجل` lives on `برمجيات_الترميز`.

So the answer to "the module binds and exposes nothing" is not one bug: it is a builtin module definition
missing its method table (عشوائي), a library package that re-exports only its own names (الترميزات), and
a naming split between the C++ originals and the port (below). objmod15_two_namespaces pins all three.

## The module naming map

Two namespaces, measured on both binaries. "Builtin" is the C++/Rust module registered in
`source/AlifCore/Objects/Config.cpp`; "library" is a package under `library/`. Where both exist they do
not agree, and the library one is usually the one that works.

| capability | builtin name | library package | works | names measured |
|---|---|---|---|---|
| time | `الوقت` | none | builtin | `الان`, `غفوة`, `وقت`, `منسق` exist; `نوم`, `تاريخ`, `ساعة`, `عداد` absent (the C++ names) |
| math | `الرياضيات` | none | builtin | `جذر`, `حد_اعلى`, `حد_ادنى`, `جيب`, `تجيب`, `ظل`, `درجة`, `مسافة`, `قيمة_مطلقة`, `المضروب`, `قم_اكبر`, `لوغ` exist; `باي`, `اس`, `قوة`, `تقريب` absent |
| random | `عشوائي` | `العشوائي.aliflib` | library | the builtin has no method table at all; `العشوائي.عشوائي()` returns a float |
| codecs | `برمجيات_ترميز` (also `برمجيات_الترميز`) | `الترميزات/` | both, different names | builtin has `سجل`; the library package has `تسوية_الترميز` and not `سجل` |
| os | `واجهة_نظام_يونكس` | `نظام_التشغيل.aliflib` (a wrapper) | both, same names | `حالة`, `محتويات_المجلد`, `اوجد_مجلد`, `عدد_المعالجات`, `اجلب_مسار_العمل` exist on both; `موجود` absent. `عدد_المعالجات()` returns عدم (objmod14_os_calls) |
| json | `تبادل` | `التبادل.aliflib` (a wrapper that re-exports) | both, same names | **there is no JSON.** The whole surface is `افتح`, a function returning a `غلاف_النص`, and `غلاف_النص`, a type; no parse, no dump under any name probed. `افتح("نص")` treats the argument as a path and raises خطأ_نظام_تشغيل, and `افتح(ملف_مفتوح)` segfaults in both builds (objjson01_open_file_object, known crash) |

Two more measured facts: `مكتبة_الاستيراد/` is a directory with no `__تهيئة__`, and importing it raises
`خطأ_اسم: الاسم '_مسار_مساحة_اسماء' غير معرف` - an internal bootstrap name leaking to the user instead of
a module error. And a module name that is not registered does not always raise: `الترميزات` is a library
package, so it imports, while `رياضي` raises خطأ_مكتبة_غير_موجودة.

## The math module exists under a name nobody guesses

`رياضي` is not a module: `استورد رياضي` raises خطأ_مكتبة_غير_موجودة "لا يوجد وحدة باسم رياضي". The module
is `الرياضيات`; `رياضيات` without the article is also absent. Probe:

```
دالة جرب(اسم):
	حاول:
		ع = __استورد__(اسم)
		اطبع(اسم, "موجود", نوع(ع))
	خلل خطأ_مكتبة_غير_موجودة ك خ:
		اطبع(اسم, "غائب")
جرب("رياضي")
جرب("رياضيات")
جرب("الرياضيات")
جرب("math")
```

Measured on the reference (164af019) and the shipped build (57781a7c): only `الرياضيات` answers موجود.

What it exposes is not one function. Measured with احضر_صفة: `حد_اعلى`, `حد_ادنى`, `جيب`, `تجيب`, `ظل`,
`درجة`, `مسافة`, `قيمة_مطلقة`, `المضروب`, `قم_اكبر`, `جذر` and `لوغ` are all builtin functions; `باي`,
`اس`, `قوة` and `تقريب` are absent. So a math module with trigonometric functions and no pi: a first-minute
surprise for anyone porting code, and a correction to an earlier note here that called it one function.

The names are the port's, not the C++ module's: `الوقت` exposes `الان`, `غفوة`, `وقت` and `منسق`, while the
C++ `TimeModule.cpp` names `نوم` and `تاريخ` are absent (objmod12_time_module_surface). A reader of the C++
source gets خطأ_صفة on every name they try, which is what made this look like an empty module at first.

## A program imports from its own directory, and from nowhere else

Corrected twice while probing it, so the measurement is spelled out:

- The search path follows the program, not the shell's directory. `objmod17_own_module.alif` imports
  `وحدة_عينة.alif` that sits beside it, and still does when the program is run from `/tmp`; the same
  import fails when the module is in `/tmp` and the program is not.
- Subdirectories are not searched. `tests/conformance/modules/وحدة_مهارة.alif` is unreachable from a
  program in `tests/conformance/`, which is why mod03_own_module, mod04_star, imp01_module and
  imp02_from_as all expect "لا يوجد وحدة باسم وحدة_مهارة".
- No path can be added: `_ورد` (the `_imp` module) exposes no `مسار_الوحدات`, `جدول_الوحدات` or
  `ابحث_وحدة`, and the language has no path list.
- A directory without `__تهيئة__` is not a namespace package: importing one raises the internal
  `خطأ_اسم: الاسم '_مسار_مساحة_الاسماء' غير معرف` (objmod16_import_internal_name).

So multi-file programs work while every file sits in one directory, and stop working the moment the program
is organised into folders - which is the first thing anyone does with a real program. The narrow sabotage
site this creates is real and was used: renaming a function in `وحدة_عينة.alif` makes objmod17 fail while
four controls pass.

## Modules that do not exist

`استورد مارشال` raises خطأ_مكتبة_غير_موجودة, so Marshal cannot be reached from the language at all -
the symbol audit counts it at 2,437 lines and no program can exercise one of them. سجل, رياضي and مجلد
are absent too (measured while writing objmod07). Four modules import: عشوائي, التبادل, نظام_التشغيل,
الترميزات.

A file in the working directory does import as a module - a local `مساعد.alif` with a value and a
function was imported and both were reachable - so user code can be split across files even though the
standard library is four modules wide.

## Builtins that do not exist

`مجموع`, `مطلق`, `دائري`, `منطقي`, `قائمة`, `مجموعة`, `مدخل` (objbuiltin01_surface). So there is no
sum, no abs, no round, no bool, and no `list()` or `set()` constructor: a set literal works, but
nothing can build one from a sequence.

## Container and text methods that do not exist

- list: `الحق`, `ازل`, `فرقع`, `فهرس`, `عد`, `اعكس`, `انسخ`, `مد`, `وسع` (objlist35_methods). A list
  has three methods - `اضف`, `ادرج`, `رتب` - and no pop, remove, count or reverse.
- dict: `احصل`, `حدث`, `ازل`, `فرقع`, `انسخ`, `امسح`, `افرغ`, `اخرج`, `تحديث`, `ضع_افتراضي`
  (objdict03_methods, objdict06_growth). A dict has five methods - `مفاتيح`, `قيم`, `عناصر`, `احضر`,
  `اسحب` - and item access; there is no copy, clear, update, setdefault or popitem. `اسحب` on a missing
  key with no default raises خطأ_نظام in both builds rather than خطأ_مفتاح
  (documents/reference-defect-dict-pop.md). Of the three views only
  `عناصر` iterates: `مفاتيح` and `قيم` print and then raise خطأ_نوع ('مفاتيح_فهرس' / 'قيم_فهرس' object
  is not iterable), so `لكل م في د.مفاتيح()` dies (objdict01_views, objdict07_iteration).

  The eight absent names above are probes, not a sentence to trust. Re-run them:

  ```
  د = {"ا": 1}
  حاول:
  	ع = د.نسخ
  خلل خطأ_صفة ك خ:
  	اطبع("نسخ:", نص(خ))
  ```

  repeated for `امسح`, `افرغ`, `اخرج`, `تحديث`, `حدث`, `ضع_افتراضي`, `ازل`. Measured on the reference
  binary (md5 164af019) and on the shipped build (md5 57781a7c), identical on both - every one answers
  خطأ_صفة: الكائن 'فهرس' لا يملك هذه الصفة '<the name>'. Note the trap that cost a second probe:
  `د.احضر("نسخ")` returns عدم for every one of them, because `احضر` is a get with a default, so asking a
  dict about a method through `احضر` proves nothing at all.

  A module can have the same shape one level up: `استورد الوقت` succeeds, the object is a real وحدة,
  and every name on it raises خطأ_صفة - a surface that answers the import and then has nothing behind it
  (objmod12_time_module_names).
- text: `شريط`, `شريط_يسار`, `شريط_يمين`, `استبدال`, `انقسام`, `اعلى`, `ادنى`, `عد`, `بداية`, `انضم`
  (objstr17_methods). Text has `اوجد`, `طول`, `نص` and operators - no strip, no replace, no split, no
  case conversion.
- set: only `اضف`; no length, no union, intersection or difference, and no method for any of them
  (objset01_methods_and_ops).
- tuple: no `*`, no slicing, no `عد`, `فهرس` or `انسخ` (objset01_methods_and_ops).
- file: no `فلاش`, no `موضع`, no `ابحث`, and no `اقرا_كل` or `اقرا_سطور` (objio22_absent_methods).

## Bytes

- **No concatenation.** `ب + ب` on two bytes objects raises خطأ_نوع "عملية غير مدعومة +" (objbyt09_ops),
  so bytes cannot be built by joining at all - and `انضم` is not a method on text either.
- **Membership is not supported**: `216 في ب` raises خطأ_نوع.
- Length and indexing are byte-based (eight for a four-letter Arabic word, and indexing gives an
  integer byte value), slicing works, and `==` and `<` compare.

## The exception name for a bad index is not the obvious one

There is no `خطأ_فهرس`. Index errors are `خطأ_مؤشر` ("مؤشر النص خارج النطاق" for `""[0]`), and a program
that writes `خلل خطأ_فهرس ك خ:` dies on the except line itself with `خطأ_اسم: الاسم 'خطأ_فهرس' غير
معرف`, so the error the user sees is not the error they made. Measured while generating
objops01_matrix, which caught it the hard way and now catches `خطأ_مؤشر`.

## A wrong argument type is reported as a wrong value

`الرياضيات.جذر("نص")` and `الرياضيات.جذر(عدم)` answer `خطأ_قيمة: خطأ في النطاق الرياضي` - the same error
and the same sentence as `جذر(-4)`. A beginner who passes text is told the number is out of range, which
sends them looking at the value instead of the type. The arity errors are good: `جذر()` says
`جذر() تستهلك فقط معامل واحد (تم تمرير 0)`, naming the function and the count it got
(objmod13_math_call_errors, measured on both binaries). The contrast is the point: the error
machinery works and the arity message names the user's own function and the count it got, so what is
missing is the type check, not the reporting. The same shape appears in نظام_التشغيل: `حالة("نص")`
answers `خطأ_نظام_تشغيل: (2, 'No such file or directory')`, an OS errno for a type mistake
(objmod14_os_calls).

## A function that returns عدم where a number belongs

`نظام_التشغيل.عدد_المعالجات()` returns عدم, not a count and not an error (objmod14_os_calls). A user who
writes `اذا عدد_المعالجات() > 1:` gets a type error two lines away from the call that caused it.

## There is no exception hierarchy

`الخطأ` is the only catch-all, and the specific classes do not sit under a common parent: a handler for
`خطأ_حسابي` does not catch `خطأ_قيمة`, and `خطأ_استثناء` is not a defined name at all - writing it makes
the handler line itself fail with خطأ_اسم. So catching "any error of this family" is impossible; the
choices are one exact class, a tuple of exact classes, or everything (objexc11_nested_handlers,
objexc10_catch_all). A handler that raises inside a handler is caught by the next level out, three deep.

## A generator is loop-only

The type is `مولد`, and it has no methods: `التالي`, `ارسال`, `اغلاق`, `ارم`, `عنصر` and `قيمة` are all
خطأ_صفة on it. So a generator cannot be advanced one item at a time, cannot be sent into, and cannot be
closed early - the only way to drive one is `لكل`, and a second loop after the first exhausts it yields
nothing (objgen13_surface). Anything that needs the next item without a loop has to build a list first,
which loses the reason to have a generator.

## Semantics that are wrong rather than absent

These are not gaps but defects, recorded so a reader does not mistake them for missing features:
`__eq__` is ignored and `in` is an identity scan (dunder02, dunder03); a set never equals itself
(dunder07); a user object cannot be a dict key or a set member at all (dunder04, dunder06); write
after close succeeds while read after close raises (objio28, and the defect entry in port-gaps); and
every float arithmetic error path segfaults where the integer path raises (objnum13-18).

**Text membership is not a substring test.** `"خطأ" في "الخطأ هنا"` answers خطأ, and so does
`"بابا" في "بابا"` - the full string is not found in itself. What answers صح is a single character that
appears in the text (`"خ" في "الخطأ هنا"`), and the empty string answers خطأ. So `في` on text compares the
needle against each character, which is what a null `contains` slot in the type table degrades to
(UStrObject.cpp:6492 lists `0, // alifUStr_contains`). The working test is `اوجد`, which returns an index
(`"الخطأ هنا".اوجد("خطأ")` is 2), and `ليس في` follows the same broken answer. Pinned in
objstr19_text_membership, and in the C++ defects document. A user writing `if "error" in line:` gets a
silent False for every needle longer than one character, which is the shape this document keeps finding:
it resolves, it answers, and the answer is wrong.

## The keyword table, audited (2026-12-30)

Every keyword in the parser's table (`source/AlifCore/Objects/AlifParser.cpp`, `reservedKeywords`
plus the soft keywords `نوع` and `_`) was checked against the corpus: does any program in
`tests/conformance/` write it, and if not, is it reachable at all? Coverage here means the corpus
before this audit. The reason to do it: `اذن` was found by accident, and a documented keyword with
no program is invisible on every green gate.

Covered (a program writes it): ك و في او من صح هو هي اذا ليس مرر عدم صنف خطأ عام عند خلل لكل احذف
دالة والا توقف ارجع حاول خطية انتج اطلق بينما استمر نهاية استورد, plus soft `نوع` (35 programs) and
`_` (5). `انتظر` and `اذن` had one program each, and both were written during this audit.

**Uncovered and reachable - now covered by a program:**

- `اواذا` (elif, the primary spelling). Zero programs; the only place it appeared was
  `examples/Statements.alif`. Now objctl10_elif_chain, which also pins that an elif condition is
  not evaluated after a branch has matched.
- The hamza variants `إذا`, `أو`, `أوإذا`, `وإلا`, `أرجع`, `خطا`, `إذن`. Zero programs each; the
  corpus only ever wrote the other spelling of every pair. All of them parse and map to the same
  token as their partner. Now objctl11_keyword_variants.
- `اذن` (loop else, the documented keyword - `والا` is what the legacy program used). Now
  objctl09_loop_else.
- `مزامنة` on `لكل` (async for). Zero programs; it runs the loop exactly like a plain `لكل` in both
  builds. Now objctl12_async_for.
- `نطاق` (nonlocal declaration). Zero programs. Reading a captured name works with or without it;
  its only meaningful effect would be a write, and a write to a free name is the listed crash in
  `objscope01_free_write`, declared or not. Now objscope02_nonlocal_read, and the crash entry
  carries the write.

**Uncovered and broken - reachable, but the construct does not do its job:**

- `مزامنة عند` (async with) parses and then silently does nothing: the block never runs, the
  context manager's `__ادخل__`/`__اخرج__` are never called, no error is raised, and the program
  exits 0 - while the same class under plain `عند` runs enter, body and exit. Both builds. Pinned
  by objctl13_async_with_skip (DEFECT-PIN) and recorded as defect ٢٨.
- `انتظر` (await) parses and every use dies with an internal stack error rather than a language
  error or an await: `انتظر 5` gives خطأ_قيمة "مخطط التحكم بالتدفق غير صحيح , قيمة المكدس منخفضة",
  and awaiting inside `مزامنة لكل` gives "مخطط التحكم بالتدفق غير صحيح, عمق المكدس غير متسق". Nothing
  in the language awaits anything. Pinned by objctl14_await_error (DEFECT-PIN).

**Not a keyword position at all:** `مزامنة دالة` (async function definition) is خطأ_نسق at the
keyword. `مزامنة` is defined only in front of `لكل` and `عند`, so async functions do not exist in
the language despite the keyword reading like they might.

That closes the table: 43 spellings, 0 with no verdict.

## The builtin and dunder surface, first pass (2026-12-30)

Same method as the keyword audit, applied to the other two name tables. The names come from the
source's own tables - the 26 builtins in `source/AlifCore/Objects/clinic/BltinModule.cpp.h` and the
`_builtinMethods_` array, and the 45 Arabic `__…__` names that appear anywhere under `source/` - so
"uncovered" means no corpus program writes the name. Reachability is a separate question and is
being answered one cluster at a time.

Builtins with no program: يملك_صفة اضف_صفة احضر_صفة احذف_صفة اسماء_محلية نفذ ترجم ثماني ست_عشري
__استورد__ __buildClass__. Thin (one program each): تحقق_اي اسماء_عامة تحقق_الكل قرب.

The attribute four are now covered by objbi07_attr_builtins, in this order on purpose: the port is
already wrong in that machinery (the `احذف كائن.صفة` syntax is DELETE_ATTR, objops02), so a program
for the builtins that reach the same slots is worth more than one for an operator that works. It
pins احضر_صفة on an instance attribute, a class attribute and a method (called through the returned
method, never printed), يملك_صفة for present, absent and class-level names, اضف_صفة for a new name
and for overwriting one, احذف_صفة followed by a يملك_صفة that must answer خطأ and an احضر_صفة that
must raise خطأ_صفة, plus the two error messages and the خطأ_نوع for a non-text attribute name.

Dunders with no program: 40 of the 45. Covered today are only __تهيئة__ (33 programs), __ادخل__ and
__اخرج__ (5 each, all through `عند`), __نص__ (1) and __فهرس__ (1). The uncovered forty are the
operator and protocol surface, and the rule for testing them is the same rule the sort sabotage
taught: the probe is the operator or the syntax that should dispatch to the name, never a direct
call to the method. A direct call proves the method is callable and proves nothing about dispatch,
which is the thing a port breaks.

### First batch of the twelve: operators, and what they reach

objdunder08_operator_dispatch probes __اجمع__ __اطرح__ __اضرب__ __سالب__ __عرض__ through `+ - *`,
unary `-`, `اطبع` and `نص`. All five dispatch correctly and identically in both builds.

Two things the batch turned up, both reachable-and-broken in different ways:

- **`+=` never reaches `__اجمع_ع__`.** `ا += 1` calls `__اجمع__` and rebinds the name to its return
  value, so the object is replaced by whatever the binary operator returned and the in-place dunder
  is dead code in the language. Pinned in the program as a DEFECT-PIN.
- **`__مطلق__` is unreachable**: the name is in the source's table, and there is no `مطلق()` builtin
  for a program to call, so the dunder cannot be reached at all (خطأ_اسم). `__قرب__` has a builtin
  (`قرب`, one program), `__ثمانيات__` and `__عشري__` have `ثماني` and `ست_عشري` (no program yet).
  So the rule for the rest of this batch: a dunder is reachable only if something names it - a
  builtin, an operator, or a protocol - and that something is what the program must write.

## A fourth verdict: in the table, and nothing names it

The keyword and surface audits have been asking "does any program write this name". The question
underneath is "can anything reach this name at all", and for a growing list the answer is no - not
because the corpus is thin, but because the language never calls the name. So every uncovered name
now gets one of four verdicts, and the fourth is the one that matters to a reader deciding what to
port:

1. covered - a program writes it;
2. reachable and uncovered - something names it and no program exercises it;
3. reachable and broken - something names it and it does not do its job;
4. **in the table, and nothing names it** - no builtin, operator or protocol reaches it, so it cannot
   run at all. The verdict is only usable with the missing namer named: which builtin does not exist,
   which operator dispatches elsewhere, which protocol is never invoked.

Verdict 4, measured so far:

| name | why nothing reaches it |
| --- | --- |
| `__مطلق__` | there is no `مطلق()` builtin. The dunder is in the name table; no program can call it. |
| `__اجمع_ع__` `__اطرح_ع__` `__اضرب_ع__` (the in-place family) | `+=`, `-=`, `*=` dispatch to the binary dunder and rebind the name to its return value. Nothing calls the in-place form. |
| `مزامنة عند` | reachable, but it dispatches to nothing: the block, `__ادخل__` and `__اخرج__` are all skipped silently (defect ٢٨). |
| `انتظر` | reachable, but it always raises an internal stack error and awaits nothing. |
| `DELETE_ATTR` (the `احذف كائن.صفة` syntax) | no case in the reference loop: it runs, exits 0, and does not delete. The port aborts on it (objops02). |
| `DICT_UPDATE` (`{**أ}`) | no case in the reference loop: it merges but shares the source dict (objops03). |

That pattern is why the port is not only a matter of porting what runs: two opcodes and the whole
async surface sit in it, and a port that faithfully reproduces the reference inherits all of it.

The consequence of the `+=` entry deserves its own line, because it is the one a user meets first:
when the binary dunder returns a different type, `ا += 1` silently replaces the object with that
value. In the probe the object became the text "اجمع", so a program that adds to a number-like
object ends up holding a string and fails two lines later with a message about a missing attribute -
the shape of bug report nobody can reproduce from the line that broke.

Not yet given a verdict, because the namer is not identified yet: `__كل__` `__معكوس__` `__نسق__`
`__تنسيق__` `__محمل__` `__خصائص__` `__جديد__` `__قرب__` `__ثمانيات__` `__عشري__` `__فهرس__`
`__خلية_صنف__` `__خلية_فهرس_صنف__` `__اجلب_وسيطات_جديدة__` `__اسم_مميز__` `__اسم__` `__الاسم_الاصل__`
`__معكوس__` `__اس__` `__اس_ع__` `__عرض__` (covered now, through اطبع) and the module-introspection
group. Each needs its namer found first - the builtin that should call it, or the operator or
protocol that should dispatch to it - and then the verdict follows from a probe like the ones above.
