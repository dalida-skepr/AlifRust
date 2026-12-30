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
