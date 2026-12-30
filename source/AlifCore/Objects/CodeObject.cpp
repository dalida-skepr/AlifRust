#include "alif.h"
#include "Opcode.h"

#include "AlifCore_Code.h"
#include "AlifCore_Frame.h"
#include "AlifCore_IndexPool.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_Object.h"
#include "AlifCore_ObjectStack.h"
#include "AlifCore_OpcodeUtils.h"
#include "AlifCore_OpcodeMetaData.h"
#include "AlifCore_Memory.h"
#include "AlifCore_State.h"
#include "AlifCore_SetObject.h"
#include "AlifCore_Tuple.h"
#include "AlifCore_UniqueID.h"


#define INITIAL_SPECIALIZED_CODE_SIZE 16 // 23


static const char* code_eventName(AlifCodeEvent _event) { // 20
	switch (_event) {
	#define CASE(_op)                \
        case Alif_Code_Event_##_op:         \
            return "Alif_Code_Event_" #_op;
		ALIF_FOREACH_CODE_EVENT(CASE)
		#undef CASE
	}
	ALIF_UNREACHABLE();
}

static void notify_codeWatchers(AlifCodeEvent _event, AlifCodeObject* _co) { // 32
	AlifInterpreter* interp = _alifInterpreter_get();
	uint8_t bits = interp->activeCodeWatchers;
	AlifIntT i = 0;
	while (bits) {
		if (bits & 1) {
			AlifCodeWatchCallback cb = interp->codeWatchers[i];
			if (cb(_event, _co) < 0) {
				//alifErr_formatUnraisable(
					//"Exception ignored in %s watcher callback for %R",
					//code_eventName(event), co);
			}
		}
		i++;
		bits >>= 1;
	}
}

//static AlifIntT should_internString(AlifObject* _o) { // 106
//	// The free-threaded build interns (and immortalizes) all string constants
//	return 1;
//}

static AlifObject* intern_oneConstant(AlifObject*); // 133

static AlifIntT intern_strings(AlifObject* _tuple) { // 137
	AlifInterpreter* interp = _alifInterpreter_get();
	AlifSizeT i{};

	for (i = ALIFTUPLE_GET_SIZE(_tuple); --i >= 0; ) {
		AlifObject* v = ALIFTUPLE_GET_ITEM(_tuple, i);
		if (v == nullptr or !ALIFUSTR_CHECKEXACT(v)) {
			alifErr_setString(_alifExcSystemError_,
				"تم العثور على نوع غير-نصي في خانة الشيفرة");
			return -1;
		}
		_alifUStr_internImmortal(interp, &ALIFTUPLE_ITEMS(_tuple)[i]);
	}
	return 0;
}


static AlifIntT intern_constants(AlifObject* _tuple, AlifIntT* _modified) { // 158
	AlifInterpreter* interp = _alifInterpreter_get();
	for (AlifSizeT i = ALIFTUPLE_GET_SIZE(_tuple); --i >= 0; ) {
		AlifObject* v = ALIFTUPLE_GET_ITEM(_tuple, i);
		if (ALIFUSTR_CHECKEXACT(v)) {
			//if (should_internString(v)) { //* alif
			// The free-threaded build interns (and immortalizes) all string constants
			AlifObject* w = v;
			_alifUStr_internMortal(interp, &v);
			if (w != v) {
				ALIFTUPLE_SET_ITEM(_tuple, i, v);
				if (_modified) {
					*_modified = 1;
				}
			}
			//}
		}
		else if (ALIFTUPLE_CHECKEXACT(v)) {
			if (intern_constants(v, nullptr) < 0) {
				return -1;
			}
		}
		else if (ALIFFROZENSET_CHECKEXACT(v)) {
			AlifObject* w = v;
			AlifObject* tmp = alifSequence_tuple(v);
			if (tmp == nullptr) {
				return -1;
			}
			AlifIntT tmpModified = 0;
			if (intern_constants(tmp, &tmpModified) < 0) {
				ALIF_DECREF(tmp);
				return -1;
			}
			if (tmpModified) {
				v = alifFrozenSet_new(tmp);
				if (v == nullptr) {
					ALIF_DECREF(tmp);
					return -1;
				}

				ALIFTUPLE_SET_ITEM(_tuple, i, v);
				ALIF_DECREF(w);
				if (_modified) {
					*_modified = 1;
				}
			}
			ALIF_DECREF(tmp);
		}
		else if (ALIFSLICE_CHECK(v)) {
			AlifSliceObject* slice = (AlifSliceObject*)v;
			AlifObject* tmp = alifTuple_new(3);
			if (tmp == nullptr) {
				return -1;
			}
			ALIFTUPLE_SET_ITEM(tmp, 0, ALIF_NEWREF(slice->start));
			ALIFTUPLE_SET_ITEM(tmp, 1, ALIF_NEWREF(slice->stop));
			ALIFTUPLE_SET_ITEM(tmp, 2, ALIF_NEWREF(slice->step));
			AlifIntT tmpModified = 0;
			if (intern_constants(tmp, &tmpModified) < 0) {
				ALIF_DECREF(tmp);
				return -1;
			}
			if (tmpModified) {
				v = alifSlice_new(ALIFTUPLE_GET_ITEM(tmp, 0),
					ALIFTUPLE_GET_ITEM(tmp, 1),
					ALIFTUPLE_GET_ITEM(tmp, 2));
				if (v == nullptr) {
					ALIF_DECREF(tmp);
					return -1;
				}
				ALIFTUPLE_SET_ITEM(_tuple, i, v);
				ALIF_DECREF(slice);
				if (_modified) {
					*_modified = 1;
				}
			}
			ALIF_DECREF(tmp);
		}

		// Intern non-string constants in the free-threaded build
		AlifThreadImpl* thread = (AlifThreadImpl*)_alifThread_get();
		if (!alif_isImmortal(v) and !ALIFCODE_CHECK(v) and
			!ALIFUSTR_CHECKEXACT(v) and !thread->suppressCoConstImmortalization) {
			AlifObject* interned = intern_oneConstant(v);
			if (interned == nullptr) {
				return -1;
			}
			else if (interned != v) {
				ALIFTUPLE_SET_ITEM(_tuple, i, interned);
				ALIF_SETREF(v, interned);
				if (_modified) {
					*_modified = 1;
				}
			}
		}
	}
	return 0;
}



