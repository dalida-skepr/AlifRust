# خريطة شهادة — شريحة eval

كل سطح في `source/AlifCore/Objects/AlifEval.cpp` فيه **قرار**، وحالته من الخمسة.
الأرقام مقيسة على **٩٤٥–١,٠٥٢ برنامجًا** من `tests/conformance/`، وثنائي `29138dc7f3beb6ec01d8546ebcaa74a3`
(أساس `91dafbd`، بناء تزايدي — **للاختيار بين المرشحين لا للبوابة**).

## قاعدة القياس

- **العدّاد المطلق بيقيس الإقلاع، والفرق (Δ) بيقيس مسار اللغة.** المرشح يتختار بـ`Δ > 0` بين
  برنامج بيمرّ بالميزة وبرنامج ما بيمرّش، مش بالعدّاد الكبير.
- **أي رقم صفر لازم معاه إثبات إن العدّاد في الثنائي** (`strings -cx` = ١)، وإلا الحكم «مفيش دليل».
- **«٠ شارد» = القياس ما اشتغلش. «٠ فاشل» = القياس اشتغل وخلص.** الجملة التانية بس هي اللي بتتحاسب.

## العدّادات: قاع ومدى

| العدّاد | القاع (الأغلب) | المدى | قيم مختلفة | الحكم |
|---|---|---|---|---|
| `initializeLocals` | 230 في ٦٥٨ برنامجًا | 229 – **6,148** | 49 | مسار، أوسع Δ في الملف |
| `sliceIndex` | — | 0 – 3,256 | 19 | مسار |
| `frameClearAndPop` | 226 | 226 – 6,144 | 50 | مسار |
| `loadGlobalStackRef` | 393 | 393 – 6,305 | 43 | مسار (منقول) |
| `checkExceptTypeValid` | 6 | 6 – 42 | 18 | مسار |
| `vector` | 52 | 52 – 2,101 | 17 | مسار |
| `unpackIterableStackRef` | 18 | 18 – 40 | 11 | مسار |
| `importName` | 10 | 10 – 18 | 9 | مسار |
| `formatExcCheckArg` | — | 0 – 24 | 6 | مسار |
| `evalCode` | 6 | 6 – 10 | 5 | مسار، Δ صغير (٦ إقلاع) |
| `getBuiltinsT` | 6 | 6 – 9 | 4 | مسار، Δ صغير |
| `importFrom` | 2 | 2 – 7 | 4 | مسار |
| `mergeCompilerFlags` | — | 0 – 9 | 4 | مسار |
| `exceptionGroupMatch`, `checkExceptStarTypeValid` | — | 0 – 2 | 3 | مسار، Δ صغير |
| `getFrameLocals` | — | 0 – 1 | 2 | مسار، Δ أصغر |
| `argsIterable` | **1** | **1 – 1** | **1** | **إقلاع — سقط من المرشحين** |
| `evalCodeEx`, `getGlobals`, `checkRecursiveCall`, `lgsr_generic` | 0 | 0 – 0 | 1 | صفر ثابت = **مفيش دليل** |

`argsIterable` كان في أول الجدول بالعدّاد المطلق (١,٠٥٢) وطلع **١ بالظبط في كل برنامج** —
رقم إقلاع متنكّر في شكل مسار.

## حدّا التكرار — تصحيح مهم

فيه **حدَّان**، مش حد واحد، ودمجهما خطأ:

| الحد | الحقل | الحارس | مين بيضربه |
|---|---|---|---|
| حد اللغة | `alifRecursionRemaining` | `_alif_enterRecursiveAlif` (`AlifEvalMacros.h:169`) | حلقة رست: `evalLoop.rs:83,795` ← `bridges.cpp:481` |
| حد `__instancecheck__` | `cppRecursionRemaining` | `_alif_checkRecursiveCall` (`AlifEval.cpp:125`) | `Abstract.cpp:940, 959, 1027, 1046` |

**`checkRecursiveCall` = ٠ في ١,٠٥٢ برنامجًا**، بينما `enterRecursiveAlif` = **65** في `01_arith`
و**66** في `147_deep_recursion` وبيوصل **2,113** في برامج تانية. `147` و`153` بيخرجا `exit=1`
بنفس الـ٦٦، و`01_arith` بيخرج ٠ بـ٦٥.

