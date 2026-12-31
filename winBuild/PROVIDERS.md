# من يعرّف ماذا: قوائم الموفّرين على المنصتين

مولَّد آليًا من `linuxBuild/Makefile.in` (متغيّر SOURCES) ومن قوائم
`ClCompile` في ملفات `winBuild/*.vcxproj`. الغرض: أن يرى القارئ أي
ملفات يترجمها ويندوز دون فتح vcxproj، وأن يرى الفرق بنظرة.

**لماذا هذا الملف**: ستة رموز حُذفت من `rust-port/ustr/bridges.cpp`
لأن لينكس يجدها في `modules/bridges.cpp` و`UStrObject.cpp`. لينكس بقي
أخضر، وويندوز فقدها كلها: مشروع Visual Studio لا يترجم هذين الملفين.
فالملف يُسمّي موفّري كل منصة صراحة.

## ويندوز: ما يترجمه `FreezeModule.vcxproj` (17 ملفًا)

هذا أصغر ربط، وهو الذي انكسر.
- `rust-port/abiport/lexer_switch.cpp`
- `rust-port/abiport/shim.cpp`
- `rust-port/cli/bridges.cpp`
- `rust-port/compiler/bridges.cpp`
- `rust-port/compiler/bridges_extra.cpp`
- `rust-port/compiler/bridges_extra_gen.cpp`
- `rust-port/compiler/compiler_switch.cpp`
- `rust-port/eval/bridges.cpp`
- `rust-port/eval/eval_switch.cpp`
- `rust-port/objects/bridges.cpp`
- `rust-port/objects/switch.cpp`
- `rust-port/parser/bridges.cpp`
- `rust-port/runtime/bridges.cpp`
- `rust-port/types/bridges.cpp`
- `rust-port/types/types_switch.cpp`
- `rust-port/ustr/bridges.cpp`
- `rust-port/ustr/switch.cpp`

## ويندوز: كل ما تترجمه المشاريع الثلاثة (18 ملفًا)

- `source/Alif/alif.cpp`

## لينكس: أنماط SOURCES

- `source/Alif/`
- `source/AlifCore/Objects/GetPath`
- `source/AlifCore/Objects/Frozen`
- `source/AlifCore/Objects/DynLoadWin`
- `source/AlifCore/Objects/`
- `source/AlifCore/Objects/dtoa/`
- `source/Modules/`
- `source/Modules/_io/`
- `source/FreezeModule/`


## قائمة العمل من الرابط، لا من التخمين (تشغيل 52748812401، 2026-12-30)

بعد ربط حزمة الموديولات على ويندوز، سمّى الرابط **14 رمزًا غير محلول** في ثلاثة أهداف.
هذه هي القائمة الكاملة، كما أعطاها MSVC، بلا اختصار:

من الوحدة المنقولة (`rust-port/modules/src/posix.rs` تنادي جسورًا POSIX في
`posix_def_posix.cpp`، وكل جسمه داخل `#ifndef _WINDOWS`، فلا نظير لها على ويندوز بعد):

| الجسر | من يناديه |
|---|---|
| `alifRustC_statCall` | `alifRustPosix_stat` - يحتاج ترجمة Win32 إلى `st_mode` (المرجع: `PosixModule.cpp:897` وما بعدها) |
| `alifRustC_pathToNarrow` | `alifRustPosix_stat` - المسار في ويندوز عريض؛ التحويل UTF-8 ← UTF-16 داخل الجسر |
| `alifRustC_dirFdConverter` | `alifRustPosix_stat` |
| `alifRustC_opendir` | `alifRustPosix_listdir` |
| `alifRustC_readdir` | `alifRustPosix_listdir` |
| `alifRustC_closedir` | `alifRustPosix_listdir` |
| `alifRustC_getcwd` | `alifRustPosix_getcwd` |
| `alifRustC_freeCwd` | `alifRustPosix_getcwd` |
| `alifRustC_mkdir` | `alifRustPosix_mkdir` |
| `alifRustC_sysconfCpuCount` | `alifRustPosix_cpuCount` |
| `alifRustC_posixModuleAddConstants` | `alifRustPosix_exec` |

ومن كائنات ++C التي استُبعدت من الترجمة (`PosixModule.cpp` و`SignalModule.cpp`)،
فلا يبقى من يعرّفها:

- `_alifOS_getFullPathName` (كانت في `PosixModule.cpp`)
- `_alifOS_sigintEvent` (كانت في `SignalModule.cpp`)
- `alifInit_nt` (وحدة nt؛ لا نظير رست لها)

وتكرارات `LNK2005` التي كشفها الربط في الوقت نفسه: `alifRustC_excOverflowError`
و`alifRustC_excTypeError` و`alifRustC_incref` و`alifRustC_none` و
`alifRustC_tupleItem` و`alifRustC_tupleSize` معرّفة في `modules/bridges.cpp` وأيضًا
في `ustr/bridges.cpp`. على لينكس يحلّها `--allow-multiple-definition`؛ وMSVC يرفضها،
فيلزم أن يملك الاسمَ ملفٌ واحد - وهو نفس درس `runIncref` في وقت سابق.

