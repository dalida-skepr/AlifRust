#include "alif.h"

#include "AlifCore_Cell.h"
#include "AlifCore_ModSupport.h"
#include "AlifCore_Object.h"


#define ALIFCELL_CAST(_op) ALIF_CAST(AlifCellObject*, _op)

extern "C" {
	AlifObject* alifRustCell_new(AlifObject*);
	AlifIntT alifRustCell_set(AlifObject*, AlifObject*);
	AlifIntT alifRustCell_traverse(AlifObject*, VisitProc, void*);
}

AlifObject* alifCell_new(AlifObject* _obj) { // 10
	// نُقلت إلى رست: الحجز عبر جسر، وكتابة الحقل الوحيد، ثم التتبّع.
	return alifRustCell_new(_obj);
}


static AlifObject* cell_new(AlifTypeObject* _type,
	AlifObject* _args, AlifObject* _kwargs) { // 36
	AlifObject* returnValue{};
	AlifObject* obj{};

	if (!_ALIFARG_NOKEYWORDS("خلية", _kwargs)) {
		goto exit;
	}
	/* min = 0: we allow the cell to be empty */
	if (!alifArg_unpackTuple(_args, "خلية", 0, 1, &obj)) {
		goto exit;
	}
	returnValue = alifCell_new(obj);

exit:
	return returnValue;
}


AlifIntT alifCell_set(AlifObject* _op, AlifObject* _value) { // 63
	// نُقلت إلى رست: فحص النوع ثم التبديل مع المرجع الجديد.
	return alifRustCell_set(_op, _value);
}









AlifTypeObject _alifCellType_ = { // 151
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "خلية",
	.basicSize = sizeof(AlifCellObject),
	//.dealloc = (Destructor)cell_dealloc,
	//.repr = (ReprFunc)cell_repr,
	.getAttro = alifObject_genericGetAttr,
	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_HAVE_GC,
	.traverse = alifRustCell_traverse,
	.new_ = cell_new
};

extern "C" {
	// الحجز يبقى في ++C بقرار مسجَّل (NOTES.md: «الموزِّع: مؤجَّل لا ملغى»)، فرست تطلبه
	// بنداء واحد وتكتب حقولها بنفسها عبر المرآة.
	void* alifRustC_cell_alloc() {
		return (void*)ALIFOBJECT_GC_NEW(AlifCellObject, &_alifCellType_);
	}

	void alifRustC_cell_track(void* _o) {
		ALIFOBJECT_GC_TRACK((AlifObject*)_o);
	}

	void* alifRustC_cell_type() {
		return (void*)&_alifCellType_;
	}

	void alifRustC_cell_setTakeRef(void* _cell, void* _value) {
		alifCell_setTakeRef((AlifCellObject*)_cell, (AlifObject*)_value);
	}

	void alifRustC_cell_layout(AlifUSizeT* _out) {
		_out[0] = sizeof(AlifCellObject);
		_out[1] = offsetof(AlifCellObject, ref);
	}
}
