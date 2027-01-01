# عائلة المحلّل — `prs-` (جرد أوّل)

الملف المسمّى في التكليف `source/AlifCore/Parser/AlifParser.cpp` غير موجود بهذا المسار؛
المحلّل في `source/AlifCore/Objects/`. والنطاق الحقيقي ستة ملفات لا واحد، لأن أفعال
التحليل (action helpers) في ملف مستقل يُنادَى من القواعد في الاثنين:

| الملف | أسطر الملف | دوال | أسطر أجسام |
|---|---|---|---|
| `AlifParser.cpp` | 15,342 | 251 | 14,113 |
| `ActionHelpers.cpp` | 1,271 | 59 | 1,198 |
| `AlifParserEngine.cpp` | 728 | 31 | 663 |
| `AlifParserEngineErrors.cpp` | 361 | 8 | 331 |
| `StringParser.cpp` | — | 5 | 196 |
| `ParserEngineAPI.cpp` | 16 | 1 | 10 |
| **المجموع** | — | **355** | **≈16,511** |

## الطريقة (نفس طريقة `long-family.md`)

1. الدوال من `nm -S --defined-only` على كائنات المحلّل الخمسة في `linuxBuild/build/obj`
   (T وt وW)، ثم `c++filt` للاسم، ثم عدّ أسطر الجسم من المصدر بمسح الأقواس.
2. **الحرارة**: عدد مواضع `call` إلى الرمز في تفكيك **الثنائي المشحون**
   (`objdump -d linuxBuild/build/alif`)، لا في الكائن. الرمز الغائب عن الثنائي حرارته صفر.
3. **الباب**: من ينادي الدالة، وهل يصل إليها برنامج ألف.

الثنائي المقيس: `6ef84473105e7dfb7b97b95479cbd63c` (8,448,912 بايت)، بناء
`USE_RUST_*` الثمانية على `main` = `cca855c6`.

## الحقيقة البنيوية: **محلّلان حيّان للقواعد نفسها**

`alifParserEngine_parse` (`AlifParser.cpp:15249`) يوزّع على مسارين:

```c
#if defined(ALIF_RUST_PARSER)
	if (_p->startRule == ALIF_FILE_INPUT) {
		return alifRustParser_parseFile(_p);      // رست: rules.rs المولَّد
	}
#endif
	if (_p->startRule == ALIF_FILE_INPUT)  result = fileRun_rule(_p);       // ++C
	else if (ALIF_SINGLE_INPUT)            result = interactiveRun_rule(_p);
	else if (ALIF_EVAL_INPUT)              result = evalRun_rule(_p);
	else if (ALIF_FUNC_TYPE_INPUT)         result = funcRun_rule(_p);
```

فبمفتاح `USE_RUST_PARSER=1` (وهو مفتاح البناء المشحون، `scripts/build-release.sh:99`):

- **مدخل الملف** (كل برامج البوابة) ← رست. `fileRun_rule` ++C في هذه الحالة **كود ميت**.
- **`ALIF_SINGLE_INPUT` و`ALIF_EVAL_INPUT` و`ALIF_FUNC_TYPE_INPUT`** ← ++C، والقواعد
  الرستية لا تُبلَغ فيها. أي أن `rules.rs` تغطي مدخلًا واحدًا من أربعة.

**الخطر ليس نظريًا وهو نفس صنف عائلة `long`:** قواعد واحدة لها نسختان حيّتان
(`AlifParser.cpp` و`rules.rs` المولَّد من `tools/gen_all.py`)، تُنفَّذ كل واحدة في مدخل
مختلف، **ولا شيء يقارن بينهما**. أي تعديل على قواعد ++C (أو إعادة توليد ناقصة) يجعل
`ترجم("...")` والبرنامج من ملف يحلّلان بقاعدتين. الحل هو حل عائلة `long`: حذف جسم ++C
وشوّاظه - لكن هنا لا يمكن الحذف قبل أن يخدم محلّل رست المداخل الأربعة، لأن الحذف يعني
«لا محلّل» لـ`SINGLE`/`EVAL`/`FUNC_TYPE`.

