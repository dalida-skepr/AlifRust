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
	AlifObject* alifRustUStr_join(AlifObject*, AlifObject*);
	AlifIntT alifRustUStr_compareWithASCIIString(AlifObject*, const char*);
	AlifIntT alifRustUStr_equalToASCIIString(AlifObject*, const char*);
	AlifObject* alifRustUStr_joinArray(AlifObject*, void* const*, int64_t);
}


AlifObject* alifUStr_subString(AlifObject* _self, AlifSizeT _start, AlifSizeT _end) {
	return alifRustUStr_subString(_self, (int64_t)_start, (int64_t)_end);
}


AlifObject* alifUStr_concat(AlifObject* _left, AlifObject* _right) {
	return alifRustUStr_concat(_left, _right);
}


AlifObject* alifUStr_join(AlifObject* _separator, AlifObject* _seq) {
	return alifRustUStr_join(_separator, _seq);
}


AlifObject* alifUStr_joinArray(AlifObject* _separator, AlifObject* const* _items,
		AlifSizeT _seqLen) {
	return alifRustUStr_joinArray(_separator, (void* const*)_items, (int64_t)_seqLen);
}


AlifIntT alifUStr_compareWithASCIIString(AlifObject* _uni, const char* _str) {
	return alifRustUStr_compareWithASCIIString(_uni, _str);
}


AlifIntT _alifUStr_equalToASCIIString(AlifObject* _uStr, const char* _str) {
	return alifRustUStr_equalToASCIIString(_uStr, _str);
}
