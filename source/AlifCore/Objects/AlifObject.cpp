#include "alif.h"

#include "AlifCore_BiaseRefCount.h"
#include "AlifCore_Call.h"
#include "AlifCore_Eval.h"
#include "AlifCore_CriticalSection.h"
#include "AlifCore_Dict.h"
#include "AlifCore_FloatObject.h"
#include "AlifCore_FreeList.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_HashTable.h"
#include "AlifCore_Object.h"
#include "AlifCore_ObjectState.h"
#include "AlifCore_Long.h"
#include "AlifCore_Optimizer.h"
#include "AlifCore_Memory.h"
#include "AlifCore_State.h"
#include "AlifCore_TypeObject.h"
#include "AlifCore_UStrObject.h"
#include "AlifCore_Errors.h" //* delete
#include "AlifCore_AST.h"




// Bodies of this set live in rust-port/objects/src/lib.rs; each is a forwarder now.
// benchmarks/eval/alifobject-init-checklist.md is the contract, including the type
// reference count that no program in this corpus can observe.
extern "C" {
	AlifObject* alifRustObjects_objectInit(AlifObject*, AlifTypeObject*);
	AlifVarObject* alifRustObjects_objectInitVar(AlifVarObject*, AlifTypeObject*, AlifSizeT);
	AlifObject* alifRustObjects_objectNew(AlifTypeObject*);
	void alifRustObjects_newReference(AlifObject*);
	AlifSizeT alifRustObjects_objectHash(AlifObject*);
	AlifObject* alifRustObjects_objectRepr(AlifObject*);
	AlifObject* alifRustObjects_objectStr(AlifObject*);
}

void alif_decRefSharedDebug(AlifObject* _obj,
	const char* _filename, AlifIntT _lineno) { // 322
	AlifIntT shouldQueue;

	AlifSizeT newShared;
	AlifSizeT shared = alifAtomic_loadSizeRelaxed(&_obj->refShared);
	do {
		shouldQueue = (shared == 0 or shared == ALIF_REF_MAYBE_WEAKREF);

		if (shouldQueue) {
			newShared = ALIF_REF_QUEUED;
		}
		else {
			newShared = shared - (1 << ALIF_REF_SHARED_SHIFT);
		}

	}
	while (!alifAtomic_compareExchangeSize(&_obj->refShared,
		&shared, newShared));

	if (shouldQueue) {
		alifBRC_queueObject(_obj);
	}
	else if (newShared == ALIF_REF_MERGED) {
		// refcount is zero AND merged
		alif_dealloc(_obj);
	}
}



void alif_decRefShared(AlifObject* _o) { // 368
	alif_decRefSharedDebug(_o, nullptr, 0);
}


void alif_mergeZeroLocalRefcount(AlifObject* _op) { // 374

	AlifSizeT shared = alifAtomic_loadSizeAcquire(&_op->refShared);
	if (shared == 0) {
		alif_dealloc(_op);
		return;
	}

	alifAtomic_storeUintptrRelaxed(&_op->threadID, 0);

	AlifSizeT newShared{};
	do {
		newShared = (shared & ~ALIFREF_SHARED_FLAG_MASK) | ALIF_REF_MERGED;
	}
	while (!alifAtomic_compareExchangeSize(&_op->refShared,
		&shared, newShared));

	if (newShared == ALIF_REF_MERGED) {
		alif_dealloc(_op);
	}
}

AlifObject* alifObject_init(AlifObject* _op, AlifTypeObject* _tp) {
	// شوّاظ إلى alifRustObjects_objectInit (رست).
	return alifRustObjects_objectInit(_op, _tp);
}

AlifVarObject* alifObject_initVar(AlifVarObject* _op,
	AlifTypeObject* _tp, AlifSizeT _size) {
	// شوّاظ إلى alifRustObjects_objectInitVar (رست).
	return alifRustObjects_objectInitVar(_op, _tp, _size);
}


AlifObject* alifObject_new(AlifTypeObject* _tp) {
	// شوّاظ إلى alifRustObjects_objectNew (رست).
	return alifRustObjects_objectNew(_tp);
}


void alifObject_callFinalizer(AlifObject* _self) { // 483
	AlifTypeObject* tp = ALIF_TYPE(_self);

	if (tp->finalize == nullptr)
		return;
	if (ALIFTYPE_IS_GC(tp) and _alifGC_finalized(_self))
		return;

	tp->finalize(_self);
	if (ALIFTYPE_IS_GC(tp)) {
		_alifGC_setFinalized(_self);
	}
}


AlifIntT alifObject_callFinalizerFromDealloc(AlifObject* _self) { // 500
	if (ALIF_REFCNT(_self) != 0) {
	}

	ALIF_SET_REFCNT(_self, 1);

	alifObject_callFinalizer(_self);


	ALIF_SET_REFCNT(_self, ALIF_REFCNT(_self) - 1);
	if (ALIF_REFCNT(_self) == 0) {
		return 0;         /* this is the normal path out */
	}

	//_alif_resurrectReference(self);

	return -1;
}

AlifIntT alifObject_print(AlifObject* op, FILE* fp, AlifIntT flags) { // 535
	AlifIntT ret = 0;
	AlifIntT write_error = 0;
	//if (alifErr_checkSignals())
	//	return -1;
#ifdef USE_STACKCHECK
	if (alifOS_checkStack()) {
		alifErr_setString(_alifExcMemoryError_, "stack overflow");
		return -1;
	}
#endif
	clearerr(fp); /* Clear any previous error condition */
	if (op == nullptr) {
		ALIF_BEGIN_ALLOW_THREADS
			fprintf(fp, "<nil>");
		ALIF_END_ALLOW_THREADS
	}
	else {
		if (ALIF_REFCNT(op) <= 0) {
			ALIF_BEGIN_ALLOW_THREADS
				fprintf(fp, "<مرجع_رقم %zd في %p>", ALIF_REFCNT(op), (void*)op);
			ALIF_END_ALLOW_THREADS
		}
		else {
			AlifObject* s{};
			if (flags & ALIF_PRINT_RAW)
				s = alifObject_str(op);
			else
				s = alifObject_repr(op);
			if (s == nullptr) {
				ret = -1;
			}
			else {
				const char* t{};
				AlifSizeT len{};
				t = alifUStr_asUTF8AndSize(s, &len);
				if (t == nullptr) {
					ret = -1;
				}
				else {
					if (fwrite(t, 1, len, fp) != (AlifUSizeT)len) {
						write_error = 1;
					}
				}
				ALIF_DECREF(s);
			}
		}
	}
	if (ret == 0) {
		if (write_error or ferror(fp)) {
			//alifErr_setFromErrno(_alifExcOSError_);
			clearerr(fp);
			ret = -1;
		}
	}
	return ret;
}