static AlifIntT init_coCached(AlifCodeObject* _self) { // 307
	if (_self->cached == nullptr) {
		_self->cached = ((AlifCoCached*)alifMem_dataAlloc(sizeof(AlifCoCached))); //* alif
		if (_self->cached == nullptr) {
			//alifErr_noMemory();
			return -1;
		}
		_self->cached->code = nullptr;
		_self->cached->cellVars = nullptr;
		_self->cached->freeVars = nullptr;
		_self->cached->varNames = nullptr;
	}
	return 0;

}


void alifSet_localsPlusInfo(AlifIntT _offset, AlifObject* _name,
	AlifLocalsKind _kind, AlifObject* _names, AlifObject* _kinds) { // 327
	ALIFTUPLE_SET_ITEM(_names, _offset, ALIF_NEWREF(_name));
	_alifLocals_setKind(_kinds, _offset, _kind);
}

static void get_localsPlusCounts(AlifObject* _names, AlifObject* _kinds,
	AlifIntT* pnlocals, AlifIntT* pncellvars,
	AlifIntT* pnfreevars) { // 335
	AlifIntT nlocals = 0;
	AlifIntT ncellvars = 0;
	AlifIntT nfreevars = 0;
	AlifSizeT nlocalsplus = ALIFTUPLE_GET_SIZE(_names);
	for (AlifIntT i = 0; i < nlocalsplus; i++) {
		AlifLocalsKind kind = _alifLocals_getKind(_kinds, i);
		if (kind & CO_FAST_LOCAL) {
			nlocals += 1;
			if (kind & CO_FAST_CELL) {
				ncellvars += 1;
			}
		}
		else if (kind & CO_FAST_CELL) {
			ncellvars += 1;
		}
		else if (kind & CO_FAST_FREE) {
			nfreevars += 1;
		}
	}
	if (pnlocals != nullptr) {
		*pnlocals = nlocals;
	}
	if (pncellvars != nullptr) {
		*pncellvars = ncellvars;
	}
	if (pnfreevars != nullptr) {
		*pnfreevars = nfreevars;
	}
}






AlifIntT _alifCode_validate(AlifCodeConstructor* _con) { // 392
	/* Check argument types */
	if (_con->argCount < _con->posOnlyArgCount or _con->posOnlyArgCount < 0 or
		_con->kwOnlyArgCount < 0 or
		_con->stackSize < 0 or _con->flags < 0 or
		_con->code == nullptr or !ALIFBYTES_CHECK(_con->code) or
		_con->consts == nullptr or !ALIFTUPLE_CHECK(_con->consts) or
		_con->names == nullptr or !ALIFTUPLE_CHECK(_con->names) or
		_con->localsPlusNames == nullptr or !ALIFTUPLE_CHECK(_con->localsPlusNames) or
		_con->localsPlusKinds == nullptr or !ALIFBYTES_CHECK(_con->localsPlusKinds) or
		ALIFTUPLE_GET_SIZE(_con->localsPlusNames)
		!= ALIFBYTES_GET_SIZE(_con->localsPlusKinds) or
		_con->name == nullptr or !ALIFUSTR_CHECK(_con->name) or
		_con->qualname == nullptr or !ALIFUSTR_CHECK(_con->qualname) or
		_con->filename == nullptr or !ALIFUSTR_CHECK(_con->filename) or
		_con->lineTable == nullptr or !ALIFBYTES_CHECK(_con->lineTable) or
		_con->exceptionTable == nullptr or !ALIFBYTES_CHECK(_con->exceptionTable)
		) {
		//ALIFERR_BADINTERNALCALL();
		return -1;
	}

	if (ALIFBYTES_GET_SIZE(_con->code) > INT_MAX) {
		alifErr_setString(_alifExcOverflowError_,
			"شيفرة: حجم الشيفرة أكبر من قيمة INT_MAX");
		return -1;
	}
	if (ALIFBYTES_GET_SIZE(_con->code) % sizeof(AlifCodeUnit) != 0 or
		!ALIF_IS_ALIGNED(ALIFBYTES_AS_STRING(_con->code), sizeof(AlifCodeUnit))
		) {
		//alifErr_setString(_alifExcValueError_, "code: co_code is malformed");
		return -1;
	}

	AlifIntT nlocals{};
	get_localsPlusCounts(_con->localsPlusNames, _con->localsPlusKinds,
		&nlocals, nullptr, nullptr);
	AlifIntT nplainlocals = nlocals -
		_con->argCount -
		_con->kwOnlyArgCount -
		((_con->flags & CO_VARARGS) != 0) -
		((_con->flags & CO_VARKEYWORDS) != 0);
	if (nplainlocals < 0) {
		//alifErr_setString(_alifExcValueError_, "code: varnames is too small");
		return -1;
	}

	return 0;
}

