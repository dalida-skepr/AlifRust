# حارة الكابَل والموديول: سجل الشرائح

ملفات الحارة: `FuncObject.cpp`، `MethodObject.cpp`، `CellObject.cpp`، `ModuleObject.cpp`،
`CodeObject.cpp`، `DescrObject.cpp`. الفرع `callable/lane`، والأساس `eval/s4-bytes`.

## جسور البنية التحتية المشتركة (تُحسب خارج نسبة الشريحة)

عتبة القرار «٨ أسطر ++C محذوفة لكل جسر» تُحسب على **الجسور الخاصة بالشريحة** وحدها.
هذه بنية تحتية تُدفع مرة واحدة لكل عائلة:

| الجسر | الحزمة | يخدم |
|---|---|---|
| `alifRustC_cell_alloc`, `alifRustC_cell_track`, `alifRustC_cell_type` | objects | كل نوع كائن: المخصِّص و`ALIFOBJECT_GC_TRACK` ونوع الكائن، وكلها مقفولة في ++C بقرار (`الموزِّع: مؤجَّل لا ملغى`) |
| `alifRustC_objects_newref` | objects | `ALIF_NEWREF` |
| كاتب UStr، `reprEnter`/`reprLeave`، `alifUStr_fromString`/`fromSubString`/`length` | ustr | كل نوع له تمثيل نصي |

## شريحة ١: `CellObject.cpp` (٣٠ ديسمبر) - مُثبتة

- منقول: `alifCell_new`، `alifCell_set`، `cell_traverse`. مؤجَّل بالاسم: `cell_new`
  (تحليل وسائط `_ALIFARG_NOKEYWORDS` و`alifArg_unpackTuple`).
- الملفات: `rust-port/objects/src/cell.rs` (جديد)، `mod cell;` + فحص إزاحات في `lib.rs`،
  المرآة `AlifCellMirror` في آخر `objects/src/layout.rs`، الموجّهات والجسور في `CellObject.cpp`.
- **النسبة: ١٩ سطرًا محذوفًا / جسرين خاصين (`setTakeRef`، `layout`) = ٩.٥** (بعد فصل
  `alloc`/`track`/`type` كبنية تحتية).
- **الدورة الكاملة (٩ شرائح، ٨٩٥ برنامجًا):**

| الحالة | ناجح | فاشل | انهيارات | بصمة الثنائي |
|---|---|---|---|---|
| الأساس | ٨٨٤ | ٠ | ١١ | `2fede43f` |
| نظيف بعد النقل | ٨٨٤ | ٠ | ١١ | `aeb2cdb8` |
| تخريب (إسقاط كتابة `alifRustCell_set`) | ٨٨١ | ٣ | ١١ | `2790a696` |
| بعد الإرجاع | ٨٨٤ | ٠ | ١١ | `aeb2cdb8` |

البرامج التي سقطت تحت التخريب (كلها إغلاق بمتغير حر): `tests/conformance/234_random_shuffle.alif`،
`tests/conformance/objmod15_two_namespaces.alif`، `examples/لعبة_اكس-او_بالذكاء_الإصطناعي.alif`.

**فخ دفع ثلاث إعادات بناء:** `ALIF_XNEWREF` ليست `ALIF_NEWREF`. الخلية الفارغة تُبنى بـ
`ref = null`، و`NEWREF` تفكّ null فتُسقط كل برنامج عند الإقلاع (كل برنامج فيه إغلاق).
كل سطر فيه `NEWREF`/`DECREF` يُنقل بحرفه `X` معه.

## حالة الملفات الستة على `eval/s4-bytes` (فحص ٣٠ ديسمبر)

| الملف | مراجع `alifRust` | الحكم |
|---|---|---|
| `CellObject.cpp` | ١١ (هذه الحارة) | شريحة ١ |
| `ModuleObject.cpp` | ٢٦، و٦ أسطر `ALIF_RUST` | **`alifModule_getAttroImpl` منقول إلى `rust-port/runtime/src/run.rs` من حارة أخرى**، مع ٢٠ جسرًا في الملف. السطح الباقي: `alifModule_execDef` وما حوله |
| `FuncObject.cpp` | ٠ | غير ملموس |
| `MethodObject.cpp` | ٠ | غير ملموس |
| `CodeObject.cpp` | ٠ | غير ملموس |
| `DescrObject.cpp` | ٠ | غير ملموس |

