// تعريف وحدة برمجيات_ترميز: جدول الدوال ووصف الوحدة.
// المنطق في modules/src/codecs.rs.

#include "alif.h"

#include "AlifCore_ModuleObject.h"
#include "MethodObject.h"

extern "C" {
AlifObject* alifRustCodecs_register(AlifObject*, AlifObject*);
} // end extern "C" - anything below declares its own linkage

static AlifMethodDef _alifRustCodecsFunctions_[] = {
	{"سجل", ALIF_CPPFUNCTION_CAST(alifRustCodecs_register), METHOD_O},
	{nullptr, nullptr} /* sentinel */
};

static AlifModuleDefSlot _alifRustCodecsSlots_[] = {
	{ALIF_MOD_MULTIPLE_INTERPRETERS, ALIF_MOD_PER_INTERPRETER_GIL_SUPPORTED},
	{ALIF_MOD_GIL, ALIF_MOD_GIL_NOT_USED},
	{0, nullptr}
};

static AlifModuleDef _alifRustCodecsModule_ = {
	.base = ALIFMODULEDEF_HEAD_INIT,
	.name = "برمجيات_ترميز",
	.methods = _alifRustCodecsFunctions_,
	.slots = _alifRustCodecsSlots_,
};

ALIFMODINIT_FUNC alifInit__codecs(void) {
	return alifModuleDef_init(&_alifRustCodecsModule_);
}