extern void _alifCode_quicken(AlifCodeUnit*, AlifSizeT, AlifObject*, AlifIntT); // 449
static AlifCodeArray* _alifCodeArray_new(AlifSizeT); // 453


extern "C" {
	AlifIntT alifRustCode_initCode(void*, void*);
}

static AlifIntT init_code(AlifCodeObject* _co, AlifCodeConstructor* _con) { // 452
	// نُقلت إلى رست: نسخ الحقول وترتيبه، وعدّ المحليّات، ومسار النسخ والتسريع.
	return alifRustCode_initCode((void*)_co, (void*)_con);
}







static AlifIntT intern_codeConstants(AlifCodeConstructor* _con) { // 616
	AlifInterpreter* interp = _alifInterpreter_get();
	AlifCodeState* state = &interp->codeState;
	ALIFMUTEX_LOCK(&state->mutex);
	if (intern_strings(_con->names) < 0) {
		goto error;
	}
	if (intern_constants(_con->consts, nullptr) < 0) {
		goto error;
	}
	if (intern_strings(_con->localsPlusNames) < 0) {
		goto error;
	}
	ALIFMUTEX_UNLOCK(&state->mutex);
	return 0;

error:
	ALIFMUTEX_UNLOCK(&state->mutex);
	return -1;
}


AlifCodeObject* alifCode_new(AlifCodeConstructor* _con) { // 647
	if (intern_codeConstants(_con) < 0) {
		return nullptr;
	}

	AlifObject* replacementLocations = nullptr;

	//if (!_alif_getConfig()->codeDebugRanges) {
	//	replacementLocations = remove_columnInfo(_con->lineTable);
	//	if (replacementLocations == nullptr) {
	//		return nullptr;
	//	}
	//	_con->lineTable = replacementLocations;
	//}

	AlifSizeT size = ALIFBYTES_GET_SIZE(_con->code) / sizeof(AlifCodeUnit);
	AlifCodeObject* co{};
	co = ALIFOBJECT_GC_NEWVAR(AlifCodeObject, &_alifCodeType_, size);
	if (co == nullptr) {
		ALIF_XDECREF(replacementLocations);
		//alifErr_noMemory();
		return nullptr;
	}

	if (init_code(co, _con) < 0) {
		ALIF_DECREF(co);
		return nullptr;
	}

	co->uniqueID = _alifObject_assignUniqueId((AlifObject*)co);	ALIFOBJECT_GC_TRACK(co);
	ALIF_XDECREF(replacementLocations);
	return co;
}









AlifIntT alifCode_addr2Line(AlifCodeObject* co, AlifIntT addrq) { // 941
	if (addrq < 0) {
		return co->firstLineno;
	}
	AlifCodeAddressRange bounds{};
	_alifCode_initAddressRange(co, &bounds);
	return _alifCode_checkLineNumber(addrq, &bounds);
}

void _alifLineTable_initAddressRange(const char* linetable, AlifSizeT length,
	AlifIntT firstlineno, AlifCodeAddressRange* range) { // 953
	range->opaque.loNext = (const uint8_t*)linetable;
	range->opaque.limit = range->opaque.loNext + length;
	range->start = -1;
	range->end = 0;
	range->opaque.computedLine = firstlineno;
	range->line = -1;
}

AlifIntT _alifCode_initAddressRange(AlifCodeObject* co,
	AlifCodeAddressRange* bounds) { // 964
	const char* linetable = ALIFBYTES_AS_STRING(co->lineTable);
	AlifSizeT length = ALIFBYTES_GET_SIZE(co->lineTable);
	_alifLineTable_initAddressRange(linetable, length, co->firstLineno, bounds);
	return bounds->line;
}


extern "C" {
	AlifIntT alifRustCode_checkLineNumber(AlifIntT, void*);
}

AlifIntT _alifCode_checkLineNumber(AlifIntT lasti,
	AlifCodeAddressRange* bounds) { // 976
	return alifRustCode_checkLineNumber(lasti, (void*)bounds);
}


extern "C" {
	AlifIntT alifRustCode_lineTablePrevRange(void*);
	AlifIntT alifRustCode_lineTableNextRange(void*);
}

/* `scan_varint`، `scan_signedVarint`، `get_lineDelta`، والقفز على الجدول: كلها في
   `rust-port/objects/src/code.rs`. بنية النطاق تُمرأى وتُفحص عند الإقلاع، فما فيش جسر
   لكل قراءة - القارئ يعمل على نفس الذاكرة التي يملكها المستدعي على مكدسه. */

AlifIntT _alifLineTable_previousAddressRange(AlifCodeAddressRange* range) { // 1179
	return alifRustCode_lineTablePrevRange((void*)range);
}

AlifIntT _alifLineTable_nextAddressRange(AlifCodeAddressRange* range) { // 1190
	return alifRustCode_lineTableNextRange((void*)range);
}



static void deopt_code(AlifCodeObject* _code, AlifCodeUnit* _instructions) { // 1634
	AlifSizeT len = ALIF_SIZE(_code);
	for (AlifIntT i = 0; i < len; i++) {
		AlifCodeUnit inst = _alif_getBaseCodeUnit(_code, i);
		AlifIntT caches = _alifOpcodeCaches_[inst.op.code];
		_instructions[i] = inst;
		for (AlifIntT j = 1; j <= caches; j++) {
			_instructions[i + j].cache = 0;
		}
		i += caches;
	}
}

