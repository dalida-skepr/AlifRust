// مفتاح النص: الأسماء الأصلية تعيش هنا وتنادي رست، و++C يبقى في الكائن
// باسم <الاسم>_cpp، فالمسار المرجعي حاضر في الملف التنفيذي نفسه.
//
// لا منطق في هذا الملف: كل دالة سطر واحد يمرّر الوسائط كما هي.

#include "alif.h"

#include "AlifCore_UStrObject.h"
#include "UStrObject.h"

extern "C" {
	AlifObject* alifRustUStr_subString(AlifObject*, int64_t, int64_t);
	AlifObject* alifRustUStr_concat(AlifObject*, AlifObject*);
}


AlifObject* alifUStr_subString(AlifObject* _self, AlifSizeT _start, AlifSizeT _end) {
	return alifRustUStr_subString(_self, (int64_t)_start, (int64_t)_end);
}


AlifObject* alifUStr_concat(AlifObject* _left, AlifObject* _right) {
	return alifRustUStr_concat(_left, _right);
}
