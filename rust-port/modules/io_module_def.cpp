// تعريف وحدة التبادل: وصف الوحدة وجدول دوالها، وربط نوعها بحالة الوحدة.
// المنطق كله في modules/src/io/module.rs؛ هذا الملف وصف فقط.
//
// باستبعاد _IOModule.o من الربط يصير كل ما في الوحدة في رست، ويبقى ++C مرجعًا
// للمقارنة في الشجرة فقط.

#include "alif.h"

#include "AlifCore_Abstract.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_State.h"

#include "_IOModule.h"

extern "C" {

AlifObject* alifRustIO_open(AlifObject*, AlifObject*, const char*, int, const char*,
	const char*, const char*, int, AlifObject*);
AlifObject* alifRustIO_openCode(AlifObject*, AlifObject*);
int alifRustIO_module_exec(AlifObject*);

}

#include "clinic/_IOModule.cpp.h"

static AlifObject* _io_openImpl(AlifObject* module, AlifObject* file, const char* mode,
	AlifIntT buffering, const char* encoding, const char* errors, const char* newline,
	AlifIntT closefd, AlifObject* opener) {
	return alifRustIO_open(module, file, mode, (int)buffering, encoding, errors,
		newline, (int)closefd, opener);
}

static AlifObject* _io_openCodeImpl(AlifObject* module, AlifObject* path) {
	return alifRustIO_openCode(module, path);
}

static AlifIntT ioModule_traverse(AlifObject* mod, VisitProc visit, void* arg) {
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

static AlifMethodDef _moduleMethods_[] = {
	_IO_OPEN_METHODDEF,
	_IO_OPEN_CODE_METHODDEF
	{nullptr, nullptr}
};

static AlifModuleDefSlot _ioModuleSlots_[] = {
	{ALIF_MOD_EXEC, (void*)alifRustIO_module_exec},
	{ALIF_MOD_MULTIPLE_INTERPRETERS, ALIF_MOD_PER_INTERPRETER_GIL_SUPPORTED},
	{ALIF_MOD_GIL, ALIF_MOD_GIL_NOT_USED},
	{0, nullptr},
};

AlifModuleDef _alifIOModule_ = {
	.base = ALIFMODULEDEF_HEAD_INIT,
	.name = "تبادل",
	.size = sizeof(AlifIOState),
	.methods = _moduleMethods_,
	.slots = _ioModuleSlots_,
	.traverse = ioModule_traverse,
};

ALIFMODINIT_FUNC alifInit__io(void) {
	return alifModuleDef_init(&_alifIOModule_);
}
