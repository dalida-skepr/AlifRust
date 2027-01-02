// What the slice port needs from C++: the object allocation and the error paths.
//
// The freelist and GC tracking stay on this side on purpose. The Rust side asks for
// a slice and gets a tracked object back; it never sees ALIF_FREELIST_POP or the
// GC macros, so it cannot get them wrong.
#include "alif.h"
#include "AlifCore_Eval.h"
#include "AlifCore_Errors.h"
#include "ByteArrayObject.h"
#include "ObjImpl.h"
#include "SliceObject.h"
#include "DictObject.h"
#include "TupleObject.h"
#include "FloatObject.h"
#include "LongObject.h"
#include "AlifCore_Long.h"
#include "AlifCore_ModSupport.h"
#include <cfloat>
#include "AlifCore_Abstract.h"
#include "AlifCore_Dict.h"
#include "SetObject.h"
#include "StringLib/Equal.h"

// The set dummy key. SetObject.cpp defines DUMMY as &_dummyStruct_ and the symbol is
// global there, so the same pointer is reachable here without redefining the macro.
extern AlifObject _dummyStruct_;
#include "AlifCore_FreeList.h"
#include "AlifCore_GC.h"
#include "AlifCore_StackRef.h"

// Defined in SliceObject.cpp; the builder owns the freelist and the GC tracking.
AlifSliceObject* _alifBuildSlice_consume2(AlifObject*, AlifObject*, AlifObject*);

extern "C" {
	AlifIntT alifRustObjects_richCompareBool(void*, void*, AlifIntT);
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
} // end extern "C" - anything below declares its own linkage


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

	// tuple_concat's error needs the type name, which lives behind a macro.
	void alifRustC_objects_tupleConcatError(AlifObject* _o) {
		alifErr_format(_alifExcTypeError_,
			"يمكن جمع مترابطة فقط (وليس \"%.200s\") لمترابطة", ALIF_TYPE(_o)->name);
	}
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

// ---- float ------------------------------------------------------------------
//
// The freelist, the object allocator and the slot dispatch stay here. Rust asks for a
// float and gets one with its type set; it never sees ALIF_FREELIST_POP or
// _alifObject_init.

