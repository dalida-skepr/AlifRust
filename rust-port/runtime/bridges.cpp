// جسور وقت التشغيل: تصل رست ببنية `AlifRuntime` التي تبقى في ++C.
// لا منطق هنا: قراءة الحقول القابلة للفقد، وتصفير البنية إلى قيمتها الابتدائية،
// ومفاتيح TSS، وإعادة الحقول.

#include "alif.h"

#include "AlifCore_InitConfig.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_RuntimeInit.h"
#include "AlifCore_State.h"
#include "AlifThread.h"
#include "AlifCore_InitConfig.h"

#include <cwchar>

#include <cstring>
#include <cstdlib>
#include "AlifCore_SysModule.h"
#include "FileObject.h"
#include "AlifCore_Run.h"
#include "AlifCore_Compile.h"
#include "AlifCore_Parser.h"

/* نسخة ابتدائية بنفس ماكرو ++C، لأن `_initial_` في AlifState.cpp ساكنة لا تُرى */
static AlifRuntime _rustInitial_ = ALIF_RUNTIMESTATE_INIT(_rustInitial_);

extern "C" {

void* alifRustC_runtimeGlobal(void) {
	return (void*)&_alifRuntime_;
}

void alifRustC_runtimeSaveAndReset(void* _runtime, void** _saved, int64_t* _nextIndex) {
	AlifRuntime* runtime = (AlifRuntime*)_runtime;
	_saved[0] = (void*)runtime->openCodeHook;
	_saved[1] = runtime->openCodeUserdata;
	_saved[2] = (void*)runtime->auditHooks.head;
	*_nextIndex = (int64_t)runtime->unicodeState.ids.nextIndex;

	if (runtime->selfInitialized) {
		memcpy(runtime, &_rustInitial_, sizeof(*runtime));
	}
}

int alifRustC_gilTssInit(void* _runtime) {
	AlifRuntime* runtime = (AlifRuntime*)_runtime;
	return alifThreadTSS_create(&runtime->autoTSSKey) == 0 ? 0 : -1;
}

int alifRustC_trashTssCreate(void* _runtime) {
	AlifRuntime* runtime = (AlifRuntime*)_runtime;
	return alifThreadTSS_create(&runtime->trashTSSKey) == 0 ? 0 : -1;
}

void alifRustC_runtimeInitFields(void* _runtime, void* const* _saved, int64_t _nextIndex) {
	AlifRuntime* runtime = (AlifRuntime*)_runtime;
	runtime->openCodeHook = (AlifOpenCodeHookFunction)_saved[0];
	runtime->openCodeUserdata = _saved[1];
	runtime->auditHooks.head = (AlifAuditHookEntry*)_saved[2];

	alifPreConfig_initAlifConfig(&runtime->preConfig);

	runtime->mainThreadID = alifThread_getThreadID();
	runtime->unicodeState.ids.nextIndex = (AlifSizeT)_nextIndex;
	runtime->selfInitialized = 1;
}

void alifRustC_runtimeStateFini(void* _runtime) {
	AlifRuntime* runtime = (AlifRuntime*)_runtime;
	if (alifThreadTSS_isCreated(&runtime->autoTSSKey)) {
		alifThreadTSS_delete(&runtime->autoTSSKey);
	}
	if (alifThreadTSS_isCreated(&runtime->trashTSSKey)) {
		alifThreadTSS_delete(&runtime->trashTSSKey);
	}
}

} /* extern "C" */ // end extern "C" - anything below declares its own linkage

#ifdef ALIF_RUST_RUNTIME
/* الواجهة التي تناديها النواة: نفس أسماء ++C، والمنطق في رست */
extern "C" {
int alifRustRuntime_stateInit(void*);
void alifRustRuntime_stateFini(void*);
int alifRustRuntime_initialize(void);
void alifRustRuntime_finalize(void);
}

AlifStatus _alifRuntimeState_init(AlifRuntime* _runtime) {
	if (alifRustRuntime_stateInit((void*)_runtime)) {
		return ALIFSTATUS_OK();
	}
	return ALIFSTATUS_NO_MEMORY();
}

