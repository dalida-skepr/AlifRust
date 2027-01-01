#include "alif.h"

#include "AlifCore_Abstract.h"
#include "AlifCore_BytesObject.h"
#include "AlifCore_Eval.h"
#include "AlifCore_Object.h"
#include "AlifCore_Long.h"
#include "BytesObject.h"






char _alifByteArrayEmptyString_[] = "";

// أجسام هذه العائلة في rust-port/objects/src/bytearray.rs.
// عيب حجم المصفوفة (الحجم المنطقي لا طول المخزن) سلوك المرجع، منقول كما هو.
extern "C" {
	AlifObject* alifRustObjects_byteArrayFromStringAndSize(const char*, AlifSizeT);
	AlifIntT alifRustObjects_byteArrayResize(AlifObject*, AlifSizeT);
	AlifObject* alifRustObjects_byteArrayAppendImpl(AlifObject*, AlifIntT);
	AlifObject* alifRustObjects_byteArrayExtend(AlifObject*, AlifObject*);
	AlifIntT alifRustObjects_byteArraySetSliceLinear(AlifObject*, AlifSizeT, AlifSizeT,
		char*, AlifSizeT);
	AlifIntT alifRustObjects_byteArraySetSlice(AlifObject*, AlifSizeT, AlifSizeT, AlifObject*);
}

static AlifIntT _get_bytevalue(AlifObject* _arg, AlifIntT* _value) { // 23
	AlifIntT overflow{};
	long faceValue = alifLong_asLongAndOverflow(_arg, &overflow);

	if (faceValue == -1 and alifErr_occurred()) {
		*_value = -1;
		return 0;
	}
	if (faceValue < 0 or faceValue >= 256) {
		/* this includes an overflow in converting to C long */
		alifErr_setString(_alifExcValueError_, "الثمانية يجب أن تكون في المدى(0, 256)");
		*_value = -1;
		return 0;
	}

	*_value = faceValue;
	return 1;
}



static AlifIntT can_resize(AlifByteArrayObject* self) { // 67
	if (self->exports > 0) {
		//alifErr_setString(_alifExcBufferError_, "Existing exports of data: object cannot be re-sized");
		return 0;
	}
	return 1;
}


static AlifIntT _can_resize(AlifByteArrayObject* _self) { // 70
	if (_self->exports > 0) {
		//alifErr_setString(_alifExcBufferError_,
		//	"تصدير بيانات متاحة: كائن لا يمكن إعادة تحجيمه");
		return 0;
	}
	return 1;
}

#include "clinic/ByteArrayObject.cpp.h"



AlifObject* alifByteArray_fromStringAndSize(const char* _bytes, AlifSizeT _size) { // 108
	return alifRustObjects_byteArrayFromStringAndSize(_bytes, _size);
}



AlifIntT alifByteArray_resize(AlifObject* _self, AlifSizeT _requestedSize) { // 170
	return alifRustObjects_byteArrayResize(_self, _requestedSize);
}












static AlifIntT byteArray_setSliceLinear(AlifByteArrayObject* _self, AlifSizeT _lo,
	AlifSizeT _hi, char* _bytes, AlifSizeT _bytesLen) { // 443
	// شوّاظ إلى alifRustObjects_byteArraySetSliceLinear (رست).
	return alifRustObjects_byteArraySetSliceLinear((AlifObject*)_self, _lo, _hi,
		_bytes, _bytesLen);
}






















static AlifObject* byteArray_appendImpl(AlifByteArrayObject* _self,
	AlifIntT _item) { // 1784
	return alifRustObjects_byteArrayAppendImpl((AlifObject*)_self, _item);
}



static AlifObject* byteArray_extend(AlifByteArrayObject* _self,
	AlifObject* _iterableOfInts) { // 1813
	// شوّاظ إلى alifRustObjects_byteArrayExtend (رست).
	return alifRustObjects_byteArrayExtend((AlifObject*)_self, _iterableOfInts);
}









static AlifMethodDef _byteArrayMethods_[] = { // 2315
	BYTEARRAY_APPEND_METHODDEF


	BYTEARRAY_EXTEND_METHODDEF


	{nullptr}
};







static AlifObject* byteArray_iter(AlifObject*); // 2413


