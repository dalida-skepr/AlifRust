#include "alif.h"

#include "AlifCore_Eval.h"
#include "AlifCore_FreeList.h"
#include "AlifCore_GC.h"
#include "AlifCore_ModSupport.h"
#include "AlifCore_Object.h"


#include "clinic/TupleObject.cpp.h"


// Bodies of this family now live in rust-port/objects/src/lib.rs. Each function
// below is a forwarder: one call and a return, no logic. Read
// benchmarks/eval/tuple-ownership-audit.md before changing any of them - the empty
// singleton comes back borrowed from four of them, and tuple_alloc hands out an
// untracked object with stale slots.
extern "C" {
	AlifObject* alifRustObjects_tupleAlloc(AlifSizeT);
	AlifObject* alifRustObjects_tupleEmpty();
	AlifObject* alifRustObjects_tupleNew(AlifSizeT);
	AlifObject* alifRustObjects_tuplePack(AlifSizeT, AlifObject* const*);
	AlifObject* alifRustObjects_tupleFromArray(AlifObject* const*, AlifSizeT);
	AlifObject* alifRustObjects_tupleFromStackRefSteal(const AlifStackRef*, AlifSizeT);
	void alifRustObjects_tupleDealloc(AlifObject*);
	AlifIntT alifRustObjects_tupleFreeListPush(AlifObject*);
	AlifObject* alifRustObjects_tupleItem(AlifObject*, AlifSizeT);
	AlifSizeT alifRustObjects_tupleLength(AlifObject*);
	AlifObject* alifRustObjects_tupleSlice(AlifObject*, AlifSizeT, AlifSizeT);
	AlifObject* alifRustObjects_tupleGetSlice(AlifObject*, AlifSizeT, AlifSizeT);
	AlifSizeT alifRustObjects_tupleSize(AlifObject*);
}

static inline AlifIntT maybe_freeListPush(AlifTupleObject*); // 21



static AlifTupleObject* tuple_alloc(AlifSizeT _size) {
	// شوّاظ إلى alifRustObjects_tupleAlloc (رست).
	return (AlifTupleObject*)alifRustObjects_tupleAlloc(_size);
}

static inline AlifObject* tuple_getEmpty(void) {
	// شوّاظ إلى alifRustObjects_tupleEmpty: الصفّ الفارغ يُرجَع مستعارًا.
	return alifRustObjects_tupleEmpty();
}

AlifObject* alifTuple_new(AlifSizeT _size) {
	// شوّاظ إلى alifRustObjects_tupleNew (رست).
	return alifRustObjects_tupleNew(_size);
}


AlifSizeT alifTuple_size(AlifObject* _op) {
	// شوّاظ إلى alifRustObjects_tupleSize (رست).
	return alifRustObjects_tupleSize(_op);
}


AlifObject* alifTuple_getItem(AlifObject* _op, AlifSizeT _i) { // 96
	if (!ALIFTUPLE_CHECK(_op)) {
		//ALIFERR_BADINTERNALCALL();
		return nullptr;
	}
	if (_i < 0 or _i >= ALIF_SIZE(_op)) {
		alifErr_setString(_alifExcIndexError_, "مؤشر المترابطة خارج النطاق");
		return nullptr;
	}
	return ((AlifTupleObject*)_op)->item[_i];
}



AlifObject* alifTuple_pack(AlifSizeT _n, ...) {
	// شوّاظ إلى alifRustObjects_tuplePack (رست): الوحيد الذي ليس سطرًا، لأن
	// Rust لا يأخذ va_list. يُجمع الوسائط في مصفوفة ثم يُمرَّر المؤشر والعدد.
	if (_n == 0) {
		return alifRustObjects_tupleEmpty();
	}
	/* `small` اسم ماكرو في ترويسات ويندوز (rpcndr.h: #define small char)، فـMSVC
	   يقرأ `AlifObject* small[16]` كـ`AlifObject* char[16]` ويسقط بـC2062.
	   الاسم هنا محلي ولا يُصدَّر، فتغييره لا يمسّ شيئًا خارج هذا الملف. */
	AlifObject* localItems[16];
	AlifObject** items = (_n <= 16) ? localItems : (AlifObject**)alifMem_dataAlloc(sizeof(AlifObject*) * (AlifUSizeT)_n);
	if (items == nullptr) {
		return nullptr;
	}
	va_list vArgs;
	va_start(vArgs, _n);
	for (AlifSizeT i_ = 0; i_ < _n; i_++) {
		items[i_] = va_arg(vArgs, AlifObject*);
	}
	va_end(vArgs);
	AlifObject* result = alifRustObjects_tuplePack(_n, items);
	if (items != localItems) {
		alifMem_dataFree(items);
	}
	return result;
}




