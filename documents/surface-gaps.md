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

## حال السطح: ما يعمل، وما لا يعمل، وما لا يمكن الوصول إليه

هذا القسم جواب سؤال واحد: أي أجزاء اللغة تعمل فعلًا؟ ليس «أي أجزاء نُقلت إلى رست»، بل أي أجزاء
يمكن لبرنامج أن يكتبها فيحصل منها على ما يتوقعه. الفرق بين السؤالين هو سبب هذا القسم: نقل أمين
للمرجع يرث كل ما فيه، فلا يصير النقل إنجازًا إذا كان الأصل نفسه لا ينفّذ ما يوثّقه.

المنهج واحد في كل جدول أدناه. تُقرأ أسماء اللغة من جداول المصدر نفسها - الكلمات المحجوزة في
`AlifParser.cpp`، والضمنيات في `clinic/BltinModule.cpp.h`، والأسماء ذات الشرطتين في مجلدات
`source/` - ثم يُسأل عن كل اسم: هل يكتبه برنامج في `tests/conformance/`؟ وإن لم يكتبه، هل يصل إليه
شيء أصلًا: ضمنية أو معامل أو بروتوكول؟ ولكل اسم واحد من أربعة أحكام، والحكم الرابع هو الجديد
وأهمها.

### الحكم الأول: مغطّى

كتبه برنامج، ويُقاس عليه في كل بوابة.

الكلمات: ك، و، في، او، من، صح، هو، هي، اذا، ليس، مرر، عدم، صنف، خطأ، عام، عند، خلل، لكل، احذف،
دالة، والا، توقف، ارجع، حاول، خطية، انتج، اطلق، بينما، استمر، نهاية، استورد، والكلمتان اللينتان
نوع و _.

الضمنيات: اطبع، طول، مرتب، حرف، اقصى، ادنى، ثنائي، هل_نوع، رمز، اجمع، ادخل.

الأسماء ذات الشرطتين: __تهيئة__ (٣٣ برنامجًا)، __ادخل__ و__اخرج__ (٥ لكل منهما، كلها عبر عند)،
__نص__ و__فهرس__ (واحد لكل منهما)، و__عرض__ صار مغطّى الآن عبر اطبع.

### الحكم الثاني: يمكن الوصول إليه، ولا برنامج له

شيء يسمّيه، ولم يكن له برنامج. كل ما في هذا الجدول صار له برنامج أثناء هذا التدقيق، وما زال
القارئ يحتاج أن يعرف أنه كان غائبًا.

| الاسم | ما يسمّيه | لماذا كان غيابه خطأً |
| --- | --- | --- |
| اواذا (والصيغة أوإذا) | الحالة الشرطية المتسلسلة | البنية التي تقرر أي فرع يُنفَّذ لم يكن لها برنامج واحد؛ لم تظهر إلا في ملف مثال |
| إذا، أو، وإلا، أرجع، خطا، إذن | الصيغ بالهمزة من كلمات مكتوبة بغيرها | النصف الآخر من كل زوج لم يُكتب قط، فنقل جدول الكلمات يمكن أن يُسقط صيغة وتبقى البوابة خضراء |
| اذن | الكلمة الموثّقة لحالة «والا» بعد الحلقات | البرنامج القديم كتب والا، فالكلمة الموثّقة نفسها لم تُختبر |
| مزامنة على لكل | التكرار غير المتزامن | يعمل كحلقة عادية تمامًا في البنّائين |
| نطاق | إعلان الاسم من النطاق الخارجي | قراءة الاسم تعمل بإعلانه وبدونه؛ أثره الوحيد الممكن كتابةٌ، والكتابة انهيار مسجَّل |
| يملك_صفة، اضف_صفة، احضر_صفة، احذف_صفة | سطح الصفات | العيب الذي وقع في النقل كان في هذه الآلة نفسها، فبرنامج لها أهم من برنامج لمعامل يعمل |
| تحقق_اي، تحقق_الكل، اسماء_عامة، قرب | الضمنيات | برنامج واحد لكل منها فقط |