void _alifRuntimeState_fini(AlifRuntime* _runtime) {
	alifRustRuntime_stateFini((void*)_runtime);
}

AlifStatus _alifRuntime_initialize() {
	if (alifRustRuntime_initialize()) {
		return ALIFSTATUS_OK();
	}
	return ALIFSTATUS_NO_MEMORY();
}

void _alifRuntime_finalize(void) {
	alifRustRuntime_finalize();
}
#endif /* ALIF_RUST_RUNTIME */

/* ---- AlifWStringList: حواشٍ لا تُكرّر التخطيط ---- */

extern "C" {

int64_t alifRustC_wslLength(void* _list) {
	return (int64_t)((AlifWStringList*)_list)->length;
}

wchar_t** alifRustC_wslItems(void* _list) {
	return ((AlifWStringList*)_list)->items;
}

void alifRustC_wslSetLength(void* _list, int64_t _len) {
	((AlifWStringList*)_list)->length = (AlifSizeT)_len;
}

void alifRustC_wslSetItems(void* _list, wchar_t** _items) {
	((AlifWStringList*)_list)->items = _items;
}

wchar_t* alifRustC_wcsDup(const wchar_t* _s) {
	return alifMem_wcsDup(_s);
}

void* alifRustC_dataAlloc(uint64_t _size) {
	return alifMem_dataAlloc((size_t)_size);
}

void* alifRustC_dataRealloc(void* _p, uint64_t _size) {
	return alifMem_dataRealloc(_p, (size_t)_size);
}

void alifRustC_dataFree(void* _p) {
	alifMem_dataFree(_p);
}

}

#ifdef ALIF_RUST_RUNTIME
/* الواجهة التي تناديها النواة: نفس أسماء ++C، والمنطق في رست */
extern "C" {
void alifRustWStringList_clear(void*);
int alifRustWStringList_copy(void*, void*);
int alifRustWStringList_insert(void*, int64_t, const wchar_t*);
int alifRustWStringList_append(void*, const wchar_t*);
int alifRustWStringList_extend(void*, void*);
}

void _alifWStringList_clear(AlifWStringList* _list) {
	alifRustWStringList_clear(_list);
}

AlifIntT _alifWStringList_copy(AlifWStringList* _list, const AlifWStringList* _list2) {
	return (AlifIntT)alifRustWStringList_copy(_list, (void*)_list2);
}

AlifStatus alifWStringList_insert(AlifWStringList* _list, AlifSizeT _index, const wchar_t* _item) {
	switch (alifRustWStringList_insert(_list, (int64_t)_index, _item)) {
	case 0:
		return ALIFSTATUS_OK();
	case 1:
		return ALIFSTATUS_NO_MEMORY();
	default:
		return ALIFSTATUS_ERR("AlifWStringList_Insert index must be >= 0");
	}
}

AlifStatus alifWStringList_append(AlifWStringList* _list, const wchar_t* _item) {
	switch (alifRustWStringList_append(_list, _item)) {
	case 0:
		return ALIFSTATUS_OK();
	case 1:
		return ALIFSTATUS_NO_MEMORY();
	default:
		return ALIFSTATUS_ERR("AlifWStringList_Insert index must be >= 0");
	}
}

AlifStatus _alifWStringList_extend(AlifWStringList* _list, const AlifWStringList* _list2) {
	switch (alifRustWStringList_extend(_list, (void*)_list2)) {
	case 0:
		return ALIFSTATUS_OK();
	case 1:
		return ALIFSTATUS_NO_MEMORY();
	default:
		return ALIFSTATUS_ERR("AlifWStringList_Insert index must be >= 0");
	}
}
#endif /* ALIF_RUST_RUNTIME */

/* ---- AlifStatus: حواشٍ لا تُكرّر التخطيط ---- */

extern "C" {

void alifRustC_statusClear(void* _s) {
	*(AlifStatus*)_s = AlifStatus{};
}

void alifRustC_statusSetType(void* _s, int _type) {
	using StatusType = decltype(((AlifStatus*)nullptr)->type);
	((AlifStatus*)_s)->type = (StatusType)_type;
}

void alifRustC_statusSetFunc(void* _s, const char* _func) {
	((AlifStatus*)_s)->func = _func;
}

void alifRustC_statusSetErrMsg(void* _s, const char* _msg) {
	((AlifStatus*)_s)->errMsg = _msg;
}

void alifRustC_statusSetExitCode(void* _s, int32_t _code) {
	((AlifStatus*)_s)->exitcode = (AlifIntT)_code;
}

int alifRustC_statusType(void* _s) {
	return (int)((AlifStatus*)_s)->type;
}

}