## شريحة ٢: `CodeObject.cpp` / `compare_constants` (٣٠ ديسمبر) - مُثبتة

- منقول: `compare_constants` (٦٢ سطرًا) - مقارنة **تمثيل** لا مساواة: tuple بعنصر بعنصر،
  frozenset بمسح متوازٍ، slice بحقولها الثلاثة، bytes/long بـ`richCompareBool`،
  float وcomplex بـ`memcmp` (فـ`+0.0` و`-0.0` مفصولتان، و`to_bits` هو نفس المقارنة).
- الملفات: `rust-port/objects/src/code.rs` (جديد)، سطر `mod code;` في `lib.rs`،
  الموجّه والجسور في `CodeObject.cpp` بكتلة `extern "C"` مقفولة.
- الجسور الخاصة: `code_type` (٧ أنواع برقم)، `setNextEntry`، `setSize`، `floatValue`،
  `complexValue`، `tupleLen`، `tupleItem` = **٧**، مقابل ٦٢ سطرًا = **٨.٩**، فوق العتبة.
  (`sliceField` و`richCompareBool` موجودان من قبل، فبنية تحتية.)
- **الدورة:**

| الحالة | النتيجة | بصمة الثنائي |
|---|---|---|
| نظيف بعد النقل | ٨٨٤ / ٠ / ١١ | `99000187` |
| تخريب ١: عناصر tuple لا تُقارن (حجم متساوٍ = متساوٍ) | ٨٨٤ / ٠ / ١١ - **لم تتحرك** | `e5066392` |
| تخريب ٢: النوع نفسه = متساوٍ، كل الفروع تُتخطى | **٢ فاشل** في الشرائح ٠-٤ (`51_float_repr`، `244_float_repr`، `269_float_repr_edges`، `conf452_print`) | `b0a39c30` |
| بعد الإرجاع | ٨٨٤ / ٠ / ١١ | `99000187` |

**ما لم يُثبت:** تخريب ١ (عدم مقارنة عناصر tuple) لم يحرّك البوابة، فمسار tuple في هذه
الدالة **لا يغطيه الكوربس** - يُسجَّل كغير مُثبت، ولا يُعدّ. تخريب ٢ أثبت أن الدالة
موصولة ومؤثرة. الشرائح ٥-٨ قُطعت عند ٨٥ ثانية في تشخيص تخريب ٢، فالأرقام الكاملة
لتخريب ٢ غير مأخوذة (الشرائح ٠-٤: ٣٨٩ ناجح / ٢ فاشل).

## تسعير بقية العائلة (من القياس لا من الانطباع)

**تصحيح مهم على طريقة العدّ:** أول نسخة من هذا الجدول عدّت «الرموز الخارجية المختلفة»
في جسم الدالة بسكربت. العدّ ده **ينقص**، لأن ++C يستعمل ماكروات (`ALIFTUPLE_GET_SIZE`،
`ALIFFLOAT_AS_DOUBLE`، `ALIFSET_GET_SIZE`) لا رموز دوال، فماكرو مثل `ALIF_XDECREF` أو قراءة
حقل لا يُحسب أصلًا. الرقم الصحيح يُقرأ من الكود: كم جسرًا **جديدًا** تحتاج الدالة فعلًا.

| الدالة | أسطر | جسور خاصة (بالقراءة) | النسبة | الحكم |
|---|---|---|---|---|
| `CodeObject::compare_constants` | ٦٢ | ٧ | **٨.٩** | نُقلت ومُثبتة |
| `CodeObject::init_code` | ٧٤ | ~٦ (تقدير) | ~١٢ | التالي، يُصحَّح عدّه عند النقل |
| `MethodObject::alifCPPMethod_new` | ٦٨ | ~٧ (تقدير) | ~٩.٧ | مرشح |
| `FuncObject::alifFunction_newWithQualName` | ٨٢ | ~١٤ (تقدير) | ~٥.٩ | تحت العتبة |
| `DescrObject::member_get` | ١٨ | ~٥ (تقدير) | ~٣.٦ | تحت العتبة |
| `DescrObject::getset_get` | ١٧ | ~٣ (تقدير) | ~٥.٧ | تحت العتبة |

