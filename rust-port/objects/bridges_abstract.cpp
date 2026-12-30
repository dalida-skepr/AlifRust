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

// ---- المتتاليات: رسائل الخطأ ------------------------------------------------
extern "C" {
	// معرَّفتان هنا لا في Abstract.cpp: هدف `freezemodule` لا يربط Abstract.o،
	// والجسر يحتاجهما، فنصّ الرسالة يُكتب مرة واحدة في المكان الذي يُربط في كل هدف.
	AlifObject* _alifAbstract_typeError(const char* _msg, AlifObject* _obj) {
		alifErr_format(_alifExcTypeError_, _msg, ALIF_TYPE(_obj)->name);
		return nullptr;
	}

	AlifObject* _alifAbstract_nullError(void) {
		AlifThread* thread = _alifThread_get();
		if (!_alifErr_occurred(thread)) {
			_alifErr_setString(thread, _alifExcSystemError_, "معامل عدم ضمن إجراء داخلي");
		}
		return nullptr;
	}

	AlifObject* alifRustC_objects_nullError() { return _alifAbstract_nullError(); }

	// خمس رسائل، كل واحدة بصيغتها: `type_error` متغيّرة الوسائط فلا تُنادى من رست.
	AlifObject* alifRustC_objects_typeError1(AlifIntT _kind, AlifObject* _o) {
		switch (_kind) {
			case 0: return _alifAbstract_typeError("%.200s ليست سلسلة", _o);
			case 1: return _alifAbstract_typeError("الكائن '%.200s' لا يدعم المؤشر", _o);
			case 2: return _alifAbstract_typeError("'%.200s' ليس متتالية", _o);
			case 3: return _alifAbstract_typeError("الكائن '%.200s' لا يدعم إسناد العنصر", _o);
			case 4: return _alifAbstract_typeError("الكائن '%.200s' لا يدعم حذف العنصر", _o);
			case 5: return _alifAbstract_typeError("مؤشر التكرار يجب أن يكون عدد صحيح, وليس '%.200s'", _o);
			case 8: return _alifAbstract_typeError("نوع المعامل '%.200s' ليس حاوية او تكرار", _o);
			case 9: return _alifAbstract_typeError("نوع المعامل '%.200s' ليس تكرار", _o);
			default: return _alifAbstract_typeError("'%.200s' كائن ليس من نوع نص جزئي", _o);
		}
	}
}

// ---- الفهرس: جسور `alifObject_getItem`/`delItem`/`setItem` ------------------
extern "C" {
	AlifIntT alifRustC_objects_indexCheck(AlifObject* _o) { return _alifIndex_check(_o) ? 1 : 0; }

	// نسخة الفهرس: `alifNumber_asSizeT` بنوع خطأ الفهرس لا بالعام.
	AlifSizeT alifRustC_objects_asSizeTIndex(AlifObject* _o) {
		return alifNumber_asSizeT(_o, _alifExcIndexError_);
	}

	AlifIntT alifRustC_objects_isTypeObj(AlifObject* _o) { return ALIFTYPE_CHECK(_o) ? 1 : 0; }

	AlifIntT alifRustC_objects_isTypeType(AlifObject* _o) {
		return ((AlifObject*)_o == (AlifObject*)&_alifTypeType_) ? 1 : 0;
	}

	AlifObject* alifRustC_objects_genericAlias(AlifObject* _o, AlifObject* _k) {
		return alif_genericAlias(_o, _k);
	}

	AlifIntT alifRustC_objects_classGetItem(AlifObject* _o, AlifObject** _meth) {
		return alifObject_getOptionalAttr(_o, &ALIF_ID(__classGetItem__), _meth);
	}

	AlifObject* alifRustC_objects_callOneArg(AlifObject* _f, AlifObject* _a) {
		return alifObject_callOneArg(_f, _a);
	}

	void alifRustC_objects_typeNotAliasError(AlifObject* _o) {
		alifErr_format(_alifExcTypeError_, "نوع '%.200s' ليس نص جزئي",
			((AlifTypeObject*)_o)->name);
	}
}

// ---- البحث في متتالية (`in`, `.index`, `.count`) -----------------------------
extern "C" {
	AlifIntT alifRustC_objects_seqContainsSlot(AlifObject* _seq, AlifObject* _ob, AlifIntT* _out) {
		AlifSequenceMethods* sqm = ALIF_TYPE(_seq)->asSequence;
		if (sqm != nullptr and sqm->contains != nullptr) {
			*_out = (*sqm->contains)(_seq, _ob);
			return 1;
		}
		return 0;
	}

	AlifIntT alifRustC_objects_exceptionMatchesTypeError(void) {
		return alifErr_exceptionMatches(_alifExcTypeError_);
	}

	// 0 = OverflowError, 1 = ValueError
	void alifRustC_objects_errSetStringKind(AlifIntT _kind, const char* _msg) {
		alifErr_setString(_kind == 0 ? _alifExcOverflowError_ : _alifExcValueError_, _msg);
	}
}
