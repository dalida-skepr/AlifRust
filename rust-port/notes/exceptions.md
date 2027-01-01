# عائلة الاستثناءات (`Exceptions.cpp`) — `exc-01`

البادئة: `exc-`. الملف: `source/AlifCore/Objects/Exceptions.cpp`. ملكية مؤكدة: لا لين أخرى تسمّيه (تحقق من `PROVIDERS.md` و`rust-port/notes/*.md` قبل البدء).

**خارج النطاق**: `baseException_new` و`baseException_vectorCall` ملك لينة أخرى - لم يُلمسا ولن يُلمسا.

## ما نُقل في هذه الشريحة

خمس دوال وصول، كلها قراءة/كتابة حقل واحد بلا تخصيص ولا مسار إقلاع:

| الدالة | الجسم في ++C | ما تفعله |
|---|---|---|
| `alifException_getTraceback` | `xNewRef(_self->traceback)` | زيادة مرجع وإرجاع |
| `alifException_getCause` | `xNewRef(_self->cause)` | زيادة مرجع وإرجاع |
| `alifException_getContext` | `xNewRef(_self->context)` | زيادة مرجع وإرجاع |
| `alifException_setCause` | `ALIF_XSETREF` + `suppressContext = 1` | سرقة مرجع وضبط علم |
| `alifException_setContext` | `ALIF_XSETREF` | سرقة مرجع |

الأجساد الخمسة في `Exceptions.cpp` صارت موجِّزات سطر واحد إلى `alifRustException_*`.

### الملفات
- `rust-port/objects/src/exceptions.rs` - الدوال الخمس + `layoutCheck` ترجع 1..8 (فهرس أول حقل لا يطابق).
- `rust-port/objects/bridges_exceptions.cpp` - تصدير الإزاحات بـ`offsetof` عبر `alifRustC_exceptions_layout`.
- `rust-port/objects/src/layout.rs` - `AlifBaseExceptionMirror` **مضاف في آخر الملف فقط** (لا إعادة ترتيب لأي شيء موجود).
- `rust-port/objects/src/lib.rs` - `mod exceptions;` بعد `mod long;`، وكتلة `excBad` ترجع `excBad + 40` بعد كتلة `code::rangeLayoutMismatch`.
- `tests/exc01_cause_chain.alif` + `.expected` - اختبار جديد يغطي `getCause` من اللغة (انظر «التغطية» أدناه).

## البوابة

```
[final2] passed: 916  failed: 0  skipped (no .expected): 0
[final2] programs: 926 (files 926, skipped 0, known-crash 10, known-hang 0, known-diff 0, regression 0)
[final2] binary: 8336336 bytes, md5 11a32fc73ed28338200eb019eb815f78
```
الرقم ٩٢٦ = ٩٢٥ برنامجًا قبل هذه الشريحة + `exc01_cause_chain.alif` الجديد. وقبل إضافة الاختبار كانت البوابة ٩١٥ ناجحًا من ٩٢٥ على نفس البصمة.
الانهيارات العشرة معروفة ومسجّلة في `scripts/known_crashes.txt`؛ المرجع ينهار مثلها.

## إثبات التخريب

**التخريب**: `alifRustException_getCause` ترجع `context` بدل `cause` (سطر ٤٣ في `exceptions.rs`).

| | النظيف | المخروب |
|---|---|---|
| بصمة الثنائي | `11a32fc7…` | `c8e01f14…` |
| تفكيك `0x246190` | `mov 0x48(%rdi)` = `cause` | `mov 0x40(%rdi)` = `context` |
| مخرج `tests/exc01_cause_chain.alif` | يطابق المتوقّع (فيه مقطع «السبب المباشر») | **ينقصه مقطع السبب بالكامل** |

الفارق في المخرج هو **غياب أربعة أسطر**: سطر `خطأ_قيمة: السبب`، سطر فارغ، سطر «الخطأ في الأعلى يعتبر سبب مباشر لهذا الخطأ:»، وسطر فارغ. أي أن المسار المغطّى تحرّك، لا أن البناء فشل.

بعد الإرجاع: البصمة رجعت إلى `11a32fc7` بالحرف، والتفكيك رجع إلى `0x48`، والمخرج رجع مطابقًا.

## التغطية - سلبيات مسجّلة