**جرد الجسر**: `rust-port/parser/bridges.cpp` = 124 جسرًا (400 سطر)، و`AlifParser.cpp:15285-15342`
يحمل 22 جسرًا آخر داخل الملف نفسه. فمحلّل رست يعبر إلى ++C في 146 رمزًا.

## الحرارة (أعلى ١٥)

| # | الدالة | مواضع النداء | أسطر الجسم | تصنيف |
|---|---|---|---|---|
| ١ | `alifParserEngine_expectToken` | **144** | 22 | محرّك مشترك |
| ٢ | `alifParserEngineError_stackOverflow` | **141** | 5 | محرّك مشترك |
| ٣ | `alifParserEngine_getLastNonWhitespaceToken` | 65 | 11 | محرّك مشترك |
| ٤ | `alifParserEngine_fillToken` | 60 | 41 | محرّك مشترك |
| ٥ | `expression_rule` (++C) | 21 | 86 | قاعدة ++C |
| ٦ | `alifParserEngine_isMemorized` | 19 | 19 | محرّك مشترك |
| ٧ | `bitwiseOr_rule` (++C) | 16 | 39 | قاعدة ++C |
| ٨ | `alifParserEngine_lookaheadWithInt` | 13 | 7 | محرّك مشترك |
| ٩ | `alifParserEngine_insertMemo` | 11 | 11 | محرّك مشترك |
| ١٠ | `factor_rule` (++C) | 9 | 117 | قاعدة ++C |
| ١١ | `alifParserEngine_nameToken` | 9 | 4 | محرّك مشترك |
| ١٢ | `starTarget_rule` (++C) | 8 | 160 | قاعدة ++C |
| ١٣ | `alifParserEngine_updateMemo` | 8 | 11 | محرّك مشترك |
| ١٤ | `alifParserEngine_lookahead` | 8 | 7 | محرّك مشترك |
| ١٥ | `term_rule` (++C) | 7 | 38 | قاعدة ++C |

توزيع العائلة: **145 دالة قاعدة** (8,952 سطرًا) + **92 مولَّدة** (`alifN`/`loop0`/`gather`،
3,974 سطرًا) + **31 محرّك** (852 سطرًا) + 59 فعلًا في `ActionHelpers.cpp` (1,198 سطرًا).

## ما لا يُنقل، بالاسم

| الدالة | السبب |
|---|---|
| `alifParserEngine_expectToken`، `fillToken`، `nameToken`، `isMemorized`، `insertMemo`، `updateMemo`، `lookahead*` | **ساخنة على كل تحليل**: تخريبها يسقّط كل برامج المجموعة (١٤٤ و٦٠ و١٩ موضع نداء)، فالنتيجة لا تميّز وصولًا من تطابق. تُثبت بالوصول فقط، وتبقى ++C بقاعدة «دالة يمرّ بها كل برنامج لا تُثبت بالعدد». |
| `alifParserEngine_dummyName` | **C-variadic**: الترميز `dummyNameP10AlifParserz` ينتهي بـ`z`، و`alifAST_call` يبني الاسم الوهمي من `va_list`. رست 1.83 لا يعرّف دالة متغيّرة ولا يستهلك `va_list` - نفس جدار `GetArgs`. |
| `fileRun_rule` (++C) | **كود ميت في البناء المشحون**: `alifParserEngine_parse` لا يبلغه مع `ALIF_RUST_PARSER=1`. لا يُنقل جسم ميت، ويُسجَّل هنا حتى لا يُقرأ «قاعدة ++C حيّة». |

## المرشّحون للنقل (من الباب الضيّق، لا من أعلى الحرارة)

| الدالة | الملف:السطر | الأسطر | الباب من اللغة | جسور جديدة | النسبة |
|---|---|---|---|---|---|
| `alifParserEngine_getCmpOps` | `ActionHelpers.cpp:139` | ~14 | `اطبع(1 < 2 < 3)` - سلسلة مقارنة | 0 (جسر قائم `bridges.cpp:309`) | ≥14/1 |
| `alifParserEngine_getKeys` / `getValues` | `ActionHelpers.cpp:244` / `:258` | ~14 لكل | `{**أ، "ب": 1}` | 0 (`:321`، `:324`) | ≥14/1 |
| `alifParserEngine_seqFlatten` | `ActionHelpers.cpp` | — | تسلسل عبارات في `EVAL_INPUT` | 0 (`:291`) | يُقاس قبل النقل |
| `alifParserEngine_starEtc` | `ActionHelpers.cpp:295` | — | `دالة f(*أ، **ك)` | 0 | يُقاس قبل النقل |