AlifObject* alifObject_repr(AlifObject* _v) {
	// شوّاظ إلى alifRustObjects_objectRepr (رست).
	return alifRustObjects_objectRepr(_v);
}

AlifObject* alifObject_str(AlifObject* _v) {
	// شوّاظ إلى alifRustObjects_objectStr (رست).
	return alifRustObjects_objectStr(_v);
}

AlifObject* _alifObject_functionStr(AlifObject* _x) { // 886
	AlifObject* qualname{};
	AlifIntT ret = alifObject_getOptionalAttr(_x, &ALIF_STR(__qualname__), &qualname);
	if (qualname == nullptr) {
		if (ret < 0) {
			return nullptr;
		}
		return alifObject_str(_x);
	}
	AlifObject* module{};
	AlifObject* result = nullptr;
	ret = alifObject_getOptionalAttr(_x, &ALIF_STR(__module__), &module);
	if (module != nullptr and module != ALIF_NONE) {
		ret = alifObject_richCompareBool(module, &ALIF_STR(Builtins), ALIF_NE);
		if (ret < 0) {
			// error
			goto done;
		}
		if (ret > 0) {
			result = alifUStr_fromFormat("%S.%S()", module, qualname);
			goto done;
		}
	}
	else if (ret < 0) {
		goto done;
	}
	result = alifUStr_fromFormat("%S()", qualname);
done:
	ALIF_DECREF(qualname);
	ALIF_XDECREF(module);
	return result;
}




AlifIntT _alifSwappedOp_[] = { ALIF_GT, ALIF_GE, ALIF_EQ, ALIF_NE, ALIF_LT, ALIF_LE }; // 953

static const char* const _opStrings_[] = { "<", "<=", "==", "!=", ">", ">=" }; // 955

static AlifObject* do_richCompare(AlifThread* _thread,
	AlifObject* _v, AlifObject* _w, AlifIntT _op) { // 959
	RichCmpFunc f_{};
	AlifObject* res_{};
	AlifIntT checkedReverseOp = 0;

	if (!ALIF_IS_TYPE(_v, ALIF_TYPE(_w)) and
		alifType_isSubType(ALIF_TYPE(_w), ALIF_TYPE(_v)) and
		(f_ = ALIF_TYPE(_w)->richCompare) != nullptr) {
		checkedReverseOp = 1;
		res_ = (*f_)(_w, _v, _alifSwappedOp_[_op]);
		if (res_ != ALIF_NOTIMPLEMENTED)
			return res_;
		ALIF_DECREF(res_);
	}
	if ((f_ = ALIF_TYPE(_v)->richCompare) != nullptr) {
		res_ = (*f_)(_v, _w, _op);
		if (res_ != ALIF_NOTIMPLEMENTED)
			return res_;
		ALIF_DECREF(res_);
	}
	if (!checkedReverseOp and (f_ = ALIF_TYPE(_w)->richCompare) != nullptr) {
		res_ = (*f_)(_w, _v, _alifSwappedOp_[_op]);
		if (res_ != ALIF_NOTIMPLEMENTED)
			return res_;
		ALIF_DECREF(res_);
	}

	switch (_op) {
	case ALIF_EQ:
		res_ = (_v == _w) ? ALIF_TRUE : ALIF_FALSE;
		break;
	case ALIF_NE:
		res_ = (_v != _w) ? ALIF_TRUE : ALIF_FALSE;
		break;
	default:
		_alifErr_format(_thread, _alifExcTypeError_,
			"'%s' ليس مدعوم بين حالات من '%.100s' و '%.100s'",
			_opStrings_[_op],
			ALIF_TYPE(_v)->name, ALIF_TYPE(_w)->name);
		return nullptr;
	}
	return ALIF_NEWREF(res_);
}

AlifObject* alifObject_richCompare(AlifObject* _v, AlifObject* _w, AlifIntT _op) { // 1011
	AlifThread* thread = _alifThread_get();

	if (_v == nullptr or _w == nullptr) {
		//if (!alifErr_occurred(thread)) {
		//	ALIFERR_BADINTERNALCALLl();
		//}
		return nullptr;
	}
	if (_alif_enterRecursiveCallThread(thread, " في المقارنة")) {
		return nullptr;
	}
	AlifObject* res_ = do_richCompare(thread, _v, _w, _op);

	_alif_leaveRecursiveCallThread(thread);
	return res_;
}


AlifIntT alifObject_richCompareBool(AlifObject* _v,
	AlifObject* _w, AlifIntT _op) { // 1033
	AlifObject* res_{};
	AlifIntT ok_{};
	if (_v == _w) {
		if (_op == ALIF_EQ)
			return 1;
		else if (_op == ALIF_NE)
			return 0;
	}

	res_ = alifObject_richCompare(_v, _w, _op);
	if (res_ == nullptr)
		return -1;
	if (ALIFBOOL_CHECK(res_))
		ok_ = (res_ == ALIF_TRUE);
	else
		ok_ = alifObject_isTrue(res_);
	ALIF_DECREF(res_);
	return ok_;
}

AlifHashT alifObject_hashNotImplemented(AlifObject* _v) { // 1059
	alifErr_format(_alifExcTypeError_, "نوع غير قابل للترميز التجزيئي: '%.200s'",
		ALIF_TYPE(_v)->name);
	return -1;
}

AlifHashT alifObject_hash(AlifObject* _v) {
	// شوّاظ إلى alifRustObjects_objectHash (رست).
	return alifRustObjects_objectHash(_v);
}

AlifObject* alifObject_getAttrString(AlifObject* _v, const char* _name) { // 1088
	AlifObject* w_{}, * res_{};

	if (ALIF_TYPE(_v)->getAttr != nullptr)
		return (*ALIF_TYPE(_v)->getAttr)(_v, (char*)_name);
	w_ = alifUStr_fromString(_name);
	if (w_ == nullptr)
		return nullptr;
	res_ = alifObject_getAttr(_v, w_);
	ALIF_DECREF(w_);
	return res_;
}


AlifIntT alifObject_setAttrString(AlifObject* _v,
	const char* _name, AlifObject* _w) { // 1126
	AlifObject* s_{};
	AlifIntT res_{};

	if (ALIF_TYPE(_v)->setAttr != nullptr)
		return (*ALIF_TYPE(_v)->setAttr)(_v, (char*)_name, _w);
	s_ = alifUStr_internFromString(_name);
	if (s_ == nullptr) return -1;
	res_ = alifObject_setAttr(_v, s_, _w);
	ALIF_XDECREF(s_);
	return res_;
}

