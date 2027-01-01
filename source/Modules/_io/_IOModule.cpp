#include "alif.h"

#include "AlifCore_Abstract.h"
#include "AlifCore_InitConfig.h"

#include "AlifCore_State.h"


#include "_IOModule.h"





extern "C" AlifIntT alifRustRun_ioBuffering(void*, AlifIntT, AlifIntT*, AlifIntT*);

extern "C" AlifIntT alifRustRun_ioDecodeMode(const char*, AlifIntT, const char*,
	const char*, const char*, AlifIntT*, char*, AlifIntT);

static AlifObject* _io_openImpl(AlifObject* _module, AlifObject* _file, const char* _mode,
	AlifIntT _buffering, const char* _encoding, const char* _errors,
	const char* _newline, AlifIntT _closefd, AlifObject* _opener) { // 199
	AlifUSizeT i{};

	AlifIntT creating = 0, reading = 0, writing = 0, appending = 0, updating = 0;
	AlifIntT text = 0, binary = 0;

	char rawmode[6]{}, * m{};
	AlifIntT lineBuffering{}, isNumber{}, isatty = 0;

	AlifObject* raw{}, * modeobj = nullptr, * buffer{}, * wrapper{}, * result = nullptr, * pathOrFD = nullptr;

	isNumber = alifNumber_check(_file);

	if (isNumber) {
		pathOrFD = ALIF_NEWREF(_file);
	}
	else {
		pathOrFD = alifOS_fsPath(_file);
		if (pathOrFD == nullptr) {
			return nullptr;
		}
	}

	if (!isNumber and
		!ALIFUSTR_CHECK(pathOrFD) and
		!ALIFBYTES_CHECK(pathOrFD)) {
		alifErr_format(_alifExcTypeError_, "ملف غير مجدي: %R", _file);
		goto error;
	}

	/* فكّ النمط والتحقق من الوسائط: المنطق كله في رست. */
	{
		AlifIntT flags[7] = {0, 0, 0, 0, 0, 0, 0};
		if (alifRustRun_ioDecodeMode(_mode, _buffering, _encoding, _errors, _newline,
				flags, rawmode, (AlifIntT)sizeof(rawmode)) < 0) {
			goto error;
		}
		creating = flags[0]; reading = flags[1]; writing = flags[2];
		appending = flags[3]; updating = flags[4]; text = flags[5]; binary = flags[6];
	}

	/* Create the Raw file stream */
	AlifIOState* state; state = get_ioState(_module); // because of "goto" error
	{
		AlifObject* RawIOClass = (AlifObject*)state->alifFileIOType;
	#ifdef HAVE_WINDOWS_CONSOLE_IO
		const AlifConfig* config = _alif_getConfig();
		if (!config->legacyWindowsStdio and _alifIO_getConsoleType(pathOrFD) != '\0') {
			RawIOClass = (AlifObject*)state->alifWindowsConsoleIOType;
			_encoding = "utf-8";
		}
	#endif
		raw = alifObject_callFunction(RawIOClass, "OsOO",
			pathOrFD, rawmode,
			_closefd ? ALIF_TRUE : ALIF_FALSE,
			_opener);
	}

	if (raw == nullptr)
		goto error;
	result = raw;

	ALIF_SETREF(pathOrFD, nullptr);

	modeobj = alifUStr_fromString(_mode);
	if (modeobj == nullptr)
		goto error;

	/* سياسة التخزين: المنطق كله في رست. */
	{
		AlifIntT newBuffering = _buffering;
		AlifIntT newLineBuffering = 0;
		if (alifRustRun_ioBuffering(raw, _buffering, &newBuffering, &newLineBuffering) < 0) {
			goto error;
		}
		_buffering = newBuffering;
		lineBuffering = newLineBuffering;
	}

	/* if not buffering, returns the raw file object */
	if (_buffering == 0) {
		if (!binary) {
			alifErr_setString(_alifExcValueError_,
				"can't have unbuffered text I/O");
			goto error;
		}

		ALIF_DECREF(modeobj);
		return result;
	}

	/* wraps into a buffered file */
	{
		AlifObject* BufferedClass{};

		if (updating) {
			BufferedClass = (AlifObject*)state->alifBufferedRandomType;
		}
		else if (creating or writing or appending) {
			BufferedClass = (AlifObject*)state->alifBufferedWriterType;
		}
		else if (reading) {
			BufferedClass = (AlifObject*)state->alifBufferedReaderType;
		}
		else {
			alifErr_format(_alifExcValueError_,
				"unknown mode: '%s'", _mode);
			goto error;
		}

		buffer = alifObject_callFunction(BufferedClass, "Oi", raw, _buffering);
	}
	if (buffer == nullptr)
		goto error;
	result = buffer;
	ALIF_DECREF(raw);


	/* if binary, returns the buffered file */
	if (binary) {
		ALIF_DECREF(modeobj);
		return result;
	}

	/* wraps into a TextIOWrapper */
	wrapper = alifObject_callFunction((AlifObject*)state->alifTextIOWrapperType,
		"OsssO",
		buffer,
		_encoding, _errors, _newline,
		lineBuffering ? ALIF_TRUE : ALIF_FALSE);
	if (wrapper == nullptr)
		goto error;
	result = wrapper;
	ALIF_DECREF(buffer);

	if (alifObject_setAttr(wrapper, &ALIF_ID(Mode), modeobj) < 0)
		goto error;
	ALIF_DECREF(modeobj);
	return result;

error:
	if (result != nullptr) {
		AlifObject* exc = alifErr_getRaisedException();
		AlifObject* close_result = alifObject_callMethodNoArgs(result, &ALIF_STR(Close));
		_alifErr_chainExceptions1(exc);
		ALIF_XDECREF(close_result);
		ALIF_DECREF(result);
	}
	ALIF_XDECREF(pathOrFD);
	ALIF_XDECREF(modeobj);
	return nullptr;
}



