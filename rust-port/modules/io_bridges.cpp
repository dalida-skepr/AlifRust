// جسور وحدة التبادل (_io): أغلفة بترابط C حول دوال AlifCore التي تحتاجها
// الوحدة المنقولة إلى رست.
//
// لماذا جسور أصلًا: أسماء السمات في ألف تُخزَّن كائنات ثابتة (ALIF_ID/ALIF_STR)
// لا يستطيع رست الوصول إليها مباشرة، فتُطلَب بالاسم من هنا. وكذلك كل ما يعتمد
// على تخطيط بنية أو ماكرو في ++C (العدّ المرجعي، الثمانيات، مكدس الوسائط).

#include "alif.h"

#include "AlifCore_Abstract.h"
#include "AlifCore_Call.h"
#include "AlifCore_Errors.h"
#include "AlifCore_GlobalString.h"
#include "AlifCore_Long.h"
#include "AlifCore_Object.h"
#include "AlifCore_UStrObject.h"
#include "ByteArrayObject.h"
#include "BytesObject.h"
#include "BoolObject.h"
#include "LongObject.h"

#include <cstring>

#include "_IOModule.h"

extern "C" {

/* ---- أسماء السمات الثابتة ---- */
/* الأسماء هنا هي نفسها التي يستعملها ++C في Modules/_io، بنفس الحرف. */

AlifObject* alifRustC_ioId(const char* _name) {
	if (strcmp(_name, "__IOBaseClosed") == 0) return (AlifObject*)&ALIF_ID(__IOBaseClosed);
	if (strcmp(_name, "Closed") == 0) return (AlifObject*)&ALIF_ID(Closed);
	if (strcmp(_name, "Seekable") == 0) return (AlifObject*)&ALIF_ID(Seekable);
	if (strcmp(_name, "Readable") == 0) return (AlifObject*)&ALIF_ID(Readable);
	if (strcmp(_name, "Writable") == 0) return (AlifObject*)&ALIF_ID(Writable);
	if (strcmp(_name, "Peek") == 0) return (AlifObject*)&ALIF_ID(Peek);
	if (strcmp(_name, "Read") == 0) return (AlifObject*)&ALIF_ID(Read);
	if (strcmp(_name, "Read1") == 0) return (AlifObject*)&ALIF_ID(Read1);
	if (strcmp(_name, "ReadAll") == 0) return (AlifObject*)&ALIF_ID(ReadAll);
	if (strcmp(_name, "ReadInto") == 0) return (AlifObject*)&ALIF_ID(ReadInto);
	if (strcmp(_name, "Decode") == 0) return (AlifObject*)&ALIF_ID(Decode);
	if (strcmp(_name, "Encode") == 0) return (AlifObject*)&ALIF_ID(Encode);
	if (strcmp(_name, "Fileno") == 0) return (AlifObject*)&ALIF_ID(Fileno);
	if (strcmp(_name, "GetState") == 0) return (AlifObject*)&ALIF_ID(GetState);
	if (strcmp(_name, "Reset") == 0) return (AlifObject*)&ALIF_ID(Reset);
	if (strcmp(_name, "Mode") == 0) return (AlifObject*)&ALIF_ID(Mode);
	if (strcmp(_name, "_blksize") == 0) return (AlifObject*)&ALIF_ID(_blksize);
	if (strcmp(_name, "_deallocWarn") == 0) return (AlifObject*)&ALIF_ID(_deallocWarn);
	if (strcmp(_name, "_isAttyOpenOnly") == 0) return (AlifObject*)&ALIF_ID(_isAttyOpenOnly);
	if (strcmp(_name, "strict") == 0) return (AlifObject*)&ALIF_ID(strict);
	return nullptr;
}

AlifObject* alifRustC_ioLit(const char* _name) {
	if (strcmp(_name, "Close") == 0) return (AlifObject*)&ALIF_STR(Close);
	if (strcmp(_name, "Flush") == 0) return (AlifObject*)&ALIF_STR(Flush);
	if (strcmp(_name, "Read") == 0) return (AlifObject*)&ALIF_STR(Read);
	if (strcmp(_name, "Write") == 0) return (AlifObject*)&ALIF_STR(Write);
	if (strcmp(_name, "Name") == 0) return (AlifObject*)&ALIF_STR(Name);
	if (strcmp(_name, "Raw") == 0) return (AlifObject*)&ALIF_STR(Raw);
	if (strcmp(_name, "Replace") == 0) return (AlifObject*)&ALIF_STR(Replace);
	if (strcmp(_name, "Empty") == 0) return (AlifObject*)&ALIF_STR(Empty);
	if (strcmp(_name, "utf_8") == 0) return (AlifObject*)&ALIF_STR(utf_8);
	return nullptr;
}

/* ---- الكائنات ---- */

int alifRustC_hasAttrWithError(AlifObject* _o, AlifObject* _name) {
	return alifObject_hasAttrWithError(_o, _name);
}

int alifRustC_getOptionalAttr(AlifObject* _o, AlifObject* _name, AlifObject** _result) {
	return alifObject_getOptionalAttr(_o, _name, _result);
}

AlifObject* alifRustC_getAttr(AlifObject* _o, AlifObject* _name) {
	return alifObject_getAttr(_o, _name);
}

int alifRustC_setAttr(AlifObject* _o, AlifObject* _name, AlifObject* _value) {
	return alifObject_setAttr(_o, _name, _value);
}

AlifObject* alifRustC_getAttrString(AlifObject* _o, const char* _name) {
	return alifObject_getAttrString(_o, _name);
}

int alifRustC_setAttrString(AlifObject* _o, const char* _name, AlifObject* _value) {
	return alifObject_setAttrString(_o, _name, _value);
}

/* ---- النداء ---- */

AlifObject* alifRustC_callMethodNoArgs(AlifObject* _o, AlifObject* _name) {
	return alifObject_callMethodNoArgs(_o, _name);
}

AlifObject* alifRustC_callMethodOneArg(AlifObject* _o, AlifObject* _name, AlifObject* _arg) {
	return _alifObject_callMethod(_o, _name, "O", _arg);
}

AlifObject* alifRustC_callMethodSizeT(AlifObject* _o, AlifObject* _name, int64_t _arg) {
	return _alifObject_callMethod(_o, _name, "n", (AlifSizeT)_arg);
}

AlifObject* alifRustC_callFunction0(AlifObject* _callable) {
	return alifObject_callFunction(_callable, "");
}

/* ---- الأخطاء ---- */

AlifObject* alifRustC_errGetRaisedException(void) {
	return alifErr_getRaisedException();
}

void alifRustC_chainExceptions1(AlifObject* _exc) {
	_alifErr_chainExceptions1(_exc);
}

AlifObject* alifRustC_excRuntimeError(void) {
	return _alifExcRuntimeError_;
}

AlifObject* alifRustC_excOSError(void) {
	return _alifExcOSError_;
}

/* ---- الأعداد والثمانيات ---- */

int64_t alifRustC_longAsLong(AlifObject* _o) {
	return (int64_t)alifLong_asLong(_o);
}

AlifObject* alifRustC_longGetOne(void) {
	return _alifLong_getOne();
}

AlifObject* alifRustC_byteArrayFromStringAndSize(const char* _s, int64_t _n) {
	return alifByteArray_fromStringAndSize(_s, (AlifSizeT)_n);
}

int alifRustC_byteArrayResize(AlifObject* _o, int64_t _n) {
	return alifByteArray_resize(_o, (AlifSizeT)_n);
}

char* alifRustC_byteArrayAsString(AlifObject* _o) {
	return alifByteArray_asString(_o);
}

int64_t alifRustC_byteArraySize(AlifObject* _o) {
	return (int64_t)alifByteArray_getSize(_o);
}

int alifRustC_bytesCheck(AlifObject* _o) {
	return ALIFBYTES_CHECK(_o) ? 1 : 0;
}

int64_t alifRustC_bytesSize(AlifObject* _o) {
	return (int64_t)alifBytes_getSize(_o);
}

const char* alifRustC_bytesAsString(AlifObject* _o) {
	return alifBytes_asString(_o);
}

AlifObject* alifRustC_bytesFromStringAndSize(const char* _s, int64_t _n) {
	return alifBytes_fromStringAndSize(_s, (AlifSizeT)_n);
}

/* ---- النوع والمراجع ---- */

const char* alifRustC_typeName(AlifObject* _o) {
	return ALIF_TYPE(_o)->name;
}

AlifObject* alifRustC_newref(AlifObject* _o) {
	return ALIF_NEWREF(_o);
}

AlifObject* alifRustC_true(void) {
	return ALIF_TRUE;
}

AlifObject* alifRustC_false(void) {
	return ALIF_FALSE;
}

int alifRustC_isTrue(AlifObject* _o) {
	return alifObject_isTrue(_o);
}

int alifRustC_isNone(AlifObject* _o) {
	return (_o == ALIF_NONE) ? 1 : 0;
}

void alifRustC_clear(AlifObject** _op) {
	AlifObject* op = *_op;
	ALIF_CLEAR(op);
	*_op = op;
}

int alifRustC_ioTrapEintr(void) {
	return (int)_alifIO_trapEintr();
}

}
