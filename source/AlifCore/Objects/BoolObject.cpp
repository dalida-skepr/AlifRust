#include "alif.h"

#include "AlifCore_Long.h"
#include "AlifCore_ModSupport.h"
#include "AlifCore_Object.h"




extern "C" {
	AlifObject* alifRustBool_repr(AlifObject*);
	AlifObject* alifRustBool_fromLong(AlifUSizeT);
	AlifObject* alifRustBool_and(AlifObject*, AlifObject*);
	AlifObject* alifRustBool_or(AlifObject*, AlifObject*);
	AlifObject* alifRustBool_xor(AlifObject*, AlifObject*);
}


AlifObject* alifBool_fromLong(long _ok) { // 21
	// نُقلت إلى رست: اختيار المفرد فقط، بلا حجز.
	return alifRustBool_fromLong((AlifUSizeT)_ok);
}



static AlifObject* bool_vectorCall(AlifObject* _type, AlifObject* const* _args,
	AlifUSizeT _nargsf, AlifObject* _kwnames) { // 44
	long ok = 0;
	if (!_ALIFARG_NOKWNAMES("منطق", _kwnames)) {
		return nullptr;
	}

	AlifSizeT nargs = ALIFVECTORCALL_NARGS(_nargsf);
	if (!_ALIFARG_CHECKPOSITIONAL("منطق", nargs, 0, 1)) {
		return nullptr;
	}

	if (nargs) {
		ok = alifObject_isTrue(_args[0]);
		if (ok < 0) {
			return nullptr;
		}
	}
	return alifBool_fromLong(ok);
}

static AlifNumberMethods _boolAsNumber_ = { // 122
	//.invert = (UnaryFunc)bool_invert, // depricated
	.and_ = alifRustBool_and,
	.xor_ = alifRustBool_xor,
	.or_ = alifRustBool_or,
};

AlifTypeObject _alifBoolType_ = { // 171
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "منطق",
	.basicSize = offsetof(AlifLongObject, longValue.digit),
	.itemSize = sizeof(digit),
	.repr = alifRustBool_repr,
	.asNumber = &_boolAsNumber_,
	.flags = ALIF_TPFLAGS_DEFAULT,
	.base = &_alifLongType_,
	.vectorCall = bool_vectorCall,
};

AlifLongObject _alifFalseClass_ = { // 215
	ALIFOBJECT_HEAD_INIT(&_alifBoolType_),
	{
		.tag = ALIFLONG_FALSE_TAG,
		.digit = {0},
	}
};

AlifLongObject _alifTrueClass_ = { // 222
	ALIFOBJECT_HEAD_INIT(&_alifBoolType_),
	{
		.tag = ALIFLONG_TRUE_TAG,
		.digit = {1},
	}
};

extern "C" {
	// المفردات والنوع، تُقرأ من رست بدل نسخها: عنوان واحد لكل كائن.
	void* alifRustC_bool_trueObj() { return (void*)ALIF_TRUE; }
	void* alifRustC_bool_falseObj() { return (void*)ALIF_FALSE; }
	void* alifRustC_bool_strTrue() { return (void*)&ALIF_STR(True); }
	void* alifRustC_bool_strFalse() { return (void*)&ALIF_STR(False); }
	void* alifRustC_bool_type() { return (void*)&_alifBoolType_; }
	// عند وجود معامل ليس منطقًا، الجواب لنوع الطول: جسر واحد بثلاث عمليات بدل ثلاثة.
	void* alifRustC_bool_longOp(void* _a, void* _b, AlifIntT _op) {
		if (_op == 0) return _alifLongType_.asNumber->and_((AlifObject*)_a, (AlifObject*)_b);
		if (_op == 1) return _alifLongType_.asNumber->or_((AlifObject*)_a, (AlifObject*)_b);
		return _alifLongType_.asNumber->xor_((AlifObject*)_a, (AlifObject*)_b);
	}
}
