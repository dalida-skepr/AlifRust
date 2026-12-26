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
