# قائمة الباتشات المعلّقة

كل باتش يصل أثناء عمل آخر يُسجَّل هنا باسمه، ويبقى حتى يُدمج أو يُرفض. القاعدة:
باتش لا يُدمج في منتصف شريحة، ولا يُصلَح في مكانه (إصلاح في الفرع = شجرة لا تخص أحدًا).

| الباتش | الكوميت | الأساس | الحالة | ما يمنع الدمج |
|---|---|---|---|---|
| `0001-cont32-tuple_newImpl-tuple_subTypeNew-a0da1efd.patch` | `99772ae` | `c3b39bfb` | **معلّق** | يعدّل ملفًا مولَّدًا يدويًا (`clinic/TupleObject.cpp.h:25,45`)؛ لا يُدمج قبل تثبيت السطرين في قالب مولِّد clinic |
| `0001-cont33-set_ior-alifTuple_getItem-3d7e7c2a.patch` | `633505f` | `c3b39bfb` | **معلّق** | يبني على `cont32` غير المدمج؛ ولا يُدمج قبل تثبيت قالب clinic |
| `0001-cont34-is_constantSlice-shouldApplyTwoElement_sliceO-36b5bda9.patch` | `39a5ce6` | `4a374251` | **معلّق** | يمسّ `linuxBuild/Makefile` (هدف `bridges_codegen.o`) و`compiler/bridges_codegen.cpp` جديد؛ ومحتاج عدّاد جسم ++C قبل/بعد |
