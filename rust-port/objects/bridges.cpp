// What the slice port needs from C++: the object allocation and the error paths.
//
// The freelist and GC tracking stay on this side on purpose. The Rust side asks for
// a slice and gets a tracked object back; it never sees ALIF_FREELIST_POP or the
// GC macros, so it cannot get them wrong.
#include "alif.h"
#include "AlifCore_Eval.h"
#include "AlifCore_Errors.h"
#include "SliceObject.h"
#include "TupleObject.h"
#include "AlifCore_FreeList.h"
#include "AlifCore_GC.h"
#include "AlifCore_StackRef.h"

// Defined in SliceObject.cpp; the builder owns the freelist and the GC tracking.
AlifSliceObject* _alifBuildSlice_consume2(AlifObject*, AlifObject*, AlifObject*);

extern "C" {
	AlifObject* alifRustC_objects_none() { return ALIF_NONE; }

	// ALIF_NEWREF, callable from Rust.
	AlifObject* alifRustC_objects_newref(AlifObject* _o) { return ALIF_NEWREF(_o); }

	AlifObject* alifRustC_objects_buildSlice(AlifObject* _start, AlifObject* _stop, AlifObject* _step) {
		return (AlifObject*)_alifBuildSlice_consume2(_start, _stop, _step);
	}

	// 0 = start, 1 = stop, 2 = step. Borrowed, no reference change.
	AlifObject* alifRustC_objects_sliceField(AlifObject* _r, int _which) {
		AlifSliceObject* r = (AlifSliceObject*)_r;
		switch (_which) {
			case 0: return r->start;
			case 1: return r->stop;
			default: return r->step;
		}
	}

	AlifIntT alifRustC_objects_sliceIndex(AlifObject* _o, AlifSizeT* _out) {
		return _alifEval_sliceIndex(_o, _out);
	}

	void alifRustC_objects_setStepZeroError() {
		alifErr_setString(_alifExcValueError_, "خطوة القطعة لا يمكن أن تكون صفر");
	}
}

// ---- tuple ------------------------------------------------------------------
//
// Same rule as the slice: the macros stay here. Rust asks for a tuple, for a slot,
// for a track; it never sees ALIF_FREELIST_POP, ALIFOBJECT_GC_NEWVAR or the
// trashcan's frame.

