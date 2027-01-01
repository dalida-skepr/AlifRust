// C++ side of the CLI bridges: the core calls and the macros the ported CLI
// needs from the C++ side.
//
// The port itself - the initialisation order, the run dispatch, the flags
// routing, the exit codes, the message text - lives in src/lib.rs and is a
// translation of source/Alif/alif.cpp. This file only gives that translation a
// symbol for each core function it calls, and a function for each macro that
// has none (ALIFUSTR_DATA, ALIF_STR, alifUStr_asUTF8String, ALIFSTATUS_NO_MEMORY,
// ALIFCOMPILERFLAGS_INIT, ALIFCF_IGNORE_COOKIE). No rule is written twice.
#include <cerrno>
#include <cstdio>
#include <cstdlib>
#include <cstring>
// MSVC has no unistd.h. This bridge's whole POSIX surface is the two calls below
// and they both have an underscore twin; ssize_t is MSVC's SSIZE_T.
#if defined(_WIN32) || defined(_WINDOWS)
#include <io.h>
#include <BaseTsd.h>
typedef SSIZE_T ssize_t;
#define write _write
#define isatty _isatty
#define fileno _fileno
#else
#include <unistd.h>
#endif

#include "alif.h"
#include "AlifCore_Call.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_Interpreter.h"
#include "AlifCore_LifeCycle.h"
#include "AlifCore_Long.h"
#include "AlifCore_PathConfig.h"
#include "AlifCore_Run.h"
#include "AlifCore_State.h"
#include "AlifCore_FileUtils.h"
#include "AlifCore_Exceptions.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_GlobalObjects.h"
#include "AlifCore_GlobalString.h"
#include "AlifCore_List.h"
#include "AlifCore_Dict.h"

// The status object crosses the boundary by value, so the Rust side mirrors it.
// These two give the crate the C++ size and the field offsets, and the entry
// point refuses to run when they disagree with the mirror.
extern "C" size_t alifRustC_cli_statusSize(void) {
	return sizeof(AlifStatus);
}

extern "C" void alifRustC_cli_statusOffsets(size_t* _out) {
	_out[0] = offsetof(AlifStatus, type);
	_out[1] = offsetof(AlifStatus, func);
	_out[2] = offsetof(AlifStatus, errMsg);
	_out[3] = offsetof(AlifStatus, exitcode);
}

extern "C" AlifStatus alifRustC_cli_statusNoMemory(const char* _func) {
	AlifStatus status{};
	status.type = AlifStatus::AlifStatus_Type_ERROR;
	status.func = _func;
	status.errMsg = ALIFSTATUS_NO_MEMORY_ERRMSG;
	return status;
}

/* ------------------------------- التهيئة ------------------------------- */

extern "C" AlifStatus alifRustC_cli_runtimeInitialize(void) {
	return _alifRuntime_initialize();
}

extern "C" AlifIntT alifRustC_cli_mainMemoryInit(void) {
	return alif_mainMemoryInit();
}

extern "C" void* alifRustC_cli_preConfigNew(void) {
	AlifPreConfig* pre = new AlifPreConfig{};
	alifPreConfig_initAlifConfig(pre);
	return pre;
}

extern "C" void alifRustC_cli_preConfigFree(void* _pre) {
	delete (AlifPreConfig*)_pre;
}

extern "C" AlifStatus alifRustC_cli_preInitializeFromArgv(void* _pre, void* _args) {
	return _alif_preInitializeFromAlifArgv((AlifPreConfig*)_pre, (AlifArgv*)_args);
}

extern "C" void* alifRustC_cli_argvNew(AlifSizeT _argc, char* const* _argv) {
	AlifArgv* args = new AlifArgv{};
	args->argc = _argc;
	args->useBytesArgv = 1;
	args->bytesArgv = _argv;
	args->wcharArgv = nullptr;
	return args;
}

extern "C" void alifRustC_cli_argvFree(void* _args) {
	delete (AlifArgv*)_args;
}

extern "C" void* alifRustC_cli_configNew(void) {
	AlifConfig* config = new AlifConfig{};
	alifConfig_initAlifConfig(config);
	return config;
}

extern "C" AlifStatus alifRustC_cli_configSetBytesArgv(void* _config, AlifSizeT _argc, char* const* _argv) {
	return alifConfig_setBytesArgv((AlifConfig*)_config, _argc, _argv);
}

extern "C" AlifStatus alifRustC_cli_initFromConfig(void* _config) {
	return alif_initFromConfig((AlifConfig*)_config);
}

extern "C" void alifRustC_cli_configFree(void* _config) {
	AlifConfig* config = (AlifConfig*)_config;
	alifConfig_clear(config);
	delete config;
}

