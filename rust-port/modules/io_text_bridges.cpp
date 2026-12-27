// جسور وحدة التبادل للنص (TextIO): محددات UStr، والترميز، والقوائم، والمباشرة.
//
// محددات النص (ALIFUSTR_KIND/DATA/READ/WRITE) تُجسر كدوال وصول محضة: لا منطق
// فيها غير قراءة محرف وكتابته، حتى يبقى منطق البحث عن نهاية السطر في رست وحده
// ولا تتكرر قاعدة تمثيل النص في مكانين.

#include "alif.h"

#include "AlifCore_Call.h"
#include "AlifCore_FileUtils.h"
#include "AlifCore_Object.h"
#include "AlifCore_Errors.h"
#include "AlifCore_State.h"

#include "_IOModule.h"
#include "BytesObject.h"
#include "ListObject.h"
#include "UStrObject.h"

#include <cstring>

extern "C" {

/* ---- محددات النص ---- */

int alifRustC_ustrKind(AlifObject* _o) {
	return (int)ALIFUSTR_KIND(_o);
}

const void* alifRustC_ustrData(AlifObject* _o) {
	return (const void*)ALIFUSTR_DATA(_o);
}

int64_t alifRustC_ustrLen(AlifObject* _o) {
	return (int64_t)ALIFUSTR_GET_LENGTH(_o);
}

uint32_t alifRustC_ustrRead(int _kind, const void* _data, int64_t _index) {
	return (uint32_t)alifUStr_read((AlifIntT)_kind, _data, (AlifSizeT)_index);
}

void alifRustC_ustrWrite(int _kind, void* _data, int64_t _index, uint32_t _value) {
	alifUStr_write((AlifIntT)_kind, _data, (AlifSizeT)_index, (AlifUCS4)_value);
}

const char* alifRustC_ustr1ByteData(AlifObject* _o) {
	return (const char*)ALIFUSTR_1BYTE_DATA(_o);
}

int alifRustC_ustrIsAscii(AlifObject* _o) {
	return ALIFUSTR_IS_ASCII(_o) ? 1 : 0;
}

int alifRustC_ustrCheck(AlifObject* _o) {
	return ALIFUSTR_CHECK(_o) ? 1 : 0;
}

AlifObject* alifRustC_ustrSubString(AlifObject* _o, int64_t _start, int64_t _end) {
	return alifUStr_subString(_o, (AlifSizeT)_start, (AlifSizeT)_end);
}

AlifObject* alifRustC_ustrFromKindAndData(int _kind, const void* _data, int64_t _len) {
	return alifUStr_fromKindAndData((AlifIntT)_kind, _data, (AlifSizeT)_len);
}

AlifObject* alifRustC_ustrConcat(AlifObject* _a, AlifObject* _b) {
	return alifUStr_concat(_a, _b);
}

void alifRustC_ustrAppendAndDel(AlifObject** _p, AlifObject* _s) {
	alifUStr_appendAndDel(_p, _s);
}

AlifObject* alifRustC_ustrJoin(AlifObject* _sep, AlifObject* _seq) {
	return alifUStr_join(_sep, _seq);
}

int64_t alifRustC_ustrFindChar(AlifObject* _o, uint32_t _ch, int64_t _start,
	int64_t _end, int _forward) {
	return (int64_t)alifUStr_findChar(_o, (AlifUCS4)_ch, (AlifSizeT)_start,
		(AlifSizeT)_end, (AlifIntT)_forward);
}

AlifObject* alifRustC_ustrFromString(const char* _s) {
	return alifUStr_fromString(_s);
}

const char* alifRustC_ustrAsUTF8(AlifObject* _o) {
	return alifUStr_asUTF8(_o);
}

const char* alifRustC_ustrAsUTF8NoNUL(AlifObject* _o) {
	return _alifUStr_asUTF8NoNUL(_o);
}

AlifObject* alifRustC_ustrDecodeUTF8Stateful(const char* _s, int64_t _len,
	int64_t* _consumed, int _final) {
	AlifSizeT consumed = 0;
	AlifObject* res = alifUStr_decodeUTF8Stateful(_s, (AlifSizeT)_len, nullptr,
		_final ? nullptr : &consumed);
	if (_consumed != nullptr) {
		*_consumed = (int64_t)consumed;
	}
	return res;
}

/* utf8_encode في TextIO.cpp: `_alifUStr_asUTF8String(text, alifUStr_asUTF8(errors))` */
AlifObject* alifRustC_ustrEncodeUTF8(AlifObject* _errors, AlifObject* _text) {
	return _alifUStr_asUTF8String(_text, alifUStr_asUTF8(_errors));
}

AlifObject* alifRustC_emptyStr(void) {
	return (AlifObject*)&ALIF_STR(Empty);
}

int alifRustC_utf8Mode(void) {
	return _alifRuntime_.preConfig.utf8Mode ? 1 : 0;
}

AlifObject* alifRustC_localeEncoding(void) {
	return _alif_getLocaleEncodingObject();
}

/* ---- القوائم ---- */

int alifRustC_listCheckExact(AlifObject* _o) {
	return ALIFLIST_CHECKEXACT(_o) ? 1 : 0;
}

AlifObject* alifRustC_listNew(int64_t _n) {
	return alifList_new((AlifSizeT)_n);
}

int alifRustC_listAppend(AlifObject* _list, AlifObject* _item) {
	return alifList_append(_list, _item);
}

void alifRustC_listSetItem(AlifObject* _list, int64_t _i, AlifObject* _item) {
	ALIFLIST_SET_ITEM(_list, (AlifSizeT)_i, _item);
}

int64_t alifRustC_listSize(AlifObject* _list) {
	return (int64_t)ALIFLIST_GET_SIZE(_list);
}

AlifObject* alifRustC_listItem(AlifObject* _list, int64_t _i) {
	return ALIFLIST_GET_ITEM(_list, (AlifSizeT)_i);
}

/* ---- الثمانيات والمباشرة ---- */

int alifRustC_bytesAsStringAndSize(AlifObject* _o, char** _s, int64_t* _len) {
	AlifSizeT len = 0;
	if (alifBytes_asStringAndSize(_o, _s, &len) < 0) {
		return -1;
	}
	*_len = (int64_t)len;
	return 0;
}

/* طول المخزن القابل للقراءة من كائن عبر بروتوكول المخزن (bytes-like) */
int alifRustC_bufferLength(AlifObject* _o, int64_t* _len) {
	AlifBuffer buf{};
	if (alifObject_getBuffer(_o, &buf, 0) != 0) {
		return -1;
	}
	*_len = (int64_t)buf.len;
	alifBuffer_release(&buf);
	return 0;
}

int alifRustC_fileFlush(AlifObject* _o) {
	return _alifFile_flush(_o);
}

/* استبدال نهاية السطر عند الكتابة: callMethod(text, "استبدل", "ss", "\n", nl) */
AlifObject* alifRustC_replaceNewline(AlifObject* _text, const char* _nl) {
	return _alifObject_callMethod(_text, (AlifObject*)&ALIF_STR(Replace),
		"ss", "\n", _nl);
}

/* فك ترميز كائن عبر بروتوكول المخزن، كما في _alifIncrementalNewlineDecoder_decode:
   المخزن يُحجز ولا يُحرَّر (نفس سلوك ++C هناك)، و consumed مُخرَج يُهمَل. */
AlifObject* alifRustC_decodeUtf8FromBuffer(AlifObject* _input, int _final) {
	AlifBuffer* data = (AlifBuffer*)alifMem_dataAlloc(sizeof(AlifBuffer));
	if (data == nullptr) {
		return nullptr;
	}
	if (alifObject_getBuffer(_input, data, ALIFBUF_SIMPLE) != 0) {
		return nullptr;
	}
	return alifUStr_decodeUTF8Stateful((const char*)data->buf, data->len,
		nullptr, _final ? nullptr : nullptr);
}

AlifObject* alifRustC_ioStateTextWrapperType(void* _state) {
	return (AlifObject*)((AlifIOState*)_state)->alifTextIOWrapperType;
}

AlifObject* alifRustC_ioBaseCheckClosed(AlifObject* _self, AlifObject* _args) {
	return _alifIOBase_checkClosed(_self, _args);
}

/* النوع نفسه، لأن _textIOWrapper_decode يمرّره حيث يُتوقع كائن مفكك */
AlifObject* alifRustC_ioStateNlDecoderType(void* _state) {
	return (AlifObject*)((AlifIOState*)_state)->alifIncrementalNewlineDecoderType;
}

AlifObject* alifRustC_typeName(AlifObject* _o);

}