static void tuple_dealloc(AlifObject** _self) {
	// شوّاظ إلى alifRustObjects_tupleDealloc (رست). إطار سلة المهملات في الجسر.
	alifRustObjects_tupleDealloc((AlifObject*)_self);
}


static AlifObject* tuple_repr(AlifObject* _self) { // 216
	AlifTupleObject* v = ALIFTUPLE_CAST(_self);
	AlifSizeT n = ALIFTUPLE_GET_SIZE(v);
	if (n == 0) {
		return alifUStr_fromString("()");
	}

	/* While not mutable, it is still possible to end up with a cycle in a
	   tuple through an object that stores itself within a tuple (and thus
	   infinitely asks for the repr of itself). This should only be
	   possible within a type. */
	int res = alif_reprEnter((AlifObject*)v);
	if (res != 0) {
		return res > 0 ? alifUStr_fromString("(...)") : nullptr;
	}

	AlifSizeT prealloc{};
	if (n > 1) {
		// "(" + "1" + ", 2" * (len - 1) + ")"
		prealloc = 1 + 1 + (2 + 1) * (n - 1) + 1;
	}
	else {
		// "(1,)"
		prealloc = 4;
	}
	AlifUStrWriter* writer = alifUStrWriter_create(prealloc);
	if (writer == nullptr) {
		goto error;
	}

	if (alifUStrWriter_writeChar(writer, '(') < 0) {
		goto error;
	}

	/* Do repr() on each element. */
	for (AlifSizeT i = 0; i < n; ++i) {
		if (i > 0) {
			if (alifUStrWriter_writeChar(writer, ',') < 0) {
				goto error;
			}
			if (alifUStrWriter_writeChar(writer, ' ') < 0) {
				goto error;
			}
		}

		if (alifUStrWriter_writeRepr(writer, v->item[i]) < 0) {
			goto error;
		}
	}

	if (n == 1) {
		if (alifUStrWriter_writeChar(writer, ',') < 0) {
			goto error;
		}
	}
	if (alifUStrWriter_writeChar(writer, ')') < 0) {
		goto error;
	}

	alif_reprLeave((AlifObject*)v);
	return alifUStrWriter_finish(writer);

error:
	alifUStrWriter_discard(writer);
	alif_reprLeave((AlifObject*)v);
	return nullptr;
}



// 304
#if SIZEOF_ALIF_UHASH_T > 4
#define ALIFHASH_XXPRIME_1 ((AlifUHashT)11400714785074694791ULL)
#define ALIFHASH_XXPRIME_2 ((AlifUHashT)14029467366897019727ULL)
#define ALIFHASH_XXPRIME_5 ((AlifUHashT)2870177450012600261ULL)
#define ALIFHASH_XXROTATE(x) ((x << 31) | (x >> 33))  /* Rotate left 31 bits */
#else
#define ALIFHASH_XXPRIME_1 ((AlifUHashT)2654435761UL)
#define ALIFHASH_XXPRIME_2 ((AlifUHashT)2246822519UL)
#define ALIFHASH_XXPRIME_5 ((AlifUHashT)374761393UL)
#define ALIFHASH_XXROTATE(x) ((x << 13) | (x >> 19))  /* Rotate left 13 bits */
#endif


