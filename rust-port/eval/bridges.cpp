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
