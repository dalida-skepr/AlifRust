// C++ side of the eval bridges: the small helpers the Rust loop needs that are
// macros or static inlines on the C++ side and therefore have no symbol.
#include "alif.h"
#include "AlifCore_Frame.h"
#include "AlifCore_StackRef.h"
#include "AlifCore_Long.h"
#include "AlifCore_Eval.h"
#include "AlifEvalMacros.h"
#include "AlifCore_Errors.h"
#include "AlifCore_Object.h"
#include "AlifCore_Abstract.h"
#include "AlifCore_Code.h"
#include "AlifCore_Optimizer.h"
#include "AlifCore_OpcodeMetaData.h"
#include "AlifCore_Function.h"
#include "AlifCore_List.h"
#include "AlifCore_Tuple.h"
#include "AlifCore_Dict.h"
#include "AlifCore_Long.h"
#include "AlifCore_Memory.h"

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

// The generic BINARY_OP table. It is a non-static global in AlifEval.cpp with
// no header declaration, so it is declared here.
extern BinaryFunc _alifEvalBinaryOps_[];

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
	return _alifErr_occurred(_thread) != nullptr;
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

extern "C" int alifRustC_eval_setItem(void* _container, void* _sub, void* _v) {
	return (int)alifObject_setItem((AlifObject*)_container, (AlifObject*)_sub, (AlifObject*)_v);
}

extern "C" void* alifRustC_eval_getIter(void* _o) {
	return (void*)alifObject_getIter((AlifObject*)_o);
}

extern "C" void* alifRustC_eval_buildList(AlifStackRef* _values, int _n) {
	return (void*)_alifList_fromStackRefSteal(_values, _n);
}

extern "C" void* alifRustC_eval_buildTuple(AlifStackRef* _values, int _n) {
	return (void*)_alifTuple_fromStackRefSteal(_values, _n);
}

// GETITEM(FRAME_CO_CONSTS, oparg)
extern "C" void* alifRustC_eval_const(AlifInterpreterFrame* _frame, int _i) {
	return (void*)ALIFTUPLE_GET_ITEM(_alifFrame_getCode(_frame)->consts, _i);
}

// ALIFSTACKREF_FROMALIFOBJECTNEW: a new reference, tagged if the object is immortal.
extern "C" size_t alifRustC_eval_refFromNew(void* _o) {
	ALIF_INCREF((AlifObject*)_o);
	AlifStackRef r = _alifStackRef_fromAlifObjectSteal((AlifObject*)_o);
	return (size_t)r.bits;
}

extern "C" int alifRustC_eval_is(void* _a, void* _b) {
	return (int)ALIF_IS((AlifObject*)_a, (AlifObject*)_b);
}

// STORE_NAME: the locals-namespace store, including the SystemError path.
extern "C" int alifRustC_eval_storeName(AlifThread* _thread, AlifInterpreterFrame* _frame, void* _name, void* _v) {
	AlifObject* name = (AlifObject*)_name;
	AlifObject* ns = _frame->locals;
	if (ns == nullptr) {
		_alifErr_format(_thread, _alifExcSystemError_,
			"متغير locals اصبح فارغ عند تخزين %R", name);
		return -1;
	}
	if (ALIFDICT_CHECKEXACT(ns)) {
		return (int)alifDict_setItem(ns, name, (AlifObject*)_v);
	}
	return (int)alifObject_setItem(ns, name, (AlifObject*)_v);
}

// --- frame switching (RETURN_VALUE / INTERPRETER_EXIT) -----------------------

extern "C" void alifRustC_eval_setCurrentFrame(AlifThread* _thread, AlifInterpreterFrame* _frame) {
	_thread->currentFrame = _frame;
}

extern "C" void* alifRustC_eval_previousFrame(AlifInterpreterFrame* _frame) {
	return (void*)_frame->previous;
}

extern "C" void alifRustC_eval_leaveRecursiveCall(AlifThread* _thread) {
	_alif_leaveRecursiveCallAlif(_thread);
}

extern "C" void alifRustC_eval_bumpCppRecursion(AlifThread* _thread) {
	_thread->cppRecursionRemaining += 2; // ALIF_EVAL_CPP_STACK_UNITS, defined in AlifEval.cpp
}

extern "C" void alifRustC_eval_frameClearAndPop(AlifThread* _thread, AlifInterpreterFrame* _frame) {
	_alifEval_frameClearAndPop(_thread, _frame);
}