extern "C" {
	// Freelist pop, or a fresh allocation plus init. A popped float keeps its type and
	// its reference: only val is written by the caller.
	AlifObject* alifRustC_objects_floatAlloc() {
		AlifFloatObject* op_ = ALIF_FREELIST_POP(AlifFloatObject, floats);
		if (op_ == nullptr) {
			op_ = (AlifFloatObject*)alifMem_objAlloc(sizeof(AlifFloatObject));
			if (!op_) {
				return nullptr;
			}
			_alifObject_init((AlifObject*)op_, &_alifFloatType_);
		}
		return (AlifObject*)op_;
	}

	void alifRustC_objects_floatFreeExact(AlifObject* _o) {
		ALIF_FREELIST_FREE(floats, FLOATS, _o, alifMem_objFree);
	}

	AlifIntT alifRustC_objects_isExactFloat(AlifObject* _o) { return ALIFFLOAT_CHECKEXACT(_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_isFloat(AlifObject* _o) { return ALIFFLOAT_CHECK(_o) ? 1 : 0; }
	double alifRustC_objects_floatValue(AlifObject* _o) { return ALIFFLOAT_AS_DOUBLE(_o); }
	void alifRustC_objects_setFloatValue(AlifObject* _o, double _v) { ((AlifFloatObject*)_o)->val = _v; }
	void alifRustC_objects_typeFree(AlifObject* _o) { ALIF_TYPE(_o)->free(_o); }

	AlifIntT alifRustC_objects_isLong(AlifObject* _o) { return ALIFLONG_CHECK(_o) ? 1 : 0; }
	double alifRustC_objects_longAsDouble(AlifObject* _o) { return alifLong_asDouble(_o); }

	AlifObject* alifRustC_objects_notImplementedNewRef() { return ALIF_NEWREF(ALIF_NOTIMPLEMENTED); }
	AlifIntT alifRustC_objects_errorOccurred() { return alifErr_occurred() ? 1 : 0; }
}

// ---- float: the number slot and the repr ------------------------------------

extern "C" {
	// nb_ == nullptr or nb_->float_ == nullptr is one condition in the C++, and the
	// Rust port needs it as one answer: 0 means "no float slot", so the index
	// fallback runs.
	AlifIntT alifRustC_objects_hasFloatSlot(AlifObject* _o) {
		AlifNumberMethods* nb = ALIF_TYPE(_o)->asNumber;
		return (nb != nullptr and nb->float_ != nullptr) ? 1 : 0;
	}

	AlifIntT alifRustC_objects_hasIndexSlot(AlifObject* _o) {
		AlifNumberMethods* nb = ALIF_TYPE(_o)->asNumber;
		return (nb != nullptr and nb->index != nullptr) ? 1 : 0;
	}

	AlifObject* alifRustC_objects_callFloatSlot(AlifObject* _o) {
		AlifNumberMethods* nb = ALIF_TYPE(_o)->asNumber;
		return (*nb->float_)(_o);
	}

	// The underscore version, because the C++ float code used it: the public
	// alifNumber_index also copies a non-exact long, which would change the value
	// this slot returns.
	AlifObject* alifRustC_objects_indexOf(AlifObject* _o) { return _alifNumber_index(_o); }
	// لا تعريف هنا: AlifObject.cpp يعرّف alifRustC_objects_decref بنفس الجسم.
	// لينكس كان يمرّره بـ-Wl,--allow-multiple-definition (أول تعريف يفوز)، وMSVC
	// لا يمرّره: LNK2005. التعريف الواحد يبقى في نواة ++C، وهذا الملف يعلن فقط.

	char* alifRustC_objects_doubleToString(double _v) {
		return alifOS_doubleToString(_v, 'r', 0, ALIF_DTSF_ADD_DOT_0, nullptr);
	}

	AlifSizeT alifRustC_objects_strlen(const char* _p) { return (AlifSizeT)strlen(_p); }

	AlifObject* alifRustC_objects_uStrFromASCII(const char* _p, AlifSizeT _n) {
		return _alifUStr_fromASCII(_p, _n);
	}

}

// ---- set: the table ---------------------------------------------------------

extern "C" {
	// The table is a C array of SetEntry. Rust gets a pointer to it and asks for
	// entries by index, so the layout stays in this file.
	AlifObject* alifRustC_objects_setTable(AlifObject* _so) {
		return (AlifObject*)((AlifSetObject*)_so)->table;
	}
	AlifUSizeT alifRustC_objects_setMask(AlifObject* _so) {
		return (AlifUSizeT)((AlifSetObject*)_so)->mask;
	}
	AlifSizeT alifRustC_objects_setUsed(AlifObject* _so) {
		return (AlifSizeT)((AlifSetObject*)_so)->used;
	}
	void alifRustC_objects_setUsedSub(AlifObject* _so) {
		AlifSetObject* s = (AlifSetObject*)_so;
		alifAtomic_storeSizeRelaxed(&s->used, s->used - 1);
	}
	void alifRustC_objects_setFreeTable(AlifObject* _so) {
		AlifSetObject* s = (AlifSetObject*)_so;
		if (s->table != s->smallTable) {
			alifMem_dataFree(s->table);
		}
	}

	AlifObject* alifRustC_objects_setEntry(AlifObject* _table, AlifUSizeT _i) {
		return (AlifObject*)(((SetEntry*)_table) + _i);
	}
	AlifObject* alifRustC_objects_setEntryNext(AlifObject* _entry) {
		return (AlifObject*)(((SetEntry*)_entry) + 1);
	}
	AlifObject* alifRustC_objects_setEntryKey(AlifObject* _entry) {
		return ((SetEntry*)_entry)->key;
	}
	void alifRustC_objects_setEntrySetKey(AlifObject* _entry, AlifObject* _key) {
		((SetEntry*)_entry)->key = _key;
	}
	AlifSizeT alifRustC_objects_setEntryHash(AlifObject* _entry) {
		return (AlifSizeT)((SetEntry*)_entry)->hash;
	}
	void alifRustC_objects_setEntrySetHash(AlifObject* _entry, AlifHashT _hash) {
		((SetEntry*)_entry)->hash = _hash;
	}
	AlifObject* alifRustC_objects_setDummy() { return &_dummyStruct_; }

	AlifHashT alifRustC_objects_hashFast(AlifObject* _o) { return alifObject_hashFast(_o); }

	AlifIntT alifRustC_objects_richCompareBool(AlifObject* _a, AlifObject* _b, AlifIntT _op) {
		return alifRustObjects_richCompareBool(_a, _b, _op);
	}
	AlifIntT alifRustC_objects_eqOp() { return ALIF_EQ; }

	AlifIntT alifRustC_objects_uStrEq(AlifObject* _a, AlifObject* _b) { return uStr_eq(_a, _b) ? 1 : 0; }

	void alifRustC_objects_incref(AlifObject* _o) { ALIF_INCREF(_o); }
	void alifRustC_objects_gcUnTrack(AlifObject* _o) { alifObject_gcUnTrack(_o); }
	AlifIntT alifRustC_objects_hasWeakRefs(AlifObject* _o) {
		return ((AlifSetObject*)_o)->weakRefList != nullptr ? 1 : 0;
	}
	void alifRustC_objects_clearWeakRefs(AlifObject* _o) { alifObject_clearWeakRefs(_o); }

	// Same split as the tuple trashcan: 0 means the object was deposited and the body
	// must not run.
	AlifIntT alifRustC_objects_setTrashBegin(AlifObject* _op) {
		AlifThread* tstate = alifThread_get();
		if (tstate->cppRecursionRemaining <= ALIF_TRASHCAN_HEADROOM
			and ALIF_TYPE(_op)->dealloc == _alifSetType_.dealloc) {
			_alifTrashThread_depositObject(tstate, _op);
			return 0;
		}
		tstate->cppRecursionRemaining--;
		return 1;
	}
	void alifRustC_objects_setTrashEnd() {
		AlifThread* tstate = alifThread_get();
		tstate->cppRecursionRemaining++;
		if (tstate->deleteLater and tstate->cppRecursionRemaining > (ALIF_TRASHCAN_HEADROOM * 2)) {
			_alifTrashThread_destroyChain(tstate);
		}
	}
}

extern "C" {
	AlifSizeT alifRustC_objects_setFill(AlifObject* _so) {
		return (AlifSizeT)((AlifSetObject*)_so)->fill;
	}
	void alifRustC_objects_setFillAdd(AlifObject* _so) { ((AlifSetObject*)_so)->fill++; }
	void alifRustC_objects_setUsedAdd(AlifObject* _so) {
		AlifSetObject* s = (AlifSetObject*)_so;
		alifAtomic_storeSizeRelaxed(&s->used, s->used + 1);
	}
	// set_tableResize is static in SetObject.cpp; this wrapper is the only way in, and
	// it is one line so the resize itself stays where the table layout lives.
	AlifIntT _alifSet_resizeForRust(AlifSetObject*, AlifSizeT);
	AlifIntT alifRustC_objects_setResize(AlifObject* _so, AlifSizeT _minUsed) {
		return _alifSet_resizeForRust((AlifSetObject*)_so, _minUsed);
	}
}

extern "C" {
	AlifObject* alifRustC_objects_floatType() { return (AlifObject*)&_alifFloatType_; }
	AlifObject* alifRustC_objects_longZero() { return _alifLong_getZero(); }
	// float_subTypeNew is static in FloatObject.cpp; this wrapper is the only way in.
	AlifObject* _alifFloat_subTypeNewForRust(AlifTypeObject*, AlifObject*);
	AlifObject* alifRustC_objects_floatSubTypeNew(AlifObject* _t, AlifObject* _x) {
		return _alifFloat_subTypeNewForRust((AlifTypeObject*)_t, _x);
	}
	AlifObject* alifRustC_objects_floatFromString(AlifObject* _x) { return alifFloat_fromString(_x); }
	AlifObject* alifRustC_objects_numberFloat(AlifObject* _x) { return alifNumber_float(_x); }
}

extern "C" {
	AlifIntT alifRustC_objects_noKwNames(AlifObject* _kwnames) {
		return _ALIFARG_NOKWNAMES("عشري", _kwnames) ? 1 : 0;
	}
	AlifSizeT alifRustC_objects_vectorCallNargs(AlifUSizeT _nargsf) {
		return (AlifSizeT)ALIFVECTORCALL_NARGS(_nargsf);
	}
	AlifIntT alifRustC_objects_checkPositional(AlifSizeT _nargs, AlifSizeT _min, AlifSizeT _max) {
		return _ALIFARG_CHECKPOSITIONAL("عشري", _nargs, _min, _max) ? 1 : 0;
	}
	AlifObject* alifRustC_objects_longFromDouble(double _v) { return alifLong_fromDouble(_v); }
}

extern "C" {
	// libm's pow plus the errno adjustment, because errno is a C object and Rust has no
	// portable way to it here. The decisions stay in Rust; this is the arithmetic and the
	// error channel.
	double alifRustC_objects_powAdjusted(double _a, double _b) {
		errno = 0;
		double r = pow(_a, _b);
		_alif_adjustErange1(r);
		return r;
	}
	AlifIntT alifRustC_objects_errnoIsSet() { return errno != 0 ? 1 : 0; }
}

extern "C" {
	AlifSizeT alifRustC_objects_asSizeT(AlifObject* _o) { return alifNumber_asSizeT(_o, nullptr); }

	// The bounds come from the same macros the C++ used, so they are computed in one place.
	AlifSizeT alifRustC_objects_ndigitsMax() {
		return (AlifSizeT)((DBL_MANT_DIG - DBL_MIN_EXP) * 0.30103);
	}
	AlifSizeT alifRustC_objects_ndigitsMin() {
		return -(AlifSizeT)((DBL_MAX_EXP + 1) * 0.30103);
	}

	// double_round is the dtoa path and stays in C++.
	AlifObject* _alifFloat_doubleRoundForRust(double, AlifIntT);
	AlifObject* alifRustC_objects_doubleRound(double _x, AlifIntT _ndigits) {
		return _alifFloat_doubleRoundForRust(_x, _ndigits);
	}
}

extern "C" {
	AlifUSizeT alifRustC_objects_setFinger(AlifObject* _so) {
		return (AlifUSizeT)((AlifSetObject*)_so)->finger;
	}
	void alifRustC_objects_setFingerSet(AlifObject* _so, AlifUSizeT _v) {
		((AlifSetObject*)_so)->finger = _v;
	}
	void alifRustC_objects_setPopEmptyError() {
		alifErr_setString(_alifExcKeyError_, "محاولة السحب من مميزة فارغة");
	}
}
// ---- repr: the writer, the re-entry guard, and the format strings -------------
//
// `alifUStr_fromFormat` is variadic and cannot be called from Rust, so the set repr
// asks for one of its three shapes by number. Everything else here is one call.

extern "C" {
	AlifObject* alifRustC_objects_uStrFromString(const char* _p) {
		return alifUStr_fromString(_p);
	}

	AlifIntT alifRustC_objects_reprEnter(AlifObject* _o) { return alif_reprEnter(_o); }
	void alifRustC_objects_reprLeave(AlifObject* _o) { alif_reprLeave(_o); }

	AlifUStrWriter* alifRustC_objects_uStrWriterCreate(AlifSizeT _n) {
		return alifUStrWriter_create(_n);
	}
	AlifIntT alifRustC_objects_uStrWriterWriteChar(AlifUStrWriter* _w, AlifUCS4 _ch) {
		return alifUStrWriter_writeChar(_w, _ch);
	}
	AlifIntT alifRustC_objects_uStrWriterWriteRepr(AlifUStrWriter* _w, AlifObject* _o) {
		return alifUStrWriter_writeRepr(_w, _o);
	}
	AlifObject* alifRustC_objects_uStrWriterFinish(AlifUStrWriter* _w) {
		return alifUStrWriter_finish(_w);
	}
	void alifRustC_objects_uStrWriterDiscard(AlifUStrWriter* _w) {
		alifUStrWriter_discard(_w);
	}

	AlifObject* alifRustC_objects_sequenceList(AlifObject* _o) { return alifSequence_list(_o); }
	AlifObject* alifRustC_objects_objectRepr(AlifObject* _o) { return alifObject_repr(_o); }
	AlifObject* alifRustC_objects_uStrSubString(AlifObject* _s, AlifSizeT _a, AlifSizeT _b) {
		return alifUStr_subString(_s, _a, _b);
	}
	AlifSizeT alifRustC_objects_uStrLength(AlifObject* _s) { return ALIFUSTR_GET_LENGTH(_s); }

	AlifSizeT alifRustC_objects_dictGetSize(AlifObject* _o) { return ALIFDICT_GET_SIZE(_o); }

	// The one dict call this family makes. No dict field is read on this side.
	AlifIntT alifRustC_objects_dictNext(AlifObject* _d, AlifSizeT* _pos, AlifObject** _key,
			AlifObject** _value, AlifHashT* _hash) {
		return _alifDict_next(_d, _pos, _key, _value, _hash);
	}

	AlifObject* alifRustC_objects_objectGetIter(AlifObject* _o) { return alifObject_getIter(_o); }
	AlifSizeT alifRustC_objects_setFillSet(AlifObject* _so, AlifSizeT _v) {
		((AlifSetObject*)_so)->fill = _v;
		return _v;
	}
	// The counter is read with a relaxed atomic load elsewhere, so it is written with a
	// relaxed atomic store; a plain assignment would be a data race the reference does
	// not have.
	AlifSizeT alifRustC_objects_setUsedSet(AlifObject* _so, AlifSizeT _v) {
		alifAtomic_storeSizeRelaxed(&((AlifSetObject*)_so)->used, _v);
		return _v;
	}

	// 0 = "%s(...)", 1 = "%s()", 2 = "{%U}" for an exact set and "%s({%U})" otherwise.
	AlifObject* alifRustC_objects_setReprFormat(AlifObject* _so, AlifObject* _inner, AlifIntT _kind) {
		switch (_kind) {
			case 0: return alifUStr_fromFormat("%s(...)", ALIF_TYPE(_so)->name);
			case 1: return alifUStr_fromFormat("%s()", ALIF_TYPE(_so)->name);
			default:
				if (!ALIFSET_CHECKEXACT(_so)) {
					return alifUStr_fromFormat("%s({%U})", ALIF_TYPE(_so)->name, _inner);
				}
				return alifUStr_fromFormat("{%U}", _inner);
		}
	}
}

// ---- القاموس: المقارنة -------------------------------------------------------
//
// البحث (`alifDict_lookupThreadSafe`) يبقى على هذا الجانب: فيه أقفال مفاتيح وفحص
// `version`، والبوابة تقيس المخرج لا السباق. المنقول هو منطق المقارنة فقط.
extern "C" {
	AlifIntT alifRustC_dict_isDict(AlifObject* _o) { return ALIFDICT_CHECK(_o) ? 1 : 0; }
	AlifSizeT alifRustC_dict_size(AlifObject* _o) { return alifDict_size(_o); }

	AlifIntT alifRustC_dict_next(AlifObject* _o, AlifSizeT* _pos,
		AlifObject** _key, AlifObject** _value) {
		return alifDict_next(_o, _pos, _key, _value);
	}

	AlifObject* alifRustC_dict_getItemWithError(AlifObject* _o, AlifObject* _key) {
		return alifDict_getItemWithError(_o, _key);
	}

	// مستعار: ++C كان يُعيد ALIF_NOTIMPLEMENTED بلا مرجع جديد، والمفرد خالد.
	AlifObject* alifRustC_objects_notImplementedBorrowed() { return ALIF_NOTIMPLEMENTED; }
// حارس الفئة: قيمة «غير مرتبطة» (`_alifStackRefNull_`) مش كائن. `typeOf` عليها
// بتفكّ وسمها وتقرا عند 0x18 — انهيار مؤجَّل. أي مسار بيوصّل قيمة غير مرتبطة
// لعملية حسابية بيفشل هنا بصوت عالي، والرسالة بتقول إن العيب في المفسّر مش في
// برنامج المستخدم.
extern "C" int alifRustC_objects_nullOperandGuard(void) {
	alifErr_setString(_alifExcSystemError_,
		"قيمة غير مرتبطة وصلت لعملية حسابية — عيب في المفسّر، مش في البرنامج");
	return -1;
}

extern "C" size_t alifRustC_objects_nullStackRefBits(void) {
	return (size_t)_alifStackRefNull_.bits;
}

}

// RangeObject.cpp: the length arithmetic reads two things and allocates nothing, so these
// are readers, not builders. `alifLong_asLongAndOverflow` sets the error itself; the bridge
// only reports it, so the Rust side never has to know which exception was raised.
extern "C" {
	long alifRustC_objects_longAsLongAndOverflow(AlifObject* _o, AlifIntT* _overflow) {
		return alifLong_asLongAndOverflow(_o, _overflow);
	}
	// `alifRustC_objects_errOccurred` is NOT defined here: `BytesObject.cpp` already exports
	// it (the compiled C++ object owns the symbol), and two definitions are a link failure the
	// build guard catches only after a merge. Rust calls the symbol directly.
}

// Bridges for each lane live in their own file: `bridges_objects.cpp` (this lane),
// `bridges_container.cpp`, `bridges_dict.cpp`, `bridges_numeric.cpp`, `bridges_lists.cpp`.
// The build compiles every `.cpp` in this directory on its own (Makefile OBJECTS_CXX), so a
// lane file needs its own includes and must close every block it opens. Nothing is added to
// the end of this file any more.

// ---- واجهة المفاتيح النصية ---------------------------------------------------
/* تعريفات المفاتيح النصية والخالد انتقلت إلى bridges_abstract.cpp في الانقسام،
   وبقيت هنا أيضًا: لينكس يمرّرها بـ--allow-multiple-definition، وويندوز يراها
   LNK2005 (١٨ خطأ في FreezeModule/AlifCore). الانقسام ينقل ولا ينسخ. */


// ---- tuple() ----------------------------------------------------------------
extern "C" {
	AlifIntT alifRustC_objects_tupleCheckExact(AlifObject* _o) { return ALIFTUPLE_CHECKEXACT(_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_listCheckExact(AlifObject* _o) { return ALIFLIST_CHECKEXACT(_o) ? 1 : 0; }
	AlifObject* alifRustC_objects_listAsTuple(AlifObject* _o) { return alifList_asTuple(_o); }
	AlifObject* alifRustC_objects_getIter(AlifObject* _o) { return alifObject_getIter(_o); }
	AlifSizeT alifRustC_objects_lengthHint(AlifObject* _o, AlifSizeT _d) { return alifObject_lengthHint(_o, _d); }
	AlifObject* alifRustC_objects_tupleNew(AlifSizeT _n) { return alifTuple_new(_n); }
	AlifIntT alifRustC_objects_tupleResize(AlifObject** _res, AlifSizeT _n) { return _alifTuple_resize(_res, _n); }
	void alifRustC_objects_tupleSetItem(AlifObject* _t, AlifSizeT _i, AlifObject* _v) {
		ALIFTUPLE_SET_ITEM(_t, _i, _v);
	}
	AlifObject* alifRustC_objects_iterNext(AlifObject* _it) { return alifIter_next(_it); }
}

// ---- __مؤشر__ وفهرس الحجم -----------------------------------------------------
extern "C" {
	// 0 = ALIFLONG_CHECK, 1 = ALIFLONG_CHECKEXACT
	AlifIntT alifRustC_objects_longCheckKind(AlifObject* _o, AlifIntT _kind) {
		return (_kind == 1 ? (ALIFLONG_CHECKEXACT(_o) ? 1 : 0) : (ALIFLONG_CHECK(_o) ? 1 : 0));
	}

	AlifObject* alifRustC_objects_numberIndexSlot(AlifObject* _o) {
		return ALIF_TYPE(_o)->asNumber->index(_o);
	}

	AlifObject* alifRustC_objects_longCopy(AlifObject* _o) {
		return (AlifObject*)_alifLong_copy((AlifLongObject*)_o);
	}

	AlifSizeT alifRustC_objects_longAsSizeT(AlifObject* _o) { return alifLong_asSizeT(_o); }

	AlifObject* alifRustC_objects_threadErrObj(void) { return _alifErr_occurred(_alifThread_get()); }

	AlifIntT alifRustC_objects_givenExceptionMatchesOverflow(AlifObject* _e) {
		return alifErr_givenExceptionMatches(_e, _alifExcOverflowError_) ? 1 : 0;
	}

	void alifRustC_objects_errClear(void) { _alifErr_clear(_alifThread_get()); }

	// 0: ليس عددًا صحيحًا، 1: __مؤشر__ أعاد نوعًا غير صحيح، 2: لا يتسع لفهرس (على `exc`)
	void alifRustC_objects_indexErr(AlifIntT _kind, AlifObject* _exc, AlifObject* _o) {
		switch (_kind) {
			case 0:
				alifErr_format(_alifExcTypeError_,
					"'%.200s' الكائن ليس من نوع عدد صحيح ", ALIF_TYPE(_o)->name);
				break;
			case 1:
				alifErr_format(_alifExcTypeError_,
					"__مؤشر__ لم يقم بإرجاع عدد صحيح (النوع %.200s)", ALIF_TYPE(_o)->name);
				break;
			default:
				_alifErr_format(_alifThread_get(), _exc,
					"cannot fit '%.200s' into an index-sized integer", ALIF_TYPE(_o)->name);
				break;
		}
	}
}

// ---- تقدير الحجم (`__lengthHint__`) ------------------------------------------
extern "C" {
	AlifIntT alifRustC_objects_lenSlot(AlifObject* _o, AlifSizeT* _out) {
		if (!alifObject_hasLen(_o)) {
			return 0;
		}
		*_out = ALIFOBJECT_LENGTH(_o);
		return 1;
	}

	// 1 إن كان الخطأ المرفوع من النوع، ويُمسح في الحالتين كما في ++C.
	AlifIntT alifRustC_objects_typeErrorMatches() {
		return alifErr_exceptionMatches(_alifExcTypeError_) ? 1 : 0;
	}
	AlifIntT alifRustC_objects_typeErrorMatchesAndClear(void) {
		AlifThread* t = _alifThread_get();
		if (!_alifErr_exceptionMatches(t, _alifExcTypeError_)) {
			return 0;
		}
		_alifErr_clear(t);
		return 1;
	}

	AlifObject* alifRustC_objects_lengthHintMethod(AlifObject* _o) {
		return _alifObject_lookupSpecial(_o, &ALIF_ID(__lengthHint__));
	}

	AlifObject* alifRustC_objects_callNoArgs(AlifObject* _f) {
		return alifObject_callNoArgs(_f);
	}

	// 0: النوع ليس عددًا صحيحًا (على `_o`)، 1: القيمة سالبة
	void alifRustC_objects_lengthHintErr(AlifIntT _kind, AlifObject* _o) {
		if (_kind == 0) {
			alifErr_format(_alifExcTypeError_,
				"__lengthHint__ من المفترض أن تكون عدد صحيح, وليس %.100s",
				ALIF_TYPE(_o)->name);
		}
		else {
			alifErr_format(_alifExcValueError_, "__lengthHint__() يجب أن ترجع >= 0");
		}
	}
}

// ---- المخزن (AlifBuffer) ------------------------------------------------------
extern "C" {
	void alifRustC_objects_bufferOffsets(size_t* _out) {
		_out[0] = offsetof(AlifBuffer, buf);
		_out[1] = offsetof(AlifBuffer, obj);
		_out[2] = offsetof(AlifBuffer, len);
		_out[3] = offsetof(AlifBuffer, itemSize);
		_out[4] = offsetof(AlifBuffer, readonly);
		_out[5] = offsetof(AlifBuffer, nDim);
		_out[6] = offsetof(AlifBuffer, format);
		_out[7] = offsetof(AlifBuffer, shape);
		_out[8] = offsetof(AlifBuffer, strides);
		_out[9] = offsetof(AlifBuffer, subOffsets);
		_out[10] = offsetof(AlifBuffer, internal);
	}

	void alifRustC_objects_bufConsts(unsigned long long* _out) {
		_out[0] = ALIFBUF_SIMPLE;
		_out[1] = ALIFBUF_READ;
		_out[2] = ALIFBUF_WRITE;
		_out[3] = ALIFBUF_WRITABLE;
		_out[4] = ALIFBUF_FORMAT;
		_out[5] = ALIFBUF_ND;
		_out[6] = ALIFBUF_STRIDES;
	}

	void alifRustC_objects_bufferReleaseProcs(AlifObject* _obj, AlifBuffer* _view) {
		AlifBufferProcs* pb = ALIF_TYPE(_obj)->asBuffer;
		if (pb and pb->releaseBuffer) {
			pb->releaseBuffer(_obj, _view);
		}
	}
}

// ---- توريث الأصناف -----------------------------------------------------------
extern "C" {
	// انتقلت من Abstract.cpp: كانت ساكنة، وهدف `freezemodule` لا يربط Abstract.o.
	AlifObject* _alifAbstract_getBases(AlifObject* _cls) {
		AlifObject* bases{};
		(void)alifObject_getOptionalAttr(_cls, &ALIF_ID(__bases__), &bases);
		if (bases != nullptr and !ALIFTUPLE_CHECK(bases)) {
			ALIF_DECREF(bases);
			return nullptr;
		}
		return bases;
	}

	AlifObject* alifRustC_objects_abstractGetBases(AlifObject* _o) {
		return _alifAbstract_getBases(_o);
	}

	AlifIntT alifRustC_objects_enterRecursiveCall(const char* _name) {
		return _alif_enterRecursiveCall(_name) ? 1 : 0;
	}

	void alifRustC_objects_leaveRecursiveCall(void) { _alif_leaveRecursiveCall(); }
}

// ---- bytearray: the buffer, the size, and the allocator ----------------------

extern "C" {
	AlifObject* alifRustC_objects_baNew() {
		return (AlifObject*)ALIFOBJECT_NEW(AlifByteArrayObject, &_alifByteArrayType_);
	}
	char* alifRustC_objects_baBytes(AlifObject* _o) { return ((AlifByteArrayObject*)_o)->bytes; }
	char* alifRustC_objects_baStart(AlifObject* _o) { return ((AlifByteArrayObject*)_o)->start; }
	AlifUSizeT alifRustC_objects_baAlloc(AlifObject* _o) {
		return (AlifUSizeT)((AlifByteArrayObject*)_o)->alloc;
	}
	AlifSizeT alifRustC_objects_baExports(AlifObject* _o) {
		return (AlifSizeT)((AlifByteArrayObject*)_o)->exports;
	}
	AlifSizeT alifRustC_objects_baSize(AlifObject* _o) { return ALIF_SIZE(_o); }
	void alifRustC_objects_baSetSize(AlifObject* _o, AlifSizeT _n) { ALIF_SET_SIZE(_o, _n); }
	void alifRustC_objects_baSetBuffer(AlifObject* _o, char* _bytes, char* _start, AlifUSizeT _alloc) {
		AlifByteArrayObject* ba = (AlifByteArrayObject*)_o;
		ba->bytes = _bytes;
		ba->start = _start;
		ba->alloc = _alloc;
	}
	char* alifRustC_objects_dataAlloc(AlifUSizeT _n) { return (char*)alifMem_dataAlloc(_n); }
	char* alifRustC_objects_dataRealloc(char* _p, AlifUSizeT _n) {
		return (char*)alifMem_dataRealloc(_p, _n);
	}
	void alifRustC_objects_dataFree(char* _p) { alifMem_dataFree(_p); }
	void alifRustC_objects_baNegSizeError() {
		alifErr_setString(_alifExcSystemError_,
			"تم تمرير حجم بالقيمة السالبة لـ alifByteArray_fromStringAndSize");
	}
	void alifRustC_objects_baOverflowError() {
		alifErr_setString(_alifExcOverflowError_,
			"لا يمكن إضافة كائنات أكثر إلى مصفوفة_ثمانية");
	}
}

// ---- bytearray: extend's bridges --------------------------------------------
//
// `byteArray_setSlice` is a static in ByteArrayObject.cpp and stays C++, so the bridge
// to it lives there as `_alifByteArray_setSliceForRust`; this side only calls it.

extern "C" {
	// The body lives in ByteArrayObject.cpp, next to the static it wraps.
	AlifIntT _alifByteArray_setSliceForRust(AlifByteArrayObject*, AlifSizeT, AlifSizeT, AlifObject*);
	AlifIntT alifRustC_objects_baSetSlice(AlifObject* _self, AlifSizeT _lo, AlifSizeT _hi,
			AlifObject* _it) {
		return _alifByteArray_setSliceForRust((AlifByteArrayObject*)_self, _lo, _hi, _it);
	}
	AlifIntT alifRustC_objects_checkBuffer(AlifObject* _o) { return alifObject_checkBuffer(_o); }
	void alifRustC_objects_baRangeError() {
		alifErr_setString(_alifExcValueError_, "الثمانية يجب أن تكون في المدى(0, 256)");
	}
	void alifRustC_objects_baExtendNotIterableError(AlifObject* _o) {
		alifErr_format(_alifExcTypeError_, "لا يمكن إطالة مصفوفة_ثمانية مع %.100s",
			ALIF_TYPE(_o)->name);
	}
	void alifRustC_objects_baExtendStrError() {
		alifErr_format(_alifExcTypeError_,
			"من المتوقع مجموعة تكرار من الاعداد الصحيحة; ولكن تم تمرير: 'نص'");
	}
}

// ===== عدّ المراجع: ما تحتاجه الحلقة المنقولة =====
// `alif_dealloc` و`alifBRC_queueObject` أسماء ++C مُشوَّهة، فلا تصلح لتصريح extern "C"
// من رست مباشرةً. الجسران هنا يمرّران الكائن كما هو.
extern "C" void alifRustObjects_dealloc(void* _o) {
	alif_dealloc((AlifObject*)_o);
}

extern "C" void alifRustObjects_queueObject(void* _o) {
	alifBRC_queueObject((AlifObject*)_o);
}

// ---- bytes: comparison needs the type test, the payload, and the singletons -----

extern "C" {
	AlifIntT alifRustC_objects_isBytes(AlifObject* _o) { return ALIFBYTES_CHECK(_o) ? 1 : 0; }
	char* alifRustC_objects_bytesVal(AlifObject* _o) { return ((AlifBytesObject*)_o)->val; }
	AlifSizeT alifRustC_objects_bytesSize(AlifObject* _o) { return ALIF_SIZE(_o); }
	AlifObject* alifRustC_objects_boolFromLong(AlifIntT _v) { return alifBool_fromLong(_v); }
	AlifObject* alifRustC_objects_notImplemented() { return ALIF_NOTIMPLEMENTED; }
}

// ---- bytes: the constructor's bridges ----------------------------------------
//
// `_alifBytes_fromSize` and `bytes_subTypeNew` are statics in BytesObject.cpp, so
// their bodies live there next to the statics; this side only declares and calls.

extern "C" {
	AlifIntT _alifBytes_fromSizeForRust(AlifObject**, AlifSizeT, AlifIntT);
	AlifIntT _alifBytes_subTypeNewForRust(AlifObject**, AlifObject*, AlifObject*);

	AlifObject* alifRustC_objects_lookupBytesDunder(AlifObject* _x) {
		return _alifObject_lookupSpecial(_x, &ALIF_STR(__bytes__));
	}
	AlifObject* alifRustC_objects_ustrAsEncodedString(AlifObject* _s, const char* _enc,
			const char* _err) {
		return alifUStr_asEncodedString(_s, _enc, _err);
	}
	AlifObject* alifRustC_objects_bytesType() { return (AlifObject*)&_alifBytesType_; }
	AlifSizeT alifRustC_objects_asSizeTWithExc(AlifObject* _o, AlifObject* _exc) {
		return alifNumber_asSizeT(_o, _exc);
	}
	AlifObject* alifRustC_objects_bytesFromObject(AlifObject* _x) {
		return alifBytes_fromObject(_x);
	}
	AlifObject* alifRustC_objects_bytesFromSize(AlifSizeT _n, AlifIntT _calloc) {
		AlifObject* _out = nullptr;
		if (_alifBytes_fromSizeForRust(&_out, _n, _calloc) < 0) return nullptr;
		return _out;
	}
	AlifObject* alifRustC_objects_bytesSubtypeNew(AlifObject* _t, AlifObject* _b) {
		AlifObject* _out = _b;
		if (_alifBytes_subTypeNewForRust(&_out, _t, _b) < 0) return nullptr;
		return _out;
	}
	// ALIF_SETREF: assign and drop the old reference.
	void alifRustC_objects_replaceRef(AlifObject** _slot, AlifObject* _v) {
		AlifObject* _old = *_slot;
		*_slot = _v;
		ALIF_XDECREF(_old);
	}
	void alifRustC_objects_bytesNewError(AlifIntT _which) {
		switch (_which) {
		case 0: alifErr_setString(_alifExcTypeError_, "ترميز بدون وسيط نصي"); break;
		case 1: alifErr_setString(_alifExcTypeError_, "اخطاء بدون وسيط نصي"); break;
		case 2: alifErr_setString(_alifExcTypeError_, "وسيط نصي بدون ترميز"); break;
		default: alifErr_setString(_alifExcValueError_, "عد بالسالب"); break;
		}
	}
	void alifRustC_objects_bytesDunderError(AlifObject* _o) {
		alifErr_format(_alifExcTypeError_,
			"__ثمانيات__ ارجعت ليس-ثمانيات (نوع %.200s)", ALIF_TYPE(_o)->name);
	}
}

// ---- bytes: the writer, behind an opaque handle ------------------------------
//
// `AlifBytesWriter` carries a 512-byte small buffer, so its layout stays here and
// Rust only ever holds a pointer. Allocation is on the heap, not the stack, because
// the writer has to outlive the calls that fill it.

extern "C" {
	void* alifRustC_objects_bytesWriterNew() {
		return (void*)new AlifBytesWriter{};
	}
	void alifRustC_objects_bytesWriterFree(void* _w) {
		delete (AlifBytesWriter*)_w;
	}
	char* alifRustC_objects_bytesWriterAlloc(void* _w, AlifSizeT _n) {
		return (char*)_alifBytesWriter_alloc((AlifBytesWriter*)_w, _n);
	}
	char* alifRustC_objects_bytesWriterResize(void* _w, char* _p, AlifSizeT _n) {
		return (char*)_alifBytesWriter_resize((AlifBytesWriter*)_w, _p, _n);
	}
	AlifSizeT alifRustC_objects_bytesWriterAllocated(void* _w) {
		return ((AlifBytesWriter*)_w)->allocated;
	}
	void alifRustC_objects_bytesWriterSetOverAllocate(void* _w, AlifIntT _v) {
		((AlifBytesWriter*)_w)->overAllocate = _v;
	}
	AlifObject* alifRustC_objects_bytesWriterFinish(void* _w, char* _p) {
		return _alifBytesWriter_finish((AlifBytesWriter*)_w, _p);
	}
	void alifRustC_objects_bytesWriterDealloc(void* _w) {
		_alifBytesWriter_dealloc((AlifBytesWriter*)_w);
	}
	AlifSizeT alifRustC_objects_listSize(AlifObject* _o) { return ALIFLIST_GET_SIZE(_o); }
	AlifObject* alifRustC_objects_listItem(AlifObject* _o, AlifSizeT _i) {
		return ALIFLIST_GET_ITEM(_o, _i);
	}
}

extern "C" {
	AlifObject* alifRustC_objects_bytesFromStringAndSizeNull(AlifSizeT _n) {
		return alifBytes_fromStringAndSize(nullptr, _n);
	}
}

// ---- bytes: fromObject dispatch ---------------------------------------------
extern "C" {
	AlifObject* _alifBytes_fromBufferForRust(AlifObject*);
	AlifIntT alifRustC_objects_isExactBytes(AlifObject* _o) {
		return ALIFBYTES_CHECKEXACT(_o) ? 1 : 0;
	}
	AlifIntT alifRustC_objects_isExactList(AlifObject* _o) {
		return ALIFLIST_CHECKEXACT(_o) ? 1 : 0;
	}
	AlifObject* alifRustC_objects_bytesFromBuffer(AlifObject* _x) {
		return _alifBytes_fromBufferForRust(_x);
	}
	void alifRustC_objects_bytesFromObjectError(AlifObject* _x) {
		alifErr_format(_alifExcTypeError_,
			"لا يمكن تحويل الكائن '%.200s' إلى نوع ثمانيات", ALIF_TYPE(_x)->name);
	}
}

// ===== إزاحات AlifTypeObject: تُقاس هنا بـoffsetof وتُقارن في رست عند الإقلاع =====
extern "C" void alifRustC_objects_typeLayout(size_t* _out) {
	_out[0] = offsetof(AlifTypeObject, objBase);
	_out[1] = offsetof(AlifTypeObject, objBase) + offsetof(AlifVarObject, objSize);
	_out[2] = offsetof(AlifTypeObject, name);
	_out[3] = offsetof(AlifTypeObject, basicSize);
	_out[4] = offsetof(AlifTypeObject, itemSize);
	_out[5] = offsetof(AlifTypeObject, dealloc);
	_out[6] = offsetof(AlifTypeObject, vectorCallOffset);
	_out[7] = offsetof(AlifTypeObject, getAttr);
	_out[8] = offsetof(AlifTypeObject, setAttr);
	_out[9] = offsetof(AlifTypeObject, repr);
	_out[10] = offsetof(AlifTypeObject, asNumber);
	_out[11] = offsetof(AlifTypeObject, asSequence);
	_out[12] = offsetof(AlifTypeObject, asMapping);
	_out[13] = offsetof(AlifTypeObject, hash);
	_out[14] = offsetof(AlifTypeObject, call);
	_out[15] = offsetof(AlifTypeObject, str);
	_out[16] = offsetof(AlifTypeObject, getAttro);
	_out[17] = offsetof(AlifTypeObject, setAttro);
	_out[18] = offsetof(AlifTypeObject, asBuffer);
	_out[19] = offsetof(AlifTypeObject, flags);
	_out[20] = offsetof(AlifTypeObject, doc);
	_out[21] = offsetof(AlifTypeObject, traverse);
	_out[22] = offsetof(AlifTypeObject, clear);
	_out[23] = offsetof(AlifTypeObject, richCompare);
	_out[24] = offsetof(AlifTypeObject, weakListOffset);
	_out[25] = offsetof(AlifTypeObject, iter);
	_out[26] = offsetof(AlifTypeObject, iterNext);
	_out[27] = offsetof(AlifTypeObject, methods);
	_out[28] = offsetof(AlifTypeObject, members);
	_out[29] = offsetof(AlifTypeObject, getSet);
	_out[30] = offsetof(AlifTypeObject, base);
	_out[31] = offsetof(AlifTypeObject, dict);
	_out[32] = offsetof(AlifTypeObject, descrGet);
	_out[33] = offsetof(AlifTypeObject, descrSet);
}

// ===== نقل alifObject_setAttr: ما تحتاجه الدالة من ++C =====
extern "C" {
	void alifRustC_objects_incRef(void* _o) { ALIF_INCREF((AlifObject*)_o); }
	void* alifRustC_objects_interpreterGet(void) { return (void*)_alifInterpreter_get(); }
	void alifRustC_objects_internMortal(void* _interp, void** _name) {
		_alifUStr_internMortal((AlifInterpreter*)_interp, (AlifObject**)_name);
	}
	const char* alifRustC_objects_uStrAsUTF8(void* _o) { return alifUStr_asUTF8((AlifObject*)_o); }
	void alifRustC_objects_setAttrNameTypeError(void* _name) {
		alifErr_format(_alifExcTypeError_,
			"اسم الصفة يجب أن يكون نص, وليس '%.200s'",
			ALIF_TYPE((AlifObject*)_name)->name);
	}
	// رسالتا «للقراءة فقط» و«لا يملك الخواص»: فيهما %.100s و%U ونص عربي، فتبقيان هنا.
	void alifRustC_objects_setAttrError(void* _tp, void* _name, void* _value, AlifIntT _hasGetAttr) {
		AlifTypeObject* tp_ = (AlifTypeObject*)_tp;
		if (!_hasGetAttr) {
			alifErr_format(_alifExcTypeError_,
				"'%.100s' كائن لا يملك الخواص (%s .%U)", tp_->name,
				_value == nullptr ? "احذف" : "اسناد إلى", (AlifObject*)_name);
		}
		else {
			alifErr_format(_alifExcTypeError_,
				"'%.100s' كائن يملك خواص للقراءة فقط (%s .%U)", tp_->name,
				_value == nullptr ? "احذف" : "اسناد إلى", (AlifObject*)_name);
		}
	}
}

// `_alifObject_setAttributeErrorContext` دالة ++C (رابط C++ مُشوَّه)،
// فتُعلَن هنا خارج كتلة extern "C" وإلا انكسر الربط.
AlifIntT _alifObject_setAttributeErrorContext(AlifObject*, AlifObject*);

// ===== نقل alifObject_getAttr =====
extern "C" {
	void alifRustC_objects_getAttrNameTypeError(void* _name) {
		alifErr_format(_alifExcTypeError_,
			"اسم الصفة يجب أن يكون نص, وليس '%.200s'",
			ALIF_TYPE((AlifObject*)_name)->name);
	}
	void alifRustC_objects_attributeError(void* _tp, void* _name) {
		alifErr_format(_alifExcAttributeError_,
			"الكائن '%.100s' لا يملك هذه الصفة '%U'",
			((AlifTypeObject*)_tp)->name, (AlifObject*)_name);
	}
	void alifRustC_objects_setAttributeErrorContext(void* _v, void* _name) {
		_alifObject_setAttributeErrorContext((AlifObject*)_v, (AlifObject*)_name);
	}
}

// ===== نقل alifObject_getOptionalAttr =====
// الدالة تقارن فتحة `getAttro` بعناوين دوال ++C بعينها، فالثلاثة تُعرَّض هنا كعناوين
// لا كنداءات - والمقارنة نفسها تبقى في رست.
AlifObject* _alifObject_genericGetAttrWithDict(AlifObject*, AlifObject*, AlifObject*, AlifIntT);
AlifObject* _alifType_getAttroImpl(AlifTypeObject*, AlifObject*, AlifIntT*);
AlifObject* alifModule_getAttroImpl(AlifModuleObject*, AlifObject*, AlifIntT);

extern "C" {
	void* alifRustC_objects_genericGetAttrAddr(void) { return (void*)alifObject_genericGetAttr; }
	void* alifRustC_objects_typeGetAttroAddr(void) { return (void*)_alifType_getAttro; }
	void* alifRustC_objects_moduleGetAttroAddr(void) { return (void*)alifModule_getAttro; }
	void* alifRustC_objects_genericGetAttrWithDict(void* _v, void* _name, void* _dict, AlifIntT _sup) {
		return (void*)_alifObject_genericGetAttrWithDict((AlifObject*)_v, (AlifObject*)_name,
			(AlifObject*)_dict, _sup);
	}
	void* alifRustC_objects_typeGetAttroImpl(void* _v, void* _name, AlifIntT* _sup) {
		return (void*)_alifType_getAttroImpl((AlifTypeObject*)_v, (AlifObject*)_name, _sup);
	}
	void* alifRustC_objects_moduleGetAttroImpl(void* _v, void* _name, AlifIntT _sup) {
		return (void*)alifModule_getAttroImpl((AlifModuleObject*)_v, (AlifObject*)_name, _sup);
	}
	AlifIntT alifRustC_objects_exceptionMatchesAttributeError(void) {
		return alifErr_exceptionMatches(_alifExcAttributeError_);
	}
}

// ===== نقل _alifObject_genericSetAttrWithDict =====
// الرسائل الأربع تبقى هنا (فيها %.100s و%U ونص عربي)، والتفرّع في رست.
extern "C" {
	void* alifRustC_objects_typeLookupRef(void* _tp, void* _name) {
		return (void*)_alifType_lookupRef((AlifTypeObject*)_tp, (AlifObject*)_name);
	}
	AlifIntT alifRustC_objects_storeInstanceAttribute(void* _o, void* _n, void* _v) {
		return alifObject_storeInstanceAttribute((AlifObject*)_o, (AlifObject*)_n, (AlifObject*)_v);
	}
	void* alifRustC_objects_managedDictPointer(void* _o) {
		AlifManagedDictPointer* m = _alifObject_managedDictPointer((AlifObject*)_o);
		return (void*)&m->dict;
	}
	void* alifRustC_objects_computedDictPointer(void* _o) {
		return (void*)_alifObject_computedDictPointer((AlifObject*)_o);
	}
	AlifIntT alifRustC_objects_dictSetItemOnObject(void* _tp, void* _o, void** _dp, void* _n, void* _v) {
		return alifObjectDict_setItem((AlifTypeObject*)_tp, (AlifObject*)_o, (AlifObject**)_dp,
			(AlifObject*)_n, (AlifObject*)_v);
	}
	AlifIntT alifRustC_objects_dictSetItem(void* _d, void* _n, void* _v) {
		return alifDict_setItem((AlifObject*)_d, (AlifObject*)_n, (AlifObject*)_v);
	}
	AlifIntT alifRustC_objects_dictDelItem(void* _d, void* _n) {
		return alifDict_delItem((AlifObject*)_d, (AlifObject*)_n);
	}
	void* alifRustC_objects_genericSetAttrAddr(void) { return (void*)alifObject_genericSetAttr; }
	AlifIntT alifRustC_objects_exceptionMatchesKeyError(void) {
		return alifErr_exceptionMatches(_alifExcKeyError_);
	}
	void alifRustC_objects_noSuchAttrError(void* _tp, void* _name, AlifIntT _generic) {
		AlifTypeObject* tp = (AlifTypeObject*)_tp;
		if (_generic) {
			alifErr_format(_alifExcAttributeError_,
				"الكائن '%.100s' لا يملك هذه الصفة '%U' ولا يملك __فهرس__ لإضافة صفة جديدة",
				tp->name, (AlifObject*)_name);
		}
		else {
			alifErr_format(_alifExcAttributeError_,
				"الكائن '%.100s' لا يملك هذه الصفة '%U'", tp->name, (AlifObject*)_name);
		}
	}
	void alifRustC_objects_readOnlyAttrError(void* _tp, void* _name) {
		alifErr_format(_alifExcAttributeError_,
			"صفة الكائن '%.100s' '%U' للقراءة-فقط",
			((AlifTypeObject*)_tp)->name, (AlifObject*)_name);
	}
	void alifRustC_objects_keyErrorAsAttrError(void* _tp, void* _name) {
		alifErr_format(_alifExcAttributeError_,
			"الكائن '%.100s' لا يملك الصفة '%U'",
			((AlifTypeObject*)_tp)->name, (AlifObject*)_name);
	}
}

// ===== نقل alifObject_richCompareBool =====
extern "C" {
	void* alifRustC_objects_richCompare(void* _v, void* _w, AlifIntT _op) {
		return (void*)alifObject_richCompare((AlifObject*)_v, (AlifObject*)_w, _op);
	}
	AlifIntT alifRustC_objects_isBool(void* _o) { return ALIFBOOL_CHECK((AlifObject*)_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_isTrueCall(void* _o) { return alifObject_isTrue((AlifObject*)_o); }
	void* alifRustC_objects_trueObj(void) { return (void*)ALIF_TRUE; }
}

// ===== نقل _alifObject_getMethod =====
extern "C" {
	AlifIntT alifRustC_objects_uStrCheckExact(void* _o) { return ALIFUSTR_CHECKEXACT((AlifObject*)_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_typeHasFeature(void* _tp, uint64_t _f) {
		return _alifType_hasFeature((AlifTypeObject*)_tp, (unsigned long)_f);
	}
	AlifIntT alifRustC_objects_descrIsData(void* _o) { return alifDescr_isData((AlifObject*)_o); }
	AlifIntT alifRustC_objects_tryGetInstanceAttribute(void* _o, void* _n, void** _a) {
		return alifObject_tryGetInstanceAttribute((AlifObject*)_o, (AlifObject*)_n, (AlifObject**)_a) ? 1 : 0;
	}
	void* alifRustC_objects_getManagedDict(void* _o) {
		return (void*)_alifObject_getManagedDict((AlifObject*)_o);
	}
	AlifIntT alifRustC_objects_dictGetItemRef(void* _d, void* _n, void** _res) {
		return alifDict_getItemRef((AlifObject*)_d, (AlifObject*)_n, (AlifObject**)_res);
	}
}

// ===== نقل _alifObject_genericGetAttrWithDict =====
extern "C" {
	void* alifRustC_objects_materializeManagedDict(void* _o) {
		return (void*)_alifObject_materializeManagedDict((AlifObject*)_o);
	}
}

// ===== نقل _alifErr_restore =====
// `alifRustC_objects_errCreateException` تُعرَّف في Errors.cpp نفسه، لأن
// `_alifErr_createException` static هناك ولا يُرى من هذه الوحدة.

extern "C" {
	void alifRustC_objects_errSetRaisedException(void* _thread, void* _v) {
		_alifErr_setRaisedException((AlifThread*)_thread, (AlifObject*)_v);
	}
	AlifIntT alifRustC_objects_tracebackCheck(void* _o) { return ALIFTRACEBACK_CHECK((AlifObject*)_o) ? 1 : 0; }
	// `alifRustC_objects_errSetString` موجود أصلًا في bridges_numeric.cpp - لا نكرره.
	void* alifRustC_objects_noneObj(void) { return (void*)ALIF_NONE; }
	void* alifRustC_objects_excTraceback(void* _o) { return (void*)((AlifBaseExceptionObject*)_o)->traceback; }
	void alifRustC_objects_setExcTraceback(void* _o, void* _tb) {
		((AlifBaseExceptionObject*)_o)->traceback = (AlifObject*)_tb;
	}
	void alifRustC_objects_typeErrorMessage(void) {
		alifErr_setString(_alifExcTypeError_, "نظام التتبع العكسي يجب أن يكون من نوع تتبع_عكسي او عدم");
	}
}

// ---- tuple: the hash needs the element hash ----------------------------------
extern "C" {
	AlifHashT alifRustC_objects_hash(AlifObject* _o) { return alifObject_hash(_o); }
}

// ---- bytes: escape decoding needs the digit table and the hex test -----------
extern "C" {
	AlifIntT alifRustC_objects_isXDigit(AlifIntT _ch) { return ALIF_ISXDIGIT(_ch) ? 1 : 0; }
}

// ---- tuple iterator: allocation stays here, the wiring moves to Rust ----------
extern "C" {
	void alifRustC_objects_tupleIterSet(AlifObject* _it, AlifSizeT _index, AlifObject* _seq) {
		AlifTupleIterObject* it = (AlifTupleIterObject*)_it;
		it->index = _index;
		it->seq = (AlifTupleObject*)_seq;
	}
	void alifRustC_objects_gcTrack(AlifObject* _o) { ALIFOBJECT_GC_TRACK(_o); }
}

// ===== نقل _alifErr_setObject =====
extern "C" {
	void alifRustC_objects_errClearThread(void* _thread) { _alifErr_clear((AlifThread*)_thread); }
	AlifIntT alifRustC_objects_isExceptionClass(void* _o) {
		return (_o != nullptr and ALIFEXCEPTIONCLASS_CHECK((AlifObject*)_o)) ? 1 : 0;
	}
	AlifIntT alifRustC_objects_isExceptionInstance(void* _o) {
		return (_o != nullptr and ALIFEXCEPTIONINSTANCE_CHECK((AlifObject*)_o)) ? 1 : 0;
	}
	AlifIntT alifRustC_objects_isSubclass(void* _o, void* _cls) {
		return alifObject_isSubclass((AlifObject*)_o, (AlifObject*)_cls);
	}
	void* alifRustC_objects_errGetRaisedException(void* _thread) {
		return (void*)_alifErr_getRaisedException((AlifThread*)_thread);
	}
	void* alifRustC_objects_errTopMostExcValue(void* _thread) {
		return (void*)_alifErr_getTopMostException((AlifThread*)_thread)->excValue;
	}
	AlifIntT alifRustC_objects_exceptionAddNote(void* _exc, void* _note) {
		return _alifException_addNote((AlifObject*)_exc, (AlifObject*)_note);
	}
	void* alifRustC_objects_exceptionGetContext(void* _o) {
		return (void*)alifException_getContext((AlifObject*)_o);
	}
	void alifRustC_objects_exceptionSetContext(void* _o, void* _c) {
		alifException_setContext((AlifObject*)_o, (AlifObject*)_c);
	}
}

// ===== نقل _alifErr_setKeyError و _alifErr_setString =====
extern "C" {
	void* alifRustC_objects_threadGet(void) { return (void*)alifThread_get(); }
	void* alifRustC_objects_keyErrorObj(void) { return (void*)_alifExcKeyError_; }
}

// ===== نقل _alifErr_setHandledException و _alifErr_chainStackItem و _alifErr_chainExceptions1 =====
extern "C" {
	void* alifRustC_objects_errOccurredThread(void* _thread) {
		return (void*)_alifErr_occurred((AlifThread*)_thread);
	}
	void* alifRustC_objects_excInfoValue(void* _thread) {
		return (void*)((AlifThread*)_thread)->excInfo->excValue;
	}
	// ضبط خام بلا عدّ مراجع: العدّ يتعمل في رست عشان ترتيب XSETREF/XNEWREF يفضل مرئي.
	void alifRustC_objects_setExcInfoValue(void* _thread, void* _v) {
		((AlifThread*)_thread)->excInfo->excValue = (AlifObject*)_v;
	}
}

// ===== نقل alifErr_givenExceptionMatches =====
extern "C" {
	void* alifRustC_objects_tupleGetItem(void* _t, AlifSizeT _i) {
		return (void*)ALIFTUPLE_GET_ITEM((AlifObject*)_t, _i);
}
// ===== نقل remove_importLibFrames =====
// الوصول إلى حقول التتبّع والإطار والكود يبقى هنا لأن التخطيطات في ++C.
	AlifIntT alifRustC_impVerbose(void* _thread) {
		return _alifInterpreterState_getConfig(((AlifThread*)_thread)->interpreter)->verbose;
	}
	AlifIntT alifRustC_impIsImportError(void* _exc) {
		return alifType_isSubType(ALIF_TYPE((AlifObject*)_exc), (AlifTypeObject*)_alifExcImportError_) ? 1 : 0;
	}
	void* alifRustC_impTbNext(void* _tb) { return (void*)((AlifTracebackObject*)_tb)->next; }
	void** alifRustC_impTbNextSlot(void* _tb) { return (void**)&((AlifTracebackObject*)_tb)->next; }
	void* alifRustC_impTbFrame(void* _tb) { return (void*)((AlifTracebackObject*)_tb)->frame; }
	void* alifRustC_impFrameCode(void* _frame) { return (void*)alifFrame_getCode((AlifFrameObject*)_frame); }
	void* alifRustC_impCodeFilename(void* _code) { return (void*)((AlifCodeObject*)_code)->filename; }
	void* alifRustC_impCodeName(void* _code) { return (void*)((AlifCodeObject*)_code)->name; }
	AlifIntT alifRustC_impUStrEqUtf8(void* _s, const char* _u) {
		if (_s == nullptr) { return 0; }
		return alifUStr_equalToUTF8((AlifObject*)_s, _u) ? 1 : 0;
	}
	AlifIntT alifRustC_impSetExcTraceback(void* _exc, void* _tb) {
		return alifException_setTraceback((AlifObject*)_exc, (AlifObject*)_tb);
	}
}

// ===== نقل _alifErr_createException =====
extern "C" {
	AlifObject* alifRustC_objects_callKw(AlifObject* _f, AlifObject* _args) {
		return alifObject_call(_f, _args, nullptr);
	}
	// نص TypeError يفضل في ++C: متغير الوسائط وبيقرا اسم النوع.
	void alifRustC_objects_errFormatNotException(void* _type, void* _exc) {
		alifErr_format(_alifExcTypeError_,
			"calling %R should have returned an instance of "
			"BaseException, not %s",
			(AlifObject*)_type, ((AlifTypeObject*)ALIF_TYPE((AlifObject*)_exc))->name);
	}
}