### الحكم الثالث: يمكن الوصول إليه، ولا يعمل

هذه أخطر من الغياب، لأنها تُحلَّل وتُرجع نتيجة، فلا ينتبه كاتب البرنامج إلى أنها لا تفعل شيئًا.

| الاسم | ما يحدث فعلًا |
| --- | --- |
| مزامنة عند | الكتلة لا تُنفَّذ، و__ادخل__ و__اخرج__ لا يُندّان، ولا خطأ يُرفع، والبرنامج يخرج بصفر. الصنف نفسه تحت عند العادية يعمل كاملًا. العيب ٢٨ |
| انتظر | كل استخدام يموت بخطأ مكدس داخلي: «مخطط التحكم بالتدفق غير صحيح , قيمة المكدس منخفضة». لا شيء في اللغة ينتظر شيئًا |
| += و -= و *= | تنادي المعامل الثنائي (__اجمع__) وتعيد ربط الاسم بناتجه، فلا يُنادى __اجمع_ع__ أبدًا |
| احذف كائن.صفة | ينفَّذ ويخرج بصفر ولا يحذف شيئًا؛ وفي النقل يتوقف العملية |
| {**أ} | يدمج لكنه يشارك القاموس المصدر نفسه |

وأثر `+=` يستحق سطرًا لأنه أول ما يصادفه المستخدم: إذا أعاد المعامل الثنائي نوعًا مختلفًا، صار
الكائن نصًّا بهدوء. في القياس صار الكائن النص «اجمع»، فيحمل البرنامج نصًّا حيث يظن أنه يحمل عددًا،
ويفشل بعد سطرين برسالة عن صفة مفقودة - وهذا تقرير عطل لا يستطيع أحد إعادة إنتاجه من السطر الذي
انكسر.

### الحكم الرابع: في الجدول، ولا شيء يسمّيه

الاسم موجود في جداول المصدر، ولا ضمنية ولا معامل ولا بروتوكول يصل إليه، فلا يمكن أن يعمل أصلًا.
هذا الحكم لا يُستعمل إلا بذكر ما ينقص: أي ضمنية غير موجودة، أو أي معامل ينادي غيره، أو أي بروتوكول
لا يُستدعى. وهو ينقسم قسمين، والفرق بينهما ليس لفظيًا: قسمٌ طرفُه خيط مفكوك، وقسمٌ قدرةٌ في اللغة
غير موجودة، يكتشفها المستخدم في يومه الأول فيحكم على اللغة بأنها غير مكتملة لا بأن فيها ثغرات.

#### ٤أ. اسم لا يناديه شيء

| الاسم | ما ينقصه |
| --- | --- |
| __مطلق__ | لا توجد ضمنية مطلق() تناديه |
| __نص__ | لا شيء يناديه: `نص(كائن)` و`اطبع(كائن)` و`m"{كائن}"` تنادي `__عرض__` (`__repr__`) كلها، فصنف يعرّف `__نص__` وحده يُطبع تمثيله لا نصّه (objdunder11) |

هذه خيوط مفكوكة: تُوثَّق وتنتظر، ولا تمنع برنامجًا من العمل.

تصحيح لقراءة سابقة: `__اجمع_ع__` ليس معاملًا في المكان، بل `__radd__` - الجمع المعكوس - وقياسه
حاضر: `1 + كائن` يناديه ويُرجع ما يُرجعه. واللاحقة `_ع` تعني «معكوس» لا «في المكان». القراءة
الخاطئة جاءت من الاسم وحده قبل أن تُقرأ خريطة الأسماء في `AlifCore_GlobalString.h`، وهي المرجع في
هذا كله:

