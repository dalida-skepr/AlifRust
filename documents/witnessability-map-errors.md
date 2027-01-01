# خريطة شهادة مسار الأخطاء (`source/AlifCore/Objects/Errors.cpp`)

جرد آلي بمطابقة أقواس على `0ee2086a`: **٤٦ دالة، ١٣ جسمها فيه قرار، ٣٣ غلاف/تفويض.**
رقم المسار ده **ليس** رقم المشروع؛ الحساب الكلي يتجمّع من ملفات المسارات.

## مستثنى عن قصد

| الاسم | السبب | الحالة |
|---|---|---|
| `alifErr_setExcFromWindowsErrWithFilenameObjects` (٦١ سطرًا) | **مسار ويندوز** - لا يُنقل ولا يُشهَد على لينكس | مستثنى عن قصد، لا دَين |
| `alifErr_setExcFromWindowsErrWithFilenameObject` (٥) | نفس السبب | مستثنى عن قصد، لا دَين |

## الأسطح الباقية ذات القرار (١١ بعد استثناء الاثنين)

| الاسم | الأسطر | القراءة |
|---|---|---|
| `_alifErr_createException` | ٢٤ | **حيّة**: كل إنشاء خطأ يمرّ منها عبر شيم `alifRustC_objects_errCreateException` (٢ نداءين من رست: `errRestore`, `errSetObject`) |
| `_alifErr_getTopMostException` | ٩ | **حيّة من اللغة**: `do_raise` (`AlifEval.cpp:1128`) على مسار **إعادة الرفع** (`ارفع` بلا وسيط)، و`do_raise` حيّ عبر `alifRustC_eval_doRaise` من `exception_handlers.rs:181`. تصحيح لتصنيف سابق قال «ميت» - النداء **ليس** داخل كود ميت |
| `getNormalization_failureNote` | ٢٠ | قابلة للوصول ونادرة: فقط لو `createException` رجعت `nullptr` |
| `_alifErr_fetch` | ١٣ | لم يُقس |
| `alifErr_setFromErrnoWithFilenameObjects` | ٩١ | لم يُقس |
| `_alifErr_setImportErrorSubclassWithNameFrom` | ٥٨ | لم يُقس |
| `_alifErr_formatV` | ١٣ | لم يُقس |
| `alifErr_newException` | ٥١ | لم يُقس |
| `alifErr_syntaxLocationObjectEx` | ١٠١ | لم يُقس |
| `_alifErr_raiseSyntaxError` | ١٧ | لم يُقس |
| `err_programText` | ٣١ | لم يُقس |
| `_alifTokenizer_findEncodingFilename` | ٣٤ | لم يُقس |

## الأغلفة (٣٣)

كل غلاف تفويض بلا قرار = **شيم مسجَّل**، مكانه `rust-port/objects/ported.errors.txt` مع تسجيل الشيم،
**ولا يُحتسب إنجاز بورت**. الأسماء المنقولة فعلًا مسجَّلة هناك.

## ملاحظة `nm` على `0ee2086a`

`nm build/alif` بيدي `T alifRustC_objects_errCreateException` (الشيم موصول)، و**مفيش رمز منفصل
`_ZL…alifErr_createException`** - الجسم `static` اتعمل له inlining جوّه الشيم عند `-O2`.
فأي تحقق بـ`nm` على الرمز المشوَّه مش هيلاقيه؛ الصحيح فحص الشيم نفسه.


## دوال متلبّسة بالإقلاع (لا تُقاس بتخريب في مسارها العام)

**القاعدة**: الدالة اللي بتشتغل وقت الإقلاع (تحليل الوحدات المجمَّدة) **مش بتتقاس بتخريب في مسارها
العام**، لأن الضابط بيقع مع الشاهد فمفيش عزل. التمثيل بيتقاس على **الفروع اللي الإقلاع ما بيلمسهاش**،
والباقي يتقال **«غير قابل للعزل»** صريحًا، مش «مغطّى».

| الدالة | الملف | سبب التلبّس | ما ثبت عزله | ما لم يُعزل |
|---|---|---|---|---|
| `alifOS_strToULong` | `AlifStrToULong.cpp` | الـparser بيحلّل الوحدات المجمَّدة وفيها أعداد، فأي تخريب في الحساب العام بيوقع الاستيراد | **فرع البادئة `0x`**: تخريب `_base=16`⇒`10` ⇒ `اطبع(0x1F)` من `31` إلى `خطأ_نسق`، والضابط `اطبع("مرحبا")` نظيف، والرجوع رجّع البصمة | الحساب العام والفيض - **غير قابل للعزل** |

**تجربة مسجَّلة حتى لا تتكرر**: تخريب `result*base + c_ + 1` ⇒ الشاهد والضابط الاتنين
`Fatal Alif error: فشل استيراد مكتبة الترميزات` ⇒ **مش توقيع، ده تخريب إقلاع**، واتسحب.
