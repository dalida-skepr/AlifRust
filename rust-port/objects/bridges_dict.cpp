// جسور لين القاموس (DictObject) — ملفه وحده، ولا أحد يضيف في غيره.
//
// يُضمّ إلى `bridges.cpp` في آخره، فالبناء لا يحتاج سطرًا جديدًا في Makefile، وذيل
// `bridges.cpp` يتوقف عن استقبال الإضافات: لا تعارض في الذيل ولا فخّ القوس المشترك.
// كل كتلة هنا تقفل نفسها بقوسها، ولا تعتمد على قوس في ملف آخر.

#include "alif.h"

// ---- مسار قراءة القاموس ------------------------------------------------------
// `alifDict_lookupThreadSafe` غير مُعلَنة في أي رأس: تعريفها في DictObject.cpp
// وربطها ++C، فالبيان هنا صريح لا مستورد.
extern AlifSizeT alifDict_lookupThreadSafe(AlifDictObject*, AlifObject*, AlifHashT, AlifObject**);

extern "C" {
	// البحث نفسه يبقى هنا: أقفال مفاتيح وفحص `version` (الخطوة العاشرة).
	AlifSizeT alifRustC_dict_lookupThreadSafe(AlifDictObject* _mp, AlifObject* _key,
		AlifHashT _hash, AlifObject** _valueAddr) {
		return alifDict_lookupThreadSafe(_mp, _key, _hash, _valueAddr);
	}

	AlifHashT alifRustC_dict_typeHash(AlifObject* _o) { return ALIF_TYPE(_o)->hash(_o); }

}