AlifObject* _alifCode_getCode(AlifCodeObject* _co) { // 1650
	if (init_coCached(_co)) {
		return nullptr;
	}
	if (_co->cached->code != nullptr) {
		return ALIF_NEWREF(_co->cached->code);
	}
	AlifObject* code = alifBytes_fromStringAndSize((const char*)ALIFCODE_CODE(_co),
		ALIFCODE_NBYTES(_co));
	if (code == nullptr) {
		return nullptr;
	}
	deopt_code(_co, (AlifCodeUnit*)ALIFBYTES_AS_STRING(code));
	_co->cached->code = ALIF_NEWREF(code);
	return code;
}









AlifTypeObject _alifCodeType_ = { // 2292
	.objBase = ALIFVAROBJECT_HEAD_INIT(&_alifTypeType_, 0),
	.name = "شفرة",
	.basicSize = offsetof(AlifCodeObject, codeAdaptive),
	.itemSize = sizeof(AlifCodeUnit),


	.getAttro = alifObject_genericGetAttr,

	.flags = ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_HAVE_GC,
};


AlifObject* _alifCode_constantKey(AlifObject* _op) { // 2331
	AlifObject* key_{};

	if (_op == ALIF_NONE or _op == ALIF_ELLIPSIS
		or ALIFLONG_CHECKEXACT(_op)
		or ALIFUSTR_CHECKEXACT(_op)
		or ALIFCODE_CHECK(_op)) {
		key_ = ALIF_NEWREF(_op);
	}
	else if (ALIFBOOL_CHECK(_op) or ALIFBYTES_CHECKEXACT(_op)) {
		key_ = alifTuple_pack(2, ALIF_TYPE(_op), _op);
	}
	else if (ALIFFLOAT_CHECKEXACT(_op)) {
		double d_ = ALIFFLOAT_AS_DOUBLE(_op);
		if (d_ == 0.0 and copysign(1.0, d_) < 0.0)
			key_ = alifTuple_pack(3, ALIF_TYPE(_op), _op, ALIF_NONE);
		else
			key_ = alifTuple_pack(2, ALIF_TYPE(_op), _op);
	}
	else if (ALIFCOMPLEX_CHECKEXACT(_op)) {
		AlifComplex z_{};
		AlifIntT realNegZero{}, imagNegZero{};
		z_ = alifComplex_asCComplex(_op);
		realNegZero = z_.real == 0.0 and copysign(1.0, z_.real) < 0.0;
		imagNegZero = z_.imag == 0.0 and copysign(1.0, z_.imag) < 0.0;
		if (realNegZero and imagNegZero) {
			key_ = alifTuple_pack(3, ALIF_TYPE(_op), _op, ALIF_TRUE);
		}
		else if (imagNegZero) {
			key_ = alifTuple_pack(3, ALIF_TYPE(_op), _op, ALIF_FALSE);
		}
		else if (realNegZero) {
			key_ = alifTuple_pack(3, ALIF_TYPE(_op), _op, ALIF_NONE);
		}
		else {
			key_ = alifTuple_pack(2, ALIF_TYPE(_op), _op);
		}
	}
	else if (ALIFTUPLE_CHECKEXACT(_op)) {
		AlifSizeT i_{}, len_{};
		AlifObject* tuple{};

		len_ = ALIFTUPLE_GET_SIZE(_op);
		tuple = alifTuple_new(len_);
		if (tuple == nullptr)
			return nullptr;

		for (i_ = 0; i_ < len_; i_++) {
			AlifObject* item{}, * itemKey{};

			item = ALIFTUPLE_GET_ITEM(_op, i_);
			itemKey = _alifCode_constantKey(item);
			if (itemKey == nullptr) {
				ALIF_DECREF(tuple);
				return nullptr;
			}

			ALIFTUPLE_SET_ITEM(tuple, i_, itemKey);
		}

		key_ = alifTuple_pack(2, tuple, _op);
		ALIF_DECREF(tuple);
	}
	else if (ALIFFROZENSET_CHECKEXACT(_op)) {
		AlifSizeT pos_ = 0;
		AlifObject* item{};
		AlifHashT hash{};
		AlifSizeT i_{}, len_{};
		AlifObject* tuple{}, * set_{};

		len_ = ALIFSET_GET_SIZE(_op);
		tuple = alifTuple_new(len_);
		if (tuple == nullptr)
			return nullptr;

		i_ = 0;
		while (_alifSet_nextEntry(_op, &pos_, &item, &hash)) {
			AlifObject* itemKey{};

			itemKey = _alifCode_constantKey(item);
			if (itemKey == nullptr) {
				ALIF_DECREF(tuple);
				return nullptr;
			}
			ALIFTUPLE_SET_ITEM(tuple, i_, itemKey);
			i_++;
		}
		set_ = alifFrozenSet_new(tuple);
		ALIF_DECREF(tuple);
		if (set_ == nullptr)
			return nullptr;

		key_ = alifTuple_pack(2, set_, _op);
		ALIF_DECREF(set_);
		return key_;
	}
	else if (ALIFSLICE_CHECK(_op)) {
		AlifSliceObject *slice = (AlifSliceObject*)_op;
		AlifObject *start_key = nullptr;
		AlifObject *stop_key = nullptr;
		AlifObject *step_key = nullptr;
		key_ = nullptr;

		start_key = _alifCode_constantKey(slice->start);
		if (start_key == nullptr) {
			goto slice_exit;
		}

		stop_key = _alifCode_constantKey(slice->stop);
		if (stop_key == nullptr) {
			goto slice_exit;
		}

		step_key = _alifCode_constantKey(slice->step);
		if (step_key == nullptr) {
			goto slice_exit;
		}

		AlifObject* sliceKey; sliceKey = alifSlice_new(start_key, stop_key, step_key);
		if (sliceKey == nullptr) {
			goto slice_exit;
		}

		key_ = alifTuple_pack(2, sliceKey, _op);
		ALIF_DECREF(sliceKey);
slice_exit:
		ALIF_XDECREF(start_key);
		ALIF_XDECREF(stop_key);
		ALIF_XDECREF(step_key);
	}
	else {
		AlifObject* objID = alifLong_fromVoidPtr(_op);
		if (objID == nullptr)
			return nullptr;

		key_ = alifTuple_pack(2, objID, _op);
		ALIF_DECREF(objID);
	}
	return key_;
}