| عربي | إنجليزي | عربي | إنجليزي |
| --- | --- | --- | --- |
| __اجمع__ | __add__ | __اجمع_ع__ | __radd__ |
| __اطرح__ | __sub__ | __اطرح_ع__ | __rsub__ |
| __اضرب__ | __mul__ | __اضرب_ع__ | __rmul__ |
| __اس__ | __pow__ | __اس_ع__ | __rpow__ |
| __تهيئة__ | __init__ | __جديد__ | __new__ |
| __عرض__ | __repr__ | __تنسيق__ | __format__ |
| __نص__ | __str__ | __ثمانيات__ | __bytes__ |
| __معكوس__ | __reversed__ | __مطلق__ | __abs__ |
| __قرب__ | __round__ | __فهرس__ | __dict__ |
| __كل__ | __all__ | __خصائص__ | __spec__ |
| __محمل__ | __loader__ | __اسم__ | __name__ |

وفي هذه الخريطة يظهر ما ليس فيها: لا اسم لـ`__iter__` ولا لـ`__next__` ولا لـ`__getitem__` ولا
لـ`__setitem__`.

#### ٤ب. قدرة لا توجد في اللغة

| القدرة | ما يمنعها | ما يراه المستخدم |
| --- | --- | --- |
| التكرار على كائن يكتبه المستخدم | لا يوجد في خريطة الأسماء اسم يقابل `__iter__` أصلًا، فبروتوكول التكرار لا يجد ما يسأل عنه، وأي صنف يُرفض: «'ع' كائن لا يمكن التكرار عليه» | `لكل س في كائني` لا يعمل، فيُجبر على تحويل الكائن إلى قائمة أولًا |
| الوصول بالعناصر إلى كائن مستخدم | لا اسم لـ`__getitem__` ولا لـ`__setitem__`؛ `__فهرس__` هو `__dict__` لا غير، وقراءته ترفع «الصفة '__فهرس__' للكائن غير قابلة للقراءة» | `كائني[0]` لا يعمل على صنف يكتبه المستخدم |
| التزامن كله | `مزامنة عند` تتخطى كتلتها، و`انتظر` تموت بخطأ مكدس داخلي، و`مزامنة دالة` خطأ_نسق | لا صيغة غير متزامنة تعمل، و`مزامنة لكل` وحدها تعمل لأنها حلقة عادية |

هاتان قدرتان لا وظيفتان ناقصتان، ولذلك موضعهما أعلى من البقية: من يكتب برنامجًا بلغة ألف يصطدم
بهما في أول يوم، لا بعد أسبوع.

| الاسم | ما ينقصه |
| --- | --- |
| __مطلق__ | لا توجد ضمنية مطلق() تناديه |
| __اجمع_ع__ __اطرح_ع__ __اضرب_ع__ | عائلة المعاملات في المكان: لا شيء يناديها، لأن += ينادي الثنائي ويعيد الربط |
| مزامنة عند | يُحلَّل ثم لا يرسل إلى شيء إطلاقًا |
| انتظر | يُحلَّل ثم يرفع خطأ مكدس داخلي، فلا ينتظر شيئًا |
| DELETE_ATTR (صيغة احذف كائن.صفة) | لا حالة له في حلقة التقييم في المرجع: ينفَّذ ولا يحذف |
| DICT_UPDATE ({**أ}) | لا حالة له في حلقة التقييم: يدمج ويشارك المصدر |

وهذا هو سبب أن النقل ليس مسألة «انقل ما يعمل»: عمليتان في حلقة التقييم وسطح التزامن كله يقعون في
هذا الحكم، ومن ينقل المرجع بأمانة يرثها كلها.

### أسماء الوحدات: مجموعة تُقرأ بما تنتمي إليه

هذه ليست معاملات، بل صفات على الوحدة المستوردة، فتُقرأ معًا لا في قائمة الأسماء:

| الاسم | الحال |
| --- | --- |
| __اسم__ | يعمل: `الرياضيات.__اسم__` = «الرياضيات» |
| __خصائص__ | يعمل: يُرجع كائن خصائص الوحدة |
| __محمل__ | يعمل: يُرجع صنف المستورد |
| __حزمة__ | يعمل ويُرجع نصًا فارغًا |
| __وحدة__ | غير موجود على الوحدة: «الوحدة 'الرياضيات' لا تملك الصفة '__وحدة__'» - وهو `__module__`، ولا معنى له على وحدة |
| __مسار__ | غير موجود: «لا تملك الصفة '__مسار__'» |

