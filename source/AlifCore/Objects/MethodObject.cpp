#include "alif.h"

#include "AlifCore_Call.h"
#include "AlifCore_Eval.h"
#include "AlifCore_Object.h"
#include "AlifCore_Errors.h"
#include "AlifCore_State.h"




static AlifObject* cfunction_vectorCallFastCall(AlifObject*,
	AlifObject* const*, AlifUSizeT, AlifObject*); // 18

static AlifObject* cfunction_vectorCallFastCallKeywords(AlifObject*,
	AlifObject* const*, AlifUSizeT, AlifObject*); // 20

static AlifObject* cfunction_vectorCallFastCallKeyWordsMethod(AlifObject*,
	AlifObject* const*, AlifUSizeT, AlifObject*); // 22

static AlifObject* cfunction_vectorCallNoArgs(AlifObject*,
	AlifObject* const*, AlifUSizeT, AlifObject*); // 24

static AlifObject* cfunction_vectorCallO(AlifObject*,
	AlifObject* const*, AlifUSizeT, AlifObject*); // 26

static AlifObject* cfunction_call(AlifObject*,
	AlifObject*, AlifObject*); // 28





extern "C" {
	AlifObject* alifRustMethod_new(void*, void*, void*, void*);
}

AlifObject* alifCPPMethod_new(AlifMethodDef* _ml,
	AlifObject* _self, AlifObject* _module, AlifTypeObject* _cls) { // 44
	// نُقلت إلى رست: اختيار نقطة الاستدعاء من الأعلام، وكائنان، وأربعة حقول.
	return alifRustMethod_new((void*)_ml, (void*)_self, (void*)_module, (void*)_cls);
}





static AlifObject* meth_get_qualname__(AlifObject* _self, void* _closure) { // 217
	AlifCPPFunctionObject* m = ALIFCPPFUNCTIONOBJECT_CAST(_self);
	if (m->self == nullptr or ALIFMODULE_CHECK(m->self)) {
		return alifUStr_fromString(m->ml_->name);
	}

	AlifObject* type = ALIFTYPE_CHECK(m->self) ? m->self : (AlifObject*)ALIF_TYPE(m->self);

	AlifObject* typeQualname = alifObject_getAttr(type, &ALIF_STR(__qualname__));
	if (typeQualname == nullptr)
		return nullptr;

	if (!ALIFUSTR_CHECK(typeQualname)) {
		alifErr_setString(_alifExcTypeError_, "<method>.__class__."
			"__اسم_مميز__ is not a unicode object");
		ALIF_XDECREF(typeQualname);
		return nullptr;
	}

	AlifObject* res = alifUStr_fromFormat("%S.%s", typeQualname, m->ml_->name);
	ALIF_DECREF(typeQualname);
	return res;
}


static AlifGetSetDef _methGetSets_[] = { // 273
	//{"__اسم__", meth_get_name__, nullptr, nullptr},
	{"__اسم_مميز__", meth_get_qualname__, nullptr, nullptr},
	//{"__self__", meth_get_self__, nullptr, nullptr},
	{0}
};



AlifTypeObject _alifCPPFunctionType_ = { // 332
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "دالة_او_صفة_مضمنة",
	.basicSize = sizeof(AlifCPPFunctionObject),
	.vectorCallOffset = offsetof(AlifCPPFunctionObject, vectorCall),
	.call = cfunction_call,
	.getAttro = alifObject_genericGetAttr,
	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_HAVE_GC |
	ALIF_TPFLAGS_HAVE_VECTORCALL,
	.weakListOffset = offsetof(AlifCPPFunctionObject, weakRefList),
	.getSet = _methGetSets_,
};



AlifTypeObject _alifCPPMethodType_ = { // 368
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "صفة_مضمنة",
	.basicSize = sizeof(AlifCPPMethodObject),
	.base = &_alifCPPFunctionType_,
};


static inline AlifIntT cfunction_checkKWArgs(AlifThread* tstate,
	AlifObject* func, AlifObject* kwnames) { // 382
	if (kwnames and ALIFTUPLE_GET_SIZE(kwnames)) {
		AlifObject* funcstr = _alifObject_functionStr(func);
		if (funcstr != nullptr) {
			//_alifErr_format(tstate, _alifExcTypeError_,
			//	"%U takes no keyword arguments", funcstr);
			ALIF_DECREF(funcstr);
		}
		return -1;
	}
	return 0;
}



typedef void (*FuncPtr)(void);

static inline FuncPtr cfunction_enterCall(AlifThread* _thread, AlifObject* _func) { // 401
	if (_alif_enterRecursiveCallThread(_thread, " while calling a Alif object")) {
		return nullptr;
	}
	return (FuncPtr)ALIFCPPFUNCTION_GET_FUNCTION(_func);
}