static AlifObject* intern_oneConstant(AlifObject* _op) { // 2461
	AlifInterpreter* interp = _alifInterpreter_get();
	AlifHashTableT* consts = interp->codeState.constants;
	AlifHashTableEntryT* entry = _alifHashTable_getEntry(consts, _op);
	if (entry == nullptr) {
		if (_alifHashTable_set(consts, _op, _op) != 0) {
			return nullptr;
		}


		_alif_setImmortal(_op);
		return _op;
	}
	return (AlifObject*)entry->value;
}

extern "C" {
	AlifIntT alifRustCode_compareConstants(void*, void*);
}

static AlifIntT compare_constants(const void* _key1, const void* _key2) { // 2491
	// نُقلت إلى رست (rust-port/objects/src/code.rs): مقارنة تمثيل لا مساواة،
	// و`+0.0`/`-0.0` مفصولتان كما في memcmp.
	return alifRustCode_compareConstants((void*)_key1, (void*)_key2);
}

static AlifUHashT hash_const(const void* _key) { // 2557
	AlifObject* op = (AlifObject*)_key;
	if (ALIFSLICE_CHECK(op)) {
		AlifSliceObject* s = (AlifSliceObject*)op;
		AlifObject* data[3] = { s->start, s->stop, s->step };
		return alif_hashBuffer(&data, sizeof(data));
	}
	else if (ALIFTUPLE_CHECKEXACT(op)) {
		AlifSizeT size = ALIFTUPLE_GET_SIZE(op);
		AlifObject** data = ALIFTUPLE_ITEMS(op);
		return alif_hashBuffer(data, sizeof(AlifObject*) * size);
	}
	AlifHashT h = alifObject_hash(op);
	if (h == -1) {
		//alif_fatalError("code: hash failed");
	}
	return (AlifUHashT)h;
}



static void destroy_key(void* _key) { // 2604
	ALIF_CLEARIMMORTAL(_key);
}



AlifStatus alifCode_init(AlifInterpreter* _interp) { // 2611
	AlifCodeState* state = &_interp->codeState;
	state->constants = _alifHashTable_newFull(&hash_const, &compare_constants,
		&destroy_key, nullptr, nullptr);
	if (state->constants == nullptr) {
		return ALIFSTATUS_NO_MEMORY();
	}
	return ALIFSTATUS_OK();
}




// Thread-local bytecode (TLBC)
//
// Each thread specializes a thread-local copy of the bytecode, created on the
// first RESUME, in free-threaded builds. All copies of the bytecode for a code
// object are stored in the `coTlbc` array. Threads reserve a globally unique
// index identifying its copy of the bytecode in all `coTlbc` arrays at thread
// creation and release the index at thread destruction. The first entry in
// every `coTlbc` array always points to the "main" copy of the bytecode that
// is stored at the end of the code object. This ensures that no bytecode is
// copied for programs that do not use threads.
//
// Concurrent modifications to the bytecode made by the specializing
// interpreter and instrumentation use atomics, with specialization taking care
// not to overwrite an instruction that was instrumented concurrently.

int32_t _alif_reserveTLBCIndex(AlifInterpreter* _interp) { // 2715
	if (_interp->config.tlbcEnabled) {
		return _alifIndexPool_allocIndex(&_interp->tlbcIndices);
	}
	// All threads share the main copy of the bytecode when TLBC is disabled
	return 0;
}

void _alif_clearTLBCIndex(AlifThreadImpl* _thread) {
	AlifInterpreter* interp = ((AlifThread*)_thread)->interpreter;
	if (interp->config.tlbcEnabled) {
		_alifIndexPool_freeIndex(&interp->tlbcIndices, _thread->tlbcIndex);
	}
}

static AlifCodeArray* _alifCodeArray_new(AlifSizeT _size) {
	AlifCodeArray* arr = (AlifCodeArray*)alifMem_dataAlloc(offsetof(AlifCodeArray, entries) + sizeof(void *) * _size);
	if (arr == nullptr) {
		//alifErr_noMemory();
		return nullptr;
	}
	arr->size = _size;
	return arr;
}

