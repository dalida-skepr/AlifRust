// جسور وحدة التبادل للوحدة نفسها: إنشاء الأنواع من مواصفاتها، وإضافة الثوابت،
// وبناء الكائنات الثلاثة في `افتح`. المنطق في modules/src/io/module.rs.

#include "alif.h"

#include "AlifCore_Abstract.h"
#include "AlifCore_Call.h"
#include "AlifCore_FileUtils.h"
#include "AlifCore_Errors.h"
#include "AlifCore_ModSupport.h"
#include "AlifCore_ModuleObject.h"
#include "AlifCore_Object.h"

#include "_IOModule.h"

extern "C" {

/* مواصفات الأنواع معرَّفة في _IOModule.h ومكانها io_*_def.cpp */

AlifObject* alifRustC_ioTypeFromSpec(AlifObject* _module, int _which, AlifObject* _base) {
	AlifTypeSpec* spec = nullptr;
	switch (_which) {
	case 0: spec = &_nlDecoderSpec_; break;
	case 1: spec = &_ioBaseSpec_; break;
	case 2: spec = &_textIOBaseSpec_; break;
	case 3: spec = &_bufferedIOBaseSpec_; break;
	case 4: spec = &_rawIOBaseSpec_; break;
	case 5: spec = &_bufferedWriterSpec_; break;
	case 6: spec = &_bufferedReaderSpec_; break;
	case 7: spec = &_bufferedRandomSpec_; break;
	case 8: spec = &_fileIOSpec_; break;
	case 9: spec = &_textIOWrapperSpec_; break;
	}
	if (spec == nullptr) {
		return nullptr;
	}
	AlifTypeObject* type = (AlifTypeObject*)alifType_fromModuleAndSpec(_module, spec, _base);
	if (type == nullptr) {
		return nullptr;
	}
	/* نفس ما تفعله ADD_TYPE في ++C: الحقل في حالة الوحدة يُضبط صراحةً */
	AlifIOState* state = get_ioState(_module);
	switch (_which) {
	case 0: state->alifIncrementalNewlineDecoderType = type; break;
	case 1: state->alifIOBaseType = type; break;
	case 2: state->alifTextIOBaseType = type; break;
	case 3: state->alifBufferedIOBaseType = type; break;
	case 4: state->alifRawIOBaseType = type; break;
	case 5: state->alifBufferedWriterType = type; break;
	case 6: state->alifBufferedReaderType = type; break;
	case 7: state->alifBufferedRandomType = type; break;
	case 8: state->alifFileIOType = type; break;
	case 9: state->alifTextIOWrapperType = type; break;
	}
	return (AlifObject*)type;
}

int alifRustC_moduleAddInt(AlifObject* _module, const char* _name, int64_t _value) {
	AlifObject* v = alifLong_fromLong((long)_value);
	if (v == nullptr) {
		return -1;
	}
	return alifModule_addObjectRef(_module, _name, v);
}

int alifRustC_moduleAddObjectRef(AlifObject* _module, const char* _name, AlifObject* _obj) {
	return alifModule_addObjectRef(_module, _name, _obj);
}

AlifObject* alifRustC_createUnsupportedOperation(void) {
	return alifObject_callFunction((AlifObject*)&_alifTypeType_, "s(OO){}",
		"UnsupportedOperation", _alifExcOSError_, _alifExcValueError_);
}

AlifObject* alifRustC_excBlockingIOError(void) {
	return _alifExcBlockingIOError_;
}

/* ---- أخطاء منسقة كما في ++C ---- */

void alifRustC_errFormatRepr(AlifObject* _exc, const char* _prefix, AlifObject* _obj) {
	alifErr_format(_exc, "%s%R", _prefix, _obj);
}

void alifRustC_errFormatString(AlifObject* _exc, const char* _prefix, const char* _s) {
	alifErr_format(_exc, "%s'%s'", _prefix, _s);
}

/* ---- بناء الكائنات في `افتح` ---- */

int alifRustC_numberCheck(AlifObject* _o) {
	return alifNumber_check(_o);
}

AlifObject* alifRustC_osFsPath(AlifObject* _o) {
	return alifOS_fsPath(_o);
}

AlifObject* alifRustC_callFileIO(AlifObject* _cls, AlifObject* _path, const char* _mode,
	AlifObject* _closefd, AlifObject* _opener) {
	return alifObject_callFunction(_cls, "OsOO", _path, _mode, _closefd, _opener);
}

AlifObject* alifRustC_callBuffered(AlifObject* _cls, AlifObject* _raw, int _buffering) {
	return alifObject_callFunction(_cls, "Oi", _raw, _buffering);
}

AlifObject* alifRustC_callTextWrapper(AlifObject* _cls, AlifObject* _buffer,
	const char* _encoding, const char* _errors, const char* _newline,
	AlifObject* _lineBuffering) {
	return alifObject_callFunction(_cls, "OsssO", _buffer, _encoding, _errors,
		_newline, _lineBuffering);
}

void* alifRustC_ioStateByModule(AlifObject* _module) {
	return (void*)get_ioState(_module);
}

AlifObject* alifRustC_openCodeObject(AlifObject* _path) {
	return alifFile_openCodeObject(_path);
}

}