AlifTypeObject _alifByteArrayType_ = { // 2389
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "مصفوفة_ثمانية",
	.basicSize = sizeof(AlifByteArrayObject),
	.getAttro = alifObject_genericGetAttr,
	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE |
		_ALIF_TPFLAGS_MATCH_SELF,
	.iter = byteArray_iter,
	.methods = _byteArrayMethods_,
	.alloc = alifType_genericAlloc,
	.new_ = alifType_genericNew,
	.free = alifMem_objFree,
	.versionTag = _ALIF_TYPE_VERSION_BYTEARRAY,
};





/*********************** Bytearray Iterator ****************************/

class BytesIterObject { // 2461
public:
	ALIFOBJECT_HEAD;
	AlifSizeT itIndex{};
	AlifByteArrayObject *itSeq{}; /* Set to nullptr when iterator is exhausted */
};

static void byteArrayIter_dealloc(BytesIterObject* _it) { // 2467
	ALIFOBJECT_GC_UNTRACK(_it);
	ALIF_XDECREF(_it->itSeq);
	alifObject_gcDel(_it);
}

static AlifObject* byteArrayIter_next(BytesIterObject* _it) { // 2482
	AlifByteArrayObject* seq{};

	seq = _it->itSeq;
	if (seq == nullptr)
		return nullptr;

	if (_it->itIndex < ALIFBYTEARRAY_GET_SIZE(seq)) {
		return _alifLong_fromUnsignedChar(
			(unsigned char)ALIFBYTEARRAY_AS_STRING(seq)[_it->itIndex++]);
	}

	_it->itSeq = nullptr;
	ALIF_DECREF(seq);
	return nullptr;
}

AlifTypeObject _alifByteArrayIterType_ = { // 2563
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "تكرار_مصفوفة_ثمانية",
	.basicSize = sizeof(BytesIterObject),
	/* methods */
	.dealloc = (Destructor)byteArrayIter_dealloc,
	.getAttro = alifObject_genericGetAttr,
	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_HAVE_GC,
	//.traverse = (TraverseProc)byteArrayIter_traverse,
	.iter = alifObject_selfIter,
	.iterNext = (IterNextFunc)byteArrayIter_next,
	//.methods = _byteArrayIterMethods_,
};




static AlifObject* byteArray_iter(AlifObject* _seq) { // 2596
	BytesIterObject* it{};

	if (!ALIFBYTEARRAY_CHECK(_seq)) {
		//ALIFERR_BADINTERNALCALL();
		return nullptr;
	}
	it = ALIFOBJECT_GC_NEW(BytesIterObject, &_alifByteArrayIterType_);
	if (it == nullptr)
		return nullptr;
	it->itIndex = 0;
	it->itSeq = (AlifByteArrayObject*)ALIF_NEWREF(_seq);
	ALIFOBJECT_GC_TRACK(it);
	return (AlifObject*)it;
}



// `byteArray_setSlice` is a static in this object and stays C++, so the Rust side
// reaches it through this wrapper. Declared in rust-port/objects/bridges.cpp.
extern "C" AlifIntT _alifByteArray_setSliceForRust(AlifByteArrayObject* _self,
	AlifSizeT _lo, AlifSizeT _hi, AlifObject* _it) {
	return alifRustObjects_byteArraySetSlice((AlifObject*)_self, _lo, _hi, _it);
}

// جسور القطع: تخطيط AlifBuffer يبقى هنا، ورست بتملك المخزن.
extern "C" {
	AlifIntT alifRustC_objects_bufferSimple() { return ALIFBUF_SIMPLE; }
	AlifIntT alifRustC_objects_getBufferView(AlifObject* _x, void* _view, AlifIntT _flags) {
		return alifObject_getBuffer(_x, (AlifBuffer*)_view, _flags);
	}
	// التعريف في rust-port/objects/bridges_numeric.cpp (بيت الجسور) - هنا تصريح فقط.
	extern "C" void alifRustC_objects_bufferReleaseView(void* _view);
	void alifRustC_objects_byteArraySetSliceTypeError(AlifObject* _v) {
		alifErr_format(_alifExcTypeError_,
			"لا يمكن ضبط قطع مصفوفة_ثمانية من %.100s", ALIF_TYPE(_v)->name);
	}
}