AlifIntT _alifObject_setAttributeErrorContext(AlifObject* _v, AlifObject* _name) { // 1177
	if (!alifErr_exceptionMatches(_alifExcAttributeError_)) {
		return 0;
	}
	AlifObject* exc = alifErr_getRaisedException();
	if (!alifErr_givenExceptionMatches(exc, _alifExcAttributeError_)) {
		goto restore;
	}
	AlifAttributeErrorObject* theExc; theExc = (AlifAttributeErrorObject*)exc;
	if (theExc->name or theExc->obj) {
		goto restore;
	}
	if (alifObject_setAttr(exc, &ALIF_STR(Name), _name) or
		alifObject_setAttr(exc, &ALIF_STR(Obj), _v)) {
		return 1;
	}
restore:
	alifErr_setRaisedException(exc);
	return 0;
}

AlifObject* alifObject_getAttr(AlifObject* _v, AlifObject* _name) { // 1204
	AlifTypeObject* tp_ = ALIF_TYPE(_v);
	if (!ALIFUSTR_CHECK(_name)) {
		alifErr_format(_alifExcTypeError_,
			"اسم الصفة يجب أن يكون نص, وليس '%.200s'",
			ALIF_TYPE(_name)->name);
		return nullptr;
	}

	AlifObject* result = nullptr;
	if (tp_->getAttro != nullptr) {
		result = (*tp_->getAttro)(_v, _name);
	}
	else if (tp_->getAttr != nullptr) {
		const char* nameStr = alifUStr_asUTF8(_name);
		if (nameStr == nullptr) {
			return nullptr;
		}
		result = (*tp_->getAttr)(_v, (char*)nameStr);
	}
	else {
		alifErr_format(_alifExcAttributeError_,
			"الكائن '%.100s' لا يملك هذه الصفة '%U'",
			tp_->name, _name);
	}

	if (result == nullptr) {
		_alifObject_setAttributeErrorContext(_v, _name);
	}
	return result;
}

AlifIntT alifObject_getOptionalAttr(AlifObject* _v,
	AlifObject* _name, AlifObject** _result) { // 1238
	AlifTypeObject* tp_ = ALIF_TYPE(_v);

	if (!ALIFUSTR_CHECK(_name)) {
		alifErr_format(_alifExcTypeError_,
			"اسم الصفة يجب أن يكون نص, وليس '%.200s'",
			ALIF_TYPE(_name)->name);
		*_result = nullptr;
		return -1;
	}

	if (tp_->getAttro == alifObject_genericGetAttr) {
		*_result = _alifObject_genericGetAttrWithDict(_v, _name, nullptr, 1);
		if (*_result != nullptr) {
			return 1;
		}
		if (alifErr_occurred()) {
			return -1;
		}
		return 0;
	}
	if (tp_->getAttro == _alifType_getAttro) {
		AlifIntT suppressMissingAttributeException = 0;
		*_result = _alifType_getAttroImpl((AlifTypeObject*)_v, _name, &suppressMissingAttributeException);
		if (suppressMissingAttributeException) {
			return 0;
		}
	}
	else if (tp_->getAttro == (GetAttroFunc)alifModule_getAttro) {
		*_result = alifModule_getAttroImpl((AlifModuleObject*)_v, _name, 1);
		if (*_result != nullptr) {
			return 1;
		}
		if (alifErr_occurred()) {
			return -1;
		}
		return 0;
	}
	else if (tp_->getAttro != nullptr) {
		*_result = (*tp_->getAttro)(_v, _name);
	}
	else if (tp_->getAttr != nullptr) {
		const char* nameStr = alifUStr_asUTF8(_name);
		if (nameStr == nullptr) {
			*_result = nullptr;
			return -1;
		}
		*_result = (*tp_->getAttr)(_v, (char*)nameStr);
	}
	else {
		*_result = nullptr;
		return 0;
	}

	if (*_result != nullptr) {
		return 1;
	}
	if (!alifErr_exceptionMatches(_alifExcAttributeError_)) {
		return -1;
	}
	alifErr_clear();
	return 0;
}


AlifIntT alifObject_hasAttrWithError(AlifObject* _obj, AlifObject* _name) { // 1330
	AlifObject* res{};
	AlifIntT rc = alifObject_getOptionalAttr(_obj, _name, &res);
	ALIF_XDECREF(res);
	return rc;
}


AlifIntT alifObject_setAttr(AlifObject* _v,
	AlifObject* _name, AlifObject* _value) { // 1354
	AlifTypeObject* tp_ = ALIF_TYPE(_v);
	AlifIntT err{};

	if (!ALIFUSTR_CHECK(_name)) {
		alifErr_format(_alifExcTypeError_,
			"اسم الصفة يجب أن يكون نص, وليس '%.200s'",
			ALIF_TYPE(_name)->name);
		return -1;
	}
	ALIF_INCREF(_name);

	AlifInterpreter* interp = _alifInterpreter_get();
	_alifUStr_internMortal(interp, &_name);
	if (tp_->setAttro != nullptr) {
		err = (*tp_->setAttro)(_v, _name, _value);
		ALIF_DECREF(_name);
		return err;
	}
	if (tp_->setAttr != nullptr) {
		const char* nameStr = alifUStr_asUTF8(_name);
		if (nameStr == nullptr) {
			ALIF_DECREF(_name);
			return -1;
		}
		err = (*tp_->setAttr)(_v, (char*)nameStr, _value);
		ALIF_DECREF(_name);
		return err;
	}
	ALIF_DECREF(_name);
	if (tp_->getAttr == nullptr and tp_->getAttro == nullptr) {
		alifErr_format(_alifExcTypeError_,
			"'%.100s' كائن لا يملك الخواص "
			"(%s .%U)", tp_->name,
			_value == nullptr ? "احذف" : "اسناد إلى", _name);
	}
	else {
		alifErr_format(_alifExcTypeError_,
			"'%.100s' كائن يملك خواص للقراءة فقط "
			"(%s .%U)", tp_->name,
			_value == nullptr ? "احذف" : "اسناد إلى", _name);
	}
	return -1;
}

AlifIntT alifObject_delAttr(AlifObject* _v, AlifObject* _name) { // 1404
	return alifObject_setAttr(_v, _name, nullptr);
}


AlifObject** _alifObject_computedDictPointer(AlifObject* _obj) { // 1409
	AlifTypeObject* tp = ALIF_TYPE(_obj);

	AlifSizeT dictOffset = tp->dictOffset;
	if (dictOffset == 0) {
		return nullptr;
	}

	if (dictOffset < 0) {
		AlifSizeT tsize = ALIF_SIZE(_obj);
		if (tsize < 0) {
			tsize = -tsize;
		}
		AlifUSizeT size = alifObject_varSize(tp, tsize);
		dictOffset += (AlifSizeT)size;
	}
	return (AlifObject**)((char*)_obj + dictOffset);
}