الأرقام المعلَّمة «تقدير» هي أعداد الرموز من السكربت، أي **حد أدنى** للجسور وحد أعلى
للنسبة؛ تُصحَّح بالقراءة قبل الحكم على أي دالة منها. الرقمان المؤكَّدان بالقراءة هما
`compare_constants` (٧ جسور، ٨.٩) و`CellObject` (جسران خاصان، ٩.٥).

الخلاصة: عائلة الاستدعاء ليست كتلة واحدة. الدوال الكبيرة (`CodeObject`) فوق العتبة،
والدوال الصغيرة (`DescrObject` get/set، `FuncObject` البناء) تحتها لأن عملها الحقيقي
في مساعدات خارج الملف. فالأولوية لـ`CodeObject` ثم `MethodObject::alifCPPMethod_new`.

## شريحة ٣: `CodeObject.cpp` / قارئ جدول الأسطر (٣٠ ديسمبر) - مُثبتة

- منقول: `scan_varint`، `scan_signedVarint`، `get_lineDelta`، `is_noLineMarker`،
  `next_codeDelta`، `previous_codeDelta`، `advance`، `retreat`، `at_end`،
  `_alifLineTable_previousAddressRange`، `_alifLineTable_nextAddressRange` = **~٩٠ سطرًا**.
- **صفر جسور**: القارئ يعمل على `AlifCodeAddressRange` التي يملكها المستدعي على مكدسه،
  فالبنية تُمرأى (`AlifCodeAddressRangeMirror` + `AlifOpaqueMirror`) وتُفحص عند الإقلاع.
  الجسران الوحيدان للفحص: `sizeof(AlifCodeUnit)` وإزاحات البنية.
- **الفحص أثبت نفسه فورًا:** أول بناء سقط بـ«أول خانة مختلفة رقم ٣٦»، والسبب أني خلطت
  إزاحة نسبية (`offset_of!(AlifOpaqueMirror, loNext)`) بإزاحة مطلقة كما يراها
  `offsetof(AlifCodeAddressRange, opaque.loNext)`. الفحص أوقف كل برنامج عند الإقلاع بدل
  أن يقرأ عنوانًا خاطئًا في كل تتبّع خطأ. الإصلاح: جمع إزاحة البنية الداخلية مع إزاحة
  `opaque` في الأب.
- **الدورة:**

| الحالة | النتيجة | بصمة الثنائي |
|---|---|---|
| نظيف بعد النقل | ٨٨٤ / ٠ / ١١ (١٨ شريحة) | `a027062d` |
| تخريب: `ONE_LINE1` يرجع ٢ بدل ١ | **٨٠٧ ناجح / ٧٧ فاشل** | `cfeca01e` |
| بعد الإرجاع | ٨٨٤ / ٠ / ١١ | `a027062d` |

٧٧ برنامجًا سقط لأن أرقام الأسطر في التتبّعات انزلقت - يعني القارئ موصول بكل مسار خطأ
في اللغة، لا بالإقلاع وحده.

**ملاحظة على الشرائح:** ٨٨٤+١١ = ٨٩٥ برنامجًا في ١٨ شريحة (`--shards 18`)، لأن ٩ شرائح
بتضغط ~١٠٠ برنامج لكل شريحة، والصندوق المشحون بيقطعها عند ٨٥ ثانية وقت الزحمة.

## شريحة ٤: `CodeObject.cpp` / `_alifCode_checkLineNumber` (٣٠ ديسمبر) - مُثبتة

- منقول: `_alifCode_checkLineNumber` (١٠ أسطر) - حلقتا المشي على النطاقات حتى يقع
  `lasti` داخل نطاق، و`-1` عند نفاد الجدول في أي اتجاه. **صفر جسور** (تعمل على البنية
  المُمرأاة التي يملكها المستدعي).
- **الدورة:** نظيف ٨٨٤/٠/١١ (`cdfe0729`) → تخريب `return line + 1`:
  **٤٠٩ ناجح / ٣١ فاشل** (`e22e434c`) → بعد الإرجاع ٨٨٤/٠/١١ (`cdfe0729`).

بهذا لا يبقى في قارئ جدول الأسطر سطر ++C واحد غير `_alifCode_initAddressRange`
(يقرأ حقول `AlifBytes`، فمكانه مع جسور البايتات لا هنا).

