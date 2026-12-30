// جسور لين الكائنات الثاني (DictObject وAbstract) — ملفه وحده.
//
// يُصرَّف مستقلًا (Makefile OBJECTS_CXX)، فله ترويساته ويقفل كل كتلة بقوسها.

#include "alif.h"
#include "AlifCore_State.h"
#include "AlifCore_UStrObject.h"
#include "AlifCore_Errors.h"
#include "DictObject.h"
#include "AlifCore_Abstract.h"
#include "LongObject.h"
#include "AlifCore_Long.h"
#include "AlifCore_ModSupport.h"

// ---- واجهة المفاتيح النصية ---------------------------------------------------
extern "C" {
	AlifIntT alifRustC_dict_setItem(AlifObject* _op, AlifObject* _key, AlifObject* _item) {
		return alifDict_setItem(_op, _key, _item);
	}

	AlifIntT alifRustC_dict_delItem(AlifObject* _op, AlifObject* _key) {
		return alifDict_delItem(_op, _key);
	}

	AlifIntT alifRustC_dict_pop(AlifObject* _op, AlifObject* _key, AlifObject** _result) {
		return alifDict_pop(_op, _key, _result);
	}

	// الإدخال في جدول النصوص الخالدة: قد يبدّل المؤشر، فالمعامل عنوان المؤشر.
	void alifRustC_objects_internImmortal(AlifObject** _key) {
		_alifUStr_internImmortal(_alifInterpreter_get(), _key);
	}
}

// ---- توزيع العمليات: إزاحات الخانات -----------------------------------------
extern "C" {
	// [0] موضع مؤشر النوع في AlifObject، [1] موضع asNumber، [2] موضع name،
	// [3] asSequence، [4] asMapping، ثم خانات المتتالية والخريطة.
	// تُقاس بـoffsetof فلا تُنسخ ولا تنحرف.
	void alifRustC_objects_abstractOffsets(AlifUSizeT* _out) {
		_out[0] = offsetof(AlifObject, type);
		_out[1] = offsetof(AlifTypeObject, asNumber);
		_out[2] = offsetof(AlifTypeObject, name);
		_out[3] = offsetof(AlifTypeObject, asSequence);
		_out[4] = offsetof(AlifTypeObject, asMapping);
		_out[5] = offsetof(AlifSequenceMethods, item);
		_out[6] = offsetof(AlifSequenceMethods, length);
		_out[7] = offsetof(AlifSequenceMethods, assItem);
		_out[8] = offsetof(AlifMappingMethods, subscript);
		_out[9] = offsetof(AlifMappingMethods, assSubscript);
	}

	AlifIntT alifRustC_objects_isSubType(AlifTypeObject* _a, AlifTypeObject* _b) {
		return alifType_isSubType(_a, _b) ? 1 : 0;
	}

	// الرسالتان بصيغتيهما: `alifErr_format` متغيّرة الوسائط فلا تُنادى من رست.
	void alifRustC_objects_typeError2(const char* _op, const char* _t1, const char* _t2) {
		alifErr_format(_alifExcTypeError_,
			"عملية غير مدعومة %.100s: '%.100s' و '%.100s'", _op, _t1, _t2);
	}

	void alifRustC_objects_typeError3(const char* _op, const char* _t1,
		const char* _t2, const char* _t3) {
		alifErr_format(_alifExcTypeError_,
			"عمليات غير مدعومة %.100s: '%.100s', '%.100s', '%.100s'", _op, _t1, _t2, _t3);
	}
}
