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

static AlifIntT byteArray_setSlice(AlifByteArrayObject* _self,
	AlifSizeT _lo, AlifSizeT _hi, AlifObject* _values) { // 527
	AlifSizeT needed{};
	void* bytes{};
	AlifBuffer vbytes{};
	AlifIntT res = 0;

	vbytes.len = -1;
	if (_values == (AlifObject*)_self) {
		AlifIntT err;
		_values = alifByteArray_fromStringAndSize(ALIFBYTEARRAY_AS_STRING(_values),
			ALIFBYTEARRAY_GET_SIZE(_values));
		if (_values == nullptr)
			return -1;
		err = byteArray_setSlice(_self, _lo, _hi, _values);
		ALIF_DECREF(_values);
		return err;
	}
	if (_values == nullptr) {
		bytes = nullptr;
		needed = 0;
	}
	else {
		if (alifObject_getBuffer(_values, &vbytes, ALIFBUF_SIMPLE) != 0) {
			alifErr_format(_alifExcTypeError_,
				"لا يمكن ضبط قطع مصفوفة_ثمانية من %.100s",
				ALIF_TYPE(_values)->name);
			return -1;
		}
		needed = vbytes.len;
		bytes = vbytes.buf;
	}

	if (_lo < 0)
		_lo = 0;
	if (_hi < _lo)
		_hi = _lo;
	if (_hi > ALIF_SIZE(_self))
		_hi = ALIF_SIZE(_self);

	res = byteArray_setSliceLinear(_self, _lo, _hi, (char*)bytes, needed);
	if (vbytes.len != -1)
		alifBuffer_release(&vbytes);
	return res;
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
	return byteArray_setSlice(_self, _lo, _hi, _it);
}
