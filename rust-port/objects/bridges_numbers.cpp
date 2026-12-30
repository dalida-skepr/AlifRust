// جسور لين الأرقام (RangeObject وLongObject وFloatObject) — ملفه وحده، ولا أحد يضيف في غيره.
//
// يُضمّ إلى `bridges.cpp` في آخره، فالبناء لا يحتاج سطرًا جديدًا في Makefile، وذيل
// `bridges.cpp` يتوقف عن استقبال الإضافات: لا تعارض في الذيل ولا فخّ القوس المشترك.
// كل كتلة هنا تقفل نفسها بقوسها، ولا تعتمد على قوس في ملف آخر.

// LongObject.cpp: the digit readers. The tag that packs sign and digit count stays in
// `LongIntRepr.h`, so Rust asks for the fields instead of decoding them a second time.
#include "LongIntRepr.h"
extern "C" {
	AlifObject* alifRustC_objects_numberIndex(AlifObject* _o) { return _alifNumber_index(_o); }
	AlifIntT alifRustC_objects_longIsCompact(AlifObject* _o) { return alifLong_isCompact((AlifLongObject*)_o); }
	AlifSizeT alifRustC_objects_longCompactValue(AlifObject* _o) { return alifLong_compactValue((AlifLongObject*)_o); }
	AlifSizeT alifRustC_objects_longDigitCount(AlifObject* _o) { return _alifLong_digitCount((AlifLongObject*)_o); }
	AlifIntT alifRustC_objects_longNonCompactSign(AlifObject* _o) { return alifLong_nonCompactSign((AlifLongObject*)_o); }
	uint32_t alifRustC_objects_longDigit(AlifObject* _o, AlifSizeT _i) { return ((AlifLongObject*)_o)->longValue.digit[_i]; }
}