**حالة المرآة عند مدير الدمج:** بلوك `AlifCodeAddressRangeMirror`/`AlifOpaqueMirror` في
`objects/src/layout.rs` ملك مدير الدمج (مولّده)، وباتشي يحتوي الإضافة لكنها قابلة للإسقاط:
الكود في `code.rs` يقرأ البنية بالإزاحات من المرآة، وأي مولّد يعطي نفس الترتيب يعمل.

## المقام مع الرقم، والأساس الذي بُني عليه

- **الرقم بلا مقامه ليس رقمًا.** ٨٨٤/٠/١١ على ٨٩٥ برنامجًا (tarball `3ceb6dc5`، أساس `a852b648`)
  و٨٨٨/٠/١١ على ٨٩٩ برنامجًا (tarball `f8dcfa32`، `main` ٣٠ ديسمبر) **ليسا تراجعًا ولا تقدمًا**:
  الكوربس نفسه كبر. الرقم الوحيد القابل للمقارنة هو ما يُقاس بنفس السكربت على نفس الشجرة.
- اللينات الأخرى تذكر أرقامًا على أشجار أخرى (٩٢٤ على `main` مثلًا). الفرق يُسجَّل ولا يُلاحَق
  حتى يُعاد العدّ على شجرة واحدة.
- **الأساس الحالي لهذه الحارة:** tarball من `main`، `md5 f8dcfa32cf3bee1e25aaaefc19534300`.
  الشجرة `/workspace/base2`. البوابة عليها: ٨٨٨ ناجح / ٠ فاشل / ١١ انهيار، الثنائي `bc360bf8`.

## `AlifCodeObject`: المرآة الكاملة، والفحص أخضر (٣٠ ديسمبر) - المرحلة ١ من `init_code`

- `AlifCodeObjectMirror` في آخر `objects/src/layout.rs`: ٣٢ حقلًا بعد التوسيع
  (`ALIFCODE_DEF(1)` + `_ALIFCODE_DEF_THREAD_LOCAL_BYTECODE` + `codeAdaptive[1]`).
- **الفحص ٣٣ مدخلًا** (الحجم + ٣٢ إزاحة) في `alifRustObjects_memoryLayoutCheck`،
  بصيغة `codeObjBad + 50`.
- **حقل `objSize` ليس عضوًا مباشرًا:** الترويسة `ALIFOBJECT_VAR_HEAD` هي `AlifVarObject objBase`،
  فالمسار الصحيح `offsetof(AlifCodeObject, objBase.objSize)`. أول بناء سقط على هذا بالحرف.
- **الدليل:** البناء نجح (الفحص يُنفَّذ في `AlifMemory.cpp` قبل أي برنامج، و`freezemodule`
  يشغّل المفسّر)، والبوابة **٨٨٨ / ٠ / ١١** على ٨٩٩ برنامجًا، الثنائي `f1f9906f`.
  صفر تغيّر سلوكي، لأن المرحلة ١ مرآة وفحص فقط.
- **المرحلة ٢ (التالي):** نقل `init_code` نفسها. الجسور المقدَّرة: قراءة حقول المُنشئ برقم،
  `internMortal`، `localsPlusCounts`، `copyBytecode`، `setTlbc`، `nextVersion`، `quicken`،
  `notifyCreate`، `frameSpecials` = **٩ جسور مقابل ٧٤ سطرًا ≈ ٨.٢**. إن زادت عن ١٠ فالشريحة
  تحت العتبة وتُسجَّل مؤجَّلة برقمها، لا تُدافَع.

## شريحة ٤ و٥ على `main` الحالي (٣٠ ديسمبر) - مُثبتتان

**الأساس:** tarball من `main`، `md5 329dbe677055f76e1e5222949dcf9a82` (فيه الشرائح ١-٣ مدموجة).
الشجرة `/workspace/base3`. البناء نجح، **والبوابة ٩١٥ / ٠ / ١٠ انهيارات معروفة**، الثنائي `4ee2c6e4`.

### شريحة ٤: `_alifCode_checkLineNumber`
- ١٠ أسطر، صفر جسور. تخريب `return line + 1` أعطى **٣١ فاشلًا** على الأساس السابق.
- (على `base2`: نظيف ٨٨٨/٠/١١ `cdfe0729` → تخريب ٤٠٩/٣١ → إرجاع ٨٨٨/٠/١١.)

