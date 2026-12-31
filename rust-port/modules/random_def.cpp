// تعريف وحدة عشوائي: نوع الكائن (عشوائية)، وجدول دواله، ووصف الوحدة،
// والأقفال حول كل نداء. المنطق كله في modules/src/random.rs.

#include "alif.h"

#include "AlifCore_CriticalSection.h"
#include "AlifCore_Long.h"
#include "AlifCore_ModuleObject.h"
#include "AlifCore_Object.h"
#include "MethodObject.h"
#include "ModSupport.h"
#include "ModuleObject.h"

#define RN 624

class RandomObject { // نفس ترتيب _RandomModule.cpp
public:
	ALIFOBJECT_HEAD{};
	AlifIntT index{};
	uint32_t state[RN]{};
};

class RustRandomState { // مؤشران كما في RandomState الأصلية
public:
	AlifObject* randomType{};
	AlifObject* longAbs{};
};

extern "C" {

AlifObject* alifRustRandom_random(AlifObject*, AlifObject*);
AlifObject* alifRustRandom_seed(AlifObject*, AlifObject* const*, int64_t);
AlifObject* alifRustRandom_getRandBits(AlifObject*, AlifObject*);
AlifIntT alifRustRandom_init(AlifObject*, AlifObject*, AlifObject*);
AlifIntT alifRustRandom_exec(AlifObject*);

} // end extern "C" - anything below declares its own linkage

static AlifMethodDef _alifRustRandomMethods_[] = {
	{"عشوائي", ALIF_CPPFUNCTION_CAST(alifRustRandom_random), METHOD_NOARGS},
	{"بذرة", ALIF_CPPFUNCTION_CAST(alifRustRandom_seed), METHOD_FASTCALL},
	{"اجلب_بتات_عشوائي", ALIF_CPPFUNCTION_CAST(alifRustRandom_getRandBits), METHOD_O},
	{nullptr, nullptr}
};

static AlifTypeSlot _alifRustRandomTypeSlots_[] = {
	{ALIF_TP_METHODS, _alifRustRandomMethods_},
	{ALIF_TP_NEW, (void*)alifType_genericNew},
	{ALIF_TP_INIT, (void*)alifRustRandom_init},
	{ALIF_TP_FREE, (void*)alifMem_objFree},
	{0, 0},
};

static AlifTypeSpec _alifRustRandomTypeSpec_ = {
	.name = "عشوائي.عشوائية",
	.basicsize = sizeof(RandomObject),
	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE,
	.slots = _alifRustRandomTypeSlots_,
};

static AlifModuleDefSlot _alifRustRandomSlots_[] = {
	{ALIF_MOD_EXEC, (void*)alifRustRandom_exec},
	{ALIF_MOD_MULTIPLE_INTERPRETERS, ALIF_MOD_PER_INTERPRETER_GIL_SUPPORTED},
	{ALIF_MOD_GIL, ALIF_MOD_GIL_NOT_USED},
	{0, nullptr}
};

static AlifModuleDef _alifRustRandomModule_ = {
	.base = ALIFMODULEDEF_HEAD_INIT,
	.name = "عشوائي",
	.size = sizeof(RustRandomState),
	.slots = _alifRustRandomSlots_,
};

extern "C" {

/* الوصول إلى حالة المولّد دون تكرار تخطيط الكائن في رست */
uint32_t* alifRustC_randomState(AlifObject* _self) {
	return ((RandomObject*)_self)->state;
}

int32_t* alifRustC_randomIndex(AlifObject* _self) {
	return &((RandomObject*)_self)->index;
}

/* الأقفال: تحتاج AlifCriticalSection على المكدس، فتبقى هنا */
AlifObject* alifRustC_randomWithLock(AlifObject* _self,
	AlifObject* (*_func)(AlifObject*)) {
	AlifObject* result{};
	ALIF_BEGIN_CRITICAL_SECTION(_self);
	result = _func(_self);
	ALIF_END_CRITICAL_SECTION();
	return result;
}

AlifObject* alifRustC_randomSeedWithLock(AlifObject* _self, AlifObject* _n,
	AlifObject* (*_func)(AlifObject*, AlifObject*)) {
	AlifObject* result{};
	ALIF_BEGIN_CRITICAL_SECTION(_self);
	result = _func(_self, _n);
	ALIF_END_CRITICAL_SECTION();
	return result;
}

AlifObject* alifRustC_randomBitsWithLock(AlifObject* _self, int32_t _k,
	AlifObject* (*_func)(AlifObject*, int32_t)) {
	AlifObject* result{};
	ALIF_BEGIN_CRITICAL_SECTION(_self);
	result = _func(_self, _k);
	ALIF_END_CRITICAL_SECTION();
	return result;
}

/* ---- النوع: الوصف والفحوص التي تحتاج تخطيط AlifTypeObject ---- */

AlifObject* alifRustC_randomTypeFromSpec(AlifObject* _module) {
	return alifType_fromModuleAndSpec(_module, &_alifRustRandomTypeSpec_, nullptr);
}

/* نفس فحص random_init: النوع نفسه أو صنف مشتق منه */
int alifRustC_randomTypeCheck(AlifObject* _self) {
	AlifObject* module = alifType_getModuleByDef(ALIF_TYPE(_self), &_alifRustRandomModule_);
	if (module == nullptr) {
		return 0;
	}
	RustRandomState* state = (RustRandomState*)_alifModule_getState(module);
	if (state == nullptr or state->randomType == nullptr) {
		return 0;
	}
	AlifTypeObject* type = (AlifTypeObject*)state->randomType;
	return (ALIF_IS_TYPE(_self, type) or ALIF_TYPE(_self)->init == type->init) ? 1 : 0;
}

/* اسم __مطلق__ على نوع الأعداد الصحيحة */
AlifObject* alifRustC_randomLongAbs(void) {
	AlifObject* zero = alifLong_fromLong(0);
	if (zero == nullptr) {
		return nullptr;
	}
	AlifObject* longType = alifObject_type(zero);
	ALIF_DECREF(zero);
	if (longType == nullptr) {
		return nullptr;
	}
	AlifObject* name = alifObject_getAttrString(longType, "__مطلق__");
	ALIF_DECREF(longType);
	return name;
}

}

ALIFMODINIT_FUNC alifInit__random(void) {
	return alifModuleDef_init(&_alifRustRandomModule_);
}