- **`tests/skill05_exceptions.alif` و`tests/t10_exceptions.alif` لا تقرأ `cause`**: كلاهما يمرّ على الثنائي المخروب بنفس المخرج. تسجيل ذلك سلبيًا يمنع أي أحد من اعتبارهما إثباتًا لاحقًا.
- المسار الحقيقي: `AlifRun.cpp:763` داخل `printException_chain` - يُقرأ `cause` فقط عند **طباعة استثناء غير ملتقط** رُفع بـ`من`. لذلك الاختبار الجديد `exc01_cause_chain.alif` يترك الاستثناء غير ملتقط عمدًا.
- `AlifRun.cpp:1314` نداء آخر (`alifException_getCause` من واجهة التشغيل) - لم يُغطَّ باختبار.

## عيب البناء المكتشف (مهم لكل لين)

`cargo build` قد يرد **`Finished`** دون أن يعيد بناء الأرشيف إذا كان fingerprint قد سُجّل في تشغيل سابق قُتل في منتصفه. النتيجة: `make release` يربط أرشيفًا قديمًا، **والبصمة لا تتحرك مع أن المصدر تغيّر**. هذا حدث فعلًا هنا وأضاع جولتين.

**القاعدة الإجبارية:**
```
touch rust-port/objects/src/<file>.rs
cargo build --release           # داخل rust-port/objects
rm -f linuxBuild/build/alif     # إجبار ربط جديد
make release USE_RUST_*=1 …
```
والتحقق من الإثبات يكون **بالتفكيك** (`objdump` على الرمز) لا بالبصمة وحدها: بصمة ثابتة مع مصدر متغيّر تعني «الربط أخذ شيئًا آخر»، لا «الكود متطابق».

## ما لم يُثبت

- **ويندوز**: لا شيء من الشريحة مثبت على MSVC؛ الفحص الحقيقي CI.
- `setCause`/`setContext`: لم يُخرَّبا منفردين؛ التخريب الواحد أثبت أن المسار كله (بما فيه `setCause` الذي يضبط `suppressContext`) يعمل، لأن مقطع السبب لا يظهر إلا إذا ضُبط العلم والمرجع معًا.

---

# `exc-02` — `baseException_str`

## القياس قبل الاختيار

`osError_init` (٣٤ سطرًا، صفر نداءات خارجية في الظاهر) **حاجز، ليس كتابة حقول**: جسمه ينادي `osError_useInit` و`_ALIFARG_NOKEYWORDS` و`osError_parseArgs` و`oserror_init` - أي تحليل وسائط وتخصيص عبر مسار الـinit. **فالافتراض «كتابة حقول = ٣٤» لم يصمد؛ الدالة على مسار الـinit والتخصيص، ونفس القاعدة التي تحجز `baseException_new` تحجزها.**

فاختيرت `baseException_str` (١٠ أسطر، لا تخصيص): `switch` على عدد وسائط الاستثناء - صفر ⇒ الثابت `ALIF_CONSTANT_EMPTY_STR`، واحد ⇒ `str` للوسيط، أكثر ⇒ `str` للـtuple.

## التصميم

- المعرفة بالتخطيط تبقى في ++C: `ALIFTUPLE_GET_SIZE`/`ALIFTUPLE_GET_ITEM` ماكروهات على بنية tuple؛ لا مرآة tuple في رست. `bridges_exceptions.cpp` يصدّر `alifRustC_excTupleSize` و`alifRustC_excTupleItem`.
- `alifObject_str` و`alif_getConstant` **ربط ++C لا C** - النداء المباشر من رست يفشل عند الربط (`undefined reference`). فالمرور عبر `alifRustC_excObjectStr` و`alifRustC_excConstant`.
- `ALIF_CONSTANT_EMPTY_STR` (= ٧) ثابت مكرر عبر الحدود: صدّره `alifRustC_excEmptyStrConstant`، وقارنه `layoutCheck`، **ويرجع ٩ عند الاختلاف** (١..٨ للحقول كما هي).

## البوابة

```
[exc02b] passed: 916  failed: 0  skipped (no .expected): 0
[exc02b] programs: 926 (files 926, known-crash 10, known-hang 0, known-diff 0, regression 0)
[exc02b] binary: 8336616 bytes, md5 26049901d199a7f318d4b3db38e0c8a8
```

## إثبات التخريب

**التخريب**: حالة الصفر ترجع `str(args)` بدل الثابت الفارغ.

