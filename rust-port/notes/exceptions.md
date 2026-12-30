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