/* --------------------------- قراءة الإعدادات --------------------------- */

extern "C" const wchar_t* alifRustC_cli_configRunCommand(void* _config) {
	return ((AlifConfig*)_config)->runCommand;
}

extern "C" const wchar_t* alifRustC_cli_configRunModule(void* _config) {
	return ((AlifConfig*)_config)->runModule;
}

extern "C" const wchar_t* alifRustC_cli_configRunFilename(void* _config) {
	return ((AlifConfig*)_config)->runFilename;
}

extern "C" const wchar_t* alifRustC_cli_configProgramName(void* _config) {
	return ((AlifConfig*)_config)->programName;
}

extern "C" AlifIntT alifRustC_cli_configSkipFirstLine(void* _config) {
	return ((AlifConfig*)_config)->skipFirstLine;
}

extern "C" AlifIntT alifRustC_cli_configInteractive(void* _config) {
	return ((AlifConfig*)_config)->interactive;
}

extern "C" AlifIntT alifRustC_cli_configUseEnvironment(void* _config) {
	return ((AlifConfig*)_config)->useEnvironment;
}

extern "C" AlifIntT alifRustC_cli_configSafePath(void* _config) {
	return ((AlifConfig*)_config)->safePath;
}

extern "C" void alifRustC_cli_configSetSysPath0(void* _config, const wchar_t* _path0) {
	((AlifConfig*)_config)->sysPath0 = (wchar_t*)_path0;
}

extern "C" void alifRustC_cli_configSetInspect(void* _config, AlifIntT _inspect) {
	((AlifConfig*)_config)->inspect = _inspect;
	_alifInspectFlag_ = _inspect;
}

extern "C" AlifIntT alifRustC_cli_stdinIsTty(void) {
	return isatty(fileno(stdin));
}

/* ------------------------------ الكائنات ------------------------------ */

extern "C" void* alifRustC_cli_uStrFromWideChar(const wchar_t* _str, AlifSizeT _len) {
	return alifUStr_fromWideChar(_str, _len);
}

extern "C" void* alifRustC_cli_uStrAsUTF8String(void* _obj) {
	return alifUStr_asUTF8String((AlifObject*)_obj);
}

extern "C" const char* alifRustC_cli_uStrData(void* _obj) {
	return (const char*)ALIFUSTR_DATA((AlifObject*)_obj);
}

extern "C" const char* alifRustC_cli_bytesAsString(void* _obj) {
	return alifBytes_asString((AlifObject*)_obj);
}

extern "C" wchar_t* alifRustC_cli_uStrAsWideCharString(void* _obj) {
	return alifUStr_asWideCharString((AlifObject*)_obj, nullptr);
}

extern "C" wchar_t* alifRustC_cli_wcsDup(const wchar_t* _str) {
	return alifMem_wcsDup(_str);
}

extern "C" void alifRustC_cli_dataFree(void* _ptr) {
	alifMem_dataFree(_ptr);
}

extern "C" void alifRustC_cli_decref(void* _obj) {
	ALIF_DECREF((AlifObject*)_obj);
}

/* -------------------------------- الملفات -------------------------------- */

extern "C" void* alifRustC_cli_fOpenObj(void* _name, const char* _mode) {
	return _alif_fOpenObj((AlifObject*)_name, _mode);
}

extern "C" AlifIntT alifRustC_cli_getc(void* _fp) {
	return getc((FILE*)_fp);
}

extern "C" AlifIntT alifRustC_cli_ungetc(AlifIntT _ch, void* _fp) {
	return ungetc(_ch, (FILE*)_fp);
}

extern "C" AlifIntT alifRustC_cli_fclose(void* _fp) {
	return fclose((FILE*)_fp);
}

extern "C" AlifIntT alifRustC_cli_errno(void) {
	return errno;
}

extern "C" void alifRustC_cli_setErrno(AlifIntT _errnum) {
	errno = _errnum;
}

extern "C" void alifRustC_cli_stdoutWrite(const char* _bytes, size_t _length) {
	fwrite(_bytes, 1, _length, stdout);
}

/* ------------------------------ التشغيل ------------------------------ */

extern "C" void* alifRustC_cli_compilerFlagsNew(void) {
	AlifCompilerFlags init = ALIFCOMPILERFLAGS_INIT;
	AlifCompilerFlags* flags = new AlifCompilerFlags(init);
	return flags;
}

extern "C" void alifRustC_cli_compilerFlagsFree(void* _flags) {
	delete (AlifCompilerFlags*)_flags;
}

extern "C" void alifRustC_cli_compilerFlagsIgnoreCookie(void* _flags) {
	((AlifCompilerFlags*)_flags)->flags |= ALIFCF_IGNORE_COOKIE;
}