static void copy_code(AlifCodeUnit* _dst, AlifCodeObject* _co) { // 2747
	AlifIntT code_len = (AlifIntT)ALIF_SIZE(_co);
	for (AlifIntT i = 0; i < code_len; i += _alifInstruction_getLength(_co, i)) {
		_dst[i] = _alif_getBaseCodeUnit(_co, i);
	}
	_alifCode_quicken(_dst, code_len, _co->consts, 1);
}

static AlifSizeT getPow2_greater(AlifSizeT _initial,
	AlifSizeT _limit) {
	// initial must be a power of two
	AlifSizeT res = _initial;
	while (res and res < _limit) {
		res <<= 1;
	}
	return res;
}

static AlifCodeUnit* createTlbc_lockHeld(AlifCodeObject* co,
	AlifSizeT idx) {
	AlifCodeArray *tlbc = co->coTlbc;
	if (idx >= tlbc->size) {
		AlifSizeT new_size = getPow2_greater(tlbc->size, idx + 1);
		if (!new_size) {
			//alifErr_noMemory();
			return nullptr;
		}
		AlifCodeArray* newTlbc = _alifCodeArray_new(new_size);
		if (newTlbc == nullptr) {
			return nullptr;
		}
		memcpy(newTlbc->entries, tlbc->entries, tlbc->size * sizeof(void *));
		alifAtomic_storePtrRelease(&co->coTlbc, newTlbc);
		_alifMem_freeDelayed(tlbc);
		tlbc = newTlbc;
	}
	char* bc = (char*)alifMem_dataAlloc(ALIFCODE_NBYTES(co));
	if (bc == nullptr) {
		//alifErr_noMemory();
		return nullptr;
	}
	copy_code((AlifCodeUnit *) bc, co);
	tlbc->entries[idx] = bc;
	return (AlifCodeUnit *) bc;
}

static AlifCodeUnit* getTlbc_lockHeld(AlifCodeObject* _co) {
	AlifCodeArray *tlbc = _co->coTlbc;
	AlifThreadImpl* tstate = (AlifThreadImpl*)alifThread_get();
	int32_t idx = tstate->tlbcIndex;
	if (idx < tlbc->size and tlbc->entries[idx] != nullptr) {
		return (AlifCodeUnit *)tlbc->entries[idx];
	}
	return createTlbc_lockHeld(_co, idx);
}

AlifCodeUnit* _alifCode_getTLBC(AlifCodeObject* _co) {
	AlifCodeUnit* result{};
	ALIF_BEGIN_CRITICAL_SECTION(_co);
	result = getTlbc_lockHeld(_co);
	ALIF_END_CRITICAL_SECTION();
	return result;
}

class FlagSet {
public:
	uint8_t* flags{};
	AlifSizeT size{};
};

static inline AlifIntT flag_isSet(FlagSet* flags, AlifSizeT idx) {
	return (idx < flags->size) and flags->flags[idx];
}

// Set the flag for each tlbc index in use
static AlifIntT getIndices_inUse(AlifInterpreter* interp,
	FlagSet* _inUse) {
	int32_t max_index = 0;
	for (AlifThread* p = interp->threads.head; p != nullptr; p = p->next) {
		int32_t idx = ((AlifThreadImpl*) p)->tlbcIndex;
		if (idx > max_index) {
			max_index = idx;
		}
	}
	_inUse->size = (size_t) max_index + 1;
	_inUse->flags = (uint8_t*)alifMem_dataAlloc(_inUse->size * sizeof(*_inUse->flags));
	if (_inUse->flags == nullptr) {
		return -1;
	}
	for (AlifThread* p = interp->threads.head; p != nullptr; p = p->next) {
		_inUse->flags[((AlifThreadImpl*)p)->tlbcIndex] = 1;
	}
	return 0;
}

class GetCodeArgs {
public:
	AlifObjectStack codeObjs{};
	FlagSet indicesInUse{};
	AlifIntT err{};
};

static void clear_getCodeArgs(GetCodeArgs* args) {
	if (args->indicesInUse.flags != nullptr) {
		alifMem_dataFree(args->indicesInUse.flags);
		args->indicesInUse.flags = nullptr;
	}
	_alifObjectStack_clear(&args->codeObjs);
}

static inline AlifIntT is_bytecodeUnused(AlifCodeArray* _tlbc, AlifSizeT _idx,
	FlagSet* _indicesInUse) {
	return _tlbc->entries[_idx] != nullptr and !flag_isSet(_indicesInUse, _idx);
}

static AlifIntT getCode_withUnusedTlbc(AlifObject* obj,
	GetCodeArgs *args) {
	if (!ALIFCODE_CHECK(obj)) {
		return 1;
	}
	AlifCodeObject* co = (AlifCodeObject*) obj;
	AlifCodeArray *tlbc = co->coTlbc;
	// The first index always points at the main copy of the bytecode embedded
	// in the code object.
	for (AlifSizeT i = 1; i < tlbc->size; i++) {
		if (is_bytecodeUnused(tlbc, i, &args->indicesInUse)) {
			if (_alifObjectStack_push(&args->codeObjs, obj) < 0) {
				args->err = -1;
				return 0;
			}
			return 1;
		}
	}
	return 1;
}

static void free_unusedBytecode(AlifCodeObject* _co,
	FlagSet* _indicesInUse) {
	AlifCodeArray *tlbc = _co->coTlbc;
	// The first index always points at the main copy of the bytecode embedded
	// in the code object.
	for (AlifSizeT i = 1; i < tlbc->size; i++) {
		if (is_bytecodeUnused(tlbc, i, _indicesInUse)) {
			alifMem_dataFree(tlbc->entries[i]);
			tlbc->entries[i] = nullptr;
		}
	}
}