### شريحة ٥: `init_code` (٧٤ سطرًا، ٩ جسور = ٨.٢)
- مرآتان جديدتان: `AlifCodeObjectMirror` (٣٢ حقلًا، ٣٤ مدخل فحص مع `FRAME_SPECIALS_SIZE`)
  و`AlifCodeConstructorMirror` (١٦ حقلًا + الحجم = ١٧ مدخلًا). **مرآة المُنشئ هي اللي خفّضت
  الجسور من ١١ إلى ٩**: قراءة الحقول صارت من المرآة، و`_con->stackSize = 1` صار كتابة مباشرة.
- **الدورة على `base2`:** نظيف ٨٨٨/٠/١١ `b347a41b` → تخريب ١ (`firstTraceable = 0`):
  **٨٨٨/٠ - لم تتحرك** (مسجَّل، غير مُثبت لهذا الحقل) → تخريب ٢ (`frameSize` بلا
  `FRAME_SPECIALS`): **كل البرامج سقطت (444 فاشل من 444 في ٩ شرائح)** → إرجاع ٨٨٨/٠/١١ `b347a41b`.
- **درس اختيار التخريب:** تخريب ١ كان «كسرًا واضحًا» لكنه غير مغطّى؛ تخريب ٢ لمس مسارًا
  مغطّى فأعطى رقمًا. القاعدة من لين الـobject التانية تنطبق: اختر أقرب مسار مغطّى، لا أوضح كسر.

**حالة `CodeObject.cpp`:** `init_code` و`compare_constants` وقارئ الأسطر و`checkLineNumber`
كلها منقولة؛ الباقي في الملف: `intern_constants` (٩٨ سطرًا، ~١٠ جسور) و`_alifCode_validate`
و`_alifCode_constantKey` و`alifCode_new` وتحرير الكائن.

## شريحة ٦: `_alifCode_validate` (٣٠ ديسمبر) - مسار مُثبت، بلا رقم

- منقول: `_alifCode_validate` (٤٩ سطرًا) إلى `code.rs`. الحقول تُقرأ من
  `AlifCodeConstructorMirror` (المضافة في شريحة ٥)، والأنواع تُفحص بجسر واحد برقم.
- **٤ جسور جديدة فقط** (`checkType` برقم، `bytesSize`، `bytesData`، `overflowError`)
  مقابل ٤٩ سطرًا = **١٢.٢**. وجسرا `tupleLen` و`localsPlusCounts` معاد استخدامهما من شريحة ٥.
- **الدورة:** نظيف **٩١٥ / ٠ / ١٠** (`a95ae632`) → تخريب (`nplainlocals < 1` بدل `< 0`):
  **البناء نفسه سقط عند `freeze failed: GetPath`**، لأن التجميد يترجم مكتبة ألف القياسية،
  وفيها دالة بلا متغيرات محلية → **مسار مُثبت، بلا رقم**. هذا هو النوع الذي حذّرت منه
  لين الـobject: تخريب على مسار إقلاع/بناء يعطي «مسارًا مُثبتًا» لا رقمًا.
- **لا يُعاد كتخريب:** أي كسر في هذه الدالة يظهر في بناء المكتبة القياسية قبل أي برنامج،
  فالقيمة الوحيدة التي تعطيها هي «الدالة تعمل» - وهي مسجّلة هنا.

**حالة `CodeObject.cpp` بعد ست شرائح:** منقول `compare_constants`، قارئ جدول الأسطر،
`_alifCode_checkLineNumber`، `init_code`، `_alifCode_validate`. الباقي: `intern_constants`
(٩٨ سطرًا، ~١٢ جسرًا = ٨.٢)، `_alifCode_constantKey` (١٤٠/١٦ = ٨.٨)، `alifCode_new`،
وتحرير الكائن (`code_dealloc`/`code_traverse`).

## شريحة ٧: `MethodObject.cpp` / `alifCPPMethod_new` (٣٠ ديسمبر) - مُثبتة

