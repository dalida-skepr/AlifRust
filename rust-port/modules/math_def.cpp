// تعريف وحدة الرياضيات: جدول الدوال ووصف الوحدة.
// المنطق كله في رست (modules/src/math.rs)؛ هذا الملف هو وصف ABI فقط،
// لأن ألف يخزّن عنوان جدول الدوال ووصف الوحدة في كائن الوحدة.

#include "alif.h"

#include "AlifCore_ModuleObject.h"
#include "MethodObject.h"

extern "C" {

AlifObject* alifRustMath_ceil(AlifObject*, AlifObject*);
AlifObject* alifRustMath_floor(AlifObject*, AlifObject*);
AlifObject* alifRustMath_sin(AlifObject*, AlifObject*);
AlifObject* alifRustMath_cos(AlifObject*, AlifObject*);
AlifObject* alifRustMath_tan(AlifObject*, AlifObject*);
AlifObject* alifRustMath_degrees(AlifObject*, AlifObject*);
AlifObject* alifRustMath_dist(AlifObject*, AlifObject* const*, int64_t);
AlifObject* alifRustMath_fabs(AlifObject*, AlifObject*);
AlifObject* alifRustMath_factorial(AlifObject*, AlifObject*);
AlifObject* alifRustMath_gcd(AlifObject*, AlifObject* const*, int64_t);
AlifObject* alifRustMath_lcm(AlifObject*, AlifObject* const*, int64_t);
AlifObject* alifRustMath_exp(AlifObject*, AlifObject*);
AlifObject* alifRustMath_log(AlifObject*, AlifObject* const*, int64_t);
AlifObject* alifRustMath_radians(AlifObject*, AlifObject*);
AlifObject* alifRustMath_sqrt(AlifObject*, AlifObject*);

int alifRustMath_exec(AlifObject*);

} // end extern "C" - anything below declares its own linkage

class RustMathState { // 3 مؤشرات كما في MathModuleState الأصلية
public:
	AlifObject* strCeil{};
	AlifObject* strFloor{};
	AlifObject* strTrunc{};
};

static AlifMethodDef _alifRustMathMethods_[] = { // نفس ترتيب MathModule.cpp
	{"حد_اعلى", ALIF_CPPFUNCTION_CAST(alifRustMath_ceil), METHOD_O},
	{"حد_ادنى", ALIF_CPPFUNCTION_CAST(alifRustMath_floor), METHOD_O},
	{"جيب", ALIF_CPPFUNCTION_CAST(alifRustMath_sin), METHOD_O},
	{"تجيب", ALIF_CPPFUNCTION_CAST(alifRustMath_cos), METHOD_O},
	{"ظل", ALIF_CPPFUNCTION_CAST(alifRustMath_tan), METHOD_O},
	{"درجة", ALIF_CPPFUNCTION_CAST(alifRustMath_degrees), METHOD_O},
	{"مسافة", ALIF_CPPFUNCTION_CAST(alifRustMath_dist), METHOD_FASTCALL},
	{"قيمة_مطلقة", ALIF_CPPFUNCTION_CAST(alifRustMath_fabs), METHOD_O},
	{"المضروب", ALIF_CPPFUNCTION_CAST(alifRustMath_factorial), METHOD_O},
	{"قم_اكبر", ALIF_CPPFUNCTION_CAST(alifRustMath_gcd), METHOD_FASTCALL},
	{"قم_اصغر", ALIF_CPPFUNCTION_CAST(alifRustMath_lcm), METHOD_FASTCALL},
	{"اس_طبيعي", ALIF_CPPFUNCTION_CAST(alifRustMath_exp), METHOD_O},
	{"لوغ", ALIF_CPPFUNCTION_CAST(alifRustMath_log), METHOD_FASTCALL},
	{"راديان", ALIF_CPPFUNCTION_CAST(alifRustMath_radians), METHOD_O},
	{"جذر", ALIF_CPPFUNCTION_CAST(alifRustMath_sqrt), METHOD_O},
	{nullptr, nullptr} /* sentinel */
};

static AlifModuleDefSlot _alifRustMathSlots_[] = {
	{ALIF_MOD_EXEC, (void*)alifRustMath_exec},
	{ALIF_MOD_MULTIPLE_INTERPRETERS, ALIF_MOD_PER_INTERPRETER_GIL_SUPPORTED},
	{ALIF_MOD_GIL, ALIF_MOD_GIL_NOT_USED},
	{0, nullptr}
};

static class AlifModuleDef _alifRustMathModule_ = {
	.base = ALIFMODULEDEF_HEAD_INIT,
	.name = "الرياضيات",
	.size = sizeof(RustMathState),
	.methods = _alifRustMathMethods_,
	.slots = _alifRustMathSlots_,
};

ALIFMODINIT_FUNC alifInit_math(void) {
	return alifModuleDef_init(&_alifRustMathModule_);
}
