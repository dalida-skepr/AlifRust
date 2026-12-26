// C++ side of the eval bridges: the small helpers the Rust loop needs that are
// macros or static inlines on the C++ side and therefore have no symbol.
#include "alif.h"
#include "AlifCore_Frame.h"
#include "AlifCore_StackRef.h"
#include "AlifCore_Long.h"
#include "AlifCore_Eval.h"

extern "C" void alifRustC_eval_incref(void* _o) {
	ALIF_INCREF((AlifObject*)_o);
}

extern "C" void alifRustC_eval_decref(void* _o) {
	ALIF_DECREF((AlifObject*)_o);
}

// &ALIFLONG_SMALL_INTS[ALIF_NSMALLNEGINTS + i] - immortal, never refcounted.
extern "C" void* alifRustC_eval_smallInt(int _i) {
	return (void*)&ALIFLONG_SMALL_INTS[ALIF_NSMALLNEGINTS + _i];
}

extern "C" size_t alifRustC_eval_breaker(AlifThread* _thread) {
	return (size_t)alifAtomic_loadUintptrRelaxed(&_thread->evalBreaker);
}

extern "C" void alifRustC_eval_qsbrQuiescent(AlifThread* _thread) {
	QSBR_QUIESCENT_STATE(_thread);
}

extern "C" void* alifRustC_eval_getItem(void* _container, void* _sub) {
	return (void*)alifObject_getItem((AlifObject*)_container, (AlifObject*)_sub);
}

// _alifEvalBinaryOps_[oparg](lhs, rhs) - the generic BINARY_OP table.
extern "C" void* alifRustC_eval_binaryOp(int _oparg, void* _lhs, void* _rhs) {
	return (void*)_alifEvalBinaryOps_[_oparg]((AlifObject*)_lhs, (AlifObject*)_rhs);
}

// ALIFSTACKREF_FALSE: the tagged bits of the False singleton.
extern "C" size_t alifRustC_eval_falseBits(void) {
	return (size_t)(((uintptr_t)&_alifFalseClass_) | ALIF_TAG_DEFERRED);
}

extern "C" void* alifRustC_eval_richCompare(void* _l, void* _r, int _op) {
	return (void*)alifObject_richCompare((AlifObject*)_l, (AlifObject*)_r, _op);
}

extern "C" int alifRustC_eval_isTrue(void* _o) {
	return (int)alifObject_isTrue((AlifObject*)_o);
}

extern "C" size_t alifRustC_eval_trueBits(void) {
	return (size_t)(((uintptr_t)&_alifTrueClass_) | ALIF_TAG_DEFERRED);
}

// ALIFSTACKREF_FROMALIFOBJECTSTEAL: immortal objects get the deferred tag.
extern "C" size_t alifRustC_eval_refFromSteal(void* _o) {
	AlifStackRef r = _alifStackRef_fromAlifObjectSteal((AlifObject*)_o);
	return (size_t)r.bits;
}

// (*ALIF_TYPE(iterObj)->iterNext)(iterObj)
extern "C" void* alifRustC_eval_iterNext(void* _o) {
	return (void*)(*ALIF_TYPE((AlifObject*)_o)->iterNext)((AlifObject*)_o);
}

extern "C" int alifRustC_eval_errOccurred(AlifThread* _thread) {
	return (int)_alifErr_occurred(_thread);
}

extern "C" int alifRustC_eval_excMatchesStopIter(AlifThread* _thread) {
	return (int)_alifErr_exceptionMatches(_thread, _alifExcStopIteration_);
}

extern "C" void alifRustC_eval_errClear(AlifThread* _thread) {
	_alifErr_clear(_thread);
}

// GETITEM(FRAME_CO_NAMES, oparg)
extern "C" void* alifRustC_eval_codeName(AlifInterpreterFrame* _frame, int _i) {
	return (void*)ALIFTUPLE_GET_ITEM(_alifFrame_getCode(_frame)->names, _i);
}

extern "C" void* alifRustC_eval_loadName(AlifThread* _thread, AlifInterpreterFrame* _frame, void* _name) {
	return (void*)_alifEval_loadName(_thread, _frame, (AlifObject*)_name);
}

extern "C" int alifRustC_eval_listAppendTakeRef(void* _list, void* _v) {
	return (int)alifList_appendTakeRef((AlifListObject*)_list, (AlifObject*)_v);
}

// alifStackRef_asAlifObjectSteal: a deferred reference becomes a new reference.
extern "C" void* alifRustC_eval_asObjectSteal(size_t _bits) {
	AlifStackRef r;
	r.bits = _bits;
	return (void*)alifStackRef_asAlifObjectSteal(r);
}

extern "C" void alifRustC_eval_loadGlobalStackRef(void* _globals, void* _builtins, void* _name, size_t* _out) {
	AlifStackRef res = _alifStackRefNull_;
	_alifEval_loadGlobalStackRef((AlifObject*)_globals, (AlifObject*)_builtins, (AlifObject*)_name, &res);
	*_out = (size_t)res.bits;
}

extern "C" size_t alifRustC_eval_nullBits(void) {
	return (size_t)_alifStackRefNull_.bits;
}

extern "C" int alifRustC_eval_getMethod(void* _o, void* _name, void** _out) {
	AlifObject* attr = nullptr;
	AlifIntT isMeth = _alifObject_getMethod((AlifObject*)_o, (AlifObject*)_name, &attr);
	*_out = (void*)attr;
	return (int)isMeth;
}

extern "C" void* alifRustC_eval_getAttr(void* _o, void* _name) {
	return (void*)alifObject_getAttr((AlifObject*)_o, (AlifObject*)_name);
}