AlifObject** _alifObject_getDictPtr(AlifObject* _obj) { // 1483
	if ((ALIF_TYPE(_obj)->flags & ALIF_TPFLAGS_MANAGED_DICT) == 0) {
		return _alifObject_computedDictPointer(_obj);
	}
	AlifDictObject* dict = _alifObject_getManagedDict(_obj);
	if (dict == nullptr and ALIF_TYPE(_obj)->flags & ALIF_TPFLAGS_INLINE_VALUES) {
		dict = _alifObject_materializeManagedDict(_obj);
		if (dict == nullptr) {
			alifErr_clear();
			return nullptr;
		}
	}
	return (AlifObject**)&_alifObject_managedDictPointer(_obj)->dict;
}

AlifObject* alifObject_selfIter(AlifObject* _obj) { // 1461
	return ALIF_NEWREF(_obj);
}

AlifObject* _alifObject_nextNotImplemented(AlifObject* _self) { // 1472
	alifErr_format(_alifExcTypeError_,
		"الكائن '%.200s' غير قابل للتكرار",
		ALIF_TYPE(_self)->name);
	return nullptr;
}


AlifIntT _alifObject_getMethod(AlifObject* _obj,
	AlifObject* _name, AlifObject** _method) { // 1492
	AlifIntT meth_found = 0;

	AlifTypeObject* tp = ALIF_TYPE(_obj);
	if (!alifType_isReady(tp)) {
		if (alifType_ready(tp) < 0) {
			return 0;
		}
	}

	if (tp->getAttro != alifObject_genericGetAttr or !ALIFUSTR_CHECKEXACT(_name)) {
		*_method = alifObject_getAttr(_obj, _name);
		return 0;
	}

	AlifObject* descr = _alifType_lookupRef(tp, _name);
	DescrGetFunc f = nullptr;
	if (descr != nullptr) {
		if (_alifType_hasFeature(ALIF_TYPE(descr), ALIF_TPFLAGS_METHOD_DESCRIPTOR)) {
			meth_found = 1;
		}
		else {
			f = ALIF_TYPE(descr)->descrGet;
			if (f != nullptr and alifDescr_isData(descr)) {
				*_method = f(descr, _obj, (AlifObject*)ALIF_TYPE(_obj));
				ALIF_DECREF(descr);
				return 0;
			}
		}
	}
	AlifObject* dict{}, * attr{};
	if ((tp->flags & ALIF_TPFLAGS_INLINE_VALUES) and
		alifObject_tryGetInstanceAttribute(_obj, _name, &attr)) {
		if (attr != nullptr) {
			*_method = attr;
			ALIF_XDECREF(descr);
			return 0;
		}
		dict = nullptr;
	}
	else if ((tp->flags & ALIF_TPFLAGS_MANAGED_DICT)) {
		dict = (AlifObject*)_alifObject_getManagedDict(_obj);
	}
	else {
		AlifObject** dictptr = _alifObject_computedDictPointer(_obj);
		if (dictptr != nullptr) {
			dict = *dictptr;
		}
		else {
			dict = nullptr;
		}
	}
	if (dict != nullptr) {
		ALIF_INCREF(dict);
		if (alifDict_getItemRef(dict, _name, _method) != 0) {
			// found or error
			ALIF_DECREF(dict);
			ALIF_XDECREF(descr);
			return 0;
		}
		// not found
		ALIF_DECREF(dict);
	}

	if (meth_found) {
		*_method = descr;
		return 1;
	}

	if (f != nullptr) {
		*_method = f(descr, _obj, (AlifObject*)ALIF_TYPE(_obj));
		ALIF_DECREF(descr);
		return 0;
	}

	if (descr != nullptr) {
		*_method = descr;
		return 0;
	}

	alifErr_format(_alifExcAttributeError_,
		"الكائن '%.100s' لا يملك هذه الصفة '%U'",
		tp->name, _name);

	_alifObject_setAttributeErrorContext(_obj, _name);
	return 0;
}


AlifObject* _alifObject_genericGetAttrWithDict(AlifObject* _obj, AlifObject* _name,
	AlifObject* _dict, AlifIntT _suppress) { // 1587

	AlifTypeObject* tp = ALIF_TYPE(_obj);
	AlifObject* descr = nullptr;
	AlifObject* res = nullptr;
	DescrGetFunc f_{};

	if (!ALIFUSTR_CHECK(_name)) {
		alifErr_format(_alifExcTypeError_,
			"اسم الصفة يجب أن يكون نص, وليس '%.200s'",
			ALIF_TYPE(_name)->name);
		return nullptr;
	}
	ALIF_INCREF(_name);

	if (!alifType_isReady(tp)) {
		if (alifType_ready(tp) < 0)
			goto done;
	}

	descr = _alifType_lookupRef(tp, _name);

	f_ = nullptr;
	if (descr != nullptr) {
		f_ = ALIF_TYPE(descr)->descrGet;
		if (f_ != nullptr and alifDescr_isData(descr)) {
			res = f_(descr, _obj, (AlifObject*)ALIF_TYPE(_obj));
			if (res == nullptr and _suppress
				and alifErr_exceptionMatches(_alifExcAttributeError_)
				) {
				alifErr_clear();
			}
			goto done;
		}
	}
	if (_dict == nullptr) {
		if ((tp->flags & ALIF_TPFLAGS_INLINE_VALUES)) {
			if (ALIFUSTR_CHECKEXACT(_name) and
				alifObject_tryGetInstanceAttribute(_obj, _name, &res)) {
				if (res != nullptr) {
					goto done;
				}
			}
			else {
				_dict = (AlifObject*)_alifObject_materializeManagedDict(_obj);
				if (_dict == nullptr) {
					res = nullptr;
					goto done;
				}
			}
		}
		else if ((tp->flags & ALIF_TPFLAGS_MANAGED_DICT)) {
			_dict = (AlifObject*)_alifObject_getManagedDict(_obj);
		}
		else {
			AlifObject** dictPtr = _alifObject_computedDictPointer(_obj);
			if (dictPtr) {
				_dict = *dictPtr;
			}
		}
	}
	if (_dict != nullptr) {
		ALIF_INCREF(_dict);
		AlifIntT rc = alifDict_getItemRef(_dict, _name, &res);
		ALIF_DECREF(_dict);
		if (res != nullptr) {
			goto done;
		}
		else if (rc < 0) {
			if (_suppress
				and alifErr_exceptionMatches(_alifExcAttributeError_)
				) {
				alifErr_clear();
			}
			else {
				goto done;
			}
		}
	}

	if (f_ != nullptr) {
		res = f_(descr, _obj, (AlifObject*)ALIF_TYPE(_obj));
		if (res == nullptr and _suppress
			/*and alifErr_exceptionMatches(alifExAttributeError)*/
			) {
			alifErr_clear();
		}
		goto done;
	}

	if (descr != nullptr) {
		res = descr;
		descr = nullptr;
		goto done;
	}

	if (!_suppress) {
		alifErr_format(_alifExcAttributeError_,
			"الكائن '%.100s' لا يملك هذه الصفة '%U'",
			tp->name, _name);

		_alifObject_setAttributeErrorContext(_obj, _name);
	}
done:
	ALIF_XDECREF(descr);
	ALIF_DECREF(_name);
	return res;
}

