// جسور وحدة التبادل للمخزن (BufferedIO): بروتوكول المخزن، ونداءات الخام،
// وحالة الوحدة، وفحص BlockingIOError. المنطق في modules/src/io/buffered.rs.

#include "alif.h"

#include "AlifCore_Abstract.h"
#include "AlifCore_Call.h"
#include "AlifCore_Errors.h"
#include "AlifCore_Object.h"
#include "BytesObject.h"
#include "AlifCore_Memory.h"

#include "_IOModule.h"

#include <cerrno>

extern "C" {

/* ---- بروتوكول المخزن: قراءة/كتابة عبر الذاكرة، كما في BufferedIO.cpp ---- */

AlifObject* alifRustC_rawReadIntoCall(AlifObject* _raw, char* _start, int64_t _len) {
	AlifBuffer buf{};
	AlifObject* memobj{};
	AlifObject* res{};
	if (alifBuffer_fillInfo(&buf, nullptr, _start, (AlifSizeT)_len, 0, ALIFBUF_CONTIG) == -1) {
		return nullptr;
	}
	memobj = alifMemoryView_fromBuffer(&buf);
	if (memobj == nullptr) {
		return nullptr;
	}
	res = alifObject_callMethodOneArg(_raw, (AlifObject*)&ALIF_ID(ReadInto), memobj);
	ALIF_DECREF(memobj);
	return res;
}

AlifObject* alifRustC_rawWriteCall(AlifObject* _raw, char* _start, int64_t _len,
	int* _errnum) {
	AlifBuffer buf{};
	AlifObject* memobj{};
	AlifObject* res{};
	if (alifBuffer_fillInfo(&buf, nullptr, _start, (AlifSizeT)_len, 1, ALIFBUF_CONTIG_RO) == -1) {
		return nullptr;
	}
	memobj = alifMemoryView_fromBuffer(&buf);
	if (memobj == nullptr) {
		return nullptr;
	}
	errno = 0;
	res = alifObject_callMethodOneArg(_raw, (AlifObject*)&ALIF_STR(Write), memobj);
	*_errnum = errno;
	ALIF_DECREF(memobj);
	return res;
}

/* ---- أعداد وأخطاء ---- */

AlifSizeT alifRustC_numberAsSizeT(AlifObject* _o, AlifObject* _exc) {
	return alifNumber_asSizeT(_o, _exc);
}

int alifRustC_exceptionMatches(AlifObject* _exc) {
	return alifErr_exceptionMatches(_exc) ? 1 : 0;
}

AlifObject* alifRustC_osErrorErrno(AlifObject* _exc) {
	return ((AlifOSErrorObject*)_exc)->myErrno;
}


/* `_buffered_checkBlockingError`: مؤشر عدد الثمانيات المكتوبة، أو nullptr */
int64_t* alifRustC_blockingWritten(void) {
	AlifObject* exc = alifErr_getRaisedException();
	if (exc == nullptr or !alifErr_givenExceptionMatches(exc, _alifExcBlockingIOError_)) {
		alifErr_setRaisedException(exc);
		return nullptr;
	}
	AlifOSErrorObject* err = (AlifOSErrorObject*)exc;
	alifErr_setRaisedException(exc);
	return &err->written;
}

AlifObject* alifRustC_callNoArgsObj(AlifObject* _callable) {
	return _alifObject_callNoArgs(_callable);
}

int alifRustC_bytesConcat(AlifObject** _p, AlifObject* _b) {
	alifBytes_concat(_p, _b);
	return *_p == nullptr ? -1 : 0;
}

/* ---- حالة الوحدة ---- */

/* `IS_CLOSED` في ++C يسأل _alifFileIO_closed عن التدفق الخام */
int alifRustC_fileIO_closed(AlifObject* _o) {
	return (int)_alifFileIO_closed(_o);
}

void* alifRustC_ioStateByCls(AlifObject* _cls) {
	return (void*)getIOState_byCls((AlifTypeObject*)_cls);
}

void* alifRustC_ioStateByDef(AlifObject* _self) {
	return (void*)findIOState_byDef(ALIF_TYPE(_self));
}

AlifObject* alifRustC_ioStateUnsupported(void* _state) {
	return ((AlifIOState*)_state)->unsupportedOperation;
}

AlifObject* alifRustC_ioStateReaderType(void* _state) {
	return (AlifObject*)((AlifIOState*)_state)->alifBufferedReaderType;
}

AlifObject* alifRustC_ioStateWriterType(void* _state) {
	return (AlifObject*)((AlifIOState*)_state)->alifBufferedWriterType;
}

AlifObject* alifRustC_ioStateRandomType(void* _state) {
	return (AlifObject*)((AlifIOState*)_state)->alifBufferedRandomType;
}

AlifObject* alifRustC_ioStateFileType(void* _state) {
	return (AlifObject*)((AlifIOState*)_state)->alifFileIOType;
}

int alifRustC_isType(AlifObject* _o, AlifObject* _cls) {
	return ALIF_IS_TYPE(_o, (AlifTypeObject*)_cls) ? 1 : 0;
}

AlifObject* alifRustC_ioBaseCheckReadable(void* _state, AlifObject* _self, AlifObject* _args) {
	return _alifIOBase_checkReadable((AlifIOState*)_state, _self, _args);
}

AlifObject* alifRustC_ioBaseCheckWritable(void* _state, AlifObject* _self, AlifObject* _args) {
	return _alifIOBase_checkWritable((AlifIOState*)_state, _self, _args);
}

AlifObject* alifRustC_ioBaseCheckSeekable(void* _state, AlifObject* _self, AlifObject* _args) {
	return _alifIOBase_checkSeekable((AlifIOState*)_state, _self, _args);
}

}