- منقول: `alifCPPMethod_new` (٦٨ سطرًا) إلى `objects/src/method.rs`. **٣ جسور فقط**
  (`meth_gcNew` برقم، `meth_vectorCall` برقم، `meth_systemError` برقم) مقابل ٦٨ سطرًا =
  **٢٢.٧**، أعلى نسبة في الحارة. المرايا: `AlifMethodDefMirror`، `AlifCPPFunctionMirror`،
  `AlifCPPMirror` (١٧ مدخل فحص).
- **خطأان في الطريق، والثاني درس:**
  1. قيم أعلام `METHOD_*` في هذا الشجرة **مختلفة عن بايثون**: `KEYWORDS` = 0x0002 (لا 0x0010)،
     `FASTCALL` = 0x0080 (لا 0x0002)، `METHOD` = 0x0200 (لا 0x0020). النسخة الأولى خمّنت ترتيب
     بايثون، فكل دالة مضمَّنة سقطت في ذراع الخطأ → `freeze failed: GetPath` (انفصال في تجميد
     المكتبة القياسية). **الدرس: قيم الأعلام تُقرأ من الترويسة، لا تُستنتج من لغة أخرى.**
  2. مرآة `AlifCPPFunctionObject` احتاجت `sizeof(AlifObject)` و`offsetof(AlifObject, type)`
     في نفس الفحص، لأن المرآة تُضمِّن ترويسة الكائن.
- **الدورة:** نظيف **٩١٥ / ٠ / ١٠** (`c9269a2c`) → تخريب (إسقاط `self_`):
  **٠ ناجح / ٩١٥ فاشل** (`f4466255`) → إرجاع `c9269a2c` (نفس البصمة، فالبوابة سارية).
- **الجسور المشتركة المستخدمة:** `objects_newref`، `objects_incref`، `cell_track`
  (المخصِّص والتتبّع، من قائمة البنية التحتية).

## شريحة ٨: `DescrObject.cpp` / بناء واصف الدالة (٣٠ ديسمبر) - مُثبتة

- منقول: `alifDescr_newMethod` (٤٢ سطرًا) + `descr_new` (١٣) + `descr_name` (٥) = **٦٠ سطرًا**
  مقابل **٥ جسور** (`genericAlloc` برقم، `setDeferredRefcount`، `internFromString`،
  `methodVectorCall` برقم، `badFlagsError`) + جسران صغيران (`isUStr`، `release`) = **٧**
  → **٨.٦**. المرايا: `AlifDescrMirror`، `AlifMethodDescrMirror` (٩ مداخل فحص).
- **تفصيل دلالي محفوظ:** `descr_new` عند فشل تدويل الاسم يعمل `ALIF_SETREF(descr, nullptr)`،
  أي **يحرّر الواصف** ثم يرجّع null - وليس مجرد تخزين null. الجسر `descr_release` يفعل
  `ALIF_DECREF`، وبدونه كان كل واصف فاشل يسرّب كائنًا.
- **الدورة:** نظيف **٩١٥ / ٠ / ١٠** (`43acd27f`) → تخريب (كل واصف يأخذ `VC_VARARGS`):
  **٠ ناجح / ٩١٢ فاشل** (`a84ee678`) → إرجاع `43acd27f` (نفس البصمة، فالبوابة سارية).

## حالة الملفات الستة في نهاية اليوم

| الملف | منقول | الباقي |
|---|---|---|
| `CellObject.cpp` | كل الدوال (عدا `cell_new` = تحليل وسائط) | `cell_new` (مؤجَّلة بالاسم) |
| `CodeObject.cpp` | `compare_constants`، قارئ الأسطر، `_alifCode_checkLineNumber`، `init_code`، `_alifCode_validate` | `intern_constants` (٩٨/١٣ ≈ ٧.٥ - **تحت العتبة، مسجَّلة**)، `_alifCode_constantKey` (١٤٠/١٦ = ٨.٨)، `alifCode_new`، تحرير الكائن |
| `MethodObject.cpp` | `alifCPPMethod_new` | `meth_get_qualname__`، `cfunction_checkKWArgs`، نقاط الاستدعاء |
| `DescrObject.cpp` | `alifDescr_newMethod`، `descr_new`، `descr_name` | `member_get`/`getset_get` (٣.٦ و٥.٧ - **تحت العتبة**)، `property_*`، `classMethod_get` (٨.٠) |
| `FuncObject.cpp` | - | `alifFunction_newWithQualName` (**٥.٩ - تحت العتبة، مسجَّلة**) |
| `ModuleObject.cpp` | - | `getAttroImpl` و`execDef` **منقولتان من حارة أخرى**؛ الباقي `alifCode_new`-المكافئ وتحرير الوحدة |