#ifdef ALIF_RUST_RUNTIME
/* الواجهة التي تناديها النواة: نفس أسماء ++C، والمنطق في رست */
extern "C" {
void alifRustStatus_ok(void*);
void alifRustStatus_error(void*, const char*);
void alifRustStatus_noMemory(void*);
void alifRustStatus_exit(void*, int32_t);
int alifRustStatus_exception(void*);
}

AlifStatus alifStatus_ok(void) {
	AlifStatus status;
	alifRustStatus_ok(&status);
	return status;
}

AlifStatus alifStatus_error(const char* _errMsg) {
	AlifStatus status;
	alifRustStatus_error(&status, _errMsg);
	return status;
}

AlifStatus alifStatus_noMemory(void) {
	AlifStatus status;
	alifRustStatus_noMemory(&status);
	return status;
}

AlifStatus alifStatus_exit(AlifIntT _exitcode) {
	AlifStatus status;
	alifRustStatus_exit(&status, (int32_t)_exitcode);
	return status;
}

AlifIntT alifStatus_exception(AlifStatus _status) {
	return (AlifIntT)alifRustStatus_exception(&_status);
}

extern "C" {
void alifRustConfig_read(void*, int32_t, void*);
}

AlifStatus _alifConfig_read(AlifConfig* _config, AlifIntT _computePathConfig) {
	AlifStatus status;
	alifRustConfig_read((void*)_config, (int32_t)_computePathConfig, (void*)&status);
	return status;
}
#endif /* ALIF_RUST_RUNTIME */

/* ---- AlifRun: حواشٍ لكائنات ++C ---- */

extern "C" {

int alifRustC_objIsLong(void* _obj) {
	return ALIFLONG_CHECK((AlifObject*)_obj) ? 1 : 0;
}

long long alifRustC_longAsLongLong(void* _obj) {
	return (long long)alifLong_asLongLong((AlifObject*)_obj);
}

int alifRustC_runErrOccurred(void) {
	return (alifErr_occurred() != nullptr) ? 1 : 0;
}

void alifRustC_runErrClear(void) {
	alifErr_clear();
}

int alifRustC_objIsNone(void* _obj) {
	return (((AlifObject*)_obj) == ALIF_NONE) ? 1 : 0;
}

}
/* ---- AlifRun: `_alif_handleSystemExit` ---- */

extern "C" {

int alifRustC_runCfgInspect(void) {
	return (int)_alif_getConfig()->inspect;
}

int alifRustC_runExceptionMatchesSystemExit(void) {
	return alifErr_exceptionMatches(_alifExcSystemExit_) ? 1 : 0;
}

void alifRustC_runFflushStdout(void) {
	fflush(stdout);
}

void* alifRustC_runGetRaisedException(void) {
	return (void*)alifErr_getRaisedException();
}

void* alifRustC_runExcCodeAttr(void* _exc) {
	return (void*)alifObject_getAttr((AlifObject*)_exc, &ALIF_STR(Code));
}

void alifRustC_runDecRef(void* _obj) {
	ALIF_DECREF((AlifObject*)_obj);
}

int alifRustC_runPrintToStderr(void* _exc) {
	AlifThread* thread = _alifThread_get();
	AlifObject* sysStderr = _alifSys_getAttr(thread, &ALIF_ID(Stderr));
	if (sysStderr != nullptr and sysStderr != ALIF_NONE) {
		if (alifFile_writeObject((AlifObject*)_exc, sysStderr, ALIF_PRINT_RAW) < 0) {
			alifErr_clear();
		}
	}
	else {
		if (alifObject_print((AlifObject*)_exc, stderr, ALIF_PRINT_RAW) < 0) {
			alifErr_clear();
		}
		fflush(stderr);
	}
	return 0;
}

void alifRustC_runExit(int _code) {
	alif_exit((AlifIntT)_code);
}

}

