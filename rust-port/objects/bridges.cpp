// What the slice port needs from C++: the object allocation and the error paths.
//
// The freelist and GC tracking stay on this side on purpose. The Rust side asks for
// a slice and gets a tracked object back; it never sees ALIF_FREELIST_POP or the
// GC macros, so it cannot get them wrong.
#include "alif.h"
#include "AlifCore_Eval.h"
#include "AlifCore_Errors.h"
#include "SliceObject.h"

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

// القاموس: قناع الجدول وقراءة فتحة، بلا كشف تخطيط `DictKeysObject`.
AlifSizeT alifDict_dkIndexAt(AlifDictKeysObject*, AlifSizeT);
uint64_t alifDict_dkMask(AlifDictKeysObject*);
extern "C" {
	uint64_t alifRustC_objects_dkMask(AlifDictKeysObject* _dk) { return alifDict_dkMask(_dk); }
	int64_t alifRustC_objects_dkIndex(AlifDictKeysObject* _dk, uint64_t _i) {
		return (int64_t)alifDict_dkIndexAt(_dk, (AlifSizeT)_i);
	}
}