**قاعدة اليوم المستخلَصة:** عائلة الاستدعاء تُسعَّر دالةً دالة. الكبيرة (`CodeObject`) فوق العتبة،
والصغيرة في `FuncObject`/`DescrObject` تحتها لأن عملها الحقيقي في مساعدات خارج الملف. والعتبة
بعد فصل جسور البنية التحتية أعطت: `CellObject` ٩.٥، `compare_constants` ٨.٩، `init_code` ٨.٢،
`_alifCode_validate` ١٢.٢، `alifCPPMethod_new` ٢٢.٧، واصفات ٨.٦.

## الدرس الذي طلبه القائد (تسجيل في الدفتر، ٣٠ ديسمبر)

**تحرير الكائن جزء من النقل، مش زيادة عليه.** `descr_release` كان جسرًا صغيرًا ومن غير الجسر
ده كل واصف فاشل كان يسرّب كائنًا: `descr_new` بيتنادى لكل دالة مضمَّنة تُنشأ، والتجميد ينشئ
مئات الواصفات. أي جسر تحرير يُحسب داخل النقل حتى لو سطره قليل، ويُذكر في السرد لا يُترك صامتًا.

**الفرق بين «قياس» و«تأجيل»:** ملف صغير يقع تحت العتبة لأن عمله في مساعدات خارج الملف هو
**قياس** - يُسجَّل ويُغلق. تأجيل = عمل فوق العتبة مؤجَّل بغير سبب. الأول إغلاق، الثاني توقف.

## الشريحة ٩ (مفتوحة): `_alifCode_constantKey` + `intern_constants` - `CodeObject.cpp`

**قرار القائد:** تُنقلان كشريحة واحدة. ٢٣٨ سطرًا ÷ ٢٩ جسرًا = **٨.٢**، وفصلهما يصنع شريحة تحت
العتبة وأخرى فوقها على نفس المسار، والدمج يفضّل وحدة مترابطة.

**خريطة العمل (قراءة، لا كتابة بعد):**
- `_alifCode_constantKey` (٤٣٧-٥٧٥): مفتاح تمييز الثوابت. الفروع: none/ellipsis/long/ustr/code
  (مرجع مباشر)، bool/bytes (type,value)، float (صفر سالب = ثلاثي)، complex (أربع حالات صفر سالب)،
  tuple (عاود لكل عنصر ثم `(keys, op)`)، frozenset (عبر `_alifSet_nextEntry`)، slice
  (ثلاث مفاتيح ثم `(sliceKey, op)`)، وغيرها `(id, op)`.
- `intern_constants` (٧٥-١٦٦): يمشي على tuple ثوابت من الآخر للأول، يدوّل ustr عبر
  `_alifUStr_internMortal`، ويعاود tuple/frozenset/slice، ويستبدل العنصر عند التغيير، وأخيرًا
  تدويل غير النصوص عبر `intern_oneConstant` مع `suppressCoConstImmortalization`.
- **جسور موجودة أصلًا في الملف** تغطي معظم الاحتياج: `code_type`، `code_tupleLen`،
  `code_tupleItem`، `code_floatValue`، `code_complexValue`، `code_setNextEntry`، `code_setSize`.
  المطلوب جديدًا: تدويل ustr، `intern_oneConstant`، `tuple_setItem`، `tupleNew`، `frozensetNew`،
  `sliceNew`، `sliceFields`، `longFromVoidPtr`، `sequenceToTuple`، `immortal`/`suppress` قراءة.
- **نقطة خطر مسجَّلة مقدمًا:** `ALIFTUPLE_SET_ITEM` عندنا يحرّر القديم ويأخذ مرجعًا جديدًا؛
  في مسار frozenset/slice يُحرَّر `w`/`slice` **مرة أخرى** بعد الاستبدال. لو الجسر عمل decref
  زائدًا صار تحريرًا مزدوجًا. لازم مطابقة دلالة `SET_ITEM` بالحرف هنا.

**الحالة عند الإغلاق:** الشجرة نظيفة، البصمة `43acd27f`، البوابة ٩١٥/٠/١٠.

