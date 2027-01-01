#include "alif.h"
// عدّادات مسار eval: رقم لا استنتاج. «الدالة لا تُنادى» لازم يبقى عددًا من مشي
// الكوربس كله، لا حدسًا من قراءة الشيفرة. التكلفة زيادة واحدة لكل نداء، والطبع
// على stderr عند الخروج فقط حين ALIF_EVAL_COUNT=1 - والبناء المشحَن لا يطبع شيئًا.
#include <cstdio>
#include <cstdlib>
namespace {
struct EvalCounters {
	const char* names[32];
	unsigned long counts[32];
	int n = 0;
	int add(const char* name) { names[n] = name; counts[n] = 0; return n++; }
	void dump() {
		const char* on = getenv("ALIF_EVAL_COUNT");
		if (on == nullptr or on[0] != '1') { return; }
		for (int i = 0; i < n; i++) { fprintf(stderr, "ECOUNT %s %lu\n", names[i], counts[i]); }
	}
};
EvalCounters g_evalCounters;
void dumpEvalCounters() { g_evalCounters.dump(); }
struct EvalCountersAtExit { EvalCountersAtExit() { atexit(dumpEvalCounters); } };
EvalCountersAtExit g_evalCountersAtExit;
int ec_evalCode = g_evalCounters.add("evalCode");
int ec_evalCodeEx = g_evalCounters.add("evalCodeEx");
int ec_vector = g_evalCounters.add("vector");
int ec_exceptionGroupMatch = g_evalCounters.add("exceptionGroupMatch");
int ec_unpackIterableStackRef = g_evalCounters.add("unpackIterableStackRef");
int ec_sliceIndex = g_evalCounters.add("sliceIndex");
int ec_loadName = g_evalCounters.add("loadName");
int ec_importName = g_evalCounters.add("importName");
int ec_importFrom = g_evalCounters.add("importFrom");
int ec_checkExceptTypeValid = g_evalCounters.add("checkExceptTypeValid");
int ec_checkExceptStarTypeValid = g_evalCounters.add("checkExceptStarTypeValid");
int ec_checkRecursiveCall = g_evalCounters.add("checkRecursiveCall");
int ec_getBuiltinsT = g_evalCounters.add("getBuiltinsT");
int ec_getFrameLocals = g_evalCounters.add("getFrameLocals");
int ec_getGlobals = g_evalCounters.add("getGlobals");
int ec_mergeCompilerFlags = g_evalCounters.add("mergeCompilerFlags");
int ec_argsIterable = g_evalCounters.add("argsIterable");
int ec_loadGlobalStackRef = g_evalCounters.add("loadGlobalStackRef");
int ec_formatExcCheckArg = g_evalCounters.add("formatExcCheckArg");
int ec_frameClearAndPop = g_evalCounters.add("frameClearAndPop");
}

#include "AlifCore_Abstract.h"
#include "AlifCore_Audit.h"
#include "AlifCore_Backoff.h"
#include "AlifCore_Call.h"
#include "AlifCore_Cell.h"
#include "AlifCore_Eval.h"
#include "AlifCore_Code.h"

#include "AlifCore_Function.h"
#include "AlifCore_Instruments.h"
#include "AlifCore_Intrinsics.h"
#include "AlifCore_Long.h"
#include "AlifCore_ModuleObject.h"
#include "AlifCore_Object.h"
#include "AlifCore_OpcodeMetaData.h"
#include "AlifCore_Optimizer.h"
#include "AlifCore_OpcodeUtils.h"
#include "AlifCore_Errors.h"

#include "AlifCore_State.h"
#include "AlifCore_SetObject.h"
#include "AlifCore_SliceObject.h"
#include "AlifEvalMacros.h" // 641

#include "AlifCore_Dict.h"

#include "AlifCore_Frame.h"

#include "Opcode.h"



// 62
#undef ALIF_IS_TYPE
#define ALIF_IS_TYPE(_ob, _type) \
    (ALIFOBJECT_CAST(_ob)->type == _type)

#undef ALIF_XDECREF
#define ALIF_XDECREF(_arg) \
    do { \
        AlifObject *xop = ALIFOBJECT_CAST(_arg); \
        if (xop != nullptr) { \
            ALIF_DECREF(xop); \
        } \
    } while (0)

 // 107
#undef ALIF_DECREF
#define ALIF_DECREF(_arg) \
    do { \
        AlifObject *op = ALIFOBJECT_CAST(_arg); \
        uint32_t local = alifAtomic_loadUint32Relaxed(&op->refLocal); \
        if (local == ALIF_IMMORTAL_REFCNT_LOCAL) { \
            break; \
        } \
        if (alif_isOwnedByCurrentThread(op)) { \
            local--; \
            alifAtomic_storeUint32Relaxed(&op->refLocal, local); \
            if (local == 0) { \
                alif_mergeZeroLocalRefcount(op); \
            } \
        } \
        else { \
            alif_decRefShared(op); \
        } \
    } while (0)







static AlifIntT get_exceptionHandler(AlifCodeObject*, AlifIntT, AlifIntT*, AlifIntT*, AlifIntT*); // 277
static AlifInterpreterFrame* _alifEval_framePushAndInitEx(AlifThread*, AlifStackRef, AlifObject*,
	AlifSizeT, AlifObject*, AlifObject*, AlifInterpreterFrame*); // 279


AlifIntT _alif_checkRecursiveCall(AlifThread* _thread, const char* _where) {
	g_evalCounters.counts[ec_checkRecursiveCall]++; // 305
#ifdef USE_STACKCHECK
	if (alifOS_checkStack()) {
		++_thread->cppRecursionRemaining;
		alifErr_setString(_thread, _alifExcMemoryError_, "Stack overflow");
		return -1;
	}
#endif
	if (_thread->recursionHeadroom) {
		if (_thread->cppRecursionRemaining < -50) {
			//alif_fatalError("Cannot recover from stack overflow.");
		}
	}
	else {
		if (_thread->cppRecursionRemaining <= 0) {
			_thread->recursionHeadroom++;
			// لا يوجد صنف خطأ تكرار مخصص في اللغة، لذا نرفع خطأ_تشغيل برسالة واضحة
			_alifErr_setString(_thread, _alifExcRuntimeError_,
				"تجاوز الحد الأقصى لعمق التكرار (مكدس الاستدعاءات ممتلئ)");
			_thread->recursionHeadroom--;
			++_thread->cppRecursionRemaining;
			return -1;
		}
	}
	return 0;
}


const BinaryFunc _alifEvalBinaryOps_[] = { // 307
	alifNumber_add, // NB_ADD
	alifNumber_and, // NB_AND
	alifNumber_floorDivide, // NB_FLOOR_DIVIDE
	alifNumber_lshift, // NB_LSHIFT
	nullptr, // alifNumber_matrixMultiply, // NB_MATRIX_MULTIPLY
	alifNumber_multiply, // NB_MULTIPLY
	alifNumber_remainder, // NB_REMAINDER
	alifNumber_or, // NB_OR
	_alifNumber_powerNoMod, // NB_POWER
	alifNumber_rshift, // NB_RSHIFT
	alifNumber_subtract, // NB_SUBTRACT
	alifNumber_trueDivide, // NB_TRUE_DIVIDE
	alifNumber_xor, // NB_XOR
	alifNumber_inPlaceAdd, // NB_INPLACE_ADD
	alifNumber_inPlaceAnd, // NB_INPLACE_AND
	alifNumber_inPlaceFloorDivide, // NB_INPLACE_FLOOR_DIVIDE
	alifNumber_inPlaceLshift, // NB_INPLACE_LSHIFT
	nullptr, // alifNumber_inPlaceMatrixMultiply, // NB_INPLACE_MATRIX_MULTIPLY
	alifNumber_inPlaceMultiply, // NB_INPLACE_MULTIPLY
	alifNumber_inPlaceRemainder, // NB_INPLACE_REMAINDER
	alifNumber_inPlaceOr, // NB_INPLACE_OR
	_alifNumber_inPlacePowerNoMod, // NB_INPLACE_POWER
	alifNumber_inPlaceRshift, // NB_INPLACE_RSHIFT
	alifNumber_inPlaceSubtract, // NB_INPLACE_SUBTRACT
	alifNumber_inPlaceTrueDivide, // NB_INPLACE_TRUE_DIVIDE
	alifNumber_inPlaceXor, // NB_INPLACE_XOR
};


const AlifSpecialMethod _alifSpecialMethods_[] = { // 378
	/*SPECIAL___ENTER__*/ {
		.name = &ALIF_STR(__enter__),
		.error = "الكائن '%.200s' لا يدعم "
		"مدير السياق (الوظيفة __ادخل__ مفقودة)",
	},
	/*SPECIAL___EXIT__*/ {
			.name = &ALIF_STR(__exit__),
			.error = "الكائن '%.200s' لا يدعم "
			"مدير السياق (الوظيفة __اخرج__ مفقودة)",
	},
	///*SPECIAL___AENTER__*/ {
	//		.name = &ALIF_STR(__aenter__),
	//		.error = "'%.200s' object does not support the asynchronous "
	//		"context manager protocol (missed __aenter__ method)",
	//},
	///*SPECIAL___AEXIT__*/ {
	//		.name = &ALIF_STR(__aexit__),
	//		.error = "'%.200s' object does not support the asynchronous "
	//		"context manager protocol (missed __aexit__ method)",
	//}
};