extern "C" {
	// The freelist pop, the size check and the GC allocation. The negative-size
	// check is the Rust function's own; this one assumes n >= 0, as the C++ did.
	AlifObject* alifRustC_objects_tupleAlloc(AlifSizeT _size) {
		AlifSizeT index = _size - 1;
		if (index < ALIFTUPLE_MAXSAVESIZE) {
			AlifTupleObject* op_ = ALIF_FREELIST_POP(AlifTupleObject, tuples[index]);
			if (op_ != nullptr) {
				return (AlifObject*)op_;
			}
		}
		if ((AlifUSizeT)_size > ((AlifUSizeT)ALIF_SIZET_MAX - (sizeof(AlifTupleObject) -
			sizeof(AlifObject*))) / sizeof(AlifObject*)) {
			return nullptr;
		}
		return (AlifObject*)ALIFOBJECT_GC_NEWVAR(AlifTupleObject, &_alifTupleType_, _size);
	}

	// Borrowed, deliberately: the C++ returned the singleton without a reference.
	AlifObject* alifRustC_objects_tupleEmpty() {
		return (AlifObject*)&ALIF_SINGLETON(tupleEmpty);
	}

	void alifRustC_objects_tupleNullSlots(AlifObject* _t, AlifSizeT _n) {
		AlifObject** item = ((AlifTupleObject*)_t)->item;
		for (AlifSizeT i = 0; i < _n; i++) {
			item[i] = nullptr;
		}
	}

	// One new reference per slot. Used by the two constructors that borrow their
	// inputs (pack and fromArray).
	void alifRustC_objects_tupleFillSlots(AlifObject* _t, AlifObject* const* _src, AlifSizeT _n) {
		AlifObject** item = ((AlifTupleObject*)_t)->item;
		for (AlifSizeT i = 0; i < _n; i++) {
			item[i] = ALIF_NEWREF(_src[i]);
		}
	}

	AlifObject* alifRustC_objects_tupleSlot(AlifObject* _t, AlifSizeT _i) {
		return ((AlifTupleObject*)_t)->item[_i];
	}

	void alifRustC_objects_tupleSetSlot(AlifObject* _t, AlifSizeT _i, AlifObject* _v) {
		((AlifTupleObject*)_t)->item[_i] = _v;
	}

	// A pointer into the item array, for the slice copy. Borrowed.
	AlifObject* const* alifRustC_objects_tupleItems(AlifObject* _t, AlifSizeT _low) {
		return (AlifObject* const*)(((AlifTupleObject*)_t)->item + _low);
	}

	void alifRustC_objects_tupleTrack(AlifObject* _t) { ALIFOBJECT_GC_TRACK(_t); }
	void alifRustC_objects_tupleUntrack(AlifObject* _t) { ALIFOBJECT_GC_UNTRACK(_t); }

	AlifSizeT alifRustC_objects_tupleSize(AlifObject* _t) { return ALIF_SIZE(_t); }
	AlifIntT alifRustC_objects_isExactTuple(AlifObject* _t) { return ALIFTUPLE_CHECKEXACT(_t) ? 1 : 0; }
	AlifIntT alifRustC_objects_isExactTupleOrSub(AlifObject* _t) { return ALIFTUPLE_CHECK(_t) ? 1 : 0; }

	AlifIntT alifRustC_objects_isEmptyTupleSingleton(AlifObject* _t) {
		return _t == (AlifObject*)&ALIF_SINGLETON(tupleEmpty) ? 1 : 0;
	}

	// The trashcan is a do/while block whose body is skipped by a `break` when the
	// object is deposited. Splitting it is only sound because the break becomes a
	// return value: 0 means deposited (do not run the body), 1 means run it.
	AlifIntT alifRustC_objects_tupleTrashBegin(AlifObject* _op) {
		AlifThread* tstate = alifThread_get();
		// _alifTupleType_.dealloc is tuple_dealloc; comparing against it is the same
		// test the C++ macro made, without naming a static that lives in another file.
		if (tstate->cppRecursionRemaining <= ALIF_TRASHCAN_HEADROOM
			and ALIF_TYPE(_op)->dealloc == _alifTupleType_.dealloc) {
			_alifTrashThread_depositObject(tstate, _op);
			return 0;
		}
		tstate->cppRecursionRemaining--;
		return 1;
	}

	void alifRustC_objects_tupleTrashEnd() {
		AlifThread* tstate = alifThread_get();
		tstate->cppRecursionRemaining++;
		if (tstate->deleteLater and tstate->cppRecursionRemaining > (ALIF_TRASHCAN_HEADROOM * 2)) {
			_alifTrashThread_destroyChain(tstate);
		}
	}

	AlifIntT alifRustC_objects_tupleFreeListPush(AlifObject* _t, AlifSizeT _index) {
		return ALIF_FREELIST_PUSH(tuples[_index], _t, ALIFTUPLE_MAXFREELIST);
	}

	void alifRustC_objects_tupleFree(AlifObject* _t) {
		ALIF_TYPE(_t)->free(_t);
	}

	AlifObject* alifRustC_objects_stackRefSteal(const AlifStackRef* _src, AlifSizeT _i) {
		return alifStackRef_asAlifObjectSteal(_src[_i]);
	}

	void alifRustC_objects_stackRefCloseAll(const AlifStackRef* _src, AlifSizeT _n) {
		for (AlifSizeT i = 0; i < _n; i++) {
			AlifStackRef ref = _src[i];
			ALIFSTACKREF_CLOSE(ref);
		}
	}

	void alifRustC_objects_xdecref(AlifObject* _o) { ALIF_XDECREF(_o); }

	void alifRustC_objects_indexError() {
		alifErr_setString(_alifExcIndexError_, "مؤشر المترابطة خارج النطاق");
	}
}