extern "C" AlifIntT alifRustC_cli_runFileObject(void* _fp, void* _filename, AlifIntT _closeIt, void* _flags) {
	return alifRun_fileObject((FILE*)_fp, (AlifObject*)_filename, _closeIt, (AlifCompilerFlags*)_flags);
}

extern "C" AlifIntT alifRustC_cli_runSimpleFileObject(void* _fp, void* _filename, AlifIntT _closeIt, void* _flags) {
	return alifRun_simpleFileObject((FILE*)_fp, (AlifObject*)_filename, _closeIt, (AlifCompilerFlags*)_flags);
}

extern "C" AlifIntT alifRustC_cli_runSimpleStringFlagsWithName(const char* _command, const char* _name, void* _flags) {
	return _alifRun_simpleStringFlagsWithName(_command, _name, (AlifCompilerFlags*)_flags);
}

/* ------------------------------- الأخطاء ------------------------------- */

extern "C" AlifIntT alifRustC_cli_handleSystemExit(AlifIntT* _exitcode) {
	return _alif_handleSystemExit(_exitcode);
}

extern "C" void alifRustC_cli_errPrint(void) {
	alifErr_print();
}

extern "C" void alifRustC_cli_errClear(void) {
	alifErr_clear();
}

extern "C" AlifIntT alifRustC_cli_errOccurred(void) {
	return alifErr_occurred() != nullptr;
}

extern "C" void alifRustC_cli_errSetFromErrnoWithFilename(void* _filename) {
	alifErr_setFromErrnoWithFilenameObjects(_alifExcOSError_, (AlifObject*)_filename, nullptr);
}

extern "C" void ALIF_NO_RETURN alifRustC_cli_exitStatusException(AlifStatus _status) {
	alif_exitStatusException(_status);
}

/* ------------------------------ مسار النظام ------------------------------ */

extern "C" void* alifRustC_cli_interpreterGet(void) {
	return _alifInterpreter_get();
}

extern "C" void* alifRustC_cli_interpreterConfig(void* _interp) {
	return (void*)_alifInterpreterState_getConfig((AlifInterpreter*)_interp);
}

extern "C" void* alifRustC_cli_interpreterSysDict(void* _interp) {
	return ((AlifInterpreter*)_interp)->sysDict;
}

extern "C" void* alifRustC_cli_globalStringPath(void) {
	return (void*)&ALIF_STR(Path);
}

extern "C" void* alifRustC_cli_dictGetItemWithError(void* _dict, void* _key) {
	return alifDict_getItemWithError((AlifObject*)_dict, (AlifObject*)_key);
}

extern "C" AlifIntT alifRustC_cli_listInsert(void* _list, AlifSizeT _index, void* _item) {
	return alifList_insert((AlifObject*)_list, _index, (AlifObject*)_item);
}

extern "C" AlifIntT alifRustC_cli_interpreterSetRunningMain(void* _interp) {
	return _alifInterpreter_setRunningMain((AlifInterpreter*)_interp);
}

extern "C" void alifRustC_cli_interpreterSetNotRunningMain(void* _interp) {
	_alifInterpreter_setNotRunningMain((AlifInterpreter*)_interp);
}

extern "C" AlifIntT alifRustC_cli_pathConfigUpdateGlobal(void* _config) {
	return _alifPathConfig_updateGlobal((const AlifConfig*)_config).type;
}

extern "C" AlifIntT alifRustC_cli_pathConfigComputeSysPath0(void* _config, void** _path0) {
	return _alifPathConfig_computeSysPath0(&((AlifConfig*)_config)->argv, (AlifObject**)_path0);
}

/* ------------------------------ الإنهاء ------------------------------ */

// تصريف المخرج القياسي قبل الخروج. مسار الملف بيصرفه في مكان آخر، ومسار النص
// (`-ص`) كان بيخرج وبفرّغ المخزن ضايع: الخرج بيظهر فقط لما يعدّي ٨ كيلوبايت
// (حجم المخزن)، وما دون ذلك بيضيع بلا رسالة. الإنهاء (`alif_finalizeEx`) معلَّق
// في `alif.cpp`، و`flush_std_files()` معلَّق معه في `AlifLifeCycle.cpp`، فالتصريف
// هنا هو اللي بيرجّع السلوك. `_alifFile_flush` هو نفس ماكرو `flush_std_files`.
extern "C" void alifRustC_cli_flushStd(void) {
	AlifObject* out = alifSys_getObject("__مخرجات__");
	if (out != nullptr and out != ALIF_NONE) {
		_alifFile_flush(out);
	}
}

extern "C" void alifRustC_cli_freeRuntime(void) {
	_alifWStringList_clear(&_alifRuntime_.origArgv);
	_alifRuntime_finalize();
}