extern "C" {

void* alifRustC_runUStrFromString(const char* _s) {
	return (void*)alifUStr_fromString(_s);
}

int alifRustC_runSimpleFileObject(void* _fp, void* _filename, int _closeIt, void* _flags) {
	return (int)alifRun_simpleFileObject((FILE*)_fp, (AlifObject*)_filename,
		(AlifIntT)_closeIt, (AlifCompilerFlags*)_flags);
}

}

extern "C" {

void* alifRustC_runAddMainModuleRef(void) {
	return (void*)alifImport_addModuleRef("__الرئيسية__");
}

void* alifRustC_runModuleDict(void* _module) {
	return (void*)alifModule_getDict((AlifObject*)_module);
}

int alifRustC_runDictContainsString(void* _dict, const char* _key) {
	return (int)alifDict_containsString((AlifObject*)_dict, _key);
}

int alifRustC_runDictSetItemString(void* _dict, const char* _key, void* _value) {
	return (int)alifDict_setItemString((AlifObject*)_dict, _key, (AlifObject*)_value);
}

int alifRustC_runDictPopString(void* _dict, const char* _key) {
	return (int)alifDict_popString((AlifObject*)_dict, _key, nullptr);
}

void* alifRustC_runNone(void) {
	return (void*)ALIF_NONE;
}

void alifRustC_runErrPrint(void) {
	alifErr_print();
}

}

extern "C" {

void* alifRustC_runThreadGet(void) {
	return (void*)_alifThread_get();
}

// لا تعريف هنا: AlifRun.cpp يعرّف alifRustC_runIncref. لينكس يربط كائنات ++C
// قبل جسور رست، فتعريف AlifRun.cpp هو الذي يعمل دائمًا وهذا كان يُرمى بـ
// -Wl,--allow-multiple-definition. MSVC لا يمرّر التكرار: LNK2005 ثم LNK1169.

void* alifRustC_runASTMemNew(void) {
	return (void*)alifASTMem_new();
}

void alifRustC_runASTMemFree(void* _mem) {
	alifASTMem_free((AlifASTMem*)_mem);
}

void* alifRustC_runParseAstFromFile(void* _fp, int _start, void* _filename,
	void* _flags, void* _mem) {
	return (void*)alifParser_astFromFile((FILE*)_fp, (AlifIntT)_start,
		(AlifObject*)_filename, nullptr, nullptr, nullptr,
		(AlifCompilerFlags*)_flags, nullptr, nullptr, (AlifASTMem*)_mem);
}

void* alifRustC_runASTCompile(void* _mod, void* _filename, void* _flags,
	int _optimize, void* _mem) {
	return (void*)_alifAST_compile((Module*)_mod, (AlifObject*)_filename,
		(AlifCompilerFlags*)_flags, (AlifIntT)_optimize, (AlifASTMem*)_mem);
}

void alifRustC_runFClose(void* _fp) {
	fclose((FILE*)_fp);
}

}

/* ---- GetPath: تعبئة قاموس التكوين ---- */

extern "C" {

void* alifRustC_gpUStrFromWideChar(const int32_t* _s, int64_t _len) {
	return (void*)alifUStr_fromWideChar((const wchar_t*)_s, (AlifSizeT)_len);
}

int32_t* alifRustC_gpDecodeLocale(const char* _s, uint64_t* _lenOut) {
	AlifUSizeT len = 0;
	const wchar_t* w = alif_decodeLocale(_s, &len);
	if (_lenOut != nullptr) {
		*_lenOut = (uint64_t)len;
	}
	return (int32_t*)w;
}

void alifRustC_gpDataFree(void* _p) {
	alifMem_dataFree(_p);
}

void* alifRustC_gpNoneRef(void) {
	AlifObject* none = ALIF_NONE;
	ALIF_INCREF(none);
	return (void*)none;
}

void alifRustC_gpDecRef(void* _obj) {
	ALIF_DECREF((AlifObject*)_obj);
}

int alifRustC_gpDictSetItemString(void* _dict, const char* _key, void* _value) {
	return (int)alifDict_setItemString((AlifObject*)_dict, _key, (AlifObject*)_value);
}

void* alifRustC_gpLongFromLong(int64_t _v) {
	/* long في MSVC 32 بت: (long) هنا يُقصّ أي قيمة 64 بت بصمت. */
	return (void*)alifLong_fromLongLong((long long)_v);
}

}