AlifObject* alifObject_genericGetAttr(AlifObject* _obj, AlifObject* _name) { // 1699
	return _alifObject_genericGetAttrWithDict(_obj, _name, nullptr, 0);
}

AlifIntT _alifObject_genericSetAttrWithDict(AlifObject* _obj, AlifObject* _name,
	AlifObject* _value, AlifObject* _dict) { // 1705
	AlifTypeObject* tp = ALIF_TYPE(_obj);
	AlifObject* descr{};
	DescrSetFunc f{};
	AlifIntT res = -1;

	if (!ALIFUSTR_CHECK(_name)) {
		alifErr_format(_alifExcTypeError_,
			"اسم الصفة يجب أن يكون نص, وليس '%.200s'",
			ALIF_TYPE(_name)->name);
		return -1;
	}

	if (!alifType_isReady(tp) and alifType_ready(tp) < 0) {
		return -1;
	}

	ALIF_INCREF(_name);
	ALIF_INCREF(tp);
	descr = _alifType_lookupRef(tp, _name);

	if (descr != nullptr) {
		f = ALIF_TYPE(descr)->descrSet;
		if (f != nullptr) {
			res = f(descr, _obj, _value);
			goto done;
		}
	}

	if (_dict == nullptr) {
		AlifObject** dictptr{};

		if ((tp->flags & ALIF_TPFLAGS_INLINE_VALUES)) {
			res = alifObject_storeInstanceAttribute(_obj, _name, _value);
			goto error_check;
		}

		if ((tp->flags & ALIF_TPFLAGS_MANAGED_DICT)) {
			AlifManagedDictPointer* managed_dict = _alifObject_managedDictPointer(_obj);
			dictptr = (AlifObject**)&managed_dict->dict;
		}
		else {
			dictptr = _alifObject_computedDictPointer(_obj);
		}
		if (dictptr == nullptr) {
			if (descr == nullptr) {
				if (tp->setAttro == alifObject_genericSetAttr) {
					alifErr_format(_alifExcAttributeError_,
						"الكائن '%.100s' لا يملك هذه الصفة '%U' ولا يملك "
						"__فهرس__ لإضافة صفة جديدة",
						tp->name, _name);
				}
				else {
					alifErr_format(_alifExcAttributeError_,
						"الكائن '%.100s' لا يملك هذه الصفة '%U'",
						tp->name, _name);
				}
				_alifObject_setAttributeErrorContext(_obj, _name);
			}
			else {
				alifErr_format(_alifExcAttributeError_,
					"صفة الكائن '%.100s' '%U' للقراءة-فقط",
					tp->name, _name);
			}
			goto done;
		}
		else {
			res = alifObjectDict_setItem(tp, _obj, dictptr, _name, _value);
		}
	}
	else {
		ALIF_INCREF(_dict);
		if (_value == nullptr)
			res = alifDict_delItem(_dict, _name);
		else
			res = alifDict_setItem(_dict, _name, _value);
		ALIF_DECREF(_dict);
	}
error_check:
	if (res < 0 and alifErr_exceptionMatches(_alifExcKeyError_)) {
		alifErr_format(_alifExcAttributeError_,
			"الكائن '%.100s' لا يملك الصفة '%U'",
			tp->name, _name);
		_alifObject_setAttributeErrorContext(_obj, _name);
	}
done:
	ALIF_XDECREF(descr);
	ALIF_DECREF(tp);
	ALIF_DECREF(_name);
	return res;
}


AlifIntT alifObject_genericSetAttr(AlifObject* _obj,
	AlifObject* _name, AlifObject* _value) { // 1840
	return _alifObject_genericSetAttrWithDict(_obj, _name, _value, nullptr);
}

AlifIntT alifObject_genericSetDict(AlifObject* _obj,
	AlifObject* _value, void* _context) { // 1846
	AlifObject** dictptr = _alifObject_getDictPtr(_obj);
	if (dictptr == nullptr) {
		if (_alifType_hasFeature(ALIF_TYPE(_obj), ALIF_TPFLAGS_INLINE_VALUES) and
			_alifObject_getManagedDict(_obj) == nullptr
			) {
			/* Was unable to convert to dict */
			//alifErr_noMemory();
		}
		else {
			alifErr_setString(_alifExcAttributeError_,
				"هذا الكائن لا يملك __فهرس__");
		}
		return -1;
	}
	if (_value == nullptr) {
		alifErr_setString(_alifExcTypeError_, "لا يمكن حذف __فهرس__");
		return -1;
	}
	if (!ALIFDICT_CHECK(_value)) {
		alifErr_format(_alifExcTypeError_,
			"__فهرس__ يجب أن يضبط إلى فهرس, "
			"وليس '%.200s'", ALIF_TYPE(_value)->name);
		return -1;
	}
	ALIF_BEGIN_CRITICAL_SECTION(_obj);
	ALIF_XSETREF(*dictptr, ALIF_NEWREF(_value));
	ALIF_END_CRITICAL_SECTION();
	return 0;
}

AlifIntT alifObject_isTrue(AlifObject* _v) { // 1883
	AlifSizeT res_{};
	if (_v == ALIF_TRUE)
		return 1;
	if (_v == ALIF_FALSE)
		return 0;
	if (_v == ALIF_NONE)
		return 0;
	else if (ALIF_TYPE(_v)->asNumber != nullptr and
		ALIF_TYPE(_v)->asNumber->bool_ != nullptr)
		res_ = (*ALIF_TYPE(_v)->asNumber->bool_)(_v);
	else if (ALIF_TYPE(_v)->asMapping != nullptr and
		ALIF_TYPE(_v)->asMapping->length != nullptr)
		res_ = (*ALIF_TYPE(_v)->asMapping->length)(_v);
	else if (ALIF_TYPE(_v)->asSequence != nullptr and
		ALIF_TYPE(_v)->asSequence->length != nullptr)
		res_ = (*ALIF_TYPE(_v)->asSequence->length)(_v);
	else
		return 1;
	return (res_ > 0) ? 1 : ALIF_SAFE_DOWNCAST(res_, AlifSizeT, AlifIntT);
}