const AlifUSizeT _alifFunctionAttributeOffsets_[] = { // 396 //* alif
	0,
	offsetof(AlifFunctionObject, defaults), // MAKE_FUNCTION_DEFAULTS
	offsetof(AlifFunctionObject, kwDefaults), // MAKE_FUNCTION_KWDEFAULTS
	0,
	offsetof(AlifFunctionObject, annotations), // MAKE_FUNCTION_ANNOTATIONS
	0,0,0,
	offsetof(AlifFunctionObject, closure), // MAKE_FUNCTION_CLOSURE
	0,
	offsetof(AlifFunctionObject, annotate), // MAKE_FUNCTION_ANNOTATE
};


static AlifIntT do_raise(AlifThread*, AlifObject*, AlifObject*); // 633

// The Rust build installs its evalFrame hook from eval_switch.cpp; call it before
// this file evaluates a frame, so a C++-side entry cannot run a frame in the C++
// loop just because no frame had reached the Rust entry yet. Weak, so the C++-only
// build links unchanged and the call disappears with the symbol.
// MSVC has no weak symbols: on Windows the hook is compiled out entirely, so the
// C++-only solution still links. __attribute__ is not MSVC syntax and the Windows
// job failed on this line alone (C3646/C2059).
// MSVC has no weak symbols, so the hook is a pointer the Rust side registers at
// load time instead of a symbol that may or may not exist. One mechanism on both
// platforms: nothing is compiled out, so the behaviour cannot diverge by compiler.
typedef void (*AlifEvalRustHookFn)(void);
static AlifEvalRustHookFn alifEval_rustHook = nullptr;

extern "C" void alifEval_setRustHook(AlifEvalRustHookFn _fn) {
	alifEval_rustHook = _fn;
}

#if defined(_MSC_VER)
// مرة واحدة، وبطلب صريح: ALIF_EVAL_PROBE=1. ثلاثة مؤشرات تجيب هل القراءة من
// العنوان صفر سببها خيط أو مفسّر غائب، بدل التخمين في التفكيك.
void alifEval_probeFrame(AlifThread* _thread) {
	static int done = 0;
	if (done) {
		return;
	}
	const char* on = getenv("ALIF_EVAL_PROBE");
	if (on == nullptr or on[0] != '1') {
		return;
	}
	done = 1;
	void* interp = (_thread != nullptr) ? (void*)_thread->interpreter : nullptr;
	void* hook = (interp != nullptr) ? (void*)_thread->interpreter->evalFrame : nullptr;
	fprintf(stderr, "eval probe: thread=%p interpreter=%p evalFrame=%p\n", (void*)_thread, interp, hook);
}
#endif

static inline void alifEval_ensureRustHook(void) {
	if (alifEval_rustHook != nullptr) {
		alifEval_rustHook();
	}
}

AlifObject* alifEval_evalCode(AlifObject* _co,
	AlifObject* _globals, AlifObject* _locals) {
	g_evalCounters.counts[ec_evalCode]++; // 592
	AlifThread* thread = _alifThread_get();
	alifEval_ensureRustHook();
	if (_locals == nullptr) {
		_locals = _globals;
	}
	AlifObject* builtins = _alifDict_loadBuiltinsFromGlobals(_globals);
	if (builtins == nullptr) {
		return nullptr;
	}
	AlifFrameConstructor desc = {
		.globals = _globals,
		.builtins = builtins,
		.name = ((AlifCodeObject*)_co)->name,
		.qualname = ((AlifCodeObject*)_co)->name,
		.code = _co,
		.defaults = nullptr,
		.kwDefaults = nullptr,
		.closure = nullptr
	};
	AlifFunctionObject* func = _alifFunction_fromConstructor(&desc);
	_alif_decrefBuiltins(builtins);
	if (func == nullptr) {
		return nullptr;
	}
	AlifObject* res = _alifEval_vector(thread, func, _locals, nullptr, 0, nullptr);
	ALIF_DECREF(func);
	return res;
}




AlifIntT _alif_checkRecursiveCallAlif(AlifThread* _thread) { // 643
	if (_thread->recursionHeadroom) {
		if (_thread->alifRecursionRemaining < -50) {
			//alif_fatalError("Cannot recover from Alif stack overflow.");
		}
	}
	else {
		if (_thread->alifRecursionRemaining <= 0) {
			_thread->recursionHeadroom++;
			// لا يوجد صنف خطأ تكرار مخصص في اللغة، لذا نرفع خطأ_تشغيل برسالة واضحة
			_alifErr_setString(_thread, _alifExcRuntimeError_,
				"تجاوز الحد الأقصى لعمق التكرار");
			_thread->recursionHeadroom--;
			return -1;
		}
	}
	return 0;
}

static const AlifCodeUnit _alifInterpreterTrampolineInstructions_[] = { // 664
	/* Put a NOP at the start, so that the IP points into
	* the code, rather than before it */
	{.op{.code = NOP, .arg = 0 } },
	{.op{.code = INTERPRETER_EXIT, .arg = 0 } },  /* reached on return */
	{.op{.code = NOP, .arg = 0 } },
	{.op{.code = INTERPRETER_EXIT, .arg = 0 } },  /* reached on yield */
	{.op{.code = RESUME, .arg = RESUME_OPARG_DEPTH1_MASK | RESUME_AT_FUNC_START } }
};


AlifObject** _alifObjectArray_fromStackRefArray(AlifStackRef* _input,
	AlifSizeT _nargs, AlifObject** _scratch) { // 692
	AlifObject** result{};
	if (_nargs > MAX_STACKREF_SCRATCH) {
		// +1 in case ALIF_VECTORCALL_ARGUMENTS_OFFSET is set.
		result = (AlifObject**)alifMem_dataAlloc((_nargs + 1) * sizeof(AlifObject*));
		if (result == nullptr) {
			return nullptr;
		}
		result++;
	}
	else {
		result = _scratch;
	}
	for (AlifIntT i = 0; i < _nargs; i++) {
		result[i] = alifStackRef_asAlifObjectBorrow(_input[i]);
	}
	return result;
}


void _alifObjectArray_free(AlifObject** _array, AlifObject** _scratch) { // 713
	if (_array != _scratch) {
		alifMem_dataFree(_array);
	}
}


#define ALIF_EVAL_CPP_STACK_UNITS 2 // 724

//  هذه يجب أن تكون في ملف منفصل مع الأوامر
#ifdef TIER_TWO
#error "This file is for Tier 1 only"
#endif
#define TIER_ONE 1





static void format_missing(AlifThread* _thread, const char* _kind,
	AlifCodeObject* _co, AlifObject* _names, AlifObject* _qualname) { // 1107
	AlifIntT err{};
	AlifSizeT len = ALIFLIST_GET_SIZE(_names);
	AlifObject* nameStr{}, * comma{}, * tail{}, * tmp{};

	switch (len) {
	case 1:
		nameStr = ALIFLIST_GET_ITEM(_names, 0);
		ALIF_INCREF(nameStr);
		break;
	case 2:
		nameStr = alifUStr_fromFormat("%U و %U",
			ALIFLIST_GET_ITEM(_names, len - 2),
			ALIFLIST_GET_ITEM(_names, len - 1));
		break;
	default:
		tail = alifUStr_fromFormat(", %U, و %U",
			ALIFLIST_GET_ITEM(_names, len - 2),
			ALIFLIST_GET_ITEM(_names, len - 1));
		if (tail == nullptr)
			return;

		err = alifList_setSlice(_names, len - 2, len, nullptr);
		if (err == -1) {
			ALIF_DECREF(tail);
			return;
		}
		comma = alifUStr_fromString(", ");
		if (comma == nullptr) {
			ALIF_DECREF(tail);
			return;
		}
		tmp = alifUStr_join(comma, _names);
		ALIF_DECREF(comma);
		if (tmp == nullptr) {
			ALIF_DECREF(tail);
			return;
		}
		nameStr = alifUStr_concat(tmp, tail);
		ALIF_DECREF(tmp);
		ALIF_DECREF(tail);
		break;
	}
	if (nameStr == nullptr)
		return;
	_alifErr_format(_thread, _alifExcTypeError_,
		"%U() مفقود %i معامل%s %s%s: %U",
		_qualname, len,
		len <= 2 ? "" : "ات", _kind,
		len <= 2 ? "" : "ات", nameStr);
	ALIF_DECREF(nameStr);
}