static AlifObject* cfunction_vectorCallFastCall(AlifObject* _func,
	AlifObject* const* _args, AlifUSizeT _nargsf, AlifObject* _kwnames) { // 411
	AlifThread* thread = _alifThread_get();
	if (cfunction_checkKWArgs(thread, _func, _kwnames)) {
		return nullptr;
	}
	AlifSizeT nargs = ALIFVECTORCALL_NARGS(_nargsf);
	AlifCPPFunctionFast meth = (AlifCPPFunctionFast)
		cfunction_enterCall(thread, _func);
	if (meth == nullptr) {
		return nullptr;
	}
	AlifObject* result = meth(ALIFCPPFUNCTION_GET_SELF(_func), _args, nargs);
	_alif_leaveRecursiveCallThread(thread);
	return result;
}



static AlifObject* cfunction_vectorCallFastCallKeywords(AlifObject* _func,
	AlifObject* const* _args, AlifUSizeT _nargsf, AlifObject* _kwnames) { // 430
	AlifThread* tstate = _alifThread_get();
	AlifSizeT nargs = ALIFVECTORCALL_NARGS(_nargsf);
	AlifCPPFunctionFastWithKeywords meth = (AlifCPPFunctionFastWithKeywords)
		cfunction_enterCall(tstate, _func);
	if (meth == nullptr) {
		return nullptr;
	}
	AlifObject* result = meth(ALIFCPPFUNCTION_GET_SELF(_func), _args, nargs, _kwnames);
	_alif_leaveRecursiveCallThread(tstate);
	return result;
}


static AlifObject* cfunction_vectorCallFastCallKeyWordsMethod(AlifObject* _func,
	AlifObject* const* _args, AlifUSizeT _nargsf, AlifObject* _kwnames) { // 446
	AlifThread* thread = _alifThread_get();
	AlifTypeObject* cls = ALIFCPPFUNCTION_GET_CLASS(_func);
	AlifSizeT nargs = ALIFVECTORCALL_NARGS(_nargsf);
	AlifCPPMethod meth = (AlifCPPMethod)cfunction_enterCall(thread, _func);
	if (meth == nullptr) {
		return nullptr;
	}
	AlifObject* result = meth(ALIFCPPFUNCTION_GET_SELF(_func), cls, _args, nargs, _kwnames);
	_alif_leaveRecursiveCallThread(thread);
	return result;
}


static AlifObject* cfunction_vectorCallNoArgs(AlifObject* _func,
	AlifObject* const* _args, AlifUSizeT _nargsf, AlifObject* _kwnames) { // 462
	AlifThread* thread = _alifThread_get();
	if (cfunction_checkKWArgs(thread, _func, _kwnames)) {
		return nullptr;
	}
	AlifSizeT nargs = ALIFVECTORCALL_NARGS(_nargsf);
	if (nargs != 0) {
		AlifObject* funcstr = _alifObject_functionStr(_func);
		if (funcstr != nullptr) {
			//_alifErr_format(thread, _alifExcTypeError_,
			//	"%U takes no arguments (%zd given)", funcstr, nargs);
			//ALIF_DECREF(funcstr);
		}
		return nullptr;
	}
	AlifCPPFunction meth = (AlifCPPFunction)cfunction_enterCall(thread, _func);
	if (meth == nullptr) {
		return nullptr;
	}
	AlifObject* result = ALIFCPPFUNCTION_TRAMPOLINECALL(
		meth, ALIFCPPFUNCTION_GET_SELF(_func), nullptr);
	_alif_leaveRecursiveCallThread(thread);
	return result;
}




static AlifObject* cfunction_vectorCallO(AlifObject* _func, AlifObject* const* _args,
	AlifUSizeT _nargsf, AlifObject* _kwnames) { // 490
	AlifThread* thread = _alifThread_get();
	if (cfunction_checkKWArgs(thread, _func, _kwnames)) {
		return nullptr;
	}
	AlifSizeT nargs = ALIFVECTORCALL_NARGS(_nargsf);
	if (nargs != 1) {
		AlifObject* funcstr = _alifObject_functionStr(_func);
		if (funcstr != nullptr) {
			_alifErr_format(thread, _alifExcTypeError_,
				"%U تستهلك فقط معامل واحد (تم تمرير %zd)", funcstr, nargs);
			ALIF_DECREF(funcstr);
		}
		return nullptr;
	}
	AlifCPPFunction meth = (AlifCPPFunction)cfunction_enterCall(thread, _func);
	if (meth == nullptr) {
		return nullptr;
	}
	AlifObject* result = ALIFCPPFUNCTION_TRAMPOLINECALL(
		meth, ALIFCPPFUNCTION_GET_SELF(_func), _args[0]);
	_alif_leaveRecursiveCallThread(thread);
	return result;
}