⇒ العدّاد القديم كان على **الدالة الغلط**، مش على مسار ميت. `_alif_checkRecursiveCall` تصنيفها
**«قابل للوصول بلا شاهد»** (٤ متصلين ++C حيّة)، مش «غير قابلة للوصول». شاهدها برنامج
`__instancecheck__` بيكرر نفسه — لم يُكتب بعد.

## `initialize_locals` — تسع مراحل (`AlifEval.cpp:637–870`)

الشكل: تفضل في ++C **قشرة**، وكل مرحلة تتنقل **دالة رست + جسر واحد**، والقشرة بتناديها بنفس
الترتيب. لما التسعة يخلصوا تبقى القشرة ترتيبًا بلا قرار ⇒ شيم رفيع مسجَّل.

| # | السطور | القرار | الشاهد | الصنف |
|---|---|---|---|---|
| ١ | 646–659 | `CO_VARKEYWORDS`: تخصيص dict ووضعه في `localsPlus[totalArgs(+1)]` | `fn03_kwargs`, `err04_kwargs` | ١ |
| ٢ | 661–669 | نسخ `min(argCount, co->argCount)` وسيطًا | كل دالة | ١ |
| ٣ | 671–683 | `CO_VARARGS`: tuple من الزيادة أو `tupleEmpty` | `fn02_varargs`, `166_many_args`, `cls07_super_args` | ١ |
| ٤ | 684–689 | زيادة موضعية بلا `*args`: إغلاق الـstackrefs الزيادة | `err03_args` | ١ |
| ٥أ | 700–705 | نوع الكلمة المفتاحية لازم نص | `err04_kwargs` | ١ |
| ٥ب | 707–713 | بحث سريع بمطابقة المؤشر في `localsPlusNames` | كل نداء بكلمة | ١ |
| ٥ج | 716–725 | بحث بطيء بـ`richCompareBool` (و`cmp<0` = فشل) | **مفيش** | **٥** |
| ٥د | 727–734 | موضعي-فقط اتمرر بالاسم ⇒ خطأ | **مفيش** | **٥** |
| ٥هـ | 736–765 | كلمة غير معروفة ⇒ اقتراح + «هل تقصد» | **مفيش** | **٥** |
| ٥و | 768–772 | إدخال الكلمة في `kwdict` | `fn03_kwargs` | ١ |
| ٥ز | 780–787 | كلمة مكررة ⇒ «قيم متعددة» | `err04_kwargs` (يحتاج تأكيد) | ١ |
| ٦ | 792–796 | زيادة موضعية ⇒ `tooMany_positional` | `err03_args`, `cont35_call_shapes` | ١ |
| ٧ | 799–826 | نقص موضعي ⇒ `missing_arguments` + نسخ القيم الافتراضية | `fn01_defaults`, `149_lambda_default`, `fn02_default_mut` | ١ |
| ٨ | 829–852 | `kwOnlyArgCount`: بحث `kwDefaults` ثم `missing_arguments(-1)` | `cls08_ctor_default`, `246_default_and_closure` | ١ |
| ٩ | 855–869 | مسارات الفشل وإغلاق الـstackrefs | برامج `.exit` بخطأ نداء | **٥** (رسائل بحتة) |

**الترتيب**: ٧ ← ٣ ← (١+٥و+٥ز) ← ٨ ← ٦ ← الباقي.

**شرط على المراحل الأربع بلا شاهد**: الشاهد بيتكتب ويتشغّل **على المرجع** الأول. لو بيدّي
`خطأ_نسق` على المرجع فالصيغة مش في اللغة والشاهد مش شاهد.

## المرحلة ٧ — الجسور المطلوبة

1. `defaultsLen(func) -> i64` — `defaults == nullptr ? 0 : ALIFTUPLE_GET_SIZE`.
2. `stackRefIsNull(localsPlus, idx) -> i32` — `ALIFSTACKREF_ISNULL`.
3. `stackRefBorrowIsNull(localsPlus, idx) -> i32` — `borrow == nullptr`.
4. `missingArguments(thread, func, missing, defcount)` — `missing_arguments(...)`.
5. `copyDefaultAt(func, localsPlus, m, i)` — `localsPlus[m+i] = ALIFSTACKREF_FROMALIFOBJECTNEW(defs[i])`.
