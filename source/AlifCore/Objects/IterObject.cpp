#include "alif.h"

#include "AlifCore_Eval.h"
#include "AlifCore_Object.h"

// نُقلت إلى رست (iterObj.rs): الإنشاء والخطوة والتحرير. الإزاحات من offsetof عند
// الإقلاع، والتخصيص يبقى على جانب ++C.
extern "C" {
	AlifIntT alifRustObjects_seqIterInit();
	AlifObject* alifRustAbstract_seqIterNew(AlifObject*);
	AlifObject* alifRustAbstract_iterNext(AlifObject*);
	void alifRustAbstract_iterDealloc(AlifObject*);
}







class SeqIterObject {
public:
	ALIFOBJECT_HEAD;
	AlifSizeT index{};
	AlifObject* seq{}; /* Set to nullptr when iterator is exhausted */
};



// جسور رست للمكرِّر: الصنف معرَّف في هذا الملف وحده، فلا يراه `bridges.cpp`.
extern "C" {
	void alifRustC_objects_seqIterOffsets(size_t* _out) {
		_out[0] = offsetof(SeqIterObject, index);
		_out[1] = offsetof(SeqIterObject, seq);
	}

	AlifObject* alifRustC_objects_seqIterAlloc(void) {
		return (AlifObject*)ALIFOBJECT_GC_NEW(SeqIterObject, &_alifSeqIterType_);
	}

	// 0 = track, 1 = untrack, 2 = gcDel
	void alifRustC_objects_gcOp(AlifIntT _kind, AlifObject* _o) {
		switch (_kind) {
			case 0: ALIFOBJECT_GC_TRACK(_o); break;
			case 1: ALIFOBJECT_GC_UNTRACK(_o); break;
			default: alifObject_gcDel(_o); break;
		}
	}

	// 0 = فحص متتالية، 1 = العنصر بالمؤشر
	AlifObject* alifRustC_objects_sequenceOp(AlifIntT _kind, AlifObject* _seq, AlifSizeT _index) {
		if (_kind == 0) {
			return alifSequence_check(_seq) ? _seq : nullptr;
		}
		return alifSequence_getItem(_seq, _index);
	}

	// 0 = IndexError, 1 = StopIteration
	AlifIntT alifRustC_objects_exceptionMatchesKind(AlifIntT _kind) {
		return alifErr_exceptionMatches(_kind == 0 ? _alifExcIndexError_ : _alifExcStopIteration_) ? 1 : 0;
	}
}

AlifObject* alifSeqIter_new(AlifObject* _seq) { // 15
	return alifRustAbstract_seqIterNew(_seq);
}



static void iter_dealloc(SeqIterObject* _it) {
	alifRustAbstract_iterDealloc((AlifObject*)_it);
}



static AlifObject* iter_iterNext(AlifObject* iterator) { // 48
	return alifRustAbstract_iterNext(iterator);
}









AlifTypeObject _alifSeqIterType_ = { // 144
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "مكرر",
	.basicSize = sizeof(SeqIterObject),

	.dealloc = (Destructor)iter_dealloc,
	.getAttro = alifObject_genericGetAttr,               
	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_HAVE_GC,

	.iter = alifObject_selfIter,
	.iterNext = iter_iterNext,
};
