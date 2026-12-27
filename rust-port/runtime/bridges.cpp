// جسور وقت التشغيل: تصل رست ببنية `AlifRuntime` التي تبقى في ++C.
// لا منطق هنا: قراءة الحقول القابلة للفقد، وتصفير البنية إلى قيمتها الابتدائية،
// ومفاتيح TSS، وإعادة الحقول.

#include "alif.h"

#include "AlifCore_InitConfig.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_RuntimeInit.h"
#include "AlifCore_State.h"
#include "AlifThread.h"

#include <cstring>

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

} /* extern "C" */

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
