# Rules a conformance program in this corpus has to satisfy

These are the rules the corpus has learned by breaking them. Each names the program where the
failure was found, so the rule is a record and not advice.

## A negative assertion must look up the name it denies

A test that cannot fail looks exactly like a test that passes, and it passes faster.

Found in `objlist35_methods` on 2026-12-29: the absence check was a loop over method names whose
`حاول` body printed the verdict without touching the list, so every name came back "موجودة" - nine
false presence reports inside a program that passed the gate. The probe that found the truth was a
separate one-line run; the corpus program itself could never have disagreed with itself.

The rule, in the two shapes `scripts/check-negative-assertions.py` enforces:

- a `حاول` block handled by `خطأ_صفة` must perform a lookup in its body;
- inside a `لكل` loop, that lookup must be selected by the loop variable - `obj.اسم` or
  `obj[اسم]`. Printing the variable is not selection.

Run `python3 scripts/check-negative-assertions.py`; it exits non-zero and names the file and line for
each offending block. It is self-tested: two known-bad programs in a scratch tree make it fail, so it
cannot pass vacuously.

## A negative assertion must not be satisfied by the wrong error

`خطأ_صفة` means "no such attribute". If a name is absent because the whole surface is absent, that is
a fact about the surface and worth writing down as one - see `objstr17_methods` and
`objio22_absent_methods`. If the name is a typo for one that exists, the program is testing the
spelling, not the language. Check the name against the clinic headers or a live probe before pinning
an absence.

## Every expectation names the reference binary

`.expected` is what reference `164af019` (from `d4d5688c`) printed, never what the shipped build
printed, unless the program is a deliberate divergence - and then the second column of
`scripts/conformance_known_diffs.txt` says `deliberate` and the commit says why. With that file
empty, a line added to it is a decision, not a convenience.

## An expectation that would contain an address gets reshaped, never normalised

Normalising an address (`s/0x[0-9a-f]+/ADDR/`) makes the expectation pass on any build, which means
it stops saying anything about the thing that produced it. Reshape the program instead: catch the
error class and print a fixed line, or drain the object into a list and print the contents.

Found twice on 2026-12-29: the multi-character format spec raises a SystemError whose text carries a
function pointer (objfmt12), and نص() of a builtin prints one directly (objbuiltin01_surface). Both
expectations were built from a class and a word rather than from the message.

## A program must be hermetic

Files only under `/tmp`, opened with `ك` so a rerun starts clean, and append-mode programs truncate
before appending. No memory addresses in output - if an expectation would contain one, catch the
error inside the program instead of letting the traceback through.

## كلمات ليست الكلمة المتوقعة

`اطلق` هي كلمة رفع الاستثناء، لا `ارفع`: `ارفع خطأ_قيمة("...")` خطأ_نسق عند التحليل، لا استثناء عند
التنفيذ. و`خطأ_فهرس` غير موجودة: فهرس خاطئ يرفع `خطأ_مؤشر`. و`برمجيات_ترميز` و`برمجيات_الترميز`
اسمان مختلفان لوحدتين مختلفتين. افحص `source/AlifCore/Objects/AlifParser.cpp` لجدول الكلمات قبل أن
تخمّن.

## القيمة الحرفية تقيس المترجم، لا المحرك

عضوية قائمة حرفية (`4 في [1, 2, 3]`) لا تصل إلى خانة `contains` وقت التنفيذ: تُحسم قبل النداء. أثبت
ذلك تخريب `list_contains` في ++C: القائمة الحرفية بقيت `خطأ`، والقائمة في متغير صارت `صح`، والبرنامج
الذي يستعمل الحرفي فقط لم يتغيّر سطر واحد فيه (objabs03 مقابل objops01_matrix).

القاعدة: كل برنامج يقيس سلوكًا وقت التنفيذ يجب أن يمرّر القيمة في متغير، لا حرفيًا. وكل برنامج يقيس
المترجم - الطيّ والتخصص - يجوز أن يستعمل الحرفي، بشرط أن يقول في تعليقه الأول إنه يقيس المترجم. نوعان
من البرامج، كلاهما مشروع، وكلاهما مكتوب على اسمه.

والحالة المعاكسة تُفحص معها: متغير يمكن للمترجم أن يطويه (تعبير ثابت، أو وسيط لا يُنادى إلا بقيمة
واحدة) له الأثر نفسه. المتغير ليس ضمانًا بذاته؛ الضمان أن القيمة لا تُعرف وقت الترجمة.

## التشريح (shard): شقّان لمجموعة واحدة

`--shard N --shards M` يأخذ كل عنصر رقم M من قائمة واحدة مرتّبة، فالشقّان يقسمان المجموعة نفسها ولا
يغيب برنامج عن أحدهما. تحقّق من ذلك بالجمع: ٤ + ٧ = ١١ انهيارًا معروفًا، و١ + ١ = ٢ انحدارًا،
والمجموعان يطابقان الكل.

والقيد الوحيد الذي يضرّ: تشغيل شقّ واحد محليًا يغطي نصف المجموعة، فكل عدد يُقتبس من شقّ واحد يذكر
أي شقّ هو - كقاعدة تسمية الشجرة نفسها.

وسُجّل هنا أن التشريح بُني على ظنّ أن البوابة تستغرق ١١٥ ثانية وهي تستغرق ٢٧. الشقّ لا يضرّ، لكنه لم
يكن لازمًا، ولا يُترك في السجل ما يوحي بأن المجموعة كبرت على تشغيل واحد.