AlifIntT alifCallable_check(AlifObject* _x) { // 1884
	if (_x == nullptr)
		return 0;
	return ALIF_TYPE(_x)->call != nullptr;
}

static AlifObject* none_repr(AlifObject* _op) { // 1970
	return alifUStr_fromString("عدم");
}

AlifTypeObject _alifNoneType_ = { // 2049
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "عدم",
	.repr = none_repr,
	.flags = ALIF_TPFLAGS_DEFAULT,
};

AlifObject _alifNoneClass_ = ALIFOBJECT_HEAD_INIT(&_alifNoneType_); // 2090

AlifTypeObject _alifNotImplementedType_ = { // 2149
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "نوع_غير_مطبق",
	.basicSize = 0,
	.itemSize = 0,
};

AlifObject _alifNotImplementedClass_ = ALIFOBJECT_HEAD_INIT(&_alifNotImplementedType_); // 2190



static AlifTypeObject* staticTypes[] = {
	// The two most important base types: must be initialized first and
	// deallocated last.
	&_alifBaseObjectType_,
	&_alifTypeType_,

	//&_alifAsyncGenType_,
	//&_alifByteArrayIterType_, // 
	&_alifByteArrayType_,
	//&_alifBytesIterType_,
	&_alifBytesType_,
	&_alifCPPFunctionType_,
	//&_alifCallIterType_,
	&_alifCapsuleType_,
	&_alifCellType_,
	&_alifClassMethodDescrType_,
	&_alifClassMethodType_,
	&_alifCodeType_,
	&_alifComplexType_,
	//&_alifContextTokenType_,
	//&_alifContextVarType_,
	//&_alifContextType_,
	//&_alifCoroType_,
	&_alifDictItemsType_,
	&_alifDictIterItemType_,
	&_alifDictIterKeyType_,
	//&_alifDictIterValueType_,
	&_alifDictKeysType_,
	//&_alifDictProxyType_,
	&_alifDictRevIterItemType_,
	&_alifDictRevIterKeyType_,
	&_alifDictRevIterValueType_,
	&_alifDictValuesType_,
	&_alifDictType_,
	//&_alifEllipsisType_,
	&_alifEnumType_,
	//&_alifFilterType_,
	&_alifFloatType_,
	&_alifFrameType_,
	&_alifFrameLocalsProxyType_,
	&_alifFrozenSetType_,
	&_alifFunctionType_,
	//&_alifGenType_,
	&_alifGetSetDescrType_,
	//&_alifInstanceMethodType_,
	//&_alifListIterType_,
	//&_alifListRevIterType_,
	&_alifListType_,
	&_alifLongRangeIterType_,
	&_alifLongType_,
	//&_alifMapType_,
	&_alifMemberDescrType_,
	//&_alifMemoryViewType_,
	//&_alifMethodDescrType_,
	&_alifMethodType_,
	&_alifModuleDefType_,
	&_alifModuleType_,
	//&_alifODictIterType_,
	//&_alifPickleBufferType_,
	&_alifPropertyType_,
	&_alifRangeIterType_,
	&_alifRangeType_,
	&_alifReversedType_,
	//&_alifSTEntryType_,
	&_alifSeqIterType_,
	//&_alifSetIterType_,
	&_alifSetType_,
	&_alifSliceType_,
	&_alifStaticMethodType_,
	&_alifStdPrinterType_,
	&_alifSuperType_,
	//&_alifTraceBackType_,
	//&_alifTupleIterType_,
	&_alifTupleType_,
	//&_alifUStrIterType_,
	&_alifUStrType_,
	&_alifWrapperDescrType_,
	&_alifZipType_,
	&_alifGenericAliasType_,
	//&_alifAnextAwaitableType_,
	//&_alifAsyncGenASendType_,
	//&_alifAsyncGenAThrowType_,
	//&_alifAsyncGenWrappedValueType_,
	//&_alifBufferWrapperType_,
	//&_alifContextTokenMissingType_,
	//&_alifCoroWrapperType_,

	//&_alifGenericAliasIterType_,
	//&_alifHamtItemsType_,
	//&_alifHamtKeysType_,
	//&_alifHamtValuesType_,
	//&_alifHamtArrayNodeType_,
	//&_alifHamtBitmapNodeType_,
	//&_alifHamtCollisionNodeType_,
	//&_alifHamtType_,
	//&_alifInstructionSequenceType_,
	//&_alifLegacyEventHandlerType_,
	//&_alifLineIterator_,
	&_alifManagedBufferType_,
	//&_alifMemoryIterType_,
	//&_alifMethodWrapperType_,
	//&_alifNamespaceType_,
	&_alifNoneType_,
	&_alifNotImplementedType_,
	//&_alifPositionsIterator_,
	//&_alifUStrASCIIIterType_,
	//&_alifUnionType_,

	// class
	&_alifBoolType_,
	&_alifCPPMethodType_,
	//&_alifODictItemsType_,
	//&_alifODictKeysType_,
	//&_alifODictValuesType_,
	//&_alifODictType_,
};


AlifStatus alifTypes_initTypes(AlifInterpreter* _interp) { // 2362
	for (AlifUSizeT i = 0; i < ALIF_ARRAY_LENGTH(staticTypes); i++) {
		AlifTypeObject* type = staticTypes[i];
		if (alifStaticType_initBuiltin(_interp, type) < 0) {
			return ALIFSTATUS_ERR("Can't initialize builtin type");
		}
		if (type == &_alifTypeType_) {
			// nothing
		}
	}

	//if (alif_initializeGeneric(_interp) < 0) {
	//	return ALIFSTATUS_ERR("Can't initialize generic types");
	//}

	return ALIFSTATUS_OK();
}


static inline void new_reference(AlifObject* _op) {
	// شوّاظ إلى alifRustObjects_newReference (رست).
	alifRustObjects_newReference(_op);
}

void _alif_newReference(AlifObject* _op) { // 2429
	new_reference(_op);
}



void _alif_newReferenceNoTotal(AlifObject* _op) { //2438
	new_reference(_op);
}

void _alif_setImmortalUntracked(AlifObject* _op) { // 2444

	_op->threadID = ALIF_UNOWNED_TID;
	_op->refLocal = ALIF_IMMORTAL_REFCNT_LOCAL;
	_op->refShared = 0;
}

void _alif_setImmortal(AlifObject* _op) { // 2463
	if (alifObject_isGC(_op) and ALIFOBJECT_GC_IS_TRACKED(_op)) {
		ALIFOBJECT_GC_UNTRACK(_op);
	}
	_alif_setImmortalUntracked(_op);
}

void alifObject_setDeferredRefcount(AlifObject* _op) { // 2472
	alifObject_setGCBits(_op, ALIFGC_BITS_DEFERRED);
	_op->refShared = ALIF_REF_SHARED(ALIF_REF_DEFERRED, 0);
}


