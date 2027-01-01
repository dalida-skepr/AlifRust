# خريطة التباعد — الرقم مقسومًا

**التاريخ:** ٢٠٢٧-٠١-٠١ · **الشجرة:** `8ba4a51b` · **البايناري:** `e4344d67` (sha256 `5d7f4b38`)

## الرقمان مع بعض

- **`matched = 1087`** — يطابق المرجع **بالحرف**.
- **`divergent = 47`** من **١١٤١**، وفي ملف الانحرافات **٤٨ سطرًا** (واحد منهم تعليق بيتعدّ في خانة «تعليق»).

**الصورة كاملة**: «١٠٨٧ مطابق للمرجع، و٤٧ متعمّد». **رقم واحد من غير التاني نص صورة.**

## الأربع خانات — بالاسم والعدد

### ١) المرجع بينهار وإحنا بنرفع خطأ — **١٠**

`objnum13_float_div_zero` · `objnum14_float_mod_zero` · `objnum15_float_floordiv_zero` · `objnum16_float_pow_negative` · `objnum17_float_pow_overflow` · `objlist02_concat_type` · `195_exception_group_star` · `objexc_egprep01_remainder` · `objexc_egprep02_two_handlers` · `objexc_egprep03_handler_raises`

الخمسة الأولى مسجّلين `ref=139` (انهيار المرجع)، والباقي بيسقط على `CALL_INTRINSIC_2` أو على مسار `errno`. **احنا بنرمي نوعًا يقول السبب.**

### ٢) المرجع بيغلط وإحنا صح — **٤**

`261_slice_variable_step` · `objslic31_variable_step_strings` · `objslic32_variable_negative_step` · `objslic33_variable_bounds_and_step`

المرجع بيبني التقطيع الثلاثي بـ`None` مكان الخطوة المتغيّرة ويرمي `خطأ_نوع`؛ احنا بنقطّع صح.

### ٣) حاجة المرجع مش عنده أصلًا — **١٣**

**`MAP_ADD`**: `objdict10_sixteen_entries` · `objargs05_sixteen_keywords` · `objargs06_seventy_keywords` · `210_dict_comprehension`
**أنواع خطأ مش موجودة في الأصل**: `خطأ_هو_مجلد` · `خطأ_موجود_بالفعل` (مشتقان من `خطأ_نظام_تشغيل`) — بدونهم معالجة أخطاء الملفات مستحيلة
**`DELETE_GLOBAL`**: `objscope04_global_delete` · **`UNPACK_EX`**: `objlist46_starred_unpack` · **`LOAD_FROM_DICT_OR_DEREF`**: `opc85_class_in_function`
**عرض القواميس**: `143_dict_values_iter` · `217_dict_views` · `ctrl07_dict_mutate` · `dict04_views` · `objdict01_views` · `dict07_keys_iterable`

قاموس بأكتر من ١٦ عنصر، كلمات مفتاحية كتير، تفكيك بالنجمة، حذف متغيّر عام، `مفاتيح()` قابلة للتكرار والعدّ — **المرجع مش بينفّذهم.**

### ٤) رسالة أو نوع أوضح — **٢٠** ← أكبر خانة

**`خطأ_نوع` بدل `خطأ_نظام`**: `182_error_family_caught` · `72_dict_from_pairs` · `dict02_ctor_forms` · `227_dict_ctor_dict` · `227b_dict_ctor_dict_caught` · `enc01_ascii_error` · `enc02_utf8_error` · `enc05_unknown_handler` · `asc03_ascii_error_message` · `asc04_utf8_error_message` · `t18_arg_unexpected_keyword` · `t20_targem_missing_mode` · `objerr06_compile_entry_paths`
**أنواع `errno`**: `93_file_missing` · `errno08_contents_enoent` · `objio33_open_paths` · `errno01_eacces` · `errno02_eacces_ar` · `errno04_enotdir` · `errno09_contents_enotdir`

المرجع بيرمي `خطأ_نظام` عام («قام بالإرجاع بدون ضبط خطأ») أو `خطأ_نظام_تشغيل` بلا نوع؛ احنا بنرمي `خطأ_ترميز` / `خطأ_ملف_غير_موجود` / `خطأ_صلاحيات` / `خطأ_ليس_مجلد`. **مفيش واحد فيهم بيغيّر نتيجة برنامج سليم — بيغيّر اللي يشوفه المبرمج لما يغلط.**

### تعليق بالتصميم — **١**

`t99_hang_big_power` — بيعلّق في المرجع وعندنا. **تحذير للمستخدم، ومفيش حد أعلى للحساب.**

## اللي يتقال في وثيقة الإصدار

> **١٠٨٧ برنامجًا بيطابقوا المرجع بالحرف. ٤٧ بيختلفوا بشكل مقصود: ١٠ فيهم المرجع بينهار واحنا بنرفع خطأ واضح، و٤ المرجع بيغلط فيهم واحنا صح، و١٣ حاجة المرجع مش بينفّذها أصلًا، و٢٠ رسالتنا أو نوعنا أوضح.**

**الخانة الرابعة هي الأكبر، وهي اللي بتحقّق شرط «أفضل من الألف الأصلية»** — لازم تبان كده، مش مدفونة في «٤٧ اختلاف».