static AlifObject* cfunction_call(AlifObject* func,
	AlifObject* args, AlifObject* kwargs) { // 530
	AlifThread* tstate = _alifThread_get();

	AlifIntT flags = ALIFCPPFUNCTION_GET_FLAGS(func);
	if (!(flags & METHOD_VARARGS)) {
		return alifVectorCall_call(func, args, kwargs);
	}

	AlifCPPFunction meth = ALIFCPPFUNCTION_GET_FUNCTION(func);
	AlifObject* self = ALIFCPPFUNCTION_GET_SELF(func);

	AlifObject* result{};
	if (flags & METHOD_KEYWORDS) {
		result = ALIFCPPFUNCTIONWITHKEYWORDS_TRAMPOLINECALL(
			(*(AlifCPPFunctionWithKeywords)(void(*)(void))meth),
			self, args, kwargs);
	}
	else {
		if (kwargs != nullptr and ALIFDICT_GET_SIZE(kwargs) != 0) {
			//_alifErr_format(tstate, _alifExcTypeError_,
			//	"%.200s() takes no keyword arguments",
			//	((AlifCPPFunctionObject*)func)->ml_->name);
			return nullptr;
		}
		result = ALIFCPPFUNCTION_TRAMPOLINECALL(meth, self, args);
	}
	return _alif_checkFunctionResult(tstate, func, result, nullptr);
}

extern "C" {
	// الحجز يبقى هنا (المخصِّص مقفول)، والعناوين الخمسة لنقاط الاستدعاء تبقى هنا أيضًا:
	// نسخها في رست يعطي كل دالة عنوانين. الباقي - الأعلام والحقول - يُقرأ ويُكتب بالمرآة.
	void* alifRustC_meth_gcNew(AlifIntT _isMethod) {
		if (_isMethod) {
			return (void*)ALIFOBJECT_GC_NEW(AlifCPPMethodObject, &_alifCPPMethodType_);
		}
		return (void*)ALIFOBJECT_GC_NEW(AlifCPPFunctionObject, &_alifCPPFunctionType_);
	}

	void* alifRustC_meth_vectorCall(AlifIntT _which) {
		switch (_which) {
		case 0: return nullptr;
		case 1: return (void*)cfunction_vectorCallFastCall;
		case 2: return (void*)cfunction_vectorCallFastCallKeywords;
		case 3: return (void*)cfunction_vectorCallNoArgs;
		case 4: return (void*)cfunction_vectorCallO;
		case 5: return (void*)cfunction_vectorCallFastCallKeyWordsMethod;
		}
		return nullptr;
	}

	void alifRustC_meth_systemError(AlifIntT _which, const char* _name) {
		switch (_which) {
		case 0:
			alifErr_format(_alifExcSystemError_,
				"الدالة %s(): استدعاء أعلام غير مناسب", _name);
			break;
		case 1:
			alifErr_setString(_alifExcSystemError_,
				"محاولة إنشاء AlifCPPMethod مع METHOD_METHOD "
				"علم وليس صنف");
			break;
		default:
			alifErr_setString(_alifExcSystemError_,
				"محاولة إنشاء AlifCPPFunction مع صنف "
				"ولكن ليس علم METHOD_METHOD");
			break;
		}
	}

	void alifRustC_meth_layout(AlifUSizeT* _out) {
		_out[0] = sizeof(AlifMethodDef);
		_out[1] = offsetof(AlifMethodDef, name);
		_out[2] = offsetof(AlifMethodDef, flags);
		_out[3] = sizeof(AlifCPPFunctionObject);
		_out[4] = offsetof(AlifCPPFunctionObject, ml_);
		_out[5] = offsetof(AlifCPPFunctionObject, self);
		_out[6] = offsetof(AlifCPPFunctionObject, module_);
		_out[7] = offsetof(AlifCPPFunctionObject, weakRefList);
		_out[8] = offsetof(AlifCPPFunctionObject, vectorCall);
		_out[9] = sizeof(AlifCPPMethodObject);
		_out[10] = offsetof(AlifCPPMethodObject, func);
		_out[11] = offsetof(AlifCPPMethodObject, class_);
		_out[12] = sizeof(AlifObject);
		_out[13] = offsetof(AlifObject, type);
		_out[14] = 0;
		_out[15] = 0;
		_out[16] = 0;
	}
}