static AlifObject* _io_openCodeImpl(AlifObject* _module,
	AlifObject* _path) { // 512
	return alifFile_openCodeObject(_path);
}




static AlifIntT ioModule_traverse(AlifObject* mod, VisitProc visit, void* arg) { // 564
	AlifIOState* state = get_ioState(mod);
	ALIF_VISIT(state->unsupportedOperation);

	ALIF_VISIT(state->alifIOBaseType);
	ALIF_VISIT(state->alifIncrementalNewlineDecoderType);
	ALIF_VISIT(state->alifRawIOBaseType);
	ALIF_VISIT(state->alifBufferedIOBaseType);
	ALIF_VISIT(state->alifBufferedRWPairType);
	ALIF_VISIT(state->alifBufferedRandomType);
	ALIF_VISIT(state->alifBufferedReaderType);
	ALIF_VISIT(state->alifBufferedWriterType);
	ALIF_VISIT(state->alifBytesIOBufferType);
	ALIF_VISIT(state->alifBytesIOType);
	ALIF_VISIT(state->alifFileIOType);
	ALIF_VISIT(state->alifStringIOType);
	ALIF_VISIT(state->alifTextIOBaseType);
	ALIF_VISIT(state->alifTextIOWrapperType);
#ifdef HAVE_WINDOWS_CONSOLE_IO
	ALIF_VISIT(state->alifWindowsConsoleIOType);
#endif
	return 0;
}




#include "clinic/_IOModule.cpp.h" // 627





static AlifMethodDef _moduleMethods_[] = { // 630
	_IO_OPEN_METHODDEF,
	//_IO_TEXT_ENCODING_METHODDEF
	_IO_OPEN_CODE_METHODDEF
	{nullptr, nullptr}
};

// 637
#define ADD_TYPE(_module, _type, _spec, _base)                               \
do {                                                                     \
    _type = (AlifTypeObject *)alifType_fromModuleAndSpec(_module, _spec,        \
                                                    (AlifObject *)_base);   \
    if (_type == nullptr) {                                                  \
        return -1;                                                       \
    }                                                                    \
    if (alifModule_addType(_module, _type) < 0) {                            \
        return -1;                                                       \
    }                                                                    \
} while (0)