extern "C" {

const char* alifRustC_gpGetenv(const char* _name) {
	return getenv(_name);
}

int alifRustC_gpUnsetenv(const char* _name) {
#if defined(_WIN32) || defined(_WINDOWS)
	// MSVC has no unsetenv; _putenv_s with an empty value removes the variable,
	// which is what the Linux call does. Same return convention: 0 on success.
	return _putenv_s(_name, "") == 0 ? 0 : -1;
#else
	return unsetenv(_name);
#endif
}

void alifRustC_gpErrClear(void) {
	alifErr_clear();
}

}

/* ---- جدول التجزئة ---- */
//
// البنية تعيش في ترويسة ++C، وهذه الجسور تقرأ إزاحاتها مرة واحدة، وتنادي
// النداءات الراجعة بتوقيعاتها ++C بدل مطابقتها في رست، وتعطي عناوين الدوال
// التي يخزّنها الجدول في حقوله.

#include "AlifCore_HashTable.h"
#include "AlifCore_Hash.h"

extern AlifUHashT _alifHashTable_hashPtr(const void*);
extern AlifIntT _alifHashTable_compareDirect(const void*, const void*);
extern AlifHashTableEntryT* alifHashTable_getEntryPtr(AlifHashTableT*, const void*);
extern AlifHashTableEntryT* alifHashTable_getEntryGeneric(AlifHashTableT*, const void*);

extern "C" {

int32_t alifRustC_htLayoutOffsets(uint64_t* _out, int32_t _n) {
	if (_n < 16) return -1;
	_out[0] = (uint64_t)sizeof(AlifHashTableT);
	_out[1] = (uint64_t)offsetof(AlifHashTableT, nentries);
	_out[2] = (uint64_t)offsetof(AlifHashTableT, nbuckets);
	_out[3] = (uint64_t)offsetof(AlifHashTableT, buckets);
	_out[4] = (uint64_t)offsetof(AlifHashTableT, getEntryFunc);
	_out[5] = (uint64_t)offsetof(AlifHashTableT, hashFunc);
	_out[6] = (uint64_t)offsetof(AlifHashTableT, compareFunc);
	_out[7] = (uint64_t)offsetof(AlifHashTableT, keyDestroyFunc);
	_out[8] = (uint64_t)offsetof(AlifHashTableT, valueDestroyFunc);
	_out[9] = (uint64_t)offsetof(AlifHashTableT, alloc);
	_out[10] = (uint64_t)sizeof(AlifHashTableEntryT);
	_out[11] = (uint64_t)offsetof(AlifHashTableEntryT, keyHash);
	_out[12] = (uint64_t)offsetof(AlifHashTableEntryT, key);
	_out[13] = (uint64_t)offsetof(AlifHashTableEntryT, value);
	_out[14] = (uint64_t)sizeof(AlifSListT);
	_out[15] = (uint64_t)sizeof(AlifHashTableAllocatorT);
	return 0;
}

uint64_t alifRustC_htHashRaw(const void* _key) {
	return (uint64_t)alif_hashPointerRaw(_key);
}

uint64_t alifRustC_htCallHash(const void* _f, const void* _key) {
	return (uint64_t)((AlifHashTableHashFunc)_f)(_key);
}

int32_t alifRustC_htCallCompare(const void* _f, const void* _a, const void* _b) {
	return (int32_t)((AlifHashTableCompareFunc)_f)(_a, _b);
}

void alifRustC_htCallDestroy(const void* _f, void* _p) {
	((AlifHashTableDestroyFunc)_f)(_p);
}

void* alifRustC_htCallMalloc(const void* _f, uint64_t _size) {
	return ((void* (*)(AlifUSizeT))_f)((AlifUSizeT)_size);
}

void alifRustC_htCallFree(const void* _f, void* _p) {
	((void (*)(void*))_f)(_p);
}

void* alifRustC_htCallGetEntry(const void* _f, AlifHashTableT* _ht, const void* _key) {
	return (void*)((AlifHashTableGetEntryFunc)_f)(_ht, _key);
}

void alifRustC_htDefaultAlloc(const void** _m, const void** _f) {
	*_m = (const void*)alifMem_dataAlloc;
	*_f = (const void*)alifMem_dataFree;
}

/* عناوين الدوال التي يخزّنها الجدول: ++C يمرّر `_alifHashTable_hashPtr`
   و`_alifHashTable_compareDirect`، والمقارنة في `newFull` تحتاج عنوانيهما
   كما يراهما ++C لا عنواني نظيريهما في رست. */
const void* alifRustC_htHashPtrAddr(void) { return (const void*)&_alifHashTable_hashPtr; }
const void* alifRustC_htCompareDirectAddr(void) { return (const void*)&_alifHashTable_compareDirect; }
const void* alifRustC_htGenericAddr(void) { return (const void*)&alifHashTable_getEntryGeneric; }
const void* alifRustC_htPtrAddr(void) { return (const void*)&alifHashTable_getEntryPtr; }

}