static AlifHashT tuple_hash(AlifObject* _op) { // 318
	AlifTupleObject* v = ALIFTUPLE_CAST(_op);
	AlifSizeT len = ALIF_SIZE(v);
	AlifObject** item = v->item;

	AlifUHashT acc = ALIFHASH_XXPRIME_5;
	for (AlifSizeT i = 0; i < len; i++) {
		AlifUHashT lane = alifObject_hash(item[i]);
		if (lane == (AlifUHashT)-1) {
			return -1;
		}
		acc += lane * ALIFHASH_XXPRIME_2;
		acc = ALIFHASH_XXROTATE(acc);
		acc *= ALIFHASH_XXPRIME_1;
	}

	/* Add input length, mangled to keep the historical value of hash(()). */
	acc += len ^ (ALIFHASH_XXPRIME_5 ^ 3527539UL);

	if (acc == (AlifUHashT)-1) {
		return 1546275796;
	}
	return acc;
}



static AlifSizeT tuple_length(AlifObject* self) {
	// شوّاظ إلى alifRustObjects_tupleLength (رست).
	return alifRustObjects_tupleLength(self);
}


static AlifObject* tuple_item(AlifObject* _op, AlifSizeT _i) {
	// شوّاظ إلى alifRustObjects_tupleItem (رست).
	return alifRustObjects_tupleItem(_op, _i);
}


AlifObject* _alifTuple_fromArray(AlifObject* const* _src, AlifSizeT _n) {
	// شوّاظ إلى alifRustObjects_tupleFromArray (رست).
	return alifRustObjects_tupleFromArray(_src, _n);
}



AlifObject* _alifTuple_fromStackRefSteal(const AlifStackRef* _src, AlifSizeT _n) {
	// شوّاظ إلى alifRustObjects_tupleFromStackRefSteal (رست).
	return alifRustObjects_tupleFromStackRefSteal(_src, _n);
}


static AlifObject* tuple_slice(AlifTupleObject* a, AlifSizeT ilow,
	AlifSizeT ihigh) {
	// شوّاظ إلى alifRustObjects_tupleSlice (رست).
	return alifRustObjects_tupleSlice((AlifObject*)a, ilow, ihigh);
}


AlifObject* alifTuple_getSlice(AlifObject* _op,
	AlifSizeT _i, AlifSizeT _j) {
	// شوّاظ إلى alifRustObjects_tupleGetSlice (رست).
	return alifRustObjects_tupleGetSlice(_op, _i, _j);
}


static AlifObject* tuple_concat(AlifObject* _aa, AlifObject* _bb) { // 462
	AlifTupleObject* a = ALIFTUPLE_CAST(_aa);
	if (ALIF_SIZE(a) == 0 and ALIFTUPLE_CHECKEXACT(_bb)) {
		return ALIF_NEWREF(_bb);
	}
	if (!ALIFTUPLE_CHECK(_bb)) {
		alifErr_format(_alifExcTypeError_,
			"يمكن جمع مترابطة فقط (وليس \"%.200s\") لمترابطة",
			ALIF_TYPE(_bb)->name);
		return nullptr;
	}
	AlifTupleObject* b = (AlifTupleObject*)_bb;

	if (ALIF_SIZE(b) == 0 and ALIFTUPLE_CHECKEXACT(a)) {
		return ALIF_NEWREF(a);
	}
	AlifSizeT size = ALIF_SIZE(a) + ALIF_SIZE(b);
	if (size == 0) {
		return tuple_getEmpty();
	}

	AlifTupleObject* np = tuple_alloc(size);
	if (np == nullptr) {
		return nullptr;
	}

	AlifObject** src = a->item;
	AlifObject** dest = np->item;
	for (AlifSizeT i = 0; i < ALIF_SIZE(a); i++) {
		AlifObject* v = src[i];
		dest[i] = ALIF_NEWREF(v);
	}

	src = b->item;
	dest = np->item + ALIF_SIZE(a);
	for (AlifSizeT i = 0; i < ALIF_SIZE(b); i++) {
		AlifObject* v = src[i];
		dest[i] = ALIF_NEWREF(v);
	}

	ALIFOBJECT_GC_TRACK(np);
	return (AlifObject*)np;
}