static void missing_arguments(AlifThread* _thread, AlifCodeObject* _co,
	AlifSizeT _missing, AlifSizeT _defcount,
	AlifStackRef* _localsPlus, AlifObject* _qualname) { // 1170
	AlifSizeT i{}, j = 0;
	AlifSizeT start{}, end{};
	AlifIntT positional = (_defcount != -1);
	const char* kind = positional ? "مكاني" : "كلمة-مفتاحية";
	AlifObject* missingNames{};

	/* Compute the names of the arguments that are missing. */
	missingNames = alifList_new(_missing);
	if (missingNames == nullptr)
		return;
	if (positional) {
		start = 0;
		end = _co->argCount - _defcount;
	}
	else {
		start = _co->argCount;
		end = start + _co->kwOnlyArgCount;
	}
	for (i = start; i < end; i++) {
		if (ALIFSTACKREF_ISNULL(_localsPlus[i])) {
			AlifObject* raw = ALIFTUPLE_GET_ITEM(_co->localsPlusNames, i);
			AlifObject* name = alifObject_repr(raw);
			if (name == nullptr) {
				ALIF_DECREF(missingNames);
				return;
			}
			ALIFLIST_SET_ITEM(missingNames, j++, name);
		}
	}
	format_missing(_thread, kind, _co, missingNames, _qualname);
	ALIF_DECREF(missingNames);
}


static void tooMany_positional(AlifThread* _thread, AlifCodeObject* _co,
	AlifSizeT _given, AlifObject* _defaults,
	AlifStackRef* _localsPlus, AlifObject* _qualname) { // 1209
	AlifIntT plural{};
	AlifSizeT kwOnlyGiven = 0;
	AlifSizeT i{};
	AlifObject* sig{}, * kwOnlySig{};
	AlifSizeT coArgCount = _co->argCount;

	/* Count missing keyword-only args. */
	for (i = coArgCount; i < coArgCount + _co->kwOnlyArgCount; i++) {
		if (alifStackRef_asAlifObjectBorrow(_localsPlus[i]) != nullptr) {
			kwOnlyGiven++;
		}
	}
	AlifSizeT defcount = _defaults == nullptr ? 0 : ALIFTUPLE_GET_SIZE(_defaults);
	if (defcount) {
		AlifSizeT atleast = coArgCount - defcount;
		plural = 1;
		sig = alifUStr_fromFormat("من %zd إلى %zd", atleast, coArgCount);
	}
	else {
		plural = (coArgCount != 1);
		sig = alifUStr_fromFormat("%zd", coArgCount);
	}
	if (sig == nullptr)
		return;
	if (kwOnlyGiven) {
		const char* format = " معامل مكاني%s (و %zd معامل مفتاحي فقط%s)";
		kwOnlySig = alifUStr_fromFormat(format,
			_given != 1 ? "ات" : "",
			kwOnlyGiven
			,kwOnlyGiven != 1 ? "ات" : "");
		if (kwOnlySig == nullptr) {
			ALIF_DECREF(sig);
			return;
		}
	}
	else {
		/* This will not fail. */
		kwOnlySig = alif_getConstant(ALIF_CONSTANT_EMPTY_STR);
	}
	_alifErr_format(_thread, _alifExcTypeError_,
		"%U() تحتاج %U معامل مكاني%s ولكن تم تمرير %zd%U",
		_qualname, sig, plural ? "ات" : "", _given, kwOnlySig
		/*,_given == 1 and !kwOnlyGiven ? "كان" : "كانوا"*/);
	ALIF_DECREF(sig);
	ALIF_DECREF(kwOnlySig);
}


static AlifIntT positionalOnly_passedAsKeyword(AlifThread* _tstate,
	AlifCodeObject* _co, AlifSizeT _kWCount,
	AlifObject* _kWNames, AlifObject* _qualname) { // 1267
	AlifIntT posOnlyConflicts = 0;
	AlifObject* posOnlyNames = alifList_new(0);
	if (posOnlyNames == nullptr) {
		goto fail;
	}
	for (AlifIntT k = 0; k < _co->posOnlyArgCount; k++) {
		AlifObject* posOnlyName = ALIFTUPLE_GET_ITEM(_co->localsPlusNames, k);

		for (AlifIntT k2 = 0; k2 < _kWCount; k2++) {
			AlifObject* kWName = ALIFTUPLE_GET_ITEM(_kWNames, k2);
			if (kWName == posOnlyName) {
				if (alifList_append(posOnlyNames, kWName) != 0) {
					goto fail;
				}
				posOnlyConflicts++;
				continue;
			}

			AlifIntT cmp_ = alifObject_richCompareBool(posOnlyName, kWName, ALIF_EQ);

			if (cmp_ > 0) {
				if (alifList_append(posOnlyNames, kWName) != 0) {
					goto fail;
				}
				posOnlyConflicts++;
			}
			else if (cmp_ < 0) {
				goto fail;
			}

		}
	}
	if (posOnlyConflicts) {
		AlifObject* comma = alifUStr_fromString(", ");
		if (comma == nullptr) {
			goto fail;
		}
		AlifObject* errorNames = alifUStr_join(comma, posOnlyNames);
		ALIF_DECREF(comma);
		if (errorNames == nullptr) {
			goto fail;
		}
		_alifErr_format(_tstate, _alifExcTypeError_,
			"%U() تم تمرير معاملات مكانية-فقط "
			" ك معاملات مفتاحية: '%U'",
			_qualname, errorNames);
		ALIF_DECREF(errorNames);
		goto fail;
	}

	ALIF_DECREF(posOnlyNames);
	return 0;

fail:
	ALIF_DECREF(posOnlyNames);
	return 1;

}


static inline unsigned char*
scanBack_toEntryStart(unsigned char* _p) { // 1370
	for (; (_p[0] & 128) == 0; _p--);
	return _p;
}

static inline unsigned char*
skipTo_nextEntry(unsigned char* _p, unsigned char* _end) {
	while (_p < _end and ((_p[0] & 128) == 0)) {
		_p++;
	}
	return _p;
}

#define MAX_LINEAR_SEARCH 40

static AlifIntT get_exceptionHandler(AlifCodeObject* code, AlifIntT index,
	AlifIntT* level, AlifIntT* handler, AlifIntT* lasti) { // 1387
	unsigned char* start = (unsigned char*)ALIFBYTES_AS_STRING(code->exceptiontable);
	unsigned char* end = start + ALIFBYTES_GET_SIZE(code->exceptiontable);
	if (end - start > MAX_LINEAR_SEARCH) {
		AlifIntT offset;
		parse_varint(start, &offset);
		if (offset > index) {
			return 0;
		}
		do {
			unsigned char* mid = start + ((end - start) >> 1);
			mid = scanBack_toEntryStart(mid);
			parse_varint(mid, &offset);
			if (offset > index) {
				end = mid;
			}
			else {
				start = mid;
			}

		}
		while (end - start > MAX_LINEAR_SEARCH);
	}
	unsigned char* scan = start;
	while (scan < end) {
		AlifIntT start_offset, size;
		scan = parse_varint(scan, &start_offset);
		if (start_offset > index) {
			break;
		}
		scan = parse_varint(scan, &size);
		if (start_offset + size > index) {
			scan = parse_varint(scan, handler);
			AlifIntT depthAndLasti{};
			parse_varint(scan, &depthAndLasti);
			*level = depthAndLasti >> 1;
			*lasti = depthAndLasti & 1;
			return 1;
		}
		scan = skipTo_nextEntry(scan, end);
	}
	return 0;
}