## شريحة ٩: `_alifCode_constantKey` + `intern_constants` (٣٠ ديسمبر) - مُثبتة

- منقول: **٢٣٨ سطرًا** محذوفًا من ++C (`intern_constants` ٩٨ + `_alifCode_constantKey` ١٤٠)
  مقابل **١٦ جسرًا جديدًا**، منها ٧ جسور قائمة أُعيد استخدامها (الأنواع، tupleLen/Item،
  setNextEntry/Size، floatValue/complexValue، sliceField) → **٢٣٨ ÷ ١٦ = ١٤.٩**.
- **مسألة التحرير المزدوج حُلّت بالقراءة لا بالتخمين:** `ALIFTUPLE_SET_ITEM` هو
  `alifTuple_setItem`، وهو **مخزن عارٍ** لا يحرّر ما يُستبدل. لذلك كل تسليم مرجع في رست مكتوب
  صراحةً، والجسر `alifRustC_code_tupleSetItem` مخزن فقط. لو حرّر داخل الجسر صار
  `ALIF_DECREF(w)` و`ALIF_DECREF(slice)` تحريرًا مزدوجًا.
- **خطأان وقعا وأُصلحا قبل البوابة، مسجَّلان لأن كليهما كان سيبدو سليمًا:**
  1. فرع complex: الحالة `imagNegZero` وحدها تحتاج `ALIF_FALSE` لا `ALIF_NONE` (أربع حالات
     مختلفة في ++C، لا ثلاث). كُتبت `NONE` أول مرة.
  2. `alifRustC_code_type` كان يرجّع null للأنواع ٧/٨/٩ لأني أضفت الجسور ولم أضف الحالات إلى
     `switch` القائم. النتيجة: `ALIFUSTR_CHECKEXACT` تسقط دائمًا، فلا تدويل نصوص، فسقط
     `objabs02_identity.alif` («نص: خطأ خطأ» بدل «صح صح»). البوابة هي التي كشفتها، لا البناء.
- **الدورة:** نظيف **٩١٥ / ٠ / ١٠** (`7a39784e`) → تخريب (تدويل الثوابت غير النصية لا يُخزَّن
  راجعًا: `if false && interned != v`) **٩٠٨ / ٧** (`d3abcda5`) → إرجاع `7a39784e` وإعادة
  البوابة **٩١٥ / ٠ / ١٠**. السبعة الساقطة: `objtup07_dict_key`، `dunder07_eq_builtin_types`،
  `objdict02_key_types`، `objset01_methods_and_ops`، `objtup03_tuple_equal`، `t5_equality`،
  وسابع في نفس العائلة.
- **تخريب أول مرفوض:** إسقاط تخزين النص المُدوَّل كسر **التجميد** (`make ... frozen`)، فالمسار
  مثبت والرقم لأ - نفس صنف `_alifCode_validate`. التخريب الثاني هو الذي أعطى رقمًا.

**بهذا أُغلقت عائلة الاستدعاء:** `CellObject`، `CodeObject`، `MethodObject`، `DescrObject`
منقولة، و`FuncObject` و`ModuleObject` **مقيسة تحت العتبة** (٥.٩ وقياس) لا مؤجَّلة.


## `alifObject_getOptionalAttr`: مقارنة عنوان فتحة في رست

**الدالة تفرّع على ثلاث حالات بمقارنة **هوية** فتحة `getAttro` (`alifObject_genericGetAttr`، `_alifType_getAttro`، `alifModule_getAttro`). المقارنة نفسها في رست، والعناوين تأتي من ++C بثلاثة جسور تُرجع العنوان ولا تنادي شيئًا.**

**المقارنة بالعنوان مقبولة هنا لأنها هوية لا محتوى. لكنها تخلق التزامًا: أي إعادة تنظيم تجعل هذه العناوين تتغيّر، أو إزالة لإحدى الدوال، تكسر التفرّع **بصمت** - لا خطأ ترجمة ولا ربط، فقط فرع لا يُؤخذ أبدًا.**

**نقل `genericGetAttr` نفسه إلى رست لا يكسر المقارنة (العنوان يبقى نفسه)؛ حذفه يكسرها. أي حذف من الثلاثة يمرّ على هذا البند أولًا.**