AlifIntT _alif_clearUnusedTLBC(AlifInterpreter* _interp) {
	GetCodeArgs args = {
		.codeObjs = {nullptr},
		.indicesInUse = {nullptr, 0},
		.err = 0,
	};
	_alifEval_stopTheWorld(_interp);
	// Collect in-use tlbc indices
	if (getIndices_inUse(_interp, &args.indicesInUse) < 0) {
		goto err;
	}
	// Collect code objects that have bytecode not in use by any thread
	//_alifGC_visitObjectsWorldStopped(
	//	_interp, (GCVisitObjectsT)getCode_withUnusedTlbc, &args);
	if (args.err < 0) {
		goto err;
	}
	// Free unused bytecode. This must happen outside of gc_visitHeaps; it is
	// unsafe to allocate or free any mimalloc managed memory when it's
	// running.
	AlifObject* obj; obj = nullptr;
	while ((obj = _alifObjectStack_pop(&args.codeObjs)) != nullptr) {
		free_unusedBytecode((AlifCodeObject*)obj, &args.indicesInUse);
	}
	_alifEval_startTheWorld(_interp);
	clear_getCodeArgs(&args);
	return 0;

err:
	_alifEval_startTheWorld(_interp);
	clear_getCodeArgs(&args);
	//alifErr_noMemory();
	return -1;
}











extern "C" {
	// الأنواع السبعة التي تفرّق بينها `compare_constants`، برقم لا بعنوان: العنوان
	// الواحد يبقى في ++C، ولو نُسخ في رست صار له رقمان.
	void* alifRustC_code_type(AlifIntT _which) {
		switch (_which) {
		case 0: return (void*)&_alifTupleType_;
		case 1: return (void*)&_alifFrozenSetType_;
		case 2: return (void*)&_alifSliceType_;
		case 3: return (void*)&_alifBytesType_;
		case 4: return (void*)&_alifLongType_;
		case 5: return (void*)&_alifFloatType_;
		case 6: return (void*)&_alifComplexType_;
		}
		return nullptr;
	}

	AlifIntT alifRustC_code_setNextEntry(void* _o, AlifSizeT* _pos,
		void** _obj, AlifHashT* _hash) {
		return _alifSet_nextEntry((AlifObject*)_o, _pos, (AlifObject**)_obj, _hash);
	}

	AlifSizeT alifRustC_code_setSize(void* _o) {
		return ALIFSET_GET_SIZE((AlifObject*)_o);
	}

	double alifRustC_code_floatValue(void* _o) {
		return ALIFFLOAT_AS_DOUBLE((AlifObject*)_o);
	}

	void alifRustC_code_complexValue(void* _o, double* _out) {
		AlifComplex c = ((AlifComplexObject*)_o)->cVal;
		_out[0] = c.real;
		_out[1] = c.imag;
	}

	AlifSizeT alifRustC_code_tupleLen(void* _o) {
		return ALIFTUPLE_GET_SIZE((AlifObject*)_o);
	}

	void* alifRustC_code_tupleItem(void* _o, AlifSizeT _i) {
		return (void*)ALIFTUPLE_GET_ITEM((AlifObject*)_o, _i);
	}
}

extern "C" {
	AlifIntT alifRustC_code_unitSize() {
		return (AlifIntT)sizeof(AlifCodeUnit);
	}

	void alifRustC_code_rangeLayout(AlifUSizeT* _out) {
		_out[0] = sizeof(AlifCodeAddressRange);
		_out[1] = offsetof(AlifCodeAddressRange, start);
		_out[2] = offsetof(AlifCodeAddressRange, end);
		_out[3] = offsetof(AlifCodeAddressRange, line);
		_out[4] = offsetof(AlifCodeAddressRange, opaque);
		_out[5] = offsetof(AlifCodeAddressRange, opaque.loNext);
		_out[6] = offsetof(AlifCodeAddressRange, opaque.limit);
	}
}

extern "C" {
	void alifRustC_code_objectLayout(AlifUSizeT* _out) {
		_out[0] = sizeof(AlifCodeObject);
		_out[1] = offsetof(AlifCodeObject, objBase.objSize);
		_out[2] = offsetof(AlifCodeObject, consts);
		_out[3] = offsetof(AlifCodeObject, names);
		_out[4] = offsetof(AlifCodeObject, exceptiontable);
		_out[5] = offsetof(AlifCodeObject, flags);
		_out[6] = offsetof(AlifCodeObject, argCount);
		_out[7] = offsetof(AlifCodeObject, posOnlyArgCount);
		_out[8] = offsetof(AlifCodeObject, kwOnlyArgCount);
		_out[9] = offsetof(AlifCodeObject, stackSize);
		_out[10] = offsetof(AlifCodeObject, firstLineno);
		_out[11] = offsetof(AlifCodeObject, nLocalsPlus);
		_out[12] = offsetof(AlifCodeObject, frameSize);
		_out[13] = offsetof(AlifCodeObject, nLocals);
		_out[14] = offsetof(AlifCodeObject, nCellVars);
		_out[15] = offsetof(AlifCodeObject, nFreeVars);
		_out[16] = offsetof(AlifCodeObject, version);
		_out[17] = offsetof(AlifCodeObject, localsPlusNames);
		_out[18] = offsetof(AlifCodeObject, localsPlusKinds);
		_out[19] = offsetof(AlifCodeObject, filename);
		_out[20] = offsetof(AlifCodeObject, name);
		_out[21] = offsetof(AlifCodeObject, qualname);
		_out[22] = offsetof(AlifCodeObject, lineTable);
		_out[23] = offsetof(AlifCodeObject, weakRefList);
		_out[24] = offsetof(AlifCodeObject, executors);
		_out[25] = offsetof(AlifCodeObject, cached);
		_out[26] = offsetof(AlifCodeObject, instrumentationVersion);
		_out[27] = offsetof(AlifCodeObject, monitoring);
		_out[28] = offsetof(AlifCodeObject, uniqueID);
		_out[29] = offsetof(AlifCodeObject, firstTraceable);
		_out[30] = offsetof(AlifCodeObject, extra);
		_out[31] = offsetof(AlifCodeObject, coTlbc);
		_out[32] = offsetof(AlifCodeObject, codeAdaptive);
		_out[33] = (AlifUSizeT)FRAME_SPECIALS_SIZE;
	}
}