static AlifIntT initialize_locals(AlifThread* _thread, AlifFunctionObject* _func,
	AlifStackRef* _localsPlus, AlifStackRef const* _args,
	AlifSizeT _argCount, AlifObject* _kwNames) { // 1399
	AlifCodeObject* co = (AlifCodeObject*)_func->code;
	const AlifSizeT totalArgs = co->argCount + co->kwOnlyArgCount;

	AlifObject* kwdict{};
	AlifSizeT i{};
	AlifSizeT j{}, n{};
	if (co->flags & CO_VARKEYWORDS) {
		kwdict = alifDict_new();
		if (kwdict == nullptr) {
			goto failPrePositional;
		}
		i = totalArgs;
		if (co->flags & CO_VARARGS) {
			i++;
		}
		_localsPlus[i] = ALIFSTACKREF_FROMALIFOBJECTSTEAL(kwdict);
	}
	else {
		kwdict = nullptr;
	}

	if (_argCount > co->argCount) {
		n = co->argCount;
	}
	else {
		n = _argCount;
	}
	for (j = 0; j < n; j++) {
		_localsPlus[j] = _args[j];
	}

	if (co->flags & CO_VARARGS) {
		AlifObject* u = nullptr;
		if (_argCount == n) {
			u = (AlifObject*)&ALIF_SINGLETON(tupleEmpty);
		}
		else {
			u = _alifTuple_fromStackRefSteal(_args + n, _argCount - n);
		}
		if (u == nullptr) {
			goto fail_post_positional;
		}
		_localsPlus[totalArgs] = ALIFSTACKREF_FROMALIFOBJECTSTEAL(u);
	}
	else if (_argCount > n) {
		/* Too many positional args. Error is reported later */
		for (j = n; j < _argCount; j++) {
			ALIFSTACKREF_CLOSE(_args[j]);
		}
	}

	/* Handle keyword arguments */
	if (_kwNames != nullptr) {
		AlifSizeT kwcount = ALIFTUPLE_GET_SIZE(_kwNames);
		for (i = 0; i < kwcount; i++) {
			AlifObject** varNames{};
			AlifObject* keyword = ALIFTUPLE_GET_ITEM(_kwNames, i);
			AlifStackRef valueStackRef = _args[i + _argCount];
			AlifSizeT j{};

			if (keyword == nullptr or !ALIFUSTR_CHECK(keyword)) {
				_alifErr_format(_thread, _alifExcTypeError_,
					"%U() الكلمات المفتاحية يجب أن تكون من نوع نص",
					_func->qualname);
				goto kw_fail;
			}

			varNames = ((AlifTupleObject*)(co->localsPlusNames))->item;
			for (j = co->posOnlyArgCount; j < totalArgs; j++) {
				AlifObject* varname = varNames[j];
				if (varname == keyword) {
					goto kw_found;
				}
			}

			/* Slow fallback, just in case */
			for (j = co->posOnlyArgCount; j < totalArgs; j++) {
				AlifObject* varname = varNames[j];
				AlifIntT cmp = alifObject_richCompareBool(keyword, varname, ALIF_EQ);
				if (cmp > 0) {
					goto kw_found;
				}
				else if (cmp < 0) {
					goto kw_fail;
				}
			}

			if (kwdict == nullptr) {

				if (co->posOnlyArgCount
					and positionalOnly_passedAsKeyword(_thread, co,
						kwcount, _kwNames,
						_func->qualname)) {
					goto kw_fail;
				}

				AlifObject* suggestionKeyword = nullptr;
				if (totalArgs > co->posOnlyArgCount) {
					AlifObject* possibleKeywords = alifList_new(totalArgs - co->posOnlyArgCount);

					if (!possibleKeywords) {
						alifErr_clear();
					}
					else {
						for (AlifSizeT k = co->posOnlyArgCount; k < totalArgs; k++) {
							ALIFLIST_SET_ITEM(possibleKeywords, k - co->posOnlyArgCount, varNames[k]);
						}

						suggestionKeyword = _alif_calculateSuggestions(possibleKeywords, keyword);
						ALIF_DECREF(possibleKeywords);
					}
				}

				if (suggestionKeyword) {
					_alifErr_format(_thread, _alifExcTypeError_,
						"%U() تم تمرير معامل مفتاحي غير صحيح '%S'. هل تقصد '%S'?",
						_func->qualname, keyword, suggestionKeyword);
					ALIF_DECREF(suggestionKeyword);
				}
				else {
					_alifErr_format(_thread, _alifExcTypeError_,
						"%U() تم تمرير معامل مفتاحي غير صحيح '%S'",
						_func->qualname, keyword);
				}

				goto kw_fail;
			}

			if (alifDict_setItem(kwdict, keyword, alifStackRef_asAlifObjectBorrow(valueStackRef)) == -1) {
				goto kw_fail;
			}
			ALIFSTACKREF_CLOSE(valueStackRef);
			continue;

kw_fail:
			for (; i < kwcount; i++) {
				ALIFSTACKREF_CLOSE(_args[i + _argCount]);
			}
			goto fail_post_args;

kw_found:
			if (alifStackRef_asAlifObjectBorrow(_localsPlus[j]) != nullptr) {
				_alifErr_format(_thread, _alifExcTypeError_,
					"%U() تم تمرير قيم متعددة للمعامل '%S'",
					_func->qualname, keyword);
				goto kw_fail;
			}
			_localsPlus[j] = valueStackRef;
		}
	}

	/* Check the number of positional arguments */
	if ((_argCount > co->argCount) and !(co->flags & CO_VARARGS)) {
		tooMany_positional(_thread, co, _argCount, _func->defaults, _localsPlus,
			_func->qualname);
		goto fail_post_args;
	}

	/* Add missing positional arguments (copy default values from defs) */
	if (_argCount < co->argCount) {
		AlifSizeT defcount = _func->defaults == nullptr ? 0 : ALIFTUPLE_GET_SIZE(_func->defaults);
		AlifSizeT m = co->argCount - defcount;
		AlifSizeT missing = 0;
		for (i = _argCount; i < m; i++) {
			if (ALIFSTACKREF_ISNULL(_localsPlus[i])) {
				missing++;
			}
		}
		if (missing) {
			missing_arguments(_thread, co, missing, defcount, _localsPlus,
				_func->qualname);
			goto fail_post_args;
		}
		if (n > m)
			i = n - m;
		else
			i = 0;
		if (defcount) {
			AlifObject** defs = &ALIFTUPLE_GET_ITEM(_func->defaults, 0);
			for (; i < defcount; i++) {
				if (alifStackRef_asAlifObjectBorrow(_localsPlus[m + i]) == nullptr) {
					AlifObject* def = defs[i];
					_localsPlus[m + i] = ALIFSTACKREF_FROMALIFOBJECTNEW(def);
				}
			}
		}
	}

	/* Add missing keyword arguments (copy default values from kwdefs) */
	if (co->kwOnlyArgCount > 0) {
		AlifSizeT missing = 0;
		for (i = co->argCount; i < totalArgs; i++) {
			if (alifStackRef_asAlifObjectBorrow(_localsPlus[i]) != nullptr)
				continue;
			AlifObject* varname = ALIFTUPLE_GET_ITEM(co->localsPlusNames, i);
			if (_func->kwDefaults != nullptr) {
				AlifObject* def{};
				if (alifDict_getItemRef(_func->kwDefaults, varname, &def) < 0) {
					goto fail_post_args;
				}
				if (def) {
					_localsPlus[i] = ALIFSTACKREF_FROMALIFOBJECTSTEAL(def);
					continue;
				}
			}
			missing++;
		}
		if (missing) {
			missing_arguments(_thread, co, missing, -1, _localsPlus,
				_func->qualname);
			goto fail_post_args;
		}
	}
	return 0;

failPrePositional:
	for (j = 0; j < _argCount; j++) {
		ALIFSTACKREF_CLOSE(_args[j]);
	}
	/* fall through */
fail_post_positional:
	if (_kwNames) {
		AlifSizeT kwcount = ALIFTUPLE_GET_SIZE(_kwNames);
		for (j = _argCount; j < _argCount + kwcount; j++) {
			ALIFSTACKREF_CLOSE(_args[j]);
		}
	}
	/* fall through */
fail_post_args:
	return -1;
}



static void clear_threadFrame(AlifThread* _thread, AlifInterpreterFrame* _frame) { // 1644
	_thread->cppRecursionRemaining--;
	_alifFrame_clearExceptCode(_frame);
	ALIFSTACKREF_CLEAR(_frame->executable);
	_thread->cppRecursionRemaining++;
	_alifThreadState_popFrame(_thread, _frame);
}

static void clear_genFrame(AlifThread* _thread,
	AlifInterpreterFrame* _frame) { // 1741
	AlifGenObject* gen = _alifGen_getGeneratorFromFrame(_frame);
	gen->giFrameState = AlifFrameState_::Frame_Cleared;
	_thread->excInfo = gen->giExcState.previousItem;
	gen->giExcState.previousItem = nullptr;
	_thread->cppRecursionRemaining--;
	_alifFrame_clearExceptCode(_frame);
	_alifErr_clearExcState(&gen->giExcState);
	_thread->cppRecursionRemaining++;
	_frame->previous = nullptr;
}

void _alifEval_frameClearAndPop(AlifThread* _thread, AlifInterpreterFrame* _frame) {
	g_evalCounters.counts[ec_frameClearAndPop]++; // 1677
	if (_frame->owner == FrameOwner::FRAME_OWNED_BY_THREAD) {
		clear_threadFrame(_thread, _frame);
	}
	else {
		clear_genFrame(_thread, _frame);
	}
}

AlifInterpreterFrame* _alifEval_framePushAndInit(AlifThread* _thread,
	AlifStackRef _func, AlifObject* _locals, AlifStackRef const* _args,
	AlifUSizeT _argCount, AlifObject* _kwNames, AlifInterpreterFrame* _previous) { // 1689
	AlifFunctionObject* funcObj = (AlifFunctionObject*)alifStackRef_asAlifObjectBorrow(_func);
	AlifCodeObject* code = (AlifCodeObject*)funcObj->code;
	AlifInterpreterFrame* frame = _alifThreadState_pushFrame(_thread, code->frameSize);
	if (frame == nullptr) {
		goto fail;
	}
	_alifFrame_initialize(_thread, frame, _func, _locals, code, 0, _previous);
	if (initialize_locals(_thread, funcObj, frame->localsPlus, _args, _argCount, _kwNames)) {
		clear_threadFrame(_thread, frame);
		return nullptr;
	}
	return frame;
fail:
	/* Consume the references */
	ALIFSTACKREF_CLOSE(_func);
	ALIF_XDECREF(_locals);
	for (size_t i = 0; i < _argCount; i++) {
		ALIFSTACKREF_CLOSE(_args[i]);
	}
	if (_kwNames) {
		AlifSizeT kwcount = ALIFTUPLE_GET_SIZE(_kwNames);
		for (AlifSizeT i = 0; i < kwcount; i++) {
			ALIFSTACKREF_CLOSE(_args[i + _argCount]);
		}
	}
		/* معلَّق عن قصد، لا نسيانًا: الشجرة لا تملك كائن استثناء للذاكرة
		   (الأرقام تقفز من RuntimeError 103 إلى NotImplementedError 107)،
		   ولا دالة alifErr_noMemory أصلًا. رفع هذا النداء يحتاج نوع استثناء
		   جديدًا واسمًا عربيًا له، وذلك قرار صاحب اللغة. */
	//alifErr_noMemory();
	return nullptr;
}





