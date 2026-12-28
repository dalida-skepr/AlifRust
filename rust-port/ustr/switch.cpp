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
	void alifRustUStr_fastFill(AlifObject*, int64_t, int64_t, uint32_t);
	int64_t alifRustUStr_fill(AlifObject*, int64_t, int64_t, uint32_t);
	AlifObject* alifRustUStr_partition(AlifObject*, AlifObject*);
	AlifObject* alifRustUStr_rpartition(AlifObject*, AlifObject*);
	AlifObject* alifRustUStr_replace(AlifObject*, AlifObject*, AlifObject*, int64_t);
	AlifObject* alifRustUStr_doStrip(AlifObject*, int32_t);
	AlifObject* alifRustUStr_xStrip(AlifObject*, int32_t, AlifObject*);
	AlifObject* alifRustUStr_split(AlifObject*, AlifObject*, int64_t);
	AlifObject* alifRustUStr_rsplit(AlifObject*, AlifObject*, int64_t);
	AlifObject* alifRustUStr_isAscii(AlifObject*);
	AlifObject* alifRustUStr_isAlnum(AlifObject*);
	AlifObject* alifRustUStr_removePrefix(AlifObject*, AlifObject*);
	AlifObject* alifRustUStr_removeSuffix(AlifObject*, AlifObject*);
	AlifObject* alifRustUStr_startsWith(AlifObject*, AlifObject*, int64_t, int64_t);
	AlifObject* alifRustUStr_endsWith(AlifObject*, AlifObject*, int64_t, int64_t);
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


void _alifUStr_fastFill(AlifObject* _unicode, AlifSizeT _start, AlifSizeT _length,
		AlifUCS4 _fillChar) {
	alifRustUStr_fastFill(_unicode, (int64_t)_start, (int64_t)_length, (uint32_t)_fillChar);
}


AlifSizeT alifUStr_fill(AlifObject* _unicode, AlifSizeT _start, AlifSizeT _length,
		AlifUCS4 _fillChar) {
	return (AlifSizeT)alifRustUStr_fill(_unicode, (int64_t)_start, (int64_t)_length,
		(uint32_t)_fillChar);
}


AlifObject* alifUStr_partition(AlifObject* _strObj, AlifObject* _sepObj) {
	return alifRustUStr_partition(_strObj, _sepObj);
}


AlifObject* alifUStr_rpartition(AlifObject* _strObj, AlifObject* _sepObj) {
	return alifRustUStr_rpartition(_strObj, _sepObj);
}


AlifObject* alifUStr_replace(AlifObject* _str, AlifObject* _subStr, AlifObject* _replstr,
		AlifSizeT _maxCount) {
	return alifRustUStr_replace(_str, _subStr, _replstr, (int64_t)_maxCount);
}


AlifObject* _alifUStr_xStrip(AlifObject* _self, AlifIntT _stripType, AlifObject* _sepObj) {
	return alifRustUStr_xStrip(_self, (int32_t)_stripType, _sepObj);
}


AlifObject* _alifUStr_doStrip(AlifObject* _self, AlifIntT _stripType) {
	return alifRustUStr_doStrip(_self, (int32_t)_stripType);
}


AlifObject* _alifUStr_split(AlifObject* _self, AlifObject* _subString, AlifSizeT _maxCount) {
	return alifRustUStr_split(_self, _subString, (int64_t)_maxCount);
}


AlifObject* _alifUStr_rsplit(AlifObject* _self, AlifObject* _subString, AlifSizeT _maxCount) {
	return alifRustUStr_rsplit(_self, _subString, (int64_t)_maxCount);
}


AlifObject* _alifUStr_isAscii(AlifObject* _self) {
	return alifRustUStr_isAscii(_self);
}


AlifObject* _alifUStr_isAlnum(AlifObject* _self) {
	return alifRustUStr_isAlnum(_self);
}


AlifObject* _alifUStr_removePrefix(AlifObject* _self, AlifObject* _prefix) {
	return alifRustUStr_removePrefix(_self, _prefix);
}


AlifObject* _alifUStr_removeSuffix(AlifObject* _self, AlifObject* _suffix) {
	return alifRustUStr_removeSuffix(_self, _suffix);
}


AlifObject* _alifUStr_startsWith(AlifObject* _self, AlifObject* _subObj, AlifSizeT _start,
		AlifSizeT _end) {
	return alifRustUStr_startsWith(_self, _subObj, (int64_t)_start, (int64_t)_end);
}


AlifObject* _alifUStr_endsWith(AlifObject* _self, AlifObject* _subObj, AlifSizeT _start,
		AlifSizeT _end) {
	return alifRustUStr_endsWith(_self, _subObj, (int64_t)_start, (int64_t)_end);
}