| | النظيف | المخروب |
|---|---|---|
| البصمة | `26049901…` | `3164a0aa…` |
| مخرج `p5.alif` (استثناء غير ملتقط بلا وسائط) | `خطأ_قيمة` | `خطأ_قيمة: ()` |

سطر واحد في المخرج يقلب، وهو السطر الذي يطبع رسالة الاستثناء. بعد الإرجاع: البصمة رجعت `26049901` بالحرف، والمخرج رجع `خطأ_قيمة`.

## ما لم يُثبت

- البوابة النهائية بعد الإرجاع **لم تُعَد تشغيلها كاملة في نافذة واحدة** (تجاوزت ١٠٠ ثانية تحت حمل الصندوق). **الدليل البديل: البصمة `26049901` هي نفسها التي عدّت البوابة ٩١٦/٠/١٠ على ٩٢٦ - بايت مطابق بايت.** ولا يُنقل هذا كبوابة مُعاد تشغيلها.
- ويندوز: كما في `exc-01`، غير مثبت.

---

# `exc-03` — `keyError_str`

## القياس أولًا: لماذا لا `new`/`vectorCall`

`baseException_new` (٢٥ سطرًا) و`baseException_vectorCall` (٢٨) **كلاهما يمرّ على `type->alloc(type, 0)`** - أي مخصِّص النوع الموقوف بقرار مكتوب. **فمُنعا بنفس القاعدة، ولم يُفتح المخصِّص.** (الملكية صارت لهذه اللين بقرار المدير، لكن الملكية لا ترفع الحجز.)

`baseException_clear` و`baseException_dealloc` يمسّان المراجع فقط: لا مخرج يراه برنامج، **فتخريبهما لا يُثبت بشيء** - سُجّلا كغير قابلين للإثبات بهذه الطريقة، لا كمنقولين.

## المنقول

`keyError_str` (٥ أسطر): مفتاح واحد يُطبع بـ`repr` لا بـ`str` للـtuple؛ غير ذلك يُسلَّم إلى `baseException_str`.

## اكتشاف: العمود الذي تُركَّب فيه الدالة هو `repr` لا `str`

**تنبيه لكل من يأتي بعدي: `str(خطأ_مفتاح(...))` و`اطبع(...)` على الاستثناء والتتبع العكسي - كلها تمرّ بـ`str`، ولا تلمس `keyError_str` إطلاقًا.** الافتراض الطبيعي أن الدالة المركَّبة في «عمود النص» هي `str` **غلط هنا**.

`COMPLEXEXTENDSEXCEPTION` تربط `EXCSTR` في **`.repr`** (سطر ٣٥١: `.repr = (ReprFunc)EXCSTR`)، و`.str` غير مضبوط فيرث من `BaseException`.

**النتيجة العملية:** `اطبع(خطأ_مفتاح(...))` و`التتبع العكسي` يمرّان بـ`str`، **فلا يتحركان بتخريب `keyError_str` إطلاقًا** - جرّبت ذلك أولًا وطلع مخدوعًا: البصمة تغيّرت والمخرج لا. المسار الصحيح للوصول هو `repr`، وأقربه من اللغة **طباعة الاستثناء داخل حاوية** (`اطبع([خطأ_مفتاح(...)])`)، لأن `repr` القائمة ينادي `repr` العنصر.

## البوابة

```
[exc03b] passed: 916  failed: 0  skipped (no .expected): 0
[exc03b] programs: 926 (files 926, known-crash 10, known-hang 0, known-diff 0, regression 0)
[exc03b] binary: 8336720 bytes, md5 fc9befd75cf208051d76c62b44d6c093
```

## إثبات التخريب

**التخريب**: شرط الحجم `== 1` يصير `== 2` - أي المسار الخطأ يُختار لمفتاح واحد وللمفتاحين.

| المخرج | النظيف `fc9befd7` | المخروب `71404c56` |
|---|---|---|
| `اطبع([خطأ_مفتاح("ا","ب")])` | `[('ا', 'ب')]` | `['ا']` |
| `اطبع([خطأ_مفتاح("ا")])` | `['ا']` | `[ا]` |

السطران يتبادلان، لأن الشرط المخروب يعكس أي فرع يُختار. بعد الإرجاع: البصمة رجعت `fc9befd7` بالحرف، والمخرجان رجعا كما في العمود النظيف.