static AlifInterpreterFrame* _alifEvalFramePushAndInit_unTagged(AlifThread* _thread,
	AlifStackRef _func, AlifObject* _locals, AlifObject* const* _args,
	AlifUSizeT _argCount, AlifObject* _kwNames, AlifInterpreterFrame* _previous) { // 1724
	AlifUSizeT kwCount = _kwNames == nullptr ? 0 : ALIFTUPLE_GET_SIZE(_kwNames);
	AlifUSizeT totalArgCount = _argCount + kwCount;
	totalArgCount ? totalArgCount : totalArgCount = 1; //* alif
	AlifStackRef* taggedArgsBuffer = (AlifStackRef*)alifMem_dataAlloc(sizeof(AlifStackRef) * totalArgCount);
	if (taggedArgsBuffer == nullptr) {
		/* معلَّق عن قصد، لا نسيانًا: الشجرة لا تملك كائن استثناء للذاكرة
		   (الأرقام تقفز من RuntimeError 103 إلى NotImplementedError 107)،
		   ولا دالة alifErr_noMemory أصلًا. رفع هذا النداء يحتاج نوع استثناء
		   جديدًا واسمًا عربيًا له، وذلك قرار صاحب اللغة. */
		//alifErr_noMemory();
		return nullptr;
	}
	for (AlifUSizeT i = 0; i < _argCount; i++) {
		taggedArgsBuffer[i] = ALIFSTACKREF_FROMALIFOBJECTSTEAL(_args[i]);
	}
	for (AlifUSizeT i = 0; i < kwCount; i++) {
		taggedArgsBuffer[_argCount + i] = ALIFSTACKREF_FROMALIFOBJECTSTEAL(_args[_argCount + i]);
	}
	AlifInterpreterFrame* res = _alifEval_framePushAndInit(_thread, _func, _locals, (AlifStackRef const*)taggedArgsBuffer, _argCount, _kwNames, _previous);
	alifMem_dataFree(taggedArgsBuffer);
	return res;
}


#include <cstdlib>
#include <cstdio>

static inline const char* alifGetenvTrace(void) { return getenv("ALIF_RUST_TRACE"); }

AlifObject* _alifEval_vector(AlifThread* _tstate, AlifFunctionObject* _func,
	AlifObject* _locals, AlifObject* const* _args, AlifUSizeT _argCount,
	AlifObject* _kwNames) {
	g_evalCounters.counts[ec_vector]++; // 1876
	{
		if (alifGetenvTrace() != nullptr) {
			fprintf(stderr, "[vector] func=%p locals=%p argc=%ld kw=%p\n",
				(void*)_func, (void*)_locals, (long)_argCount, (void*)_kwNames);
			for (long i = 0; i < (long)_argCount; i++)
				fprintf(stderr, "[vector]   arg[%ld]=%p\n", i, (void*)_args[i]);
		}
	}
	ALIF_XINCREF(_locals);
	for (AlifUSizeT i = 0; i < _argCount; i++) {
		ALIF_INCREF(_args[i]);
	}
	if (_kwNames) {
		AlifSizeT kwcount = ALIFTUPLE_GET_SIZE(_kwNames);
		for (AlifSizeT i = 0; i < kwcount; i++) {
			ALIF_INCREF(_args[i + _argCount]);
		}
	}
	AlifInterpreterFrame* frame = _alifEvalFramePushAndInit_unTagged(
		_tstate, ALIFSTACKREF_FROMALIFOBJECTNEW(_func), _locals, _args, _argCount, _kwNames, nullptr);
	if (frame == nullptr) {
		return nullptr;
	}
	return alifEval_evalFrame(_tstate, frame, 0);
}


static AlifInterpreterFrame* _alifEval_framePushAndInitEx(AlifThread* _thread,
	AlifStackRef _func, AlifObject* _locals, AlifSizeT _nargs,
	AlifObject* _callargs, AlifObject* _kwargs, AlifInterpreterFrame* _previous) { // 1815
	bool hasDict = (_kwargs != nullptr and ALIFDICT_GET_SIZE(_kwargs) > 0);
	AlifObject* kwnames = nullptr;
	AlifObject* const* newargs;
	if (hasDict) {
		newargs = _alifStack_unpackDict(_thread, ALIFTUPLE_ITEMS(_callargs), _nargs, _kwargs, &kwnames);
		if (newargs == nullptr) {
			ALIFSTACKREF_CLOSE(_func);
			goto error;
		}
	}
	else {
		newargs = &ALIFTUPLE_GET_ITEM(_callargs, 0);
		/* We need to incref all our args since the new frame steals the references. */
		for (AlifSizeT i = 0; i < _nargs; ++i) {
			ALIF_INCREF(ALIFTUPLE_GET_ITEM(_callargs, i));
		}
	}
	AlifInterpreterFrame* newFrame; newFrame = _alifEvalFramePushAndInit_unTagged(
		_thread, _func, _locals,
		newargs, _nargs, kwnames, _previous
	);
	if (hasDict) {
		_alifStack_unpackDictFreeNoDecRef(newargs, kwnames);
	}
	/* No need to decref func here because the reference has been stolen by
	   _alifEval_framePushAndInit.
	*/
	ALIF_DECREF(_callargs);
	ALIF_XDECREF(_kwargs);
	return newFrame;
error:
	ALIF_DECREF(_callargs);
	ALIF_XDECREF(_kwargs);
	return nullptr;
}

AlifObject* alifEval_evalCodeEx(AlifObject* _co, AlifObject* _globals, AlifObject* _locals,
	AlifObject* const* _args, AlifIntT _argCount,
	AlifObject* const* _kws, AlifIntT _kwCount,
	AlifObject* const* _defs, AlifIntT _defCount,
	AlifObject* _kwDefs, AlifObject* _closure) {
	g_evalCounters.counts[ec_evalCodeEx]++;
	AlifThread* tstate = _alifThread_get();
	AlifObject* res = nullptr;
	AlifObject* defaults = _alifTuple_fromArray(_defs, _defCount);
	if (defaults == nullptr) {
		return nullptr;
	}
	AlifObject* builtins = _alifDict_loadBuiltinsFromGlobals(_globals);
	if (builtins == nullptr) {
		ALIF_DECREF(defaults);
		return nullptr;
	}
	if (_locals == nullptr) {
		_locals = _globals;
	}
	AlifFrameConstructor constr{};
	AlifObject* kwnames = nullptr;
	AlifObject* const* allargs;
	AlifObject** newargs = nullptr;
	AlifFunctionObject* func = nullptr;
	if (_kwCount == 0) {
		allargs = _args;
	}
	else {
		kwnames = alifTuple_new(_kwCount);
		if (kwnames == nullptr) {
			goto fail;
		}
		newargs = (AlifObject**)alifMem_dataAlloc(sizeof(AlifObject*) * (_kwCount + _argCount));
		if (newargs == nullptr) {
			goto fail;
		}
		for (AlifIntT i = 0; i < _argCount; i++) {
			newargs[i] = _args[i];
		}
		for (AlifIntT i = 0; i < _kwCount; i++) {
			ALIFTUPLE_SET_ITEM(kwnames, i, ALIF_NEWREF(_kws[2 * i]));
			newargs[_argCount + i] = _kws[2 * i + 1];
		}
		allargs = newargs;
	}
	constr = {
		.globals = _globals,
		.builtins = builtins,
		.name = ((AlifCodeObject*)_co)->name,
		.qualname = ((AlifCodeObject*)_co)->name,
		.code = _co,
		.defaults = defaults,
		.kwDefaults = _kwDefs,
		.closure = _closure
	};
	func = _alifFunction_fromConstructor(&constr);
	if (func == nullptr) {
		goto fail;
	}
	//EVAL_CALL_STAT_INC(EVAL_CALL_LEGACY);
	res = _alifEval_vector(tstate, func, _locals,
		allargs, _argCount,
		kwnames);
fail:
	ALIF_XDECREF(func);
	ALIF_XDECREF(kwnames);
	alifMem_dataFree(newargs);
	_alif_decrefBuiltins(builtins);
	ALIF_DECREF(defaults);
	return res;
}