كلها أفعال تُنفَّذ في المسارين (قواعد ++C تناديها مباشرة، وقواعد رست تناديها بالجسر)،
فنقلها يحذف جسم ++C ويجعل الجسر يذهب إلى رست مباشرةً: **صفر جسر جديد، وحذف كامل**.
والإثبات صنف أ: تخريب في الجسم الرستي (عامل مقارنة واحد مثلًا) يجب أن يحرّك شاهدًا
واحدًا بالاسم لا كل المجموعة.

## قياس البناء والبوابة (أساس هذه الليلة)

```
[base] passed: 253  failed: 0  skipped: 0        (شريحة 0 من 4، 256 برنامجًا)
[base] programs: 1021 (files 1021, known-crash 3, known-hang 0, known-diff 0, regression 0)
[base] binary: 8448912 bytes, md5 6ef84473105e7dfb7b97b95479cbd63c
```

زمن الشريحة الواحدة 64 ثانية على نواتين؛ البوابة كاملة نحو ٤٫٣ دقيقة.

## عيب بناء اكتُشف عند أول بناء على استنساخ نظيف

`scripts/build-release.sh:104`:
```sh
DEPS_LOCAL="$(find build -name '*.d' 2>/dev/null | tr '\n' ' ')"
```
على استنساخ نظيف لا وجود لـ`linuxBuild/build`، فـ`find` يرجع ١، و`pipefail` + `set -e`
يخرجان من السكربت **بلا رسالة ولا بناء** (`rc=1` وأول سطر بعده غائب). هذا نفس صنف
«`grep` تحت `set -e`» المسجَّل في `AGENTS.md`، ونفس العلاج: `mkdir -p build` قبل السطر،
أو `|| true`. لم يُعدَّل السكربت هنا (خارج نطاق الشريحة)؛ العيب مسجَّل.

## `prs-01` — `alifParserEngine_getCmpOps`

**١١ سطر ++C محذوفة صافية، جسر واحد جديد** (`alifRustP_newIntSeq`، ثلاثة أسطر، في كتلة
الجسور المكتوبة يدويًا في `AlifParser.cpp` لا في `bridges.cpp` المولَّد). النسبة 11:1، فوق عتبة ٨.

| | قبل | بعد |
|---|---|---|
| `ActionHelpers.cpp:139` | ١٤ سطرًا: `alifNew_intSeq` ثم حلقة `ASDL_SEQ_SET` | ٣ أسطر: تصريح + شوّاظ سطر واحد |
| `rust-port/parser/src/lib.rs` | — | ٤٣ سطرًا: مرآتا `ASDLIntSeq` و`CompExprPair` + `alifRustParser_getCmpOps` |

**المسار بعد النقل**: قاعدة رست ← `alifRustP_getCmpOps` (جسر مولَّد) ←
`alifParserEngine_getCmpOps` (شوّاظ) ← `alifRustParser_getCmpOps` (الجسم). ومسار
غير الملف (++C) يبلغ الشوّاظ نفسه، فالجسم واحد في المسارين - وهو المقصود.

### الإثبات: صنف أ، بتخريب مقيَّد

**التخريب الأول كان واسعًا فلم يميّز**: كل `<` تصير `>` (٣←٥) أسقطت **٥٥** برنامجًا من
١٠٢٢ بتوزيع ١٧/١٠/١٣/١٥ - لأن `<` في `طالما س < ن` تمرّ بالدالة أيضًا. أثبت الوصول لا التطابق.

**التخريب المقيس (المقيَّد)**: نفس القلب لكن **في سلسلة طولها > ١ فقط**. النتيجة:

| الشريحة | ساقط |
|---|---|
| 0 | 1 — `num04_chain` |
| 1 | 2 — `99_compare_chain`، `objctl06_compare_chain` |
| 2 | 1 — `05_compare` |
| 3 | 1 — `cmp01_chain` |

**٥ من ١٠٢٢، وكلها سلاسل مقارنة بالاسم.** والقيمة المرئية في `cmp01_chain`:

```
-صح          (المتوقَّع، السطر ١: اطبع(1 < 2 < 3))
+خطأ         (المخروب)
```

والبصمة تحرّكت `38df06b6` ← `f2b869f3`، وبعد الإرجاع رجعت `38df06b6` بالحرف.

### البوابة

```
[fin] 254 / 252 / 251 / 251 ناجحًا، صفر فاشل، صفر انحدار   (المقام 1022)
[fin] binary: 8448824 bytes, md5 38df06b65b2591230477366c4ccdae5c
```

### ملاحظة على البناء

بوابة `run-tests.sh` ترفض القياس إذا كان `build/freezemodule` أقدم من أي أرشيف رست:
`FATAL: linuxBuild/build/freezemodule أقدم من ...libalif_lexer_abi.a`. أي إعادة بناء
للكريتات تُوجب `--stage=2` (إعادة ربط أداة التجميد) قبل البوابة، لا `--stage=3` وحده.

## `prs-02` — `alifParserEngine_getKeys` و`getValues`

**١٨ سطر ++C محذوفة صافية، جسر واحد جديد** (`alifRustP_newExprSeq`، ٣ أسطر، في كتلة
`AlifParser.cpp` المكتوبة يدويًا). النسبة 18:1. الأساس: `main`=`a6e61020` (بعد rebase لحظة التوليد)، المقام 1052.

| | قبل | بعد |
|---|---|---|
| `ActionHelpers.cpp:244` (`getKeys`) | ١٢ سطرًا | تصريح + شوّاظ سطر واحد |
| `ActionHelpers.cpp:258` (`getValues`) | ١٢ سطرًا | تصريح + شوّاظ سطر واحد |
| `rust-port/parser/src/lib.rs` | — | ٥٤ سطرًا: مرآتا `ASDLExprSeq` و`KeyValuePair` + الدالتان |

### الإثبات: صنف أ، تخريب على شكل واحد فقط

`getKeys`/`getValues` تُنفَّذان في **كل** عرض قاموس، فتخريب عام فيهما يسقّط كل قاموس في
المجموعة ولا يميّز. فالتخريب قُيِّد بالشكل الذي يخصّ برنامجًا واحدًا: قاموس بطول ٢
مفتاحه الأول `null` (أي مدخل `**`)، فيُكتب المفتاح الثاني `null` بدل مفتاحه الحقيقي.

| الشريحة | ساقط |
|---|---|
| 0 | 1 — `dict_unpack_mixed` |
| 1 | 0 |
| 2 | 0 |
| 3 | 0 |

**١ من ١٠٥٢.** والقيمة المرئية (الشاهد على معامل غير قابل للطيّ: `أ` متغيّر لا حرفي):

```
-توسيع أولا: {'ب': 2}      (المتوقَّع)
+توسيع أولا: 2             (المخروب)
```

الشاهد `dict_unpack_mixed.alif` موسوم `DEFECT-PIN`: عيب في ألف نفسها (القاموس الذي يفتح
`**` ومعاه مفتاح صريح يفقد أحد الجانبين بصمت)، و`getKeys` على مساره. النقل يحفظ العيب
بالجرف: مخرج البناء المنقول = مخرج المرجع حرفًا بحرف.

### البوابة

```
[prs02] 260 / 260 / 260 / 259 ناجحًا، صفر فاشل، صفر انحدار   (المقام 1052)
[prs02] binary: 8455624 bytes, md5 6e1bd173a42018cd7414ba8911607b18
```

البصمة: `6e1bd173` نظيف ← `54f36edc` مخروب ← **رجعت `6e1bd173` بالحرف** بعد الإرجاع.
الحارسان قبل البوابة: `stale-objects: OK`، `ported-bodies: OK - لا اسم جديد منقول نقلًا
عاديًا له جسم ++C معرَّف`.