## ما لم يُثبت

- لم يُعَد تشغيل البوابة بعد الإرجاع في نافذة واحدة؛ **الدليل البديل أن البصمة `fc9befd7` هي نفس بايتات الثنائي الذي عدّى ٩١٦/٠/١٠ على ٩٢٦** - ولا يُنقل هذا كبوابة معادة.
- ويندوز: غير مثبت.

---

# `exc-04` — `importError_str`

## المنقول

`importError_str` (٥ أسطر): رسالة آلية الاستيراد (`msg`) تغلب tuple الوسائط، **بشرط أن تكون `str` بالضبط** (`ALIFUSTR_CHECKEXACT`)، وإلا فالمسار الافتراضي `baseException_str`.

- `msg` يُقرأ عبر جسر `alifRustC_excImportMsg` (تخطيط `AlifImportErrorObject` يبقى في ++C، لا مرآة جديدة).
- `ALIFUSTR_CHECKEXACT` ماكرو على `_alifUStrType_` - يُصدَّر عبر `alifRustC_excUStrCheckExact`.

## التغطية: مسار حقيقي من اللغة

`استورد وحدة_غير_موجودة` يبني `ImportError` بـ`msg` مضبوطة من آلية الاستيراد. **والعمود هنا `.repr` أيضًا** (نفس درس `exc-03`)، فالقياس عبر `اطبع([خ])` - طباعة الاستثناء داخل حاوية.

## البوابة

```
[exc04b] passed: 916  failed: 0  skipped (no .expected): 0
[exc04b] programs: 926 (files 926, known-crash 10, known-hang 0, known-diff 0, regression 0)
[exc04b] binary: 8336880 bytes, md5 f4d134d8b372cfabf3d45299374ad92f
```

## إثبات التخريب

**التخريب**: فرع `msg` يرجع `args` بدل `msg`.

| المخرج | النظيف `f4d134d8` | المخروب `c35811de` |
|---|---|---|
| `اطبع([خ])` بعد `استورد وحدة_غير_موجودة` | `[لا يوجد وحدة باسم وحدة_غير_موجودة]` | `خطأ_نوع: __عرض__ يجب أن ترجع نوع نص` |
| `اطبع(خ)` | `لا يوجد وحدة باسم وحدة_غير_موجودة` | (لم يُبلغ) |

المخروب لا يطبع سطرًا خاطئًا فقط: **`__repr__` يرجع tuple بدل نص فيرفع `خطأ_نوع`** - أي أن الوظيفة تُستدعى فعلًا في المسار المرئي، والخطأ نفسه هو الدليل.

بعد الإرجاع: البصمة رجعت `f4d134d8` بالحرف، والمخرجان رجعا كما في العمود النظيف.

## ما لم يُثبت

- البوابة بعد الإرجاع لم تُعَد في نافذة؛ **الدليل البديل أن البصمة `f4d134d8` هي نفس بايتات الثنائي الذي عدّى ٩١٦/٠/١٠ على ٩٢٦.**
- ويندوز: غير مثبت.

## سجل الشيمات المقصودة في مسار الخطأ

الشيم هو `extern "C"` مكتوب في **ملف C++ الذي يعرّف الرمز** (لا في ملفات الجسور)، ويُستدعى من رست.
السبب في كل بند واحد من ثلاثة: الرمز `static`، أو الدالة متغيرة الوسائط، أو النص العربي للرسالة لازم
يفضل في C++. **حد أقصى: جسم الشيم سطر واحد، وكل شيم مسجَّل هنا ومحسوب في الحارس.**

| الشيم | في | السبب | الشريحة |
|---|---|---|---|
| `alifRustC_objects_errCreateException` | `Errors.cpp` | `_alifErr_createException` **static** (`Errors.cpp:25`) - لا يُربط من الجسور | `slice/errRestore2` |
| `alifRustC_objects_normalizationFailureNote` | `Errors.cpp` | `getNormalization_failureNote` **static** | `slice/errSetObject` |
| `alifRustC_objects_errFormatNotClass` | `Errors.cpp` | `_alifErr_format` **متغيرة الوسائط** + نص `SystemError` العربي | `slice/errSetObject` |
| `alifRustC_objects_traceSetObject` | `Errors.cpp` | `alifTraceSetObject` **static inline** + `fprintf`؛ مفتاح `ALIF_RUST_TRACE` محفوظ لا متروك | `slice/errSetObject` |