// LOAD_IP(_frame->returnOffset): where the caller resumes.
extern "C" AlifCodeUnit* alifRustC_eval_loadIp(AlifInterpreterFrame* _frame) {
	return _alifFrame_getBytecode(_frame) + _frame->returnOffset;
}

extern "C" AlifCodeUnit* alifRustC_eval_bytecode(AlifInterpreterFrame* _frame) {
	return _alifFrame_getBytecode(_frame);
}

extern "C" AlifStackRef* alifRustC_eval_stackBase(AlifInterpreterFrame* _frame) {
	return _alifFrame_stackBase(_frame);
}

extern "C" int alifRustC_eval_contains(void* _right, void* _left) {
	return (int)alifSequence_contains((AlifObject*)_right, (AlifObject*)_left);
}

// LIST_EXTEND, including the "value after * is not iterable" TypeError.
extern "C" void* alifRustC_eval_listExtend(AlifThread* _thread, void* _list, void* _iterable) {
	AlifObject* noneVal = _alifList_extend((AlifListObject*)_list, (AlifObject*)_iterable);
	if (noneVal == nullptr) {
		AlifIntT matches = _alifErr_exceptionMatches(_thread, _alifExcTypeError_);
		if (matches and (ALIF_TYPE((AlifObject*)_iterable)->iter == nullptr
				and !alifSequence_check((AlifObject*)_iterable))) {
			_alifErr_clear(_thread);
			_alifErr_format(_thread, _alifExcTypeError_,
				"القيمة بعد * يجب أن تكون قابلة للتكرار, وليس %.200s",
				ALIF_TYPE((AlifObject*)_iterable)->name);
		}
	}
	return (void*)noneVal;
}

extern "C" int alifRustC_eval_setAttr(void* _owner, void* _name, void* _v) {
	return (int)alifObject_setAttr((AlifObject*)_owner, (AlifObject*)_name, (AlifObject*)_v);
}

extern "C" int alifRustC_eval_unpackSequence(AlifThread* _thread, size_t _seqBits, int _n, AlifStackRef* _top) {
	AlifStackRef seq;
	seq.bits = _seqBits;
	return (int)_alifEval_unpackIterableStackRef(_thread, seq, _n, -1, _top);
}

extern "C" int alifRustC_eval_setAdd(void* _set, void* _v) {
	return (int)alifSet_add((AlifObject*)_set, (AlifObject*)_v);
}

extern "C" void* alifRustC_eval_newFunction(void* _code, void* _globals) {
	return (void*)alifFunction_new((AlifObject*)_code, (AlifObject*)_globals);
}

extern "C" void alifRustC_eval_setFunctionVersion(void* _func, void* _code) {
	_alifFunction_setVersion((AlifFunctionObject*)_func, ((AlifCodeObject*)_code)->version);
}

extern "C" int alifRustC_eval_isExactUStr(void* _o) {
	return (int)ALIFUSTR_CHECKEXACT((AlifObject*)_o);
}

extern "C" void* alifRustC_eval_format(void* _o) {
	return (void*)alifObject_format((AlifObject*)_o, nullptr);
}

// --- exception unwind --------------------------------------------------------

extern "C" int alifRustC_eval_exceptionHandler(void* _code, int _index, int* _level, int* _handler, int* _lasti) {
	return (int)alifRustC_eval_exceptionHandler((AlifCodeObject*)_code, _index, _level, _handler, _lasti);
}

extern "C" void* alifRustC_eval_frameCode(AlifInterpreterFrame* _frame) {
	return (void*)_alifFrame_getCode(_frame);
}

extern "C" int alifRustC_eval_frameIncomplete(AlifInterpreterFrame* _frame) {
	return (int)_alifFrame_isIncomplete(_frame);
}

extern "C" void alifRustC_eval_tracebackHere(AlifInterpreterFrame* _frame) {
	AlifFrameObject* f = _alifFrame_getFrameObject(_frame);
	if (f != nullptr) {
		alifTraceBack_here(f);
	}
}

extern "C" void* alifRustC_eval_longFromLong(int _v) {
	return (void*)alifLong_fromLong(_v);
}

extern "C" void* alifRustC_eval_getRaisedException(AlifThread* _thread) {
	return (void*)_alifErr_getRaisedException(_thread);
}