extern "C" {
	void alifRustC_code_ctorLayout(AlifUSizeT* _out) {
		_out[0] = sizeof(AlifCodeConstructor);
		_out[1] = offsetof(AlifCodeConstructor, filename);
		_out[2] = offsetof(AlifCodeConstructor, name);
		_out[3] = offsetof(AlifCodeConstructor, qualname);
		_out[4] = offsetof(AlifCodeConstructor, flags);
		_out[5] = offsetof(AlifCodeConstructor, code);
		_out[6] = offsetof(AlifCodeConstructor, firstLineno);
		_out[7] = offsetof(AlifCodeConstructor, lineTable);
		_out[8] = offsetof(AlifCodeConstructor, consts);
		_out[9] = offsetof(AlifCodeConstructor, names);
		_out[10] = offsetof(AlifCodeConstructor, localsPlusNames);
		_out[11] = offsetof(AlifCodeConstructor, localsPlusKinds);
		_out[12] = offsetof(AlifCodeConstructor, argCount);
		_out[13] = offsetof(AlifCodeConstructor, posOnlyArgCount);
		_out[14] = offsetof(AlifCodeConstructor, kwOnlyArgCount);
		_out[15] = offsetof(AlifCodeConstructor, stackSize);
		_out[16] = offsetof(AlifCodeConstructor, exceptionTable);
	}
}

extern "C" {
	// الحقول تُقرأ عبر مرآة المُنشئ، فما فيش جسر لكل حقل. الجسور هنا للأشياء التي تملك
	// حالة أو موارد: المُفسّر، وعدّاد النسخ، ومصفوفة الشيفرة، والمراقبون.
	void alifRustC_code_internNames(void* _co) {
		AlifCodeObject* co = (AlifCodeObject*)_co;
		AlifInterpreter* interp = _alifInterpreter_get();
		_alifUStr_internMortal(interp, &co->filename);
		_alifUStr_internMortal(interp, &co->name);
		_alifUStr_internMortal(interp, &co->qualname);
	}

	void alifRustC_code_localsPlusCounts(void* _names, void* _kinds,
		AlifIntT* _nlocals, AlifIntT* _ncell, AlifIntT* _nfree) {
		get_localsPlusCounts((AlifObject*)_names, (AlifObject*)_kinds,
			_nlocals, _ncell, _nfree);
	}

	AlifUIntT alifRustC_code_nextVersion() {
		AlifInterpreter* interp = _alifInterpreter_get();
		ALIFMUTEX_LOCK(&interp->funcState.mutex);
		AlifUIntT version = interp->funcState.nextVersion;
		if (interp->funcState.nextVersion != 0) {
			interp->funcState.nextVersion++;
		}
		ALIFMUTEX_UNLOCK(&interp->funcState.mutex);
		return version;
	}

	AlifIntT alifRustC_code_copyBytecode(void* _co, void* _bytes) {
		AlifCodeObject* co = (AlifCodeObject*)_co;
		memcpy(ALIFCODE_CODE(co), ALIFBYTES_AS_STRING((AlifObject*)_bytes),
			ALIFBYTES_GET_SIZE((AlifObject*)_bytes));
		return 0;
	}

	AlifIntT alifRustC_code_setTlbc(void* _co) {
		AlifCodeObject* co = (AlifCodeObject*)_co;
		co->coTlbc = _alifCodeArray_new(INITIAL_SPECIALIZED_CODE_SIZE);
		if (co->coTlbc == nullptr) {
			return -1;
		}
		co->coTlbc->entries[0] = co->codeAdaptive;
		return 0;
	}

	AlifSizeT alifRustC_code_size(void* _co) {
		return ALIF_SIZE((AlifObject*)_co);
	}

	AlifIntT alifRustC_code_opAt(void* _co, AlifSizeT _i) {
		return (AlifIntT)ALIFCODE_CODE((AlifCodeObject*)_co)[_i].op.code;
	}

	void alifRustC_code_quicken(void* _co) {
		AlifCodeObject* co = (AlifCodeObject*)_co;
		AlifInterpreter* interp = _alifInterpreter_get();
		_alifCode_quicken(ALIFCODE_CODE(co), ALIF_SIZE(co), co->consts,
			interp->config.tlbcEnabled);
	}

	void alifRustC_code_notifyCreate(void* _co) {
		notify_codeWatchers(AlifCodeEvent::Alif_Code_Event_Create, (AlifCodeObject*)_co);
	}
}