// ===== نقل iomodule_exec =====
// الأصناف وأوصافها تبقى في ++C (تخطيطات)، ورست يقرر أي صنف يُسجَّل وبأي أساس
// وبأي ترتيب عبر الفهارس. `ADD_TYPE` نفسها تبقى هنا لأنها تلمس حالة الوحدة.
extern "C" {
	void* alifRustC_ioState(void* _m) { return (void*)get_ioState((AlifObject*)_m); }

	AlifObject** alifRustC_ioSlot(void* _st, int32_t _which) {
		AlifIOState* st = (AlifIOState*)_st;
		switch (_which) {
			case 0: return (AlifObject**)&st->alifIncrementalNewlineDecoderType;
			case 1: return (AlifObject**)&st->alifIOBaseType;
			case 2: return (AlifObject**)&st->alifTextIOBaseType;
			case 3: return (AlifObject**)&st->alifBufferedIOBaseType;
			case 4: return (AlifObject**)&st->alifRawIOBaseType;
			case 5: return (AlifObject**)&st->alifBufferedWriterType;
			case 6: return (AlifObject**)&st->alifBufferedReaderType;
			case 7: return (AlifObject**)&st->alifBufferedRandomType;
			case 8: return (AlifObject**)&st->alifFileIOType;
			case 9: return (AlifObject**)&st->alifTextIOWrapperType;
		}
		return nullptr;
	}

	AlifTypeSpec* alifRustC_ioSpec(int32_t _which) {
		switch (_which) {
			case 0: return &_nlDecoderSpec_;
			case 1: return &_ioBaseSpec_;
			case 2: return &_textIOBaseSpec_;
			case 3: return &_bufferedIOBaseSpec_;
			case 4: return &_rawIOBaseSpec_;
			case 5: return &_bufferedWriterSpec_;
			case 6: return &_bufferedReaderSpec_;
			case 7: return &_bufferedRandomSpec_;
			case 8: return &_fileIOSpec_;
			case 9: return &_textIOWrapperSpec_;
		}
		return nullptr;
	}

	AlifIntT alifRustC_ioAddType(void* _m, int32_t _slot, int32_t _spec, int32_t _baseSlot) {
		AlifIOState* st = (AlifIOState*)alifRustC_ioState(_m);
		AlifObject** slot = alifRustC_ioSlot((void*)st, _slot);
		AlifTypeSpec* spec = alifRustC_ioSpec(_spec);
		AlifObject* base = nullptr;
		if (_baseSlot >= 0) {
			AlifObject** b = alifRustC_ioSlot((void*)st, _baseSlot);
			if (b == nullptr) { return -1; }
			base = *b;
		}
		if (slot == nullptr || spec == nullptr) { return -1; }
		AlifObject* type = alifType_fromModuleAndSpec((AlifObject*)_m, spec, base);
		if (type == nullptr) { return -1; }
		*slot = type;
		// الأصل يستخدم `alifModule_addType` لا `addObjectRef`: هي التي تضبط اسم
		// الصنف بالنسبة للوحدة. استخدام `addObjectRef` كان يترك الأصناف بلا
		// تسجيل صحيح فينكسر `init_sysStreams` عند الإقلاع.
		if (alifModule_addType((AlifObject*)_m, (AlifTypeObject*)type) < 0) { return -1; }
		return 0;
	}

	AlifIntT alifRustC_ioAddIntMacro(void* _m, const char* _name, AlifIntT _v) {
		return ALIFMODULE_ADDINTMACRO((AlifObject*)_m, _name, _v);
	}
	AlifIntT alifRustC_ioAddObjectRef(void* _m, const char* _name, void* _o) {
		return alifModule_addObjectRef((AlifObject*)_m, _name, (AlifObject*)_o);
	}
	void* alifRustC_ioNewUnsupported(void) {
		return (void*)alifObject_callFunction((AlifObject*)&_alifTypeType_, "s(OO){}",
			"UnsupportedOperation", _alifExcOSError_, _alifExcValueError_);
	}
	void* alifRustC_ioBlockingIOError(void) { return (void*)_alifExcBlockingIOError_; }
	void* alifRustC_ioSetUnsupported(void* _st, void* _o) {
		((AlifIOState*)_st)->unsupportedOperation = (AlifObject*)_o;
		return _o;
	}
	void* alifRustC_ioGetUnsupported(void* _st) { return (void*)((AlifIOState*)_st)->unsupportedOperation; }
	void* alifRustC_ioValueError(void) { return (void*)_alifExcValueError_; }
	void* alifRustC_ioIsAttyId(void) { return (void*)&ALIF_ID(_isAttyOpenOnly); }
	void* alifRustC_ioBlksizeId(void) { return (void*)&ALIF_ID(_blksize); }
	void* alifRustC_ioGetAttr(void* _o, void* _name) { return (void*)alifObject_getAttr((AlifObject*)_o, (AlifObject*)_name); }
}

extern "C" AlifIntT alifRustRun_ioModuleExec(void*);

static AlifIntT iomodule_exec(AlifObject* m) { // 650
	/* المنطق كله في `alifRustRun_ioModuleExec`؛ الجسم ++C محذوف لا متروك في #else. */
	return (AlifIntT)alifRustRun_ioModuleExec((void*)m);
}

static AlifModuleDefSlot _ioModuleSlots_[] = { // 717
	{ALIF_MOD_EXEC, (void*)iomodule_exec},
	{ALIF_MOD_MULTIPLE_INTERPRETERS, ALIF_MOD_PER_INTERPRETER_GIL_SUPPORTED},
	{ALIF_MOD_GIL, ALIF_MOD_GIL_NOT_USED},
	{0, nullptr},
};

AlifModuleDef _alifIOModule_ = { // 724
	.base = ALIFMODULEDEF_HEAD_INIT,
	.name = "تبادل",
	//.doc = module_doc,
	.size = sizeof(AlifIOState),
	.methods = _moduleMethods_,
	//.clear = iomodule_clear,
	//.free = iomodule_free,
	.slots = _ioModuleSlots_,
	.traverse = ioModule_traverse,
};

ALIFMODINIT_FUNC alifInit__io(void) { // 736
	return alifModuleDef_init(&_alifIOModule_);
}