/* ---- مواصفة التنسيق ---- */
//
// المحلّل في رست، والبنية في ترويسة ++C. الجسر يقرأ الوحدات ويعطي الإزاحات
// ويضبط الأخطاء برسائل ++C نفسها.

#include "AlifCore_FormatSpec.h"
#include "UStrObject.h"
#include "AlifCore_Errors.h"

extern AlifIntT _alifUStr_toDecimalDigit(AlifUCS4);

extern "C" {

int64_t alifRustC_fmtSpecLen(AlifObject* _spec) {
	return (int64_t)ALIFUSTR_GET_LENGTH(_spec);
}

uint32_t alifRustC_fmtSpecUnit(AlifObject* _spec, int64_t _i) {
	return (uint32_t)ALIFUSTR_READ(ALIFUSTR_KIND(_spec), ALIFUSTR_DATA(_spec), (AlifSizeT)_i);
}

int32_t alifRustC_fmtDecimal(uint32_t _c) {
	return (int32_t)_alifUStr_toDecimalDigit((AlifUCS4)_c);
}

int32_t alifRustC_fmtLayoutOffsets(uint64_t* _out, int32_t _n) {
	if (_n < 10) return -1;
	_out[0] = (uint64_t)sizeof(InternalFormatSpec);
	_out[1] = (uint64_t)offsetof(InternalFormatSpec, fillChar);
	_out[2] = (uint64_t)offsetof(InternalFormatSpec, align);
	_out[3] = (uint64_t)offsetof(InternalFormatSpec, alternate);
	_out[4] = (uint64_t)offsetof(InternalFormatSpec, noNeg0);
	_out[5] = (uint64_t)offsetof(InternalFormatSpec, sign);
	_out[6] = (uint64_t)offsetof(InternalFormatSpec, width);
	_out[7] = (uint64_t)offsetof(InternalFormatSpec, thousandsSeparators);
	_out[8] = (uint64_t)offsetof(InternalFormatSpec, precision);
	_out[9] = (uint64_t)offsetof(InternalFormatSpec, type);
	return 0;
}



}

/* نصّان متساويان: `_alifUStr_equal` لها ربط ++C (ليست extern "C")، فهذا جسر
   الاسم الوحيد لرست. تعريف واحد فقط هنا (حارس التكرار). */
extern "C" int32_t alifRustC_argsUStrEqual(void* _a, void* _b) {
	return (int32_t)_alifUStr_equal((AlifObject*)_a, (AlifObject*)_b);
}
/* رفع خطأ نظام من رست (رسالة `scan_keywords` انتقلت مع الجسم). */
extern "C" void alifRustC_argsSetSystemError(const char* _msg) {
	alifErr_setString(_alifExcSystemError_, _msg);
}