static AlifObject* tuple_subTypeNew(AlifTypeObject*, AlifObject*); // 690


static AlifObject* tuple_newImpl(AlifTypeObject* _type, AlifObject* _iterable) { // 706
	if (_type != &_alifTupleType_)
		return tuple_subTypeNew(_type, _iterable);

	if (_iterable == nullptr) {
		return tuple_getEmpty();
	}
	else {
		return alifSequence_tuple(_iterable);
	}
}

static AlifObject* tuple_vectorCall(AlifObject* _type, AlifObject* const* _args,
	AlifUSizeT _nargsf, AlifObject* _kwnames) { // 721
	if (!_ALIFARG_NOKWNAMES("مترابطة", _kwnames)) {
		return nullptr;
	}

	AlifSizeT nargs = ALIFVECTORCALL_NARGS(_nargsf);
	if (!_ALIFARG_CHECKPOSITIONAL("مترابطة", nargs, 0, 1)) {
		return nullptr;
	}

	if (nargs) {
		return tuple_newImpl(ALIFTYPE_CAST(_type), _args[0]);
	}
	else {
		return tuple_getEmpty();
	}
}

static AlifObject* tuple_subTypeNew(AlifTypeObject* _type, AlifObject* _iterable) { // 742
	AlifObject* tmp{}, * newobj{}, * item{};
	AlifSizeT i{}, n{};

	tmp = tuple_newImpl(&_alifTupleType_, _iterable);
	if (tmp == nullptr)
		return nullptr;
	newobj = _type->alloc(_type, n = ALIFTUPLE_GET_SIZE(tmp));
	if (newobj == nullptr) {
		ALIF_DECREF(tmp);
		return nullptr;
	}
	for (i = 0; i < n; i++) {
		item = ALIFTUPLE_GET_ITEM(tmp, i);
		ALIFTUPLE_SET_ITEM(newobj, i, ALIF_NEWREF(item));
	}
	ALIF_DECREF(tmp);

	if (!ALIFOBJECT_GC_IS_TRACKED(newobj)) {
		ALIFOBJECT_GC_TRACK(newobj);
	}
	return newobj;
}

static AlifSequenceMethods tupleAsSequence = { // 777
	tuple_length,
	tuple_concat,
	0,//tuple_repeat,
	tuple_item,
	0,
	0,
	0,
	0,//tuple_contains,
};


static AlifObject* tuple___getnewargs__Impl(AlifTupleObject* _self) { // 846
	return alif_buildValue("(N)", tuple_slice(_self, 0, ALIF_SIZE(_self)));
}


static AlifMethodDef _tupleMethods_[] = { // 853
	TUPLE___GETNEWARGS___METHODDEF
	{nullptr,              nullptr}           /* sentinel */
};


static AlifObject* tuple_iter(AlifObject* _seq); // 863

AlifTypeObject _alifTupleType_ = { // 865
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "مترابطة",
	.basicSize = sizeof(AlifTupleObject) - sizeof(AlifObject*),
	.itemSize = sizeof(AlifObject*),
	.dealloc = (Destructor)tuple_dealloc,
	.repr = tuple_repr,
	.asSequence = &tupleAsSequence,
	.hash = tuple_hash,
	.getAttro = alifObject_genericGetAttr,
	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_HAVE_GC |
		ALIF_TPFLAGS_BASETYPE | ALIF_TPFLAGS_TUPLE_SUBCLASS |
		_ALIF_TPFLAGS_MATCH_SELF | ALIF_TPFLAGS_SEQUENCE,
	.iter = tuple_iter,
	.methods = _tupleMethods_,
	.new_ = tuple_new,
	.free = alifObject_gcDel,
	.versionTag = _ALIF_TYPE_VERSION_TUPLE,
	.vectorCall = tuple_vectorCall,
};