/* Logic for the raise statement (too complicated for inlining).
This *consumes* a reference count to each of its arguments. */
static AlifIntT do_raise(AlifThread* _thread,
	AlifObject* _exc, AlifObject* _cause) { // 1981
	AlifObject* type = nullptr, * value = nullptr;

	if (_exc == nullptr) {
		/* Reraise */
		AlifErrStackItem* excInfo = _alifErr_getTopMostException(_thread);
		_exc = excInfo->excValue;
		if (ALIF_ISNONE(_exc) or _exc == nullptr) {
			_alifErr_setString(_thread, _alifExcRuntimeError_,
				"لا يوجد خلل مفعل ليتم من خلاله إعادة إطلاق الخطأ");
			return 0;
		}
		ALIF_INCREF(_exc);
		_alifErr_setRaisedException(_thread, _exc);
		return 1;
	}

	/* We support the following forms of raise:
	raise
	raise <instance>
	raise <type> */

	if (ALIFEXCEPTIONCLASS_CHECK(_exc)) {
		type = _exc;
		value = _alifObject_callNoArgs(_exc);
		if (value == nullptr)
			goto raise_error;
		if (!ALIFEXCEPTIONINSTANCE_CHECK(value)) {
			_alifErr_format(_thread, _alifExcTypeError_,
				"استدعاء %R يجب أن يرجع نسخة من "
				"خطأ_اساس, وليس %R",
				type, ALIF_TYPE(value));
			goto raise_error;
		}
	}
	else if (ALIFEXCEPTIONINSTANCE_CHECK(_exc)) {
		value = _exc;
		type = ALIFEXCEPTIONINSTANCE_CLASS(_exc);
		ALIF_INCREF(type);
	}
	else {
		/* Not something you can raise.  You get an exception
		anyway, just not what you specified :-) */
		ALIF_DECREF(_exc);
		_alifErr_setString(_thread, _alifExcTypeError_,
			"الأخطاء يجب أن تستخرج من خطأ_اساس");
		goto raise_error;
	}

	if (_cause) {
		AlifObject* fixedCause{};
		if (ALIFEXCEPTIONCLASS_CHECK(_cause)) {
			fixedCause = _alifObject_callNoArgs(_cause);
			if (fixedCause == nullptr)
				goto raise_error;
			if (!ALIFEXCEPTIONINSTANCE_CHECK(fixedCause)) {
				_alifErr_format(_thread, _alifExcTypeError_,
					"استدعاء %R يجب أن يرجع نسخة من "
					"خطأ_اساس, وليس %R",
					_cause, ALIF_TYPE(fixedCause));
				goto raise_error;
			}
			ALIF_DECREF(_cause);
		}
		else if (ALIFEXCEPTIONINSTANCE_CHECK(_cause)) {
			fixedCause = _cause;
		}
		else if (ALIF_ISNONE(_cause)) {
			ALIF_DECREF(_cause);
			fixedCause = nullptr;
		}
		else {
			_alifErr_setString(_thread, _alifExcTypeError_,
				"مسببات الخطأ يجب أن تستخرج من "
				"خطأ_اساس");
			goto raise_error;
		}
		alifException_setCause(value, fixedCause);
	}

	_alifErr_setObject(_thread, type, value);
	/* _alifErr_setObject incref's its arguments */
	ALIF_DECREF(value);
	ALIF_DECREF(type);
	return 0;

raise_error:
	ALIF_XDECREF(value);
	ALIF_XDECREF(type);
	ALIF_XDECREF(_cause);
	return 0;
}

// Exported for the Rust port: do_raise is static to this file, and the
// RAISE_VARARGS handler in Rust needs exactly this entry point. The C++
// interpreter keeps calling do_raise directly, so nothing changes for it.
extern "C" AlifIntT alifRustC_eval_doRaise(AlifThread* _thread, AlifObject* _exc,
	AlifObject* _cause) {
	return do_raise(_thread, _exc, _cause);
}


AlifIntT _alifEval_exceptionGroupMatch(AlifObject* _excValue, AlifObject* _matchType,
	AlifObject** _match, AlifObject** _rest) {
	g_evalCounters.counts[ec_exceptionGroupMatch]++; // 2040
	if (ALIF_ISNONE(_excValue)) {
		*_match = ALIF_NEWREF(ALIF_NONE);
		*_rest = ALIF_NEWREF(ALIF_NONE);
		return 0;
	}

	if (alifErr_givenExceptionMatches(_excValue, _matchType)) {
		/* Full match of exc itself */
		bool is_eg = ALIFBASEEXCEPTIONGROUP_CHECK(_excValue);
		if (is_eg) {
			*_match = ALIF_NEWREF(_excValue);
		}
		else {
			/* naked exception - wrap it */
			AlifObject* excs = alifTuple_pack(1, _excValue);
			if (excs == nullptr) {
				return -1;
			}
			AlifObject* wrapped = _alifExc_createExceptionGroup("", excs);
			ALIF_DECREF(excs);
			if (wrapped == nullptr) {
				return -1;
			}
			*_match = wrapped;
		}
		*_rest = ALIF_NEWREF(ALIF_NONE);
		return 0;
	}

	/* exc_value does not match match_type.
	 * Check for partial match if it's an exception group.
	 */
	if (ALIFBASEEXCEPTIONGROUP_CHECK(_excValue)) {
		AlifObject* pair = alifObject_callMethod(_excValue, "split", "(O)",
			_matchType);
		if (pair == nullptr) {
			return -1;
		}
		*_match = ALIF_NEWREF(ALIFTUPLE_GET_ITEM(pair, 0));
		*_rest = ALIF_NEWREF(ALIFTUPLE_GET_ITEM(pair, 1));
		ALIF_DECREF(pair);
		return 0;
	}
	/* no match */
	*_match = ALIF_NEWREF(ALIF_NONE);
	*_rest = ALIF_NEWREF(_excValue);
	return 0;
}



AlifIntT _alifEval_unpackIterableStackRef(AlifThread* _thread, AlifStackRef _vStackRef,
	AlifIntT _argCnt, AlifIntT _argCntAfter, AlifStackRef* _sp) {
	g_evalCounters.counts[ec_unpackIterableStackRef]++; // 2064
	AlifIntT i = 0, j = 0;
	AlifSizeT ll = 0;
	AlifObject* it{};  /* iter(v) */
	AlifObject* w{};
	AlifObject* l = nullptr; /* variable list */

	AlifObject* v = alifStackRef_asAlifObjectBorrow(_vStackRef);

	it = alifObject_getIter(v);
	if (it == nullptr) {
		if (_alifErr_exceptionMatches(_thread, _alifExcTypeError_) and
			ALIF_TYPE(v)->iter == nullptr and !alifSequence_check(v))
		{
			_alifErr_format(_thread, _alifExcTypeError_,
				"لا يمكن فك تغليف كائن غير قابل للتكرار %.200s",
				ALIF_TYPE(v)->name);
		}
		return 0;
	}

	for (; i < _argCnt; i++) {
		w = alifIter_next(it);
		if (w == nullptr) {
			/* Iterator done, via error or exhaustion. */
			if (!_alifErr_occurred(_thread)) {
				if (_argCntAfter == -1) {
					_alifErr_format(_thread, _alifExcValueError_,
						"لا يوجد قيم كافية لفك تغليفها "
						"(من المتوقع %d, ولكن يوجد %d)",
						_argCnt, i);
				}
				else {
					_alifErr_format(_thread, _alifExcValueError_,
						"لا يوجد قيم كافية لفك تغليفها "
						"(من المتوقع على الأقل %d, ولكن يوجد %d)",
						_argCnt + _argCntAfter, i);
				}
			}
			goto Error;
		}
		*--_sp = ALIFSTACKREF_FROMALIFOBJECTSTEAL(w);
	}

	if (_argCntAfter == -1) {
		/* We better have exhausted the iterator now. */
		w = alifIter_next(it);
		if (w == nullptr) {
			if (_alifErr_occurred(_thread))
				goto Error;
			ALIF_DECREF(it);
			return 1;
		}
		ALIF_DECREF(w);

		if (ALIFLIST_CHECKEXACT(v) or ALIFTUPLE_CHECKEXACT(v)
			or ALIFDICT_CHECKEXACT(v)) {
			ll = ALIFDICT_CHECKEXACT(v) ? alifDict_size(v) : ALIF_SIZE(v);
			if (ll > _argCnt) {
				_alifErr_format(_thread, _alifExcValueError_,
					"يوجد الكثير من القيم ولا يمكن فك تغليفها (من المتوقع %d, ولكن يوجد %zd)",
					_argCnt, ll);
				goto Error;
			}
		}
		_alifErr_format(_thread, _alifExcValueError_,
			"يوجد الكثير من القيم ولا يمكن فك تغليفها (من المتوقع %d)",
			_argCnt);
		goto Error;
	}

	l = alifSequence_list(it);
	if (l == nullptr)
		goto Error;
	*--_sp = ALIFSTACKREF_FROMALIFOBJECTSTEAL(l);
	i++;

	ll = ALIFLIST_GET_SIZE(l);
	if (ll < _argCntAfter) {
		_alifErr_format(_thread, _alifExcValueError_,
			"لا يوجد قيم كافية لفك تغليفها (من المتوقع على الأقل %d, ولكن يوجد %zd)",
			_argCnt + _argCntAfter, _argCnt + ll);
		goto Error;
	}

	/* Pop the "after-variable" args off the list. */
	for (j = _argCntAfter; j > 0; j--, i++) {
		*--_sp = ALIFSTACKREF_FROMALIFOBJECTSTEAL(ALIFLIST_GET_ITEM(l, ll - j));
	}
	/* Resize the list. */
	ALIF_SET_SIZE(l, ll - _argCntAfter);
	ALIF_DECREF(it);
	return 1;

Error:
	for (; i > 0; i--, _sp++) {
		ALIFSTACKREF_CLOSE(*_sp);
	}
	ALIF_XDECREF(it);
	return 0;
}










