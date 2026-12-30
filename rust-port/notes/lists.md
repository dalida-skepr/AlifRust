# حارة القوائم (`io/readline`)

## قرار: جسور القوائم تسكن في `ListObject.cpp`، لا ملف منفصل

`bridges.cpp` المشترك كان يتعارض في ذيله لأن كل الحارات تضيف فيه. أما جسوري
(`alifRustC_ls*`) فهي في `source/AlifCore/Objects/ListObject.cpp`، وهو ملف هذه
الحارة، فلا تعارض فيه أصلًا. وإزالة `static` عن ست دوال مساعدة وإعادة تسميتها
وتحديث مواضع النداء = شغل ميكانيكي بمخاطرة مقابل صفر مكسب.

**القاعدة:** الجسور تسكن في الملف الذي تخدمه. ومن يضيف في `bridges.cpp` المشترك
وحده يحتاج ملفًا منفصلًا باسم حارته.

## ما نُقل في هذه الحارة

١١ دالة: آلة الفرز كاملة (binarySort، count_run، gallop، merge_lo/hi/at،
forceCollapse، found_newRun، merge_init، list_sortImpl)، و`listRepeat`،
`listAssSlice`، `list_extendFast`، `ins1`، `list_slice`، `listConcat`،
`reverse_slice`، `listInplaceRepeat`، `listExtendIter`، `list_resize`،
`list_reprImpl`.

**متروك بالرقم:** `list_clearImpl` (٤.٧ سطر/جسر).
**سالب مقفول:** `list_popImpl` كود ميت (تعريف بلا نداء في المستودع كله).

## عائلة الوحدات: مرجع لا تنفيذ

`Modules/*.cpp` تُترجم لكن صفر رموز منها في الثنائي المشحون (قياس `nm -C` على
كل ملف)؛ جداول الوحدات فيه `_alifRustMathMethods_` وأخواتها. فالعائلة مغلقة
بالنقل، والحصر الذي يعدّ سطورها «متبقّية» يعدّ نصًّا لا تنفيذًا.