**قاعدة مشتقة:** دالة جسمها `static` في ملفها تفضل `static`، والشيم بيتكتب عندها في نفس الملف.
تعريف الرمز في ملف الجسور كان هيبقى `undefined reference` عند الربط، مش خطأ ترجمة.

## الخيط الحالي ليس الخيط المعامل

`alifRustC_objects_errClear()` القديم بينادي `_alifErr_clear(alifThread_get())` - أي **الخيط الحالي**.
`_alifErr_setObject(thread, ...)` بتاخد الخيط **كمعامل**، والاثنان مش نفس الحاجة دائمًا (نداء من خيط
غير الخيط المسجَّل، أو نداء بخطأ محفوظ لخيط تاني). في الشريحة `slice/errSetObject` أضفت جسرًا منفصلًا
`alifRustC_objects_errClearThread(thread)` **ولم أبنِ على القديم**.

**القاعدة:** أي جسر بيغطي دالة بتاخد `AlifThread*` لازم يمرّر الخيط المعامل، وممنوع يستخدم
`alifThread_get()` بدلًا عنه. الجسور القديمة اللي فيها `alifThread_get()` تُراجع عند أول استخدام في
مسار بياخد الخيط كمعامل.

## بند مفتوح بعد الإصدار: تكراران في خط الأساس

`alifRustC_objects_decref` و`alifRustC_objects_isUStr` معرَّفان مرتين:

| الرمز | التعريف الأول | التعريف الثاني |
|---|---|---|
| `alifRustC_objects_decref` | `rust-port/objects/bridges.cpp:739` | `source/AlifCore/Objects/AlifObject.cpp:948` |
| `alifRustC_objects_isUStr` | `rust-port/objects/bridges.cpp:763` | `source/AlifCore/Objects/AlifObject.cpp:947` |

**الحالة:** مقبولان في `scripts/duplicate-symbols-baseline.txt` (خط الأساس ٣٠ بعد شيل
`alifRustC_bytesSize`)، والأجسام متطابقة حرفيًا (`ALIF_DECREF` و`ALIFUSTR_CHECK`). الحارس بيقبلهم
بقرار مسجّل.

**القرار:** بند **نظافة بعد الإصدار، مش قبل التسليم** - لا يُلمس الآن.

**ملاحظة:** في `bridges.cpp:253` تعليق بيقول «لا تعريف هنا: AlifObject.cpp يعرّف ... بنفس الجسم»،
والنسخة لسه موجودة في ٧٣٩. فالتعليق سبق التنفيذ - لو حد رجع للبند ده يبدأ من السطر ٧٣٩ مش من التعليق.

## دالة ++C بيتنادى عليها من رست حيّة - حتى لو كل متصليها من ++C اتشالوا

«الحلقة ++C اتحذفت» معناها إن **المتصل القديم** مات، **مش** إن الدالة ماتت. أي دالة ++C ليها نداء من رست
(شيم أو جسر) لسه بتنفّذ من اللغة.

**سابقة:** `_alifErr_getTopMostException` صنّفتها «ميتة» لأن نداءها الوحيد من ++C في `AlifEval.cpp:1128`
داخل حلقة محذوفة. غلط: `do_raise` نفسها حيّة عبر `alifRustC_eval_doRaise` ← `exception_handlers.rs:181`
(معالج RAISE_VARARGS)، فالنداء بيتنفّذ في `ارفع` بلا وسيط. **التصنيف الصح كان هيدفن مسار إعادة الرفع.**

**القاعدة:** قبل ما تصنّف دالة ميتة، اسأل: فيه شيم أو جسر بيوصّلها من رست؟ لو آه ⇒ حيّة.

## تحذير `_ZL…`→`_Z…` بينطبق على الجسم المصدَّر لا على المُinlined

`nm build/alif` على `0ee2086a`: `T alifRustC_objects_errCreateException` (الشيم موصول)، و**مفيش رمز
`_ZL24_alifErr_createException` منفصل** - الجسم `static` اتعمل له inlining جوّه الشيم عند `-O2`.
فالبحث عن الرمز المشوَّه هيرجع صفر **مش** لأن الشيم مش موصول. الصحيح: افحص **الشيم** (`T`) لا الجسم.