AlifIntT alif_reprEnter(AlifObject* _obj) { // 2690
	AlifObject* dict{};
	AlifObject* list{};
	AlifSizeT i{};

	dict = alifThreadState_getDict();
	if (dict == nullptr)
		return 0;
	list = alifDict_getItemWithError(dict, &ALIF_ID(AlifRepr));
	if (list == nullptr) {
		if (alifErr_occurred()) {
			return -1;
		}
		list = alifList_new(0);
		if (list == nullptr)
			return -1;
		if (alifDict_setItem(dict, &ALIF_ID(AlifRepr), list) < 0)
			return -1;
		ALIF_DECREF(list);
	}
	i = ALIFLIST_GET_SIZE(list);
	while (--i >= 0) {
		if (ALIFLIST_GET_ITEM(list, i) == _obj)
			return 1;
	}
	if (alifList_append(list, _obj) < 0)
		return -1;
	return 0;
}

void alif_reprLeave(AlifObject* _obj) { // 2724
	AlifObject* dict{};
	AlifObject* list{};
	AlifSizeT i{};

	//AlifObject* exc = alifErr_getRaisedException();

	dict = alifThreadState_getDict();
	if (dict == nullptr)
		goto finally;

	list = alifDict_getItemWithError(dict, &ALIF_ID(AlifRepr));
	if (list == nullptr or !ALIFLIST_CHECK(list))
		goto finally;

	i = ALIFLIST_GET_SIZE(list);
	/* Count backwards because we always expect obj to be list[-1] */
	while (--i >= 0) {
		if (ALIFLIST_GET_ITEM(list, i) == _obj) {
			alifList_setSlice(list, i, i + 1, nullptr);
			break;
		}
	}

	finally:
	//alifErr_setRaisedException(exc);
	return; //* delete
}


void _alifTrashThread_depositObject(AlifThread* _tstate, AlifObject* _op) { // 2761
	_op->threadID = (uintptr_t)_tstate->deleteLater;
	_tstate->deleteLater = _op;
}

void _alifTrashThread_destroyChain(AlifThread* _thread) { // 2777
	_thread->cppRecursionRemaining--;
	while (_thread->deleteLater) {
		AlifObject* op = _thread->deleteLater;
		Destructor dealloc = ALIF_TYPE(op)->dealloc;

		_thread->deleteLater = (AlifObject*)op->threadID;
		op->threadID = 0;
		alifAtomic_storeSizeRelaxed(&op->refShared, ALIF_REF_MERGED);

		(*dealloc)(op);
	}
	_thread->cppRecursionRemaining++;
}


void alif_dealloc(AlifObject* _op) { // 2868
	AlifTypeObject* type = ALIF_TYPE(_op);
	Destructor dealloc = type->dealloc;

	_ALIFREFTRACERTRACK(_op, AlifRefTracerEvent_::Alif_RefTracer_Destroy);

	(*dealloc)(_op);
}








#undef ALIF_TYPE
AlifTypeObject* ALIF_TYPE(AlifObject* _ob) { // 3042
	return _alif_type(_ob);
}


#undef ALIF_REFCNT
AlifSizeT ALIF_REFCNT(AlifObject* _ob) { // 3051
	return _alif_refCnt(_ob);
}






static AlifObject* constants[] = { // 3026
	&_alifNoneClass_,                   // ALIF_CONSTANT_NONE
	(AlifObject*)(&_alifFalseClass_),     // ALIF_CONSTANT_FALSE
	(AlifObject*)(&_alifTrueClass_),      // ALIF_CONSTANT_TRUE
	&_alifEllipsisObject_,               // ALIF_CONSTANT_ELLIPSIS
	&_alifNotImplementedClass_,         // ALIF_CONSTANT_NOT_IMPLEMENTED
	nullptr,  // ALIF_CONSTANT_ZERO
	nullptr,  // ALIF_CONSTANT_ONE
	nullptr,  // ALIF_CONSTANT_EMPTY_STR
	nullptr,  // ALIF_CONSTANT_EMPTY_BYTES
	nullptr,  // ALIF_CONSTANT_EMPTY_TUPLE
};

void _alif_getConstantInit(void) { // 3039
	constants[ALIF_CONSTANT_ZERO] = _alifLong_getZero();
	constants[ALIF_CONSTANT_ONE] = _alifLong_getOne();
	constants[ALIF_CONSTANT_EMPTY_STR] = alifUStr_new(0, 0);
	constants[ALIF_CONSTANT_EMPTY_BYTES] = alifBytes_fromStringAndSize(nullptr, 0);
	constants[ALIF_CONSTANT_EMPTY_TUPLE] = alifTuple_new(0);
}

AlifObject* alif_getConstant(AlifUIntT _constantId) { // 3055
	if (_constantId < ALIF_ARRAY_LENGTH(constants)) {
		return constants[_constantId];
	}
	else {
		//ALIFERR_BADINTERNALCALL();
		return nullptr;
	}
}

extern "C" {
	// The header inlines and the allocator stay here: every translation unit has its own
	// copy of `_alifObject_init`, so the Rust side asks for the steps by name.
	void alifRustC_objects_setType(AlifObject* _op, AlifTypeObject* _tp) {
		ALIF_SET_TYPE(_op, _tp);
	}
	void alifRustC_objects_incRefType(AlifTypeObject* _tp) { _alif_incRefType(_tp); }
	void alifRustC_objects_newReference(AlifObject* _op) { _alif_newReference(_op); }
	void alifRustC_objects_setSize(AlifObject* _op, AlifSizeT _size) { ALIF_SET_SIZE(_op, _size); }
	AlifSizeT alifRustC_objects_objectSize(AlifTypeObject* _tp) { return _alifObject_size(_tp); }
	void* alifRustC_objects_objAlloc(AlifSizeT _size) { return alifMem_objAlloc(_size); }
}

extern "C" {
	// One field per bridge, so the Rust side never guesses a layout: the struct and the
	// mutex's representation stay in the header where every translation unit sees them.
	uintptr_t alifRustC_objects_threadID() { return (uintptr_t)alif_threadID(); }
	void alifRustC_objects_setThreadID(AlifObject* _op, uintptr_t _id) { _op->threadID = _id; }
	void alifRustC_objects_setPadding(AlifObject* _op) { _op->padding = 0; }
	void alifRustC_objects_setMutexZero(AlifObject* _op) { _op->mutex = { .bits = 0 }; }
	void alifRustC_objects_setGCBitsZero(AlifObject* _op) { _op->gcBits = 0; }
	void alifRustC_objects_setRefLocal(AlifObject* _op, uint32_t _v) { _op->refLocal = _v; }
	void alifRustC_objects_setRefShared(AlifObject* _op, AlifSizeT _v) { _op->refShared = _v; }
	void alifRustC_objects_refTraceCreate(AlifObject* _op) {
		_ALIFREFTRACERTRACK(_op, AlifRefTracerEvent_::Alif_RefTracer_Create);
	}
}