AlifIntT _alifTuple_resize(AlifObject** _pv, AlifSizeT _newSize) { // 922
	AlifTupleObject* v_{};
	AlifTupleObject* sv_{};
	AlifSizeT i_{};
	AlifSizeT oldSize{};

	v_ = (AlifTupleObject*)*_pv;
	if (v_ == nullptr or !ALIF_IS_TYPE(v_, &_alifTupleType_) or
		(ALIF_SIZE(v_) != 0 and ALIF_REFCNT(v_) != 1)) {
		*_pv = 0;
		ALIF_XDECREF(v_);
		//ALIFERR_BADINTERNALCALL();
		return -1;
	}

	oldSize = ALIF_SIZE(v_);
	if (oldSize == _newSize) {
		return 0;
	}
	if (_newSize == 0) {
		ALIF_DECREF(v_);
		*_pv = tuple_getEmpty();
		return 0;
	}
	if (oldSize == 0) {
		ALIF_DECREF(v_);
		*_pv = alifTuple_new(_newSize);
		return *_pv == nullptr ? -1 : 0;
	}

	if (ALIFOBJECT_GC_IS_TRACKED(v_)) {
		ALIFOBJECT_GC_UNTRACK(v_);
	}
	for (i_ = _newSize; i_ < oldSize; i_++) {
		ALIF_CLEAR(v_->item[i_]);
	}
	_ALIFREFTRACERTRACK((AlifObject*)v_, AlifRefTracerEvent_::Alif_RefTracer_Destroy);

	sv_ = ALIFOBJECT_GC_RESIZE(AlifTupleObject, v_, _newSize);
	if (sv_ == nullptr) {
		*_pv = nullptr;
		alifObject_gcDel(v_);
		return -1;
	}
	_alif_newReferenceNoTotal((AlifObject*)sv_);
	if (_newSize > oldSize)
		memset(&sv_->item[oldSize], 0,
			sizeof(*sv_->item) * (_newSize - oldSize));
	*_pv = (AlifObject*)sv_;
	ALIFOBJECT_GC_TRACK(sv_);
	return 0;
}





/* -------------------------------  Tuple Iterator ------------------------------- */

static void tupleIter_dealloc(AlifTupleIterObject* _it) { // 986
	ALIFOBJECT_GC_UNTRACK(_it);
	ALIF_XDECREF(_it->seq);
	alifObject_gcDel(_it);
}

static AlifObject* tupleIter_next(AlifObject* _obj) { // 1001
	AlifTupleIterObject* it = (AlifTupleIterObject*)_obj;
	AlifTupleObject* seq{};
	AlifObject* item{};

	seq = it->seq;
	if (seq == nullptr)
		return nullptr;

	if (it->index < ALIFTUPLE_GET_SIZE(seq)) {
		item = ALIFTUPLE_GET_ITEM(seq, it->index);
		++it->index;
		return ALIF_NEWREF(item);
	}

	it->seq = nullptr;
	ALIF_DECREF(seq);
	return nullptr;
}

AlifTypeObject _alifTupleIterType_ = { // 1076
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "مترابطة_تكرار",
	.basicSize = sizeof(AlifTupleIterObject),
	/* methods */
	.dealloc = (Destructor)tupleIter_dealloc,
	.getAttro = alifObject_genericGetAttr,
	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_HAVE_GC,
	//.traverse = (TraverseProc)tupleIter_traverse,
	.iter = alifObject_selfIter,
	.iterNext = tupleIter_next,
	//.methods = tupleIter_methods,
};



static AlifObject* tuple_iter(AlifObject* _seq) { // 1109
	AlifTupleIterObject* it{};

	if (!ALIFTUPLE_CHECK(_seq)) {
		//ALIFERR_BADINTERNALCALL();
		return nullptr;
	}
	it = ALIFOBJECT_GC_NEW(AlifTupleIterObject, &_alifTupleIterType_);
	if (it == nullptr)
		return nullptr;
	it->index = 0;
	it->seq = (AlifTupleObject*)ALIF_NEWREF(_seq);
	ALIFOBJECT_GC_TRACK(it);
	return (AlifObject*)it;
}




static inline AlifIntT maybe_freeListPush(AlifTupleObject* _op) {
	// شوّاظ إلى alifRustObjects_tupleFreeListPush (رست).
	return alifRustObjects_tupleFreeListPush((AlifObject*)_op);
}