/* --- جسور `_alifArg_unpackKeywords` (المنطق في رست، ورسائل الخطأ هنا بنفس حرفيات ++C) --- */
extern "C" void alifRustC_argsBadInternalCall(void) { alifErr_badInternalCall(); }
extern "C" int alifRustC_argsTupleCheck(void* _o) { return ALIFTUPLE_CHECK((AlifObject*)_o) ? 1 : 0; }
extern "C" int64_t alifRustC_argsTupleSize(void* _o) { return (int64_t)ALIFTUPLE_GET_SIZE((AlifObject*)_o); }
extern "C" void* alifRustC_argsTupleItem(void* _o, int64_t _i) {
	return (void*)ALIFTUPLE_GET_ITEM((AlifObject*)_o, (AlifSizeT)_i);
}
extern "C" int64_t alifRustC_argsDictSize(void* _o) { return (int64_t)ALIFDICT_GET_SIZE((AlifObject*)_o); }
extern "C" int alifRustC_argsDictGetItemRef(void* _d, void* _k, void** _out) {
	return (int)alifDict_getItemRef((AlifObject*)_d, (AlifObject*)_k, (AlifObject**)_out);
}
AlifIntT parser_init(AlifArgParser*);
extern "C" int alifRustC_argsParserInit(void* _p) { return (int)parser_init((AlifArgParser*)_p); }
extern "C" void* alifRustC_argsParserKwTuple(void* _p) { return (void*)((AlifArgParser*)_p)->kwTuple; }
extern "C" int32_t alifRustC_argsParserPos(void* _p) { return ((AlifArgParser*)_p)->pos; }
extern "C" const char* alifRustC_argsParserFname(void* _p) { return ((AlifArgParser*)_p)->fname; }
extern "C" void alifRustC_argsDecRef(void* _o) { ALIF_DECREF((AlifObject*)_o); }

extern "C" void alifRustC_argsUnpackError(int _code, int _sel, const char* _fname,
		void* _keyword, int64_t _n1, int64_t _n2) {
	const char* fn = _fname ? _fname : "دالة";
	const char* par = _fname ? "()" : "";
	switch (_code) {
	case 1:
		alifErr_format(_alifExcTypeError_,
			"%.150s%s تحتاج على الأكثر %d معامل%s (%zd المعطى)",
			fn, par, (AlifIntT)_n1, (_n1 == 1) ? "" : "ات", (AlifSizeT)_n2);
		break;
	case 2:
		alifErr_format(_alifExcTypeError_, "%.200s%s لا تحتاج إلى أي معاملات مكانية", fn, par);
		break;
	case 3:
		alifErr_format(_alifExcTypeError_, "%.200s%s تحتاج %s %d معامل%s مكانية (المعطى %zd)",
			fn, par, _sel ? "على الأكثر" : "تماماً", (AlifIntT)_n1,
			(_n1 == 1) ? "" : "ات", (AlifSizeT)_n2);
		break;
	case 4:
		alifErr_format(_alifExcTypeError_, "%.200s%s تحتاج %s %d معامل%s مكاني (%zd المعطى)",
			fn, par, _sel ? "على الأقل" : "تماماً", (AlifIntT)_n1,
			(_n1 == 1) ? "" : "ات", (AlifSizeT)_n2);
		break;
	case 5:
		alifErr_format(_alifExcTypeError_, "%.200s%s معامل مطلوب مفقود '%S' (الموقع %d)",
			fn, par, (AlifObject*)_keyword, (AlifIntT)_n1);
		break;
	case 6:
		alifErr_format(_alifExcTypeError_, "معامل لـ %.200s%s معطى بالأسم ('%S') والموقع (%d)",
			fn, par, (AlifObject*)_keyword, (AlifIntT)_n1);
		break;
	default:
		break;
	}
}

AlifObject* find_keyword(AlifObject*, AlifObject* const*, AlifObject*);
extern "C" void* alifRustC_argsFindKeyword(void* _kwnames, void* const* _kwstack, void* _key) {
	return (void*)find_keyword((AlifObject*)_kwnames, (AlifObject* const*)_kwstack, (AlifObject*)_key);
}

/* زيادة مرجع يملكه ++C بناءً على طلب رست (الملكية تُطلب لا تُنسخ). */
extern "C" void* alifRustC_argsNewRef(void* _o) { return (void*)ALIF_NEWREF((AlifObject*)_o); }