فالثلاثة الأولى تعمل ويُبنى عليها، والثلاثة الأخيرة غائبة، وغيابها متوقّع لاثنين منها.

### الخريطة ليست اللغة

اسمان في خريطة الأسماء ولا يبلغهما شيء، وكلاهما صامت: `__مطلق__` لا ضمنية تناديه، و`__نص__` تناديه
المواضع الثلاثة المفروضة (`نص` و`اطبع` و`m""`) بـ`__عرض__` بدلًا منه. كاتب البرنامج يكتب الدالة،
وهي موثّقة في الخريطة، فلا خطأ ولا تحذير - يرى تمثيلًا حيث كتب نصًّا. والعيب ٣٢ يسجّل ما يراه
المستخدم، وهذا القسم يسجّل موضعه في الخريطة.

### ما لم يُحكم عليه بعد

تسعة عشر اسمًا لم أجد من يسمّيها بعد، فلا أعطيها حكمًا بلا دليل: __كل__ __معكوس__ __نسق__
__تنسيق__ __محمل__ __خصائص__ __جديد__ __قرب__ __ثمانيات__ __عشري__ __فهرس__ __خلية_صنف__
__خلية_فهرس_صنف__ __اجلب_وسيطات_جديدة__ __اسم_مميز__ __اسم__ __الاسم_الاصل__ __اس__ __اس_ع__.
الطريقة في كل واحد منها: يُبحث عن المسمّي أولًا - الضمنية التي يجب أن تناديه، أو المعامل أو
البروتوكول الذي يجب أن يرسل إليه - ثم يُختبر المسمّي، لأن اختبار الاسم نفسه لا يقول شيئًا عن
الإرسال. أربعة منها تحكم صورة الكائن كلها: __كل__ و__معكوس__ و__نسق__ و__جديد__، أي التكرار
والعكس والتنسيق والإنشاء.

### البرامج التي تحمل هذه الأحكام

الكلمات: `objctl09_loop_else`، `objctl10_elif_chain`، `objctl11_keyword_variants`،
`objctl12_async_for`، `objctl13_async_with_skip`، `objctl14_await_error`، `objscope02_nonlocal_read`.
الضمنيات: `objbi07_attr_builtins`. الأسماء ذات الشرطتين: `objdunder08_operator_dispatch`.

### الحساب: المعاملات موجودة، وأسماؤها هي المشكلة

قيل ليلة أمس إن اللغة لا تملك باقيًا ولا قسمة صحيحة، لأن `%` و`//` خطأ نسق. القياس يقول إن
المعاملين موجودان، لكن بأسماء لا يخمّنها أحد:

| العملية | المعامل | القياس |
| --- | --- | --- |
| قسمة عادية | `\` | `7 \ 3` = 2.3333333333333335 |
| قسمة صحيحة (أرضية) | `\*` | `7 \* 2` = 3، `-7 \* 2` = -4، `-7 \* -2` = 3 |
| باقي | `\\` | `7 \\ 3` = 1، `-7 \\ 3` = 2، `7 \\ -3` = -2 |
| أس | `^` | `2 ^ 10` = 1024 |
| `%` و`//` | غير موجودين | خطأ_نسق في البنّائين |

فهذه ليست قدرة ناقصة، بل سطحًا لا يُكتشف: من يكتب `%` يحصل على خطأ نسق فيستنتج أن الباقي غير موجود،
ومن يكتب `//` يحصل على «حرف غير متوقع بعد حرف استمرار السطر» فيستنتج الشيء نفسه. والقياس موجود في
المجموعة منذ قبل: `49_mod_floor` و`231_modulo_negatives` و`num02_div_rem_signs` (كان اسمه `num02_floor_neg`، والاسم
القديم كان يقول «أرضية» بينما `\` فيه قسمة عادية - وقد صُحّح الاسم بعد أن ضلّل قارئًا).