`time_def.cpp` مستبعد من الترجمة على ويندوز (سبعة تراكيب POSIX: `clock_nanosleep`
و`CLOCK_MONOTONIC` و`TIMER_ABSTIME` و`timegm` و`tm_zone` و`tm_gmtoff` و
`_alifTime_asTimeSpec` المحجوب خلف `HAVE_CLOCK_GETTIME`). بنية ويندوز المرجعية في
`TimeModule.cpp` (مؤقت قابل للانتظار بدقة عالية) وتُنقل بعد جسور posix.

## البصمة قبل/بعد صالحة فقط لو الثنائي أحدث من الأرشيفات

قاعدة القياس على لينكس: **قبل أن تفسّر بصمة، تحقق أن `linuxBuild/build/alif` أحدث من كل أرشيف رست يربطه** (`stat -c '%Y'`، أو مقارنة `st_mtime`). لو الثنائي أقدم من أرشيف، فالثنائي المقاس قديم والرقم ليس رقمًا.

السبب أن `make` في هذا المشروع يعيد الربط عندما يتغير `.rs` (الأرشيف هدف لـ`$(wildcard $(OBJECTS_DIR)/src/*.rs)` ويستهلكه الربط عبر `OBJECTS_DEPS`)، لكن هدف ربط واحدًا على الأقل قِيس ومعه أرشيف أحدث من الثنائي - فالفئة موجودة ولا تُنفى بالثقة.

الاحتياط الرخيص الذي يسدّ الفئة كلها: `rm -f linuxBuild/build/alif` قبل أي قياس بعد تغيير في رست، ثم بناء، ثم `stat` للتأكيد. لا تعيد قياس أرقام سليمة: **تحقق بـ`stat`، ولا تفترض أن `make` أخطأ في كل الحالات.**

## بوابة بمسارَي مقارنة: الغلط هو الذي يقرر اللون

حدث في هذه الشجرة (2026-12-30): خطوة تقرير الكوربس على ويندوز طُبِّعت فيها المقارنة (تطبيع `<repo>` و`<addr>` والفاصل)، وخطوة **بوابة** الخمسة برامج كانت تقارن الخرج الخام. فكان `02_float` يفشل في البوابة وينجح في التقرير، وكل إصلاح صحيح في مسار التقرير كان يجعل الفشل يبدو أعمق.

القاعدة: **بوابة بأكثر من مسار مقارنة دائمًا فيها واحد غلط، والغلط هو اللي يقرر اللون.** أي مشروع فيه مسار «تقرير» ومسار «بوابة» يجب أن يتأكد أن الاثنين ينادِيان الدالة نفسها - لا أن يتطابقا بالنسخ.

والدرس الثاني الذي جعل الخطأ يعيش: **`FAIL` بلا `expected/actual` يجعل كل إصلاح تخمينًا.** إضافة الطباعة كانت الشرط الذي كشف الطبقة الثالثة (الفاصل المُهرَّب داخل تمثيل الصفّ)، لا التطبيع نفسه.

## `long` ليس `long` بين المنصتين

في MSVC عرض `long` **٣٢ بت**، وفي LP64 على لينكس **٦٤**. فأي قيمة ٦٤ بت تمرّ على `long` أو `(long)` تُقصّ **في صمت** على ويندوز: لا خطأ، لا تحذير، رقم مختلف.

كُشف في `objfun04_recursion` (2026-12-30): الخرج `2432902008176640000` صار `-2102132736`، وهي بالضبط القيمة `mod 2^32` كعدد صحيح 32 بت - إثبات رياضي لا تخمين.

العلاج: `alifLong_fromLongLong((long long)v)` في كل جسر يستقبل `int64_t` أو `AlifSizeT`. فُحصت ثلاثة مواضع (`modules/bridges.cpp`، `runtime/bridges.cpp`، `eval/bridges.cpp`). وأي `c_long` جديد في رست، أو `(long)` في جسر، يحتاج فحصًا على ويندوز قبل أن يُعتبر سليمًا.

**قاعدة الفحص:** رقم أكبر من 2^32 يمرّ على مسار حسابي ويطبع صحيحًا. `2432902008176640000` كافٍ.

## بند مفتوح: الوضع الصارم لمولِّد الجسور اختياري مؤقتًا

`rust-port/compiler/tools/gen_extra.py` يطبع اليوم كل زوج دوال ++C يفترق اسمه بشرطة سفلية واحدة (‏`alifDict_next`/`_alifDict_next`، `alifDict_getItemWithError`/`_…`، `alifErr_clear`/`_…`، وفي `ustr` كذلك)، لأن رمز رست يُشتق من الاسم فيتعارض الزوجان.

الحالة الآن: الفحص يطبع التحذير، والفشل (`GEN_EXTRA_STRICT=1`) **اختياري** حتى لا ينكسر بناء بقية اللين على سؤال تسمية.

**البند المفتوح:** بعد إصلاح التسمية (بادئة الملف: `alifRustC_dictAlifDict_next` مقابل `alifRustC_dictObjectAlifDict_next`)، **يصبح الوضع الصارم افتراضيًا**، وينزل `scripts/bridges_regen_baseline.txt` من ٨ إلى صفر. حتى ذلك الحين يبقى الاختياري مذكورًا هنا - **الاختياري الذي لا يعود إليه أحد يصير منسيًا.**