extern "C" {
	AlifObject* alifRustC_objects_typeOf(AlifObject* _o) { return (AlifObject*)ALIF_TYPE(_o); }
	const void* alifRustC_objects_typeHashSlot(AlifObject* _tp) {
		return (const void*)((AlifTypeObject*)_tp)->hash;
	}
	AlifSizeT alifRustC_objects_callHash(AlifObject* _tp, AlifObject* _o) {
		return (AlifSizeT)(*((AlifTypeObject*)_tp)->hash)(_o);
	}
	AlifIntT alifRustC_objects_typeIsReady(AlifObject* _tp) {
		return alifType_isReady((AlifTypeObject*)_tp) ? 1 : 0;
	}
	AlifIntT alifRustC_objects_typeReady(AlifObject* _tp) {
		return alifType_ready((AlifTypeObject*)_tp);
	}
	AlifSizeT alifRustC_objects_hashNotImplemented(AlifObject* _o) {
		return alifObject_hashNotImplemented(_o);
	}
}

extern "C" {
	AlifObject* alifRustC_objects_uStrFromCStr(const char* _s) { return alifUStr_fromString(_s); }
	// The placeholder's text lives here, with its format string, rather than in Rust.
	AlifObject* alifRustC_objects_uStrFromObjectAddress(AlifTypeObject* _tp, AlifObject* _v) {
		return alifUStr_fromFormat("<كائن %s في %p>", _tp->name, _v);
	}
	// 0 = repr, 1 = str: two different messages in the reference, so the kind chooses.
	AlifIntT alifRustC_objects_enterRecursive(AlifIntT _kind) {
		const char* msg = _kind == 0
			? " بينما يقوم بجلب دالة العرض التابعة للكائن"
			: " أثناء الحصول على نص الكائن";
		return _alif_enterRecursiveCallThread(_alifThread_get(), msg);
	}
	void alifRustC_objects_leaveRecursive() {
		_alif_leaveRecursiveCallThread(_alifThread_get());
	}
	const void* alifRustC_objects_typeReprSlot(AlifTypeObject* _tp) { return (const void*)_tp->repr; }
	AlifObject* alifRustC_objects_callRepr(AlifTypeObject* _tp, AlifObject* _v) {
		return (*_tp->repr)(_v);
	}
	const void* alifRustC_objects_typeStrSlot(AlifTypeObject* _tp) { return (const void*)_tp->str; }
	AlifObject* alifRustC_objects_callStr(AlifTypeObject* _tp, AlifObject* _v) {
		return (*_tp->str)(_v);
	}
	AlifIntT alifRustC_objects_isExactUStr(AlifObject* _o) { return ALIFUSTR_CHECKEXACT(_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_isUStr(AlifObject* _o) { return ALIFUSTR_CHECK(_o) ? 1 : 0; }
	void alifRustC_objects_decref(AlifObject* _o) { ALIF_DECREF(_o); }
	/* حالة الخطأ: خانة واحدة على الخيط. تُعرَّف هنا لأن AlifObject.cpp في كل رابط -
	   أداة التجميد ولغة ألف - وحزمة رست للأخطاء تطلبها في كليهما. */
	AlifObject* alifRustC_err_currentException(AlifThread* _thread) { return _thread->currentException; }
	void alifRustC_err_setCurrentException(AlifThread* _thread, AlifObject* _exc) {
		_thread->currentException = _exc;
	}
	/* إزاحات شجرة الصياغة: تُقارن بمرآة رست عند الإقلاع. القائمة مولَّدة من الترويسة
	   بـscripts/ast_mirror_gen.py، لا مكتوبة بيد: قائمة مكتوبة تنحرف أول تعديل. */
	void alifRustC_astLayout(uintptr_t* _out) {
#include "AlifASTLayout.inc"
	}

	/* الخمسة التالية يحتاجها أي رابط يشمل حزم رست، ومنها أداة التجميد: حزمة
	   ustr وحدها تطلب alifRustC_none وalifRustC_tupleItem وalifRustC_incref
	   واثنين من الأخطاء. كانت في rust-port/modules/bridges.cpp، وذلك الملف لم
	   يبق في رابط أداة التجميد (الوحدات مُصفّاة عمدًا)، فصارت غير معرَّفة هناك.
	   مكانها هنا لأن AlifObject.cpp في كل رابط: أداة التجميد ولغة ألف معًا. */
	void alifRustC_incref(AlifObject* _o) { ALIF_INCREF(_o); }
	AlifObject* alifRustC_none(void) { return ALIF_NONE; }
	AlifObject* alifRustC_tupleItem(AlifObject* _o, int64_t _index) {
		return ALIFTUPLE_GET_ITEM(_o, (AlifSizeT)_index);
	}
	AlifObject* alifRustC_excOverflowError(void) { return _alifExcOverflowError_; }
	AlifObject* alifRustC_excTypeError(void) { return _alifExcTypeError_; }

	void alifRustC_objects_reprResultTypeError(AlifObject* _res) {
		_alifErr_format(_alifThread_get(), _alifExcTypeError_,
			"__عرض__ يجب أن ترجع نوع نص (النوع %.200s)", ALIF_TYPE(_res)->name);
	}
	void alifRustC_objects_strResultTypeError(AlifObject* _res) {
		_alifErr_format(_alifThread_get(), _alifExcTypeError_,
			"__نص__ يجب أن يرجع نوع نص (النوع %.200s)", ALIF_TYPE(_res)->name);
	}
}

extern "C" {
	// The object header's offsets, in the Rust mirror's order, from offsetof so the two
	// cannot drift. Checked at startup with the allocator's check, one call.
	void alifRustC_objects_objectLayout(AlifUSizeT* _out) {
		_out[0] = sizeof(AlifObject);
		_out[1] = offsetof(AlifObject, threadID);
		_out[2] = offsetof(AlifObject, padding);
		_out[3] = offsetof(AlifObject, mutex);
		_out[4] = offsetof(AlifObject, gcBits);
		_out[5] = offsetof(AlifObject, refLocal);
		_out[6] = offsetof(AlifObject, refShared);
		_out[7] = offsetof(AlifObject, type);
	}
	// Read once at init; nothing in this tree installs a tracer, so this is null and the
	// per-call check stays a compare.
	const void* alifRustC_objects_refTracerFunc() {
		return (const void*)_alifRuntime_.refTracer.tracerFunc;
	}
}