AlifObject* _alifEval_getBuiltins(AlifThread* _thread) {
	g_evalCounters.counts[ec_getBuiltinsT]++; // 2444
	AlifInterpreterFrame* frame = _alifThreadState_getFrame(_thread);
	if (frame != nullptr) {
		return frame->builtins;
	}
	return _thread->interpreter->builtins;
}


AlifObject* alifEval_getBuiltins() { // 2455
	AlifThread* thread = _alifThread_get();
	return _alifEval_getBuiltins(thread);
}


AlifObject* _alifEval_getFrameLocals(void) {
	g_evalCounters.counts[ec_getFrameLocals]++; // 2617
	AlifThread* tstate = _alifThread_get();
	AlifInterpreterFrame* current_frame = _alifThreadState_getFrame(tstate);
	if (current_frame == nullptr) {
		_alifErr_setString(tstate, _alifExcSystemError_, "لا يوجد إطار");
		return nullptr;
	}

	AlifObject* locals = _alifFrame_getLocals(current_frame);
	if (locals == nullptr) {
		return nullptr;
	}

	if (ALIFFRAMELOCALSPROXY_CHECK(locals)) {
		AlifObject* ret = alifDict_new();
		if (ret == nullptr) {
			ALIF_DECREF(locals);
			return nullptr;
		}
		if (alifDict_update(ret, locals) < 0) {
			ALIF_DECREF(ret);
			ALIF_DECREF(locals);
			return nullptr;
		}
		ALIF_DECREF(locals);
		return ret;
	}

	return locals;
}


AlifObject* alifEval_getGlobals() { // 2651
	AlifThread* thread = _alifThread_get();
	AlifInterpreterFrame* current_frame = _alifThreadState_getFrame(thread);
	if (current_frame == nullptr) {
		return nullptr;
	}
	return current_frame->globals;
}


AlifIntT alifEval_mergeCompilerFlags(AlifCompilerFlags* _cf) {
	g_evalCounters.counts[ec_mergeCompilerFlags]++; // 2684
	AlifThread* thread = _alifThread_get();
	AlifInterpreterFrame* currentFrame = thread->currentFrame;
	AlifIntT result = _cf->flags != 0;

	if (currentFrame != nullptr) {
		const AlifIntT codeflags = _alifFrame_getCode(currentFrame)->flags;
		const AlifIntT compilerflags = codeflags & ALIFCF_MASK;
		if (compilerflags) {
			result = 1;
			_cf->flags |= compilerflags;
		}
	}
	return result;
}


AlifIntT _alifEval_sliceIndex(AlifObject* _v, AlifSizeT* _pi) {
	g_evalCounters.counts[ec_sliceIndex]++; // 2720
	AlifThread* thread = _alifThread_get();
	if (!ALIF_ISNONE(_v)) {
		AlifSizeT x{};
		if (_alifIndex_check(_v)) {
			x = alifNumber_asSizeT(_v, nullptr);
			if (x == -1 and _alifErr_occurred(thread))
				return 0;
		}
		else {
			_alifErr_setString(thread, _alifExcTypeError_,
				"مؤشرات القطع يجب أن تكون اعداد صحيحة أو "
				"عدم أو تملك دالة __مؤشر__");
			return 0;
		}
		*_pi = x;
	}
	return 1;
}


AlifObject* _alifEval_importName(AlifThread* _thread, AlifInterpreterFrame* _frame,
	AlifObject* _name, AlifObject* _fromList, AlifObject* _level) {
	g_evalCounters.counts[ec_importName]++; // 2683
	AlifObject* importFunc{};
	if (alifMapping_getOptionalItem(_frame->builtins, &ALIF_STR(__import__), &importFunc) < 0) {
		return nullptr;
	}
	if (importFunc == nullptr) {
		_alifErr_setString(_thread, _alifExcImportError_, "لم يتم العثور على __استورد__");
		return nullptr;
	}

	AlifObject* locals = _frame->locals;
	if (locals == nullptr) {
		locals = ALIF_NONE;
	}

	/* Fast path for not overloaded __import__. */
	if (_alifImport_isDefaultImportFunc(_thread->interpreter, importFunc)) {
		ALIF_DECREF(importFunc);
		AlifIntT ilevel = alifLong_asInt(_level);
		if (ilevel == -1 and _alifErr_occurred(_thread)) {
			return nullptr;
		}
		return alifImport_importModuleLevelObject(_name,
			_frame->globals, locals, _fromList, ilevel);
	}

	AlifObject* args[5] = { _name, _frame->globals, locals, _fromList, _level };
	AlifObject* res = alifObject_vectorCall(importFunc, args, 5, nullptr);
	ALIF_DECREF(importFunc);
	return res;
}

AlifObject* _alifEval_importFrom(AlifThread* _thread,
	AlifObject* _v, AlifObject* _name) {
	g_evalCounters.counts[ec_importFrom]++; // 2722
	AlifObject* x{};
	AlifObject* fullmodname{}, * modName{}, * origin{}, * modNameOrUnknown{}, * errmsg{}, * spec{};

	if (alifObject_getOptionalAttr(_v, _name, &x) != 0) {
		return x;
	}

	if (alifObject_getOptionalAttr(_v, &ALIF_STR(__name__), &modName) < 0) {
		return nullptr;
	}
	if (modName == nullptr or !ALIFUSTR_CHECK(modName)) {
		ALIF_CLEAR(modName);
		goto error;
	}
	fullmodname = alifUStr_fromFormat("%U.%U", modName, _name);
	if (fullmodname == nullptr) {
		ALIF_DECREF(modName);
		return nullptr;
	}
	x = alifImport_getModule(fullmodname);
	ALIF_DECREF(fullmodname);
	if (x == nullptr and !_alifErr_occurred(_thread)) {
		goto error;
	}
	ALIF_DECREF(modName);
	return x;
error:
	if (modName == nullptr) {
		modNameOrUnknown = alifUStr_fromString("<unknown module name>");
		if (modNameOrUnknown == nullptr) {
			return nullptr;
		}
	}
	else {
		modNameOrUnknown = modName;
	}

	origin = nullptr;
	if (alifObject_getOptionalAttr(_v, &ALIF_STR(__spec__), &spec) < 0) {
		ALIF_DECREF(modNameOrUnknown);
		return nullptr;
	}
	if (spec == nullptr) {
		errmsg = alifUStr_fromFormat(
			"لا يمكن استيراد الاسم %R من %R (موقع غير معروف)",
			_name, modNameOrUnknown
		);
		goto done_with_errmsg;
	}
	if (_alifModuleSpec_getFileOrigin(spec, &origin) < 0) {
		goto done;
	}

	AlifIntT isPossiblyShadowing; isPossiblyShadowing = _alifModule_isPossiblyShadowing(origin);
	if (isPossiblyShadowing < 0) {
		goto done;
	}
	AlifIntT isPossiblyShadowingStdlib; isPossiblyShadowingStdlib = 0;
	if (isPossiblyShadowing) {
		AlifObject* stdlibModules = alifSys_getObject("stdlib_module_names");
		if (stdlibModules and ALIFANYSET_CHECK(stdlibModules)) {
			isPossiblyShadowingStdlib = alifSet_contains(stdlibModules, modNameOrUnknown);
			if (isPossiblyShadowingStdlib < 0) {
				goto done;
			}
		}
	}

	if (isPossiblyShadowingStdlib) {
		errmsg = alifUStr_fromFormat(
			"لا يمكن استيراد الاسم %R من %R "
			"(فكر في إعادة تسمية %R لأن لها الاسم نفسه "
			"لمكتبة قياسية اسمها %R "
			"وتمنع استيرادها)",
			_name, modNameOrUnknown, origin, modNameOrUnknown
		);
	}
	else {
		AlifIntT rc = _alifModuleSpec_isInitializing(spec);
		if (rc < 0) {
			goto done;
		}
		else if (rc > 0) {
			if (isPossiblyShadowing) {
				// For non-stdlib modules, only mention the possibility of
				// shadowing if the module is being initialized.
				errmsg = alifUStr_fromFormat(
					"لا يمكن استيراد الاسم %R من %R "
					"(فكر في إعادة تسمية %R إن كان لها الاسم نفسه "
					"لمكتبة أردت استيرادها)",
					_name, modNameOrUnknown, origin
				);
			}
			else if (origin) {
				errmsg = alifUStr_fromFormat(
					"لا يمكن استيراد الاسم %R من مكتبة مهيأة جزئيا %R "
					"(السبب الأرجح استيراد دائري) (%S)",
					_name, modNameOrUnknown, origin
				);
			}
			else {
				errmsg = alifUStr_fromFormat(
					"لا يمكن استيراد الاسم %R من مكتبة مهيأة جزئيا %R "
					"(السبب الأرجح استيراد دائري)",
					_name, modNameOrUnknown
				);
			}
		}
		else {
			if (origin) {
				errmsg = alifUStr_fromFormat(
					"لا يمكن استيراد الاسم %R من %R (%S)",
					_name, modNameOrUnknown, origin
				);
			}
			else {
				errmsg = alifUStr_fromFormat(
					"لا يمكن استيراد الاسم %R من %R (موقع غير معروف)",
					_name, modNameOrUnknown
				);
			}
		}
	}

done_with_errmsg:
	// The helper this line used to call does not exist in this core, which is why it
	// was commented: the message was built, freed, and null returned with nothing set.
	// Raising the type directly keeps the message the code went to the trouble of
	// building - it names the missing symbol and the module it was asked from.
	_alifErr_setObject(_thread, _alifExcImportError_, errmsg);
	ALIF_DECREF(errmsg);

done:
	ALIF_XDECREF(origin);
	ALIF_XDECREF(spec);
	ALIF_DECREF(modNameOrUnknown);
	return nullptr;
}

// 2861 
#define CANNOT_CATCH_MSG "catching classes that do not inherit from "\
                         "BaseException is not allowed"

#define CANNOT_EXCEPT_STAR_EG "catching ExceptionGroup with except* "\
                              "is not allowed. Use except instead."

AlifIntT _alifEval_checkExceptTypeValid(AlifThread* _thread, AlifObject* _right) {
	g_evalCounters.counts[ec_checkExceptTypeValid]++; // 2867
	if (ALIFTUPLE_CHECK(_right)) {
		AlifSizeT i{}, length{};
		length = ALIFTUPLE_GET_SIZE(_right);
		for (i = 0; i < length; i++) {
			AlifObject* exc = ALIFTUPLE_GET_ITEM(_right, i);
			if (!ALIFEXCEPTIONCLASS_CHECK(exc)) {
				_alifErr_setString(_thread, _alifExcTypeError_,
					CANNOT_CATCH_MSG);
				return -1;
			}
		}
	}
	else {
		if (!ALIFEXCEPTIONCLASS_CHECK(_right)) {
			_alifErr_setString(_thread, _alifExcTypeError_,
				CANNOT_CATCH_MSG);
			return -1;
		}
	}
	return 0;
}

AlifIntT _alifEval_checkExceptStarTypeValid(AlifThread* _thread, AlifObject* _right) {
	g_evalCounters.counts[ec_checkExceptStarTypeValid]++; // 2892
	if (_alifEval_checkExceptTypeValid(_thread, _right) < 0) {
		return -1;
	}

	/* reject except *ExceptionGroup */

	AlifIntT isSubclass = 0;
	if (ALIFTUPLE_CHECK(_right)) {
		AlifSizeT length = ALIFTUPLE_GET_SIZE(_right);
		for (AlifSizeT i = 0; i < length; i++) {
			AlifObject* exc = ALIFTUPLE_GET_ITEM(_right, i);
			isSubclass = alifObject_isSubclass(exc, _alifExcBaseExceptionGroup_);
			if (isSubclass < 0) {
				return -1;
			}
			if (isSubclass) {
				break;
			}
		}
	}
	else {
		isSubclass = alifObject_isSubclass(_right, _alifExcBaseExceptionGroup_);
		if (isSubclass < 0) {
			return -1;
		}
	}
	if (isSubclass) {
		_alifErr_setString(_thread, _alifExcTypeError_,
			CANNOT_EXCEPT_STAR_EG);
		return -1;
	}
	return 0;
}


AlifIntT _alifCheck_argsIterable(AlifThread* _thread, AlifObject* _func, AlifObject* _args) {
	g_evalCounters.counts[ec_argsIterable]++; // 2951
	if (ALIF_TYPE(_args)->iter == nullptr and !alifSequence_check(_args)) {
		_alifErr_clear(_thread);
		AlifObject* funcstr = _alifObject_functionStr(_func);
		if (funcstr != nullptr) {
			_alifErr_format(_thread, _alifExcTypeError_,
				"%U المعامل بعد * يجب أن يكون قابل للتكرار, وليس %.200s",
				funcstr, ALIF_TYPE(_args)->name);
			ALIF_DECREF(funcstr);
		}
		return -1;
	}
	return 0;
}


void _alifEval_loadGlobalStackRef(AlifObject* _globals, AlifObject* _builtins,
	AlifObject* _name, AlifStackRef* _writeto) {
	g_evalCounters.counts[ec_loadGlobalStackRef]++; // 3225
	AlifObject* res{};
	if (ALIFDICT_CHECKEXACT(_globals) and ALIFDICT_CHECKEXACT(_builtins)) {
		_alifDict_loadGlobalStackRef((AlifDictObject*)_globals,
			(AlifDictObject*)_builtins, _name, _writeto);
		if (ALIFSTACKREF_ISNULL(*_writeto) and !alifErr_occurred()) {
			_alifEval_formatExcCheckArg(ALIFTHREADSTATE_GET(), _alifExcNameError_,
				NAME_ERROR_MSG, _name);
		}
	}
	else {
		AlifObject* res{};
		if (alifMapping_getOptionalItem(_globals, _name, &res) < 0) {
			*_writeto = _alifStackRefNull_;
			return;
		}
		if (res == nullptr) {
			/* namespace 2: builtins */
			if (alifMapping_getOptionalItem(_builtins, _name, &res) < 0) {
				*_writeto = _alifStackRefNull_;
				return;
			}
			if (res == nullptr) {
				_alifEval_formatExcCheckArg(
					ALIFTHREADSTATE_GET(), _alifExcNameError_,
					NAME_ERROR_MSG, _name);
			}
		}
		*_writeto = ALIFSTACKREF_FROMALIFOBJECTSTEAL(res);
	}
}


void _alifEval_formatExcCheckArg(AlifThread* _thread, AlifObject* _exc,
	const char* _formatStr, AlifObject* _obj) {
	g_evalCounters.counts[ec_formatExcCheckArg]++; // 3093
	const char* objStr{};

	if (!_obj)
		return;

	objStr = alifUStr_asUTF8(_obj);
	if (!objStr)
		return;

	_alifErr_format(_thread, _exc, _formatStr, objStr);

	if (_exc == _alifExcNameError_) {
		AlifObject* _exc = alifErr_getRaisedException();
		if (alifErr_givenExceptionMatches(_exc, _alifExcNameError_)) {
			if (((AlifNameErrorObject*)_exc)->name == nullptr) {
				(void)alifObject_setAttr(_exc, &ALIF_STR(Name), _obj);
			}
		}
		alifErr_setRaisedException(_exc);
	}
}


AlifObject* _alifEval_loadName(AlifThread* _thread,
	AlifInterpreterFrame* _frame, AlifObject* _name) {
	g_evalCounters.counts[ec_loadName]++; // 3133

	AlifObject* value{};
	if (_frame->locals == nullptr) {
		_alifErr_setString(_thread, _alifExcSystemError_,
			"اسماء_محلية فارغة");
		return nullptr;
	}
	if (alifMapping_getOptionalItem(_frame->locals, _name, &value) < 0) {
		return nullptr;
	}
	if (value != nullptr) {
		return value;
	}
	if (alifDict_getItemRef(_frame->globals, _name, &value) < 0) {
		return nullptr;
	}
	if (value != nullptr) {
		return value;
	}
	if (alifMapping_getOptionalItem(_frame->builtins, _name, &value) < 0) {
		return nullptr;
	}
	if (value == nullptr) {
		_alifEval_formatExcCheckArg(
			_thread, _alifExcNameError_,
			NAME_ERROR_MSG, _name);
	}
	return value;
}


// Bridge for the Rust eval loop (USE_RUST_EVAL=1).
//
// `get_exceptionHandler` is static to this file, so the Rust loop cannot call
// it. This is a one-line export of that function, nothing else: the search
// itself stays exactly where it was written.
extern "C" AlifIntT alifRustC_eval_exceptionHandler(AlifCodeObject* _code, AlifIntT _index,
		AlifIntT* _level, AlifIntT* _handler, AlifIntT* _lasti) {
	return get_exceptionHandler(_code, _index, _level, _handler, _lasti);
}


// Bridge for the Rust eval loop: the trampoline instructions are static here.
extern "C" AlifCodeUnit* alifRustC_eval_trampolineInstructions() {
	return (AlifCodeUnit*)_alifInterpreterTrampolineInstructions_;
}


// Bridges for the Rust eval loop. The two tables below are namespace-scope
// const, which in C++ means internal linkage: no other translation unit can
// reference them, so the access has to happen here.
extern "C" void* alifRustC_eval_binaryOpTable(int _oparg, void* _lhs, void* _rhs) {
	return (void*)_alifEvalBinaryOps_[_oparg]((AlifObject*)_lhs, (AlifObject*)_rhs);
}

extern "C" void alifRustC_eval_setFunctionAttributeImpl(void* _func, void* _attr, int _oparg) {
	AlifUSizeT offset = _alifFunctionAttributeOffsets_[_oparg];
	AlifObject** ptr = (AlifObject**)(((char*)_func) + offset);
	*ptr = (AlifObject*)_attr;
}
