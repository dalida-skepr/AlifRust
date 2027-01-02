// C++ side of the eval bridges: the small helpers the Rust loop needs that are
// macros or static inlines on the C++ side and therefore have no symbol.
#include <cstddef>
#include "alif.h"
#include "AlifCore_Frame.h"
#include "AlifCore_StackRef.h"
#include "AlifCore_Long.h"
#include "AlifCore_Eval.h"
#include "AlifCore_Call.h"
#include "AlifCore_SetObject.h"
#include "AlifCore_Cell.h"
#include "AlifCore_Intrinsics.h"
#include "AlifCore_ThreadState.h"
#include "AlifCore_Frame.h"
#include "AlifEvalMacros.h"
#include "AlifCore_Errors.h"
#include "AlifCore_Object.h"
#include "AlifCore_Abstract.h"
#include "AlifCore_Code.h"
#include "AlifCore_Optimizer.h"
#include "AlifCore_OpcodeMetaData.h"
#include "AlifCore_Function.h"
#include "AlifCore_SliceObject.h"
#include "Abstract.h"
#include <cstdio>
#include <cstdlib>
// MSVC has no unistd.h. This bridge's whole POSIX surface is the two calls below
// and they both have an underscore twin; ssize_t is MSVC's SSIZE_T.
#if defined(_WIN32) || defined(_WINDOWS)
#include <io.h>
#include <BaseTsd.h>
typedef SSIZE_T ssize_t;
#define write _write
#define isatty _isatty
#define fileno _fileno
#else
#endif
#include "AlifCore_List.h"
#include "AlifCore_Tuple.h"
#include "AlifCore_Dict.h"

// A Rust stack slot can hold a tagged small int (evalLoop.rs: tag 0b010, mask 0b111,
// value in the top 61 bits). It is not an AlifObject*: the generic stack-ref macros
// mask only the C++ deferred bit, so an immediate reaches the callee as a bogus
// pointer and dies on the first hash or dereference. BUILD_MAP and BUILD_SET did
// exactly that - `{"ا": س+1}` and `{س+1}` died with SIGSEGV (139) while the reference
// ran them - and the same value in a keyword argument killed `ع(أ=س+1)` through the
// kwargs dict. Every conversion of a stack slot in this file goes through here.
#define ALIF_RUST_IMMEDIATE_TAG ((uintptr_t)0b010)
#define ALIF_RUST_IMMEDIATE_MASK ((uintptr_t)0b111)

// Closing a slot: an immediate holds no reference at all, and ALIFSTACKREF_CLOSE
// masks only the deferred bit, so closing one would decref a bogus pointer - the
// other half of the same crash.
static inline void alifRustStackRefClose(AlifStackRef _ref) {
	if ((_ref.bits & ALIF_RUST_IMMEDIATE_MASK) == ALIF_RUST_IMMEDIATE_TAG) {
		return;
	}
	ALIFSTACKREF_CLOSE(_ref);
}

// A strong reference for every slot: a new reference for a tagged immediate, an
// incref for a real object. The caller decrefs each one, which is what lets the
// immediates be boxed here instead of in each caller.
static inline AlifObject* alifRustStackRefStrong(AlifStackRef _ref) {
	if ((_ref.bits & ALIF_RUST_IMMEDIATE_MASK) == ALIF_RUST_IMMEDIATE_TAG) {
		return alifLong_fromLongLong((long long)(((intptr_t)_ref.bits) >> 3));
	}
	AlifObject* o = alifStackRef_asAlifObjectBorrow(_ref);
	ALIF_INCREF(o);
	return o;
}

#include "AlifCore_Long.h"
#include "AlifCore_Memory.h"

extern "C" void alifRustC_eval_incref(void* _o) {
	ALIF_INCREF((AlifObject*)_o);
}

extern "C" void alifRustC_eval_decref(void* _o) {
	ALIF_DECREF((AlifObject*)_o);
}

// &_alifLongType_: the exact long type, so the Rust side can tell a compact
// integer apart by its type pointer without calling isLongExact per operand.
extern "C" void* alifRustC_eval_longType() {
	return (void*)&_alifLongType_;
}

// &_alifListType_: the exact list type, so the Rust side can take the list
// subscript fast path without asking the type slots.
extern "C" void* alifRustC_eval_listType() {
	return (void*)&_alifListType_;
}

// &ALIFLONG_SMALL_INTS[ALIF_NSMALLNEGINTS + i] - immortal, never refcounted.
// The exact range-iterator type: the FOR_ITER fast path compares against it
// before it reads start/step/len itself.
extern "C" void* alifRustC_eval_rangeIterType(void) {
	return (void*)&_alifRangeIterType_;
}

extern "C" void* alifRustC_eval_smallInt(int _i) {
	return (void*)&ALIFLONG_SMALL_INTS[ALIF_NSMALLNEGINTS + _i];
}

extern "C" size_t alifRustC_eval_breaker(AlifThread* _thread) {
	return (size_t)alifAtomic_loadUintptrRelaxed(&_thread->evalBreaker);
}

extern "C" void alifRustC_eval_qsbrQuiescent(AlifThread* _thread) {
	QSBR_QUIESCENT_STATE(_thread);
}

extern "C" void* alifRustC_eval_getItem(void* _container, void* _sub) {
	return (void*)alifObject_getItem((AlifObject*)_container, (AlifObject*)_sub);
}

// The generic BINARY_OP table is a namespace-scope const in AlifEval.cpp, which
// means internal linkage in C++: it cannot be referenced from here at all, so
// AlifEval.cpp exposes a call-through instead.
extern "C" void* alifRustC_eval_binaryOpTable(int _oparg, void* _lhs, void* _rhs);

extern "C" int alifRustC_objects_nullOperandGuard(void);
extern "C" size_t alifRustC_objects_nullStackRefBits(void);

extern "C" void* alifRustC_eval_binaryOp(int _oparg, void* _lhs, void* _rhs) {
	// نفس حارس `alifRustAbstract_binaryOp1`، بس على المسار اللي بيعدّي جدول
	// `_alifEvalBinaryOps_` بدل `binary_op1`: `ع += 1` على اسم غير مرتبط بيوصل
	// هنا، والجدول بينده `alifNumber_inplaceAdd` اللي بيسأل `typeOf` على قيمة
	// غير مرتبطة ⇒ قراءة عند 0x18. الحارس في `binaryOp1` وحده ما بيغطّيش المسار
	// ده — مقيس: مع تعطيل فحص المحلي، `objscope01_free_write` فضل rc=139.
	// الشبكة تحت الفحص لازم تغطي كل مسار الفحص بيمرّ عليه.
	size_t _nb = alifRustC_objects_nullStackRefBits();
	if (_lhs == NULL || (size_t)_lhs == _nb || _rhs == NULL || (size_t)_rhs == _nb) {
		alifRustC_objects_nullOperandGuard();
		return NULL;
	}
	return alifRustC_eval_binaryOpTable(_oparg, _lhs, _rhs);
}

// BINARY_SLICE builds the slice from two stack refs it consumes, then indexes.
// The stack refs are passed as their raw bits so Rust does not have to know the
// union layout beyond the 8-byte word it already mirrors.
extern "C" void* alifRustC_eval_buildSliceConsume(size_t _startBits, size_t _stopBits) {
	AlifStackRef start{.bits = _startBits};
	AlifStackRef stop{.bits = _stopBits};
	return (void*)_alifBuildSlice_consumeRefs(alifStackRef_asAlifObjectSteal(start),
		alifStackRef_asAlifObjectSteal(stop));
}

extern "C" int alifRustC_eval_delItem(void* _container, void* _sub) {
	return alifObject_delItem((AlifObject*)_container, (AlifObject*)_sub);
}

// DELETE_NAME: the locals mapping is not reachable from Rust as a macro, and the
// SystemError it formats when locals is null is easier to keep in one place.
extern "C" void* alifRustC_eval_codeName(AlifInterpreterFrame* _frame, int _i);

extern "C" int alifRustC_eval_deleteName(AlifThread* _thread, AlifInterpreterFrame* _frame, int _oparg) {
	AlifObject* name = (AlifObject*)alifRustC_eval_codeName(_frame, _oparg);
	AlifObject* ns = _frame->locals;
	if (ns == nullptr) {
		_alifErr_format(_thread, _alifExcSystemError_,
			"قيمة locals اصبحت فارغة عند حذف %R", name);
		return -1;
	}
	// The failure itself is what used to take the frame down: asking the mapping
	// to delete a key it does not hold raises through a path that leaves the Rust
	// frame's error state inconsistent, so the frame returned as if it had
	// finished (rc=0 with no output) or the process died. Test for the name first,
	// for the dict namespaces that make up every module and function scope, and
	// only ask the mapping to delete when the delete will succeed.
	if (ALIF_IS_TYPE(ns, &_alifDictType_)) {
		AlifIntT has = alifDict_contains(ns, name);
		if (has < 0) {
			return -1;
		}
		if (has == 0) {
			const char* missing = alifUStr_asUTF8(name);
			_alifErr_format(_thread, _alifExcNameError_,
				NAME_ERROR_MSG, missing != nullptr ? missing : "");
			return -1;
		}
	}
	if (alifObject_delItem(ns, name) == 0) {
		return 0;
	}
	// A name that is not there is a NameError in the language, not the mapping's
	// own KeyError: the C++ loop converted it at the same place, with the same
	// message. Without the conversion the delete failed with an exception of the
	// wrong class, and the frame unwound with no traceback and no message.
	if (_alifErr_exceptionMatches(_thread, _alifExcKeyError_)) {
		_alifErr_clear(_thread);
		const char* utf8 = alifUStr_asUTF8(name);
		if (utf8 != nullptr) {
			_alifErr_format(_thread, _alifExcNameError_, NAME_ERROR_MSG, utf8);
		}
		else {
			_alifErr_format(_thread, _alifExcNameError_, "الاسم غير معرف");
		}
	}
	return -1;
}

// DELETE_GLOBAL: the reference has no arm for this opcode either, so `عام ع` followed
// by `احذف ع` leaves the global in place and deleting a global that is not there
// raises nothing. That is a missing arm, not a language decision, so this deletes
// from the globals mapping and raises خطأ_اسم when the name is absent - a deliberate
// divergence, recorded in documents/opcode-gaps.md.
extern "C" int alifRustC_eval_deleteGlobal(AlifThread* _thread, AlifInterpreterFrame* _frame, int _oparg) {
	AlifObject* name = (AlifObject*)alifRustC_eval_codeName(_frame, _oparg);
	AlifObject* globals = _frame->globals;
	if (globals == nullptr) {
		_alifErr_format(_thread, _alifExcSystemError_,
			"قيمة globals اصبحت فارغة عند حذف %R", name);
		return -1;
	}
	if (ALIF_IS_TYPE(globals, &_alifDictType_)) {
		AlifIntT has = alifDict_contains(globals, name);
		if (has < 0) {
			return -1;
		}
		if (has == 0) {
			const char* missing = alifUStr_asUTF8(name);
			_alifErr_format(_thread, _alifExcNameError_,
				NAME_ERROR_MSG, missing != nullptr ? missing : "");
			return -1;
		}
	}
	return alifObject_delItem(globals, name) != 0 ? -1 : 0;
}

// A new reference to an integer of any size (the i32 bridge only covers the
// values a frame's lasti can take).
extern "C" void* alifRustC_eval_longFromSizeT(size_t _v) {
	/* AlifSizeT 64 بت، وalifLong_fromLong تأخذ long (32 بت في MSVC). */
	return (void*)alifLong_fromLongLong((long long)(AlifSizeT)_v);
}

// PUSH_EXC_INFO and POP_EXCEPT both swap the thread's current exception value.
// One call covers both: it hands the old value to the caller (ownership
// transferred, may be null) and stores the new one, taking over the reference
// the caller passes (null clears it).
extern "C" void* alifRustC_eval_excInfoSwap(AlifThread* _thread, void* _newValue) {
	AlifObject* old = _thread->excInfo->excValue;
	_thread->excInfo->excValue = (AlifObject*)_newValue;
	return (void*)old;
}

// CLEANUP_THROW reads the value carried by a StopIteration. There is no public
// accessor for it, so this is the one place that reaches into the struct, and it
// returns a NEW reference (the C++ handler builds the stack ref with
// ALIFSTACKREF_FROMALIFOBJECTNEW, so the same rule applies here).
extern "C" void* alifRustC_eval_stopIterationValue(void* _exc) {
	AlifObject* v = ((AlifStopIterationObject*)_exc)->value;
	if (v == nullptr) {
		return nullptr;
	}
	return (void*)ALIF_NEWREF(v);
}

// Installs the Rust loop as the interpreter's frame evaluator. `alifEval_evalFrame`
// checks `interpreter->evalFrame` before falling back to the C++ loop, and it is
// a static inline, so every translation unit - AlifEval.cpp included - goes
// through that check. This is the only hook that catches the interpreter's own
// internal calls; renaming the symbol with objcopy does not, because it rewrites
// AlifEval.o's internal call sites too and they then call the C++ loop directly.
extern "C" int alifRustC_eval_installEvalFrame(void* _fn) {
	AlifThread* thread = _alifThread_get();
	if (thread == nullptr or thread->interpreter == nullptr) {
		return -1;
	}
	thread->interpreter->evalFrame = (AlifFrameEvalFunction)_fn;
	return 0;
}

// _MAYBE_EXPAND_METHOD: when CALL gets a bound method object and no self on the
// stack, the C++ rewrites the stack into (self, func) and closes the method. Rust
// cannot reach the MethodObject fields, so the pieces are here.
extern "C" int alifRustC_eval_isMethod(void* _o) {
	return ALIF_TYPE((AlifObject*)_o) == &_alifMethodType_;
}

extern "C" void* alifRustC_eval_methodSelf(void* _o) {
	return (void*)ALIF_NEWREF(((AlifMethodObject*)_o)->self);
}

extern "C" void* alifRustC_eval_methodFunc(void* _o) {
	return (void*)ALIF_NEWREF(((AlifMethodObject*)_o)->func);
}

// ALIFSTACKREF_FALSE: the tagged bits of the False singleton.
extern "C" size_t alifRustC_eval_falseBits(void) {
	return (size_t)(((uintptr_t)&_alifFalseClass_) | ALIF_TAG_DEFERRED);
}

extern "C" void* alifRustC_eval_richCompare(void* _l, void* _r, int _op) {
	return (void*)alifObject_richCompare((AlifObject*)_l, (AlifObject*)_r, _op);
}

extern "C" int alifRustC_eval_isTrue(void* _o) {
	return (int)alifObject_isTrue((AlifObject*)_o);
}

extern "C" size_t alifRustC_eval_trueBits(void) {
	return (size_t)(((uintptr_t)&_alifTrueClass_) | ALIF_TAG_DEFERRED);
}

// ALIFSTACKREF_FROMALIFOBJECTSTEAL: immortal objects get the deferred tag.
extern "C" size_t alifRustC_eval_refFromSteal(void* _o) {
	AlifStackRef r = _alifStackRef_fromAlifObjectSteal((AlifObject*)_o);
	return (size_t)r.bits;
}

// UNARY_NEGATIVE / UNARY_INVERT. Same contract as the binary op bridge: the
// return value is already a stack ref (0 means the operation raised).
extern "C" size_t alifRustC_eval_numberNegative(void* _v) {
	AlifObject* r = alifNumber_negative((AlifObject*)_v);
	return r == nullptr ? 0 : alifRustC_eval_refFromSteal(r);
}

extern "C" size_t alifRustC_eval_numberInvert(void* _v) {
	AlifObject* r = alifNumber_invert((AlifObject*)_v);
	return r == nullptr ? 0 : alifRustC_eval_refFromSteal(r);
}


// (*ALIF_TYPE(iterObj)->iterNext)(iterObj)
extern "C" void* alifRustC_eval_iterNext(void* _o) {
	return (void*)(*ALIF_TYPE((AlifObject*)_o)->iterNext)((AlifObject*)_o);
}

extern "C" int alifRustC_eval_errOccurred(AlifThread* _thread) {
	return _alifErr_occurred(_thread) != nullptr;
}

extern "C" int alifRustC_eval_excMatchesStopIter(AlifThread* _thread) {
	return (int)_alifErr_exceptionMatches(_thread, _alifExcStopIteration_);
}

extern "C" void alifRustC_eval_errClear(AlifThread* _thread) {
	_alifErr_clear(_thread);
}

// GETITEM(FRAME_CO_NAMES, oparg)
// اسم المحلي غير المرتبط، من `localsPlusNames` (مش `names`: فهارس LOAD_FAST
// تشير إلى الأولى وفهارس LOAD_NAME إلى الثانية).
extern "C" void alifRustC_eval_unboundLocal(AlifInterpreterFrame* _frame, int _i) {
	AlifObject* name = ALIFTUPLE_GET_ITEM(_alifFrame_getCode(_frame)->localsPlusNames, _i);
	alifErr_format(_alifExcNameError_,
		"الاسم '%U' غير معرف — أو اتستخدم قبل إسناده", name);
}

extern "C" void* alifRustC_eval_codeName(AlifInterpreterFrame* _frame, int _i) {
	return (void*)ALIFTUPLE_GET_ITEM(_alifFrame_getCode(_frame)->names, _i);
}

// The whole names array for a frame, so the loop fetches it once per frame
// instead of one bridge call per name lookup. The length comes back with the
// pointer because Rust indexing past the end is undefined behaviour, and a name
// index bug would not announce itself.
// `long long` لا `long`: رست تعلن `*mut i64`، و`long` ٣٢ بت على MSVC فتكتب ٤ بايتات
// في خانة ٨ بايتات وتمرّر قيمة مقطوعة. على لينكس `long` ٦٤ فما ظهر شيء.
extern "C" void* alifRustC_eval_namesBase(AlifInterpreterFrame* _frame, long long* _len) {
	AlifObject* names = _alifFrame_getCode(_frame)->names;
	*_len = (long)ALIFTUPLE_GET_SIZE(names);
	return (void*)&ALIFTUPLE_GET_ITEM(names, 0);
}


// LOAD_NAME: القرار (محلي ← عام ← مدمج) انتقل إلى رست. هذه الجسور الأربعة هي
// الحدّ الذي بقي في ++C: بحثان في التعيين، وصياغة رسالة خطأ_اسم، ورسالة
// «اسماء_محلية فارغة». لا قرار في أي منها - كل واحدة تحويل نوع ونداء واحد.
// LOAD_GLOBAL: القرار (قاموسان بالضبط ← المسار السريع، وإلا المسار العام) في رست.
// كل جسر هنا تفويض سطر واحد بلا فرع.
extern "C" int alifRustC_eval_isExactDict(void* _o) {
	return ALIFDICT_CHECKEXACT((AlifObject*)_o) ? 1 : 0;
}

extern "C" void alifRustC_eval_dictLoadGlobalStackRef(void* _g, void* _b, void* _name, void* _writeto) {
	_alifDict_loadGlobalStackRef((AlifDictObject*)_g, (AlifDictObject*)_b,
		(AlifObject*)_name, (AlifStackRef*)_writeto);
}

extern "C" void alifEval_bumpLgsrFast(void);
extern "C" void alifEval_bumpLgsrGeneric(void);

extern "C" void alifRustC_eval_bumpLgsrFast(void) { alifEval_bumpLgsrFast(); }
extern "C" void alifRustC_eval_bumpLgsrGeneric(void) { alifEval_bumpLgsrGeneric(); }

extern "C" int alifRustC_eval_mappingGetOptional(void* _mapping, void* _name, void** _value) {
	return alifMapping_getOptionalItem((AlifObject*)_mapping, (AlifObject*)_name, (AlifObject**)_value);
}

extern "C" int alifRustC_eval_dictGetItemRef(void* _dict, void* _name, void** _value) {
	return alifDict_getItemRef((AlifObject*)_dict, (AlifObject*)_name, (AlifObject**)_value);
}

// ---- اقتراح أقرب اسم في خطأ_اسم (مسار الفشل فقط) ----
//
// انحراف مقصود عن المرجع: المرجع لا يقترح شيئًا. الرسالة «غير معرف» لاسم قريب
// جدًا من اسم موجود تدفع القارئ للبحث في المكان الخطأ (منطقي/منطق، لاجل/لكل).
// التكلفة على التنفيذ العادي صفر: كل ما تحت لا يعمل إلا عند رفع خطأ_اسم.
//
// التطبيع قبل المقارنة: حذف التشكيل والتطويل، وتوحيد الهمزات والألف المقصورة
// والتاء المربوطة (أ إ آ ٱ⇒ا، ى ئ⇒ي، ة⇒ه، ؤ⇒و).
// المسافة: ليفنشتاين على نقاط الترميز. الحد المقبول:
//   - مسافة 1 لأي اسم من 3 نقاط فأكثر (خطأ حرف واحد: منطقي/منطق)
//   - مسافة 2 فقط لو أقصر الاسمين 6 نقاط فأكثر (خطأ حرفين في اسم طويل)
//   - مسافة 0 مسموحة: الاسم يختلف عن الموجود بالتشكيل وحده
// أي شيء أوسع من ذلك يُسكت: اقتراح غلط أسوأ من مفيش اقتراح.

#define SUG_MAX_CODE_POINTS 64
#define SUG_MAX_DIST 2

static int sug_normalize(int _c) {
	if ((_c >= 0x064B and _c <= 0x065F) or _c == 0x0670 or _c == 0x0640)
		return -1;
	switch (_c) {
		case 0x0622: case 0x0623: case 0x0625: case 0x0671: return 0x0627;
		case 0x0649: case 0x0626: return 0x064A;
		case 0x0629: return 0x0647;
		case 0x0624: return 0x0648;
	}
	return _c;
}

static int sug_decode(const char* _s, int* _out, int _cap) {
	int n = 0;
	const unsigned char* p = (const unsigned char*)_s;
	while (*p) {
		int c{}, len{};
		if (*p < 0x80) { c = *p; len = 1; }
		else if ((*p & 0xE0) == 0xC0) { c = *p & 0x1F; len = 2; }
		else if ((*p & 0xF0) == 0xE0) { c = *p & 0x0F; len = 3; }
		else if ((*p & 0xF8) == 0xF0) { c = *p & 0x07; len = 4; }
		else return -1;
		for (int i = 1; i < len; i++) {
			if ((p[i] & 0xC0) != 0x80)
				return -1;
			c = (c << 6) | (p[i] & 0x3F);
		}
		p += len;
		c = sug_normalize(c);
		if (c < 0)
			continue;
		if (n >= _cap)
			return -1;
		_out[n++] = c;
	}
	return n;
}

static int sug_distance(const int* _a, int _la, const int* _b, int _lb) {
	int prev[SUG_MAX_CODE_POINTS + 1];
	int cur[SUG_MAX_CODE_POINTS + 1];
	for (int j = 0; j <= _lb; j++)
		prev[j] = j;
	for (int i = 1; i <= _la; i++) {
		cur[0] = i;
		for (int j = 1; j <= _lb; j++) {
			int cost = (_a[i - 1] == _b[j - 1]) ? 0 : 1;
			int m = prev[j] + 1;
			if (cur[j - 1] + 1 < m)
				m = cur[j - 1] + 1;
			if (prev[j - 1] + cost < m)
				m = prev[j - 1] + cost;
			cur[j] = m;
		}
		for (int j = 0; j <= _lb; j++)
			prev[j] = cur[j];
	}
	return prev[_lb];
}

static void sug_consider(AlifObject* _dict, const int* _tgt, int _tl,
		int* _bestDist, AlifObject** _best) {
	if (_dict == nullptr or not ALIFDICT_CHECK(_dict))
		return;
	AlifSizeT pos = 0;
	AlifObject* key{};
	AlifObject* value{};
	int bestLen = 0;
	while (alifDict_next(_dict, &pos, &key, &value)) {
		if (key == nullptr or not ALIFUSTR_CHECK(key))
			continue;
		const char* s = alifUStr_asUTF8(key);
		if (s == nullptr)
			continue;
		int buf[SUG_MAX_CODE_POINTS];
		int n = sug_decode(s, buf, SUG_MAX_CODE_POINTS);
		if (n <= 0)
			continue;
		int diff = n - _tl;
		if (diff < 0)
			diff = -diff;
		if (diff > SUG_MAX_DIST)
			continue;
		int d = sug_distance(_tgt, _tl, buf, n);
		int minLen = (n < _tl) ? n : _tl;
		if (minLen < 3 and d != 0)
			continue;
		if (d > 1 and minLen < 6)
			continue;
		if (d > SUG_MAX_DIST)
			continue;
		if (d < *_bestDist
				or (d == *_bestDist and bestLen > 0
					and ((n > _tl) ? n - _tl : _tl - n) < bestLen)) {
			*_bestDist = d;
			*_best = key;
			bestLen = (n > _tl) ? n - _tl : _tl - n;
		}
	}
}

extern "C" void alifRustC_eval_nameError(void* _thread, void* _name) {
	AlifThread* thread = (AlifThread*)_thread;
	AlifObject* name = (AlifObject*)_name;

	if (name == nullptr or not ALIFUSTR_CHECK(name)) {
		_alifEval_formatExcCheckArg(thread, _alifExcNameError_,
			"الاسم '%.200s' غير معرف", name);
		return;
	}

	const char* nameStr = alifUStr_asUTF8(name);
	int tgt[SUG_MAX_CODE_POINTS];
	int tl = (nameStr != nullptr) ? sug_decode(nameStr, tgt, SUG_MAX_CODE_POINTS) : -1;

	AlifObject* best{};
	int bestDist = SUG_MAX_DIST + 1;
	if (tl > 0) {
		AlifInterpreterFrame* fr = thread->currentFrame;
		if (fr != nullptr) {
			AlifObject* loc = _alifFrame_getLocals(fr);
			if (loc != nullptr) {
				sug_consider(loc, tgt, tl, &bestDist, &best);
				ALIF_DECREF(loc);
			}
			sug_consider(fr->globals, tgt, tl, &bestDist, &best);
			sug_consider(fr->builtins, tgt, tl, &bestDist, &best);
		}
		if (best == nullptr and thread->interpreter != nullptr)
			sug_consider(thread->interpreter->builtins, tgt, tl, &bestDist, &best);
	}

	const char* bestStr = (best != nullptr) ? alifUStr_asUTF8(best) : nullptr;
	if (bestStr == nullptr) {
		_alifEval_formatExcCheckArg(thread, _alifExcNameError_,
			"الاسم '%.200s' غير معرف", name);
		return;
	}

	_alifErr_format(thread, _alifExcNameError_,
		"الاسم '%.200s' غير معرف. هل تقصد '%.200s'؟", nameStr, bestStr);

	AlifObject* raised = _alifErr_getRaisedException(thread);
	if (raised != nullptr and alifErr_givenExceptionMatches(raised, _alifExcNameError_)) {
		if (((AlifNameErrorObject*)raised)->name == nullptr)
			(void)alifObject_setAttr(raised, &ALIF_STR(Name), name);
		_alifErr_setRaisedException(thread, raised);
	}
}

extern "C" int alifRustC_eval_nullLocalsError(void* _thread) {
	_alifErr_setString((AlifThread*)_thread, _alifExcSystemError_, "اسماء_محلية فارغة");
	return -1;
}

extern "C" int alifRustC_eval_listAppendTakeRef(void* _list, void* _v) {
	return (int)alifList_appendTakeRef((AlifListObject*)_list, (AlifObject*)_v);
}

// alifStackRef_asAlifObjectSteal: a deferred reference becomes a new reference.
extern "C" void* alifRustC_eval_asObjectSteal(size_t _bits) {
	AlifStackRef r;
	r.bits = _bits;
	return (void*)alifStackRef_asAlifObjectSteal(r);
}


extern "C" size_t alifRustC_eval_nullBits(void) {
	return (size_t)_alifStackRefNull_.bits;
}

extern "C" int alifRustC_eval_getMethod(void* _o, void* _name, void** _out) {
	AlifObject* attr = nullptr;
	AlifIntT isMeth = _alifObject_getMethod((AlifObject*)_o, (AlifObject*)_name, &attr);
	*_out = (void*)attr;
	return (int)isMeth;
}

extern "C" void* alifRustC_eval_getAttr(void* _o, void* _name) {
	return (void*)alifObject_getAttr((AlifObject*)_o, (AlifObject*)_name);
}

extern "C" int alifRustC_eval_setItem(void* _container, void* _sub, void* _v) {
	return (int)alifObject_setItem((AlifObject*)_container, (AlifObject*)_sub, (AlifObject*)_v);
}

extern "C" void* alifRustC_eval_getIter(void* _o) {
	return (void*)alifObject_getIter((AlifObject*)_o);
}

extern "C" void* alifRustC_eval_buildList(AlifStackRef* _values, int _n) {
	return (void*)_alifList_fromStackRefSteal(_values, _n);
}

extern "C" void* alifRustC_eval_buildTuple(AlifStackRef* _values, int _n) {
	return (void*)_alifTuple_fromStackRefSteal(_values, _n);
}

// GETITEM(FRAME_CO_CONSTS, oparg)
extern "C" void* alifRustC_eval_const(AlifInterpreterFrame* _frame, int _i) {
	return (void*)ALIFTUPLE_GET_ITEM(_alifFrame_getCode(_frame)->consts, _i);
}

// ALIFSTACKREF_FROMALIFOBJECTNEW: a new reference, tagged if the object is immortal.
extern "C" size_t alifRustC_eval_refFromNew(void* _o) {
	ALIF_INCREF((AlifObject*)_o);
	AlifStackRef r = _alifStackRef_fromAlifObjectSteal((AlifObject*)_o);
	return (size_t)r.bits;
}

extern "C" int alifRustC_eval_is(void* _a, void* _b) {
	return (int)ALIF_IS((AlifObject*)_a, (AlifObject*)_b);
}

// STORE_NAME: the locals-namespace store, including the SystemError path.
extern "C" int alifRustC_eval_storeName(AlifThread* _thread, AlifInterpreterFrame* _frame, void* _name, void* _v) {
	AlifObject* name = (AlifObject*)_name;
	AlifObject* ns = _frame->locals;
	if (ns == nullptr) {
		_alifErr_format(_thread, _alifExcSystemError_,
			"متغير locals اصبح فارغ عند تخزين %R", name);
		return -1;
	}
	if (ALIFDICT_CHECKEXACT(ns)) {
		return (int)alifDict_setItem(ns, name, (AlifObject*)_v);
	}
	return (int)alifObject_setItem(ns, name, (AlifObject*)_v);
}

// --- frame switching (RETURN_VALUE / INTERPRETER_EXIT) -----------------------

extern "C" void alifRustC_eval_setCurrentFrame(AlifThread* _thread, AlifInterpreterFrame* _frame) {
	_thread->currentFrame = _frame;
}

extern "C" void* alifRustC_eval_previousFrame(AlifInterpreterFrame* _frame) {
	return (void*)_frame->previous;
}

extern "C" void alifRustC_eval_leaveRecursiveCall(AlifThread* _thread) {
	_alif_leaveRecursiveCallAlif(_thread);
}

// The Alif depth guard. The C++ runs it at evalFrameDefault entry; the Rust loop
// pushes frames itself, so it has to ask the same question at the same moment or
// a program the reference rejects runs to completion here.
extern "C" int alifRustC_eval_enterRecursiveCall(AlifThread* _thread) {
	return _alif_enterRecursiveAlif(_thread);
}

// When a handler takes over, the depth counter has to say what the frame chain
// says, not what the unwind arithmetic happened to leave behind: an exception
// pops frames in an order that does not match the order their enters arrived in.
extern "C" long alifRustC_eval_recursionRemaining(AlifThread* _thread) {
	return (long)_thread->alifRecursionRemaining;
}

// نفس السبب: رست تعلن `i64`.
extern "C" void alifRustC_eval_setRecursionRemaining(AlifThread* _thread, long long _value) {
	_thread->alifRecursionRemaining = (AlifIntT)_value;
}

// The address of the Alif depth counter. The loop decrements and compares it in
// place instead of paying two bridge calls per frame; it is the same field the
// C++ frames use, so there is still exactly one counter and one authority.
extern "C" AlifIntT* alifRustC_eval_recursionCounterAddr(AlifThread* _thread) {
	return &_thread->alifRecursionRemaining;
}

extern "C" void alifRustC_eval_bumpCppRecursion(AlifThread* _thread) {
	_thread->cppRecursionRemaining += 2; // ALIF_EVAL_CPP_STACK_UNITS, defined in AlifEval.cpp
}

extern "C" int alifRustC_eval_checkExceptStarTypeValid(AlifThread* _thread, AlifObject* _type) {
	return _alifEval_checkExceptStarTypeValid(_thread, _type);
}

extern "C" int alifRustC_eval_exceptionGroupMatch(AlifObject* _exc, AlifObject* _type,
		AlifObject** _match, AlifObject** _rest) {
	return _alifEval_exceptionGroupMatch(_exc, _type, _match, _rest);
}

extern "C" int alifRustC_eval_isNone(AlifObject* _o) {
	return ALIF_ISNONE(_o);
}

extern "C" void alifRustC_eval_setHandledException(AlifObject* _o) {
	alifErr_setHandledException(_o);
}

extern "C" void alifRustC_eval_frameClearAndPop(AlifThread* _thread, AlifInterpreterFrame* _frame) {
	_alifEval_frameClearAndPop(_thread, _frame);
}

// LOAD_IP(_frame->returnOffset): where the caller resumes.
// LOAD_IP(_offset) is `nextInstr = _frame->instrPtr + (_offset)`, NOT the
// bytecode base plus an offset. On the trampoline (entry) frame instrPtr points
// into the static trampoline array while the frame has no real code object, so
// deriving the base from the code object there returns garbage.
extern "C" AlifCodeUnit* alifRustC_eval_loadIp(AlifInterpreterFrame* _frame) {
	return _frame->instrPtr + _frame->returnOffset;
}

extern "C" void alifRustC_eval_dbg(const char* _tag, void* _a, void* _b) {
	char b[200];
	int n = snprintf(b, sizeof b, "[dbg] %s a=%p b=%p\n", _tag, _a, _b);
	if (n > 0) { ssize_t ig = write(2, b, (size_t)n); (void)ig; }
}

static int g_bcCalls = 0;

extern "C" AlifCodeUnit* alifRustC_eval_bytecode(AlifInterpreterFrame* _frame) {
	AlifCodeUnit* r = _alifFrame_getBytecode(_frame);
	g_bcCalls++;
	if (r == nullptr) {
		char b[240];
		int k = snprintf(b, sizeof b, "[bc-null] frame=%p idx=%d exec=%p ip=%p\n",
			(void*)_frame, (int)_frame->tlbcIndex, *(void**)&_frame->executable,
			(void*)_frame->instrPtr);
		if (k > 0) { ssize_t ig = write(2, b, (size_t)k); (void)ig; }
	}
	return r;
}

extern "C" AlifStackRef* alifRustC_eval_stackBase(AlifInterpreterFrame* _frame) {
	return _alifFrame_stackBase(_frame);
}

extern "C" int alifRustC_eval_contains(void* _right, void* _left) {
	return (int)alifSequence_contains((AlifObject*)_right, (AlifObject*)_left);
}

// LIST_EXTEND, including the "value after * is not iterable" TypeError.
extern "C" void* alifRustC_eval_listExtend(AlifThread* _thread, void* _list, void* _iterable) {
	AlifObject* noneVal = _alifList_extend((AlifListObject*)_list, (AlifObject*)_iterable);
	if (noneVal == nullptr) {
		AlifIntT matches = _alifErr_exceptionMatches(_thread, _alifExcTypeError_);
		if (matches and (ALIF_TYPE((AlifObject*)_iterable)->iter == nullptr
				and !alifSequence_check((AlifObject*)_iterable))) {
			_alifErr_clear(_thread);
			_alifErr_format(_thread, _alifExcTypeError_,
				"القيمة بعد * يجب أن تكون قابلة للتكرار, وليس %.200s",
				ALIF_TYPE((AlifObject*)_iterable)->name);
		}
	}
	return (void*)noneVal;
}

extern "C" int alifRustC_eval_setAttr(void* _owner, void* _name, void* _v) {
	return (int)alifObject_setAttr((AlifObject*)_owner, (AlifObject*)_name, (AlifObject*)_v);
}

extern "C" int alifRustC_eval_unpackSequence(AlifThread* _thread, size_t _seqBits, int _n, AlifStackRef* _top) {
	AlifStackRef seq;
	seq.bits = _seqBits;
	return (int)_alifEval_unpackIterableStackRef(_thread, seq, _n, -1, _top);
}

// UNPACK_EX: starred unpacking. The reference has no arm for it either, and prints
// `<nullptr>` for the starred name; the same call with -1 as the trailing count is
// what UNPACK_SEQUENCE uses above.
extern "C" int alifRustC_eval_unpackEx(AlifThread* _thread, size_t _seqBits, int _before, int _after, AlifStackRef* _top) {
	AlifStackRef seq;
	seq.bits = _seqBits;
	return (int)_alifEval_unpackIterableStackRef(_thread, seq, _before, _after, _top);
}

extern "C" int alifRustC_eval_setAdd(void* _set, void* _v) {
	return (int)alifSet_add((AlifObject*)_set, (AlifObject*)_v);
}

extern "C" void* alifRustC_eval_newFunction(void* _code, void* _globals) {
	return (void*)alifFunction_new((AlifObject*)_code, (AlifObject*)_globals);
}

extern "C" void alifRustC_eval_setFunctionVersion(void* _func, void* _code) {
	_alifFunction_setVersion((AlifFunctionObject*)_func, ((AlifCodeObject*)_code)->version);
}

extern "C" int alifRustC_eval_isExactUStr(void* _o) {
	return (int)ALIFUSTR_CHECKEXACT((AlifObject*)_o);
}

extern "C" void* alifRustC_eval_format(void* _o) {
	return (void*)alifObject_format((AlifObject*)_o, nullptr);
}

// --- exception unwind --------------------------------------------------------

/* alifRustC_eval_exceptionHandler معرَّف في source/AlifCore/Objects/AlifEval.cpp:
   غلاف حول get_exceptionHandler الثابتة هناك. النسخة التي كانت هنا كانت **تعريفًا
   ثانيًا لنفس رمز C** ينادي نفسه بالحسّانة (void* ← AlifCodeObject*) - أي LNK2005 على
   ويندوز، وحلقة لا تنتهي على لينكس لو اختار الرابط هذه النسخة. التعريف واحد. */

extern "C" void* alifRustC_eval_frameCode(AlifInterpreterFrame* _frame) {
	return (void*)_alifFrame_getCode(_frame);
}

extern "C" int alifRustC_eval_frameIncomplete(AlifInterpreterFrame* _frame) {
	return (int)_alifFrame_isIncomplete(_frame);
}

extern "C" void alifRustC_eval_tracebackHere(AlifInterpreterFrame* _frame) {
	if (getenv("ALIF_RUST_TRACE") != nullptr) {
		AlifThread* th = _alifThread_get();
		fprintf(stderr, "[tb] frame=%p exec=%lx prev=%p owner=%d frameObj=%p err=%d\n",
			(void*)_frame, (unsigned long)_frame->executable.bits,
			(void*)_frame->previous, (int)_frame->owner,
			(void*)_frame->frameObj, _alifErr_occurred(th) != nullptr);
	}
	AlifFrameObject* f = _alifFrame_getFrameObject(_frame);
	if (f != nullptr) {
		alifTraceBack_here(f);
	}
}

extern "C" void* alifRustC_eval_longFromLong(int _v) {
	return (void*)alifLong_fromLong(_v);
}

extern "C" void* alifRustC_eval_getRaisedException(AlifThread* _thread) {
	return (void*)_alifErr_getRaisedException(_thread);
}

// --- call family bridges (from the call-family branch, signatures checked
// against AlifCore_Call.h, AlifCore_Frame.h and the Atomics headers) -------

extern "C" int alifRustC_eval_tryFramePushAndInit(
    AlifThread* thread, AlifInterpreterFrame* previous, AlifStackRef function,
    AlifStackRef const* args, int total_args, AlifObject* kw_names,
    AlifInterpreterFrame** out_frame) {
    *out_frame = nullptr;
    AlifObject* callable = alifStackRef_asAlifObjectBorrow(function);
    if (callable == nullptr || ALIF_TYPE(callable) != &_alifFunctionType_ ||
        ((AlifFunctionObject*)callable)->vectorCall != alifFunction_vectorCall) return 0;
    AlifSizeT kw_count = kw_names == nullptr ? 0 : ALIFTUPLE_GET_SIZE(kw_names);
    AlifSizeT positional_args = total_args - kw_count;
    if (positional_args < 0) return 0;
    AlifCodeObject* code = (AlifCodeObject*)ALIFFUNCTION_GET_CODE(callable);
    AlifObject* locals = (code->flags & CO_OPTIMIZED) ? nullptr :
        ALIF_NEWREF(ALIFFUNCTION_GET_GLOBALS(callable));
    *out_frame = _alifEval_framePushAndInit(thread, function, locals, args,
        positional_args, kw_names, previous);
    return *out_frame == nullptr ? -1 : 1;
}

// getenv walks the environment on every call, and this sits in the builtin call
// path: two scans of environ per call showed up as a measurable share of a call.
static inline bool rustTrace() {
	static int cached = -1;
	if (cached < 0) {
		cached = getenv("ALIF_RUST_TRACE") != nullptr ? 1 : 0;
	}
	return cached != 0;
}

extern "C" void* alifRustC_eval_callVector(
    AlifThread* thread, void* callable, AlifStackRef* args, int total_args,
    void* kw_names) {
    AlifInterpreterFrame* caller = thread->currentFrame;
    AlifStackRef* saved_sp = caller == nullptr ? nullptr : caller->stackPointer;
    AlifObject* result = nullptr;
    if (rustTrace() && caller != nullptr) {
        int nulls = 0;
        for (int i = 0; i < total_args; i++) {
            AlifObject* a = alifStackRef_asAlifObjectBorrow(args[i]);
            if (a == nullptr) nulls++;
        }
        const char* tname = "NULL";
        if (callable != nullptr) {
            tname = "?";
            AlifTypeObject* tp = ALIF_TYPE((AlifObject*)callable);
            if (tp != nullptr && tp->name != nullptr) tname = tp->name;
        }
        fprintf(stderr, "[callVector] enter type=%s ptr=%p total=%d nulls=%d ip=%ld\n",
            tname, callable, total_args, nulls,
            (long)(caller->instrPtr - _alifFrame_getBytecode(caller)));
    }
    if (callable == nullptr) {
        if (rustTrace())
            fprintf(stderr, "[callVector] NULL callable total=%d\n", total_args);
        if (caller != nullptr) caller->stackPointer = saved_sp;
        return nullptr;
    }
    // Not STACKREFS_TO_ALIFOBJECTS: that macro masks only the C++ deferred bit, so a
    // Rust tagged immediate reaches vectorcall as a bogus pointer. A keyword argument
    // whose value is computed (`ع(أ=س+1)`) died here even when the callee ignored it.
    AlifObject* argsTemp[MAX_STACKREF_SCRATCH + 1]{};
    bool argsHeap = total_args > MAX_STACKREF_SCRATCH;
    AlifObject** argsRaw = nullptr;
    AlifObject** argsObj = argsTemp + 1;
    if (argsHeap) {
        argsRaw = (AlifObject**)alifMem_dataAlloc(((size_t)total_args + 1) * sizeof(AlifObject*));
        if (argsRaw == nullptr) {
            if (caller != nullptr) caller->stackPointer = saved_sp;
            return nullptr;
        }
        argsObj = argsRaw + 1;
    }
    for (int i = 0; i < total_args; i++) {
        argsObj[i] = alifRustStackRefStrong(args[i]);
    }
    if (rustTrace()) {
        int cnull = 0;
        for (int i = 0; i < total_args; i++) if (argsObj[i] == nullptr) cnull++;
        fprintf(stderr, "[callVector] converted nulls=%d total=%d arr=%p\n", cnull, total_args, (void*)argsObj);
    }
    result = alifObject_vectorCall((AlifObject*)callable, argsObj,
        total_args | ALIF_VECTORCALL_ARGUMENTS_OFFSET, (AlifObject*)kw_names);
    for (int i = 0; i < total_args; i++) {
        ALIF_DECREF(argsObj[i]);
    }
    if (argsHeap) {
        alifMem_dataFree(argsRaw);
    }
    if (rustTrace())
        fprintf(stderr, "[callVector] exit res=%p\n", (void*)result);
    if (caller != nullptr) caller->stackPointer = saved_sp;
    return (void*)result;
}

extern "C" int alifRustC_eval_callFunctionEx(
    AlifThread* thread, AlifInterpreterFrame* frame, AlifStackRef function_ref,
    AlifStackRef callargs_ref, AlifStackRef kwargs_ref,
    AlifStackRef** stack_pointer, AlifInterpreterFrame** out_frame,
    void** out_result) {
    *out_frame = nullptr; *out_result = nullptr;
    AlifStackRef* saved_sp = *stack_pointer;
    AlifObject* function = alifStackRef_asAlifObjectBorrow(function_ref);
    AlifObject* callargs = alifStackRef_asAlifObjectBorrow(callargs_ref);
    AlifObject* kwargs = ALIFSTACKREF_ISNULL(kwargs_ref) ? nullptr :
        alifStackRef_asAlifObjectBorrow(kwargs_ref);
    AlifObject* converted_tuple = nullptr;
    if (!ALIFTUPLE_CHECKEXACT(callargs)) {
        frame->stackPointer = saved_sp;
        AlifIntT err = _alifCheck_argsIterable(thread, function, callargs);
        frame->stackPointer = saved_sp; *stack_pointer = saved_sp;
        if (err < 0) return -1;
        converted_tuple = alifSequence_tuple(callargs);
        frame->stackPointer = saved_sp; *stack_pointer = saved_sp;
        if (converted_tuple == nullptr) return -1;
        callargs = converted_tuple;
    }
    if (ALIF_TYPE(function) == &_alifFunctionType_ &&
        thread->interpreter->evalFrame == nullptr &&
        ((AlifFunctionObject*)function)->vectorCall == alifFunction_vectorCall) {
        AlifSizeT nargs = ALIFTUPLE_GET_SIZE(callargs);
        AlifObject* kw_names = nullptr;
        AlifObject* const* source_args = ALIFTUPLE_ITEMS(callargs);
        bool has_dict = kwargs != nullptr && ALIFDICT_GET_SIZE(kwargs) > 0;
        if (has_dict) {
            source_args = _alifStack_unpackDict(thread, ALIFTUPLE_ITEMS(callargs),
                nargs, kwargs, &kw_names);
            if (source_args == nullptr) { ALIF_XDECREF(converted_tuple); return -1; }
        }
        AlifSizeT kw_count = kw_names == nullptr ? 0 : ALIFTUPLE_GET_SIZE(kw_names);
        AlifSizeT total = nargs + kw_count;
        AlifStackRef* stack_args = total == 0 ? nullptr :
            (AlifStackRef*)alifMem_dataAlloc(sizeof(AlifStackRef) * total);
        if (total != 0 && stack_args == nullptr) {
            if (has_dict) _alifStack_unpackDictFree(source_args, nargs, kw_names);
            ALIF_XDECREF(converted_tuple); return -1;
        }
        for (AlifSizeT i = 0; i < total; ++i)
            stack_args[i] = has_dict ? ALIFSTACKREF_FROMALIFOBJECTSTEAL(source_args[i]) :
                ALIFSTACKREF_FROMALIFOBJECTNEW(source_args[i]);
        AlifCodeObject* code = (AlifCodeObject*)ALIFFUNCTION_GET_CODE(function);
        AlifObject* locals = (code->flags & CO_OPTIMIZED) ? nullptr :
            ALIF_NEWREF(ALIFFUNCTION_GET_GLOBALS(function));
        AlifInterpreterFrame* new_frame = _alifEval_framePushAndInit(thread,
            ALIFSTACKREF_FROMALIFOBJECTNEW(function), locals, stack_args, nargs,
            kw_names, frame);
        if (stack_args != nullptr) alifMem_dataFree(stack_args);
        if (has_dict) _alifStack_unpackDictFreeNoDecRef(source_args, kw_names);
        ALIF_XDECREF(converted_tuple);
        *stack_pointer = saved_sp; frame->stackPointer = saved_sp;
        if (new_frame == nullptr) return -1;
        *out_frame = new_frame; return 1;
    }
    frame->stackPointer = saved_sp;
    AlifObject* result = alifObject_call(function, callargs, kwargs);
    frame->stackPointer = saved_sp; *stack_pointer = saved_sp;
    ALIF_XDECREF(converted_tuple);
    if (result == nullptr) return -1;
    *out_result = (void*)result; return 0;
}

extern "C" int alifRustC_eval_resume(
    AlifThread* thread, AlifInterpreterFrame* frame, AlifCodeUnit* this_instr,
    AlifCodeUnit** next_instr, AlifStackRef** stack_pointer) {
    AlifStackRef* saved_sp = *stack_pointer;
    frame->stackPointer = saved_sp;
    if (frame->tlbcIndex != ((AlifThreadImpl*)thread)->tlbcIndex) {
        AlifCodeUnit* bytecode = _alifEval_getExecutableCode(thread,
            _alifFrame_getCode(frame));
        frame->stackPointer = saved_sp; *stack_pointer = saved_sp;
        if (bytecode == nullptr) return -1;
        ptrdiff_t offset = this_instr - _alifFrame_getBytecode(frame);
        frame->tlbcIndex = ((AlifThreadImpl*)thread)->tlbcIndex;
        frame->instrPtr = bytecode + offset; *next_instr = frame->instrPtr;
        return 1;
    }
    if (thread->tracing == 0) {
        uintptr_t global_version = alifAtomic_loadUintptrRelaxed(&thread->evalBreaker) &
            ~ALIF_EVAL_EVENTS_MASK;
        uintptr_t code_version = alifAtomic_loadUintptrAcquire(
            &_alifFrame_getCode(frame)->instrumentationVersion);
        if (code_version != global_version) {
            AlifIntT err = _alif_instrument(_alifFrame_getCode(frame), thread->interpreter);
            frame->stackPointer = saved_sp; *stack_pointer = saved_sp;
            if (err) return -1;
            *next_instr = this_instr; return 1;
        }
    }
#if ENABLE_SPECIALIZATION_FT
    if (thread->tracing == 0 && this_instr->op.code == RESUME)
        alifAtomic_storeUint8Relaxed(&this_instr->op.code, RESUME_CHECK);
#endif
    frame->stackPointer = saved_sp; *stack_pointer = saved_sp;
    return 0;
}


extern "C" size_t alifRustC_eval_noneBits(void) {
	return (size_t)(((uintptr_t)&_alifNoneClass_) | ALIF_TAG_DEFERRED);
}

extern "C" int alifRustC_eval_emptyLocalsError(AlifThread* _thread) {
	_alifErr_setString(_thread, _alifExcSystemError_, "قيمة local فارغة");
	return -1;
}

// BUILD_STRING: the stack-ref to object-array conversion has no Rust form.
extern "C" void* alifRustC_eval_buildString(AlifStackRef* _pieces, int _n) {
	AlifObject* scratch[MAX_STACKREF_SCRATCH]{};
	AlifObject** piecesO = _n <= MAX_STACKREF_SCRATCH
		? scratch : (AlifObject**)alifMem_dataAlloc((size_t)_n * sizeof(AlifObject*));
	if (piecesO == nullptr) {
		for (AlifIntT i = _n; --i >= 0;) {
			alifRustStackRefClose(_pieces[i]);
		}
		return nullptr;
	}
	for (AlifIntT i = 0; i < _n; i++) {
		piecesO[i] = alifRustStackRefStrong(_pieces[i]);
	}
	AlifObject* strO = alifUStr_joinArray(&ALIF_STR(Empty), piecesO, _n);
	for (AlifIntT i = 0; i < _n; i++) {
		ALIF_DECREF(piecesO[i]);
	}
	if (piecesO != scratch) {
		alifMem_dataFree(piecesO);
	}
	for (AlifIntT i = _n; --i >= 0;) {
		alifRustStackRefClose(_pieces[i]);
	}
	return (void*)strO;
}

extern "C" int alifRustC_eval_dictSetItem(void* _dict, void* _key, void* _v) {
	return (int)alifDict_setItem((AlifObject*)_dict, (AlifObject*)_key, (AlifObject*)_v);
}

// COPY_FREE_VARS: closure tuple -> free-variable slots in the frame.
extern "C" void alifRustC_eval_copyFreeVars(AlifInterpreterFrame* _frame, int _n) {
	AlifCodeObject* co = _alifFrame_getCode(_frame);
	AlifFunctionObject* func = (AlifFunctionObject*)alifStackRef_asAlifObjectBorrow(_frame->funcObj);
	AlifObject* closure = func->closure;
	AlifIntT offset = co->nLocalsPlus - _n;
	for (AlifIntT i = 0; i < _n; ++i) {
		AlifObject* o = ALIFTUPLE_GET_ITEM(closure, i);
		_frame->localsPlus[offset + i] = ALIFSTACKREF_FROMALIFOBJECTNEW(o);
	}
}

extern "C" void* alifRustC_eval_cellGetRef(void* _cell) {
	return (void*)alifCell_getRef((AlifCellObject*)_cell);
}

// LOAD_FROM_DICT_OR_DEREF (85): a class body inside a function that reads a name
// from the enclosing function's scope compiles to LOAD_LOCALS followed by this
// opcode. The mapping on the stack wins when it holds the name; otherwise the value
// comes from the cell at oparg, which is what the language says. The reference build
// has no working arm: it leaves the mapping itself as the value, so `نوع(س)` prints
// <صنف 'فهرس'> where the language prints <صنف 'عدد صحيح'>. This follows the language;
// the divergence is recorded in documents/opcode-gaps.md.
extern "C" void* alifRustC_eval_loadFromDictOrDeref(AlifThread* _thread, AlifInterpreterFrame* _frame,
		void* _mapping, int _oparg) {
	AlifObject* name = (AlifObject*)alifRustC_eval_codeName(_frame, _oparg);
	AlifObject* value = alifObject_getItem((AlifObject*)_mapping, name);
	if (value == nullptr) {
		if (!_alifErr_exceptionMatches(_thread, _alifExcKeyError_)) {
			return nullptr;
		}
		_alifErr_clear(_thread);
		AlifObject* cell = alifStackRef_asAlifObjectBorrow(_frame->localsPlus[_oparg]);
		value = alifCell_getRef((AlifCellObject*)cell);
	}
	return (void*)value;
}

extern "C" void* alifRustC_eval_cellNew(void* _initial) {
	return (void*)alifCell_new((AlifObject*)_initial);
}

extern "C" void alifRustC_eval_cellSetTakeRef(void* _cell, size_t _vBits) {
	AlifStackRef v;
	v.bits = _vBits;
	alifCell_setTakeRef((AlifCellObject*)_cell, alifStackRef_asAlifObjectSteal(v));
}

extern "C" void* alifRustC_eval_buildMap(AlifStackRef* _values, int _n) {
	AlifIntT total = _n * 2;
	AlifObject* scratch[2 * MAX_STACKREF_SCRATCH]{};
	AlifObject** valuesObj = total <= 2 * MAX_STACKREF_SCRATCH
		? scratch : (AlifObject**)alifMem_dataAlloc((size_t)total * sizeof(AlifObject*));
	if (valuesObj == nullptr) {
		for (AlifIntT i = total; --i >= 0;) {
			alifRustStackRefClose(_values[i]);
		}
		return nullptr;
	}
	for (AlifIntT i = 0; i < total; i++) {
		valuesObj[i] = alifRustStackRefStrong(_values[i]);
	}
	AlifObject* mapObj = _alifDict_fromItems(valuesObj, 2, valuesObj + 1, 2, _n);
	for (AlifIntT i = 0; i < total; i++) {
		ALIF_DECREF(valuesObj[i]);
	}
	if (valuesObj != scratch) {
		alifMem_dataFree(valuesObj);
	}
	for (AlifIntT i = total; --i >= 0;) {
		alifRustStackRefClose(_values[i]);
	}
	return (void*)mapObj;
}

extern "C" void* alifRustC_eval_buildSet(AlifStackRef* _values, int _n) {
	AlifObject* setObj = alifSet_new(nullptr);
	if (setObj == nullptr) {
		for (AlifIntT i = _n; --i >= 0;) {
			alifRustStackRefClose(_values[i]);
		}
		return nullptr;
	}
	AlifIntT err = 0;
	for (AlifIntT i = 0; i < _n; i++) {
		if (err == 0) {
			AlifObject* item = alifRustStackRefStrong(_values[i]);
			err = alifSet_add(setObj, item);
			ALIF_DECREF(item);
		}
		alifRustStackRefClose(_values[i]);
	}
	if (err != 0) {
		ALIF_DECREF(setObj);
		return nullptr;
	}
	return (void*)setObj;
}

// SET_FUNCTION_ATTRIBUTE: the offset table is also internal to AlifEval.cpp.
extern "C" void alifRustC_eval_setFunctionAttributeImpl(void* _func, void* _attr, int _oparg);

extern "C" void alifRustC_eval_setFunctionAttribute(void* _func, void* _attr, int _oparg) {
	alifRustC_eval_setFunctionAttributeImpl(_func, _attr, _oparg);
}

extern "C" int alifRustC_eval_dictMergeEx(void* _dict, void* _update, int _override) {
	return (int)_alifDict_mergeEx((AlifObject*)_dict, (AlifObject*)_update, _override);
}

extern "C" void* alifRustC_eval_importName(AlifThread* _thread, AlifInterpreterFrame* _frame,
		void* _name, void* _fromList, void* _level) {
	return (void*)_alifEval_importName(_thread, _frame, (AlifObject*)_name,
		(AlifObject*)_fromList, (AlifObject*)_level);
}

extern "C" void* alifRustC_eval_importFrom(AlifThread* _thread, void* _from, void* _name) {
	return (void*)_alifEval_importFrom(_thread, (AlifObject*)_from, (AlifObject*)_name);
}

extern "C" void* alifRustC_eval_buildClass(AlifInterpreterFrame* _frame) {
	AlifObject* bc = nullptr;
	AlifIntT err = alifMapping_getOptionalItem(_frame->builtins, &ALIF_ID(__buildClass__), &bc);
	if (err < 0) return nullptr;
	if (bc == nullptr) {
		// القيمة الغائبة كانت ترد nullptr بلا استثناء، فيصل الأمر إلى تسجيل
		// التتبّع وهو يقرأ استثناءً غير موجود، فيسقط المفسّر بلا رسالة.
		// الحدث: حذف __buildClass__ من المدمجة ثم تعريف صنف.
		_alifErr_setString(_alifThread_get(), _alifExcNameError_,
			"__buildClass__ غير موجود في المدمجة");
		return nullptr;
	}
	return (void*)bc;
}

extern "C" void* alifRustC_eval_intrinsic1(AlifThread* _thread, int _oparg, void* _value) {
	return (void*)_alifIntrinsicsUnaryFunctions_[_oparg].func(_thread, (AlifObject*)_value);
}

// CALL_INTRINSIC_2 (52): المرجع لا يعرف الأمر إطلاقًا - لا كتلة TARGET له في مفتاح
// ++C ولا جدول دوال ثنائية (كل عناصره معلَّقة)، فالبرنامج الذي يستخدم `خلل*` يسقط
// هناك بـSIGSEGV. فالدلالة هنا قرار نقل لا مطابقة: نُبقي كل عنصر غير معالَج من
// قائمة المعالجات (كل عنصر إما عدم أو مجموعة بالباقي)، نفكّ مستوى واحدًا من كل
// مجموعة، ونلفّ الناتج في مجموعة جديدة. لا باقٍ ← عدم، وهذا ما يجعل `خلل*` يكمل.
extern "C" void* alifRustC_eval_intrinsic2(AlifThread* _thread, int _oparg, void* _a, void* _b) {
	if (_oparg != INTRINSIC_PREP_RERAISE_STAR) {
		_alifErr_format(_thread, _alifExcSystemError_,
			"وظيفة جوهرية ثنائية غير معروفة %d", _oparg);
		return nullptr;
	}
	AlifObject* excs = (AlifObject*)_b;
	AlifObject* flat = alifList_new(0);
	if (flat == nullptr) {
		return nullptr;
	}
	AlifSizeT n = alifList_size(excs);
	for (AlifSizeT i = 0; i < n; i++) {
		AlifObject* item = alifList_getItem(excs, i);
		if (item == nullptr) {
			ALIF_DECREF(flat);
			return nullptr;
		}
		if (item == ALIF_NONE) {
			continue;
		}
		if (ALIFBASEEXCEPTIONGROUP_CHECK(item)) {
			AlifObject* inner = ((AlifBaseExceptionGroupObject*)item)->excs;
			AlifSizeT m = (inner == nullptr) ? 0 : ALIF_SIZE(inner);
			for (AlifSizeT j = 0; j < m; j++) {
				AlifObject* leaf = alifSequence_getItem(inner, j);
				if (leaf == nullptr) {
					ALIF_DECREF(flat);
					return nullptr;
				}
				if (alifList_append(flat, leaf) < 0) {
					ALIF_DECREF(leaf);
					ALIF_DECREF(flat);
					return nullptr;
				}
				ALIF_DECREF(leaf);
			}
			continue;
		}
		if (alifList_append(flat, item) < 0) {
			ALIF_DECREF(flat);
			return nullptr;
		}
	}
	if (alifList_size(flat) == 0) {
		ALIF_DECREF(flat);
		return (void*)ALIF_NEWREF(ALIF_NONE);
	}
	AlifObject* res = _alifExc_createExceptionGroup("", flat);
	ALIF_DECREF(flat);
	return (void*)res;
}

// LOAD_SPECIAL: the special-method table and its error messages live in AlifEval.cpp.
extern "C" void* alifRustC_eval_lookupSpecial(AlifThread* _thread, void* _owner, int _oparg, void** _self) {
	AlifObject* selfOrNull = nullptr;
	AlifObject* name = _alifSpecialMethods_[_oparg].name;
	AlifObject* attrObj = _alifObject_lookupSpecialMethod((AlifObject*)_owner, name, &selfOrNull);
	*_self = (void*)selfOrNull;
	if (attrObj == nullptr) {
		if (!_alifErr_occurred(_thread)) {
			_alifErr_format(_thread, _alifExcTypeError_, _alifSpecialMethods_[_oparg].error,
				ALIF_TYPE((AlifObject*)_owner)->name);
		}
		return nullptr;
	}
	return (void*)attrObj;
}

// --- generators (YIELD_VALUE / RETURN_GENERATOR) ------------------------------

extern "C" void* alifRustC_eval_genFromFrame(AlifInterpreterFrame* _frame) {
	return (void*)_alifGen_getGeneratorFromFrame(_frame);
}

extern "C" void alifRustC_eval_genSetFrameState(void* _gen, int _state) {
	((AlifGenObject*)_gen)->giFrameState = (AlifFrameState_)_state;
}

// thread->excInfo <-> gen->giExcState.previousItem
extern "C" void alifRustC_eval_genSwapExcState(AlifThread* _thread, void* _gen) {
	AlifGenObject* gen = (AlifGenObject*)_gen;
	_thread->excInfo = gen->giExcState.previousItem;
	gen->giExcState.previousItem = nullptr;
}

extern "C" void* alifRustC_eval_makeCoro(void* _func) {
	return (void*)_alif_makeCoro((AlifFunctionObject*)_func);
}

extern "C" void* alifRustC_eval_genFrame(void* _gen) {
	return (void*)&((AlifGenObject*)_gen)->giIFrame;
}

extern "C" void alifRustC_eval_frameCopy(AlifInterpreterFrame* _src, AlifInterpreterFrame* _dst) {
	_alifFrame_copy(_src, _dst);
}

extern "C" void alifRustC_eval_setFrameOwnerGenerator(void* _frame) {
	((AlifInterpreterFrame*)_frame)->owner = (char)FrameOwner::FRAME_OWNED_BY_GENERATOR;
}

extern "C" void alifRustC_eval_popFrame(AlifThread* _thread, AlifInterpreterFrame* _frame) {
	_alifThreadState_popFrame(_thread, _frame);
}

extern "C" void alifRustC_eval_setFramePrevious(void* _frame, void* _prev) {
	((AlifInterpreterFrame*)_frame)->previous = (AlifInterpreterFrame*)_prev;
}

extern "C" AlifCodeUnit* alifRustC_eval_loadIpAt(AlifInterpreterFrame* _frame, int _offset) {
	return _frame->instrPtr + _offset;
}

// INLINE_CACHE_ENTRIES_SEND, from the code-object cache layout.
extern "C" int alifRustC_eval_inlineCacheEntriesSend(void) {
	return (int)INLINE_CACHE_ENTRIES_SEND;
}

extern "C" void alifRustC_eval_frameFunc(AlifInterpreterFrame* _frame, void** _out) {
	*_out = (void*)alifStackRef_asAlifObjectBorrow(_frame->funcObj);
}

extern "C" AlifCodeUnit* alifRustC_eval_trampolineInstructions(void);

// --- entry into the Rust loop -------------------------------------------------
// The C++ builds a trampoline frame on its own stack so the loop never runs off
// the bottom; the Rust loop needs the same thing, so it hands over a buffer and
// this fills it in and does the recursion accounting the C++ prologue does.
extern "C" void* alifRustC_eval_enterFrame(AlifThread* _thread, AlifInterpreterFrame* _frame, void* _buf) {
	AlifInterpreterFrame* entry = (AlifInterpreterFrame*)_buf;
	entry->executable = ALIFSTACKREF_NONE;
	entry->instrPtr = alifRustC_eval_trampolineInstructions() + 1;
	entry->stackPointer = entry->localsPlus;
	entry->owner = (char)FrameOwner::FRAME_OWNED_BY_CSTACK;
	entry->returnOffset = 0;
	entry->previous = _thread->currentFrame;
	_frame->previous = entry;
	_thread->currentFrame = _frame;

	_thread->cppRecursionRemaining -= 1; // ALIF_EVAL_CPP_STACK_UNITS - 1
	if (_alif_enterRecursiveCallThread(_thread, "")) {
		_thread->cppRecursionRemaining--;
		_thread->alifRecursionRemaining--;
		return nullptr;
	}
	return (void*)entry;
}

// Size the Rust side has to reserve for the trampoline frame.
extern "C" int alifRustC_eval_frameBufferBytes(void) {
	return (int)sizeof(AlifInterpreterFrame) + (int)(sizeof(AlifObject*) * 8);
}

// Diagnostic for the first real run: how far instrPtr is from the bytecode base.
extern "C" long alifRustC_eval_ipDelta(AlifInterpreterFrame* _frame) {
	AlifCodeUnit* base = _alifFrame_getBytecode(_frame);
	return (long)(_frame->instrPtr - base);
}

// CALL_KW: the converted array must hold the keyword values too (the callee
// increfs `args[positional + i]` for each name), while the call itself takes the
// positional count.
extern "C" void* alifRustC_eval_callVectorKw(
    AlifThread* thread, void* callable, AlifStackRef* args, int total_args,
    int positional_args, void* kw_names) {
    AlifInterpreterFrame* caller = thread->currentFrame;
    AlifStackRef* saved_sp = caller == nullptr ? nullptr : caller->stackPointer;
    AlifObject* result = nullptr;
    STACKREFS_TO_ALIFOBJECTS(args, total_args, argsObj);
    if (!CONVERSION_FAILED(argsObj)) {
        result = alifObject_vectorCall((AlifObject*)callable, argsObj,
            (AlifUSizeT)positional_args | ALIF_VECTORCALL_ARGUMENTS_OFFSET,
            (AlifObject*)kw_names);
        STACKREFS_TO_ALIFOBJECTS_CLEANUP(argsObj);
    }
    if (caller != nullptr) caller->stackPointer = saved_sp;
    return (void*)result;
}

// CHECK_EXC_MATCH: the type check raises on a bad type, then the match result
// decides the boolean pushed back on the stack.
extern "C" int alifRustC_eval_checkExcMatch(AlifThread* thread, void* left, void* right) {
	if (_alifEval_checkExceptTypeValid(thread, (AlifObject*)right) < 0) {
		return -1;
	}
	return alifErr_givenExceptionMatches((AlifObject*)left, (AlifObject*)right);
}

// --- error and exception surface for the exception handlers ------------------
// Ownership: setRaisedException STEALS its argument (the C++ owns the reference
// afterwards); getRaisedException returns a NEW reference; setObject/setString
// borrow their object argument and copy the message.
extern "C" void alifRustC_eval_setRaisedException(void* _exc) {
	alifErr_setRaisedException((AlifObject*)_exc);
}

extern "C" void alifRustC_eval_setObject(void* _exc, void* _value) {
	alifErr_setObject((AlifObject*)_exc, (AlifObject*)_value);
}

extern "C" void alifRustC_eval_setString(void* _exc, const char* _message) {
	alifErr_setString((AlifObject*)_exc, _message);
}

extern "C" int alifRustC_eval_givenExceptionMatches(void* _exc, void* _type) {
	return alifErr_givenExceptionMatches((AlifObject*)_exc, (AlifObject*)_type);
}

extern "C" int alifRustC_eval_exceptionMatches(void* _type) {
	return alifErr_exceptionMatches((AlifObject*)_type);
}

// FORMAT_WITH_SPEC: both arguments borrowed, result is a NEW reference.
extern "C" void* alifRustC_eval_formatWithSpec(void* _value, void* _spec) {
	return (void*)alifObject_format((AlifObject*)_value, (AlifObject*)_spec);
}

// SET_UPDATE: both borrowed, no result reference; 0 ok, -1 with the error set.
extern "C" int alifRustC_eval_setUpdate(void* _set, void* _iterable) {
	return _alifSet_update((AlifObject*)_set, (AlifObject*)_iterable);
}

// RERAISE reads the saved instruction offset back out of the stack.
extern "C" int alifRustC_eval_isLong(void* _o) {
	return ALIFLONG_CHECK((AlifObject*)_o);
}

extern "C" long alifRustC_eval_longAsLong(void* _o) {
	return (long)alifLong_asLong((AlifObject*)_o);
}

// The message lives here so the Arabic text stays in one place.
extern "C" void alifRustC_eval_setLastiTypeError(AlifThread* _thread) {
	_alifErr_setString(_thread, _alifExcSystemError_, "lasti ليس رقم صحيح");
}

// `alifLong_isCompact` is only meaningful for a long: this is the check the C++
// callers make before reading the tag, and the Rust side needs it too.
extern "C" int alifRustC_eval_isLongExact(void* _o) {
	return ALIFLONG_CHECKEXACT((AlifObject*)_o);
}

// --- the exception surface WITH_EXCEPT_START and the async handlers need ------
// The traceback of an exception instance: NEW reference, or null with no error set
// when the exception has none. Borrowed would be wrong here - the caller stores it.
extern "C" void* alifRustC_eval_getTraceback(void* _exc) {
	if (_exc == nullptr) {
		return nullptr;
	}
	return (void*)alifException_getTraceback((AlifObject*)_exc);
}

// Which builtin exception a value is an instance of. The ids are fixed here so the
// Rust side never reads a type object by guessing an offset.
enum {
	ALIF_RUST_EXC_STOP_ITERATION = 1,
	ALIF_RUST_EXC_STOP_ASYNC_ITERATION = 2,
	ALIF_RUST_EXC_SYSTEM_ERROR = 3,
};

extern "C" int alifRustC_eval_excMatchesBuiltin(void* _exc, int _which) {
	AlifObject* type = nullptr;
	switch (_which) {
		case ALIF_RUST_EXC_STOP_ITERATION: type = _alifExcStopIteration_; break;
		case ALIF_RUST_EXC_STOP_ASYNC_ITERATION: type = _alifExcStopAsyncIteration_; break;
		case ALIF_RUST_EXC_SYSTEM_ERROR: type = _alifExcSystemError_; break;
		default: return 0;
	}
	return alifErr_givenExceptionMatches((AlifObject*)_exc, type);
}

// LOAD_SUPER_ATTR calls the `super` builtin with (class, self) and a count that
// the oparg decides. Result is a NEW reference, or null with the error set.
extern "C" void* alifRustC_eval_callSuper(AlifThread* thread, void* callable,
	void* class_, void* self, int argCount) {
	AlifObject* stack[2] = {(AlifObject*)class_, (AlifObject*)self};
	(void)thread;
	return (void*)alifObject_vectorCall((AlifObject*)callable, stack,
		(AlifUSizeT)argCount, nullptr);
}

extern "C" int alifRustC_eval_kwCount(void* _kwNames) {
	if (_kwNames == nullptr) return 0;
	return (int)ALIFTUPLE_GET_SIZE((AlifObject*)_kwNames);
}

extern "C" int alifRustTraceOn(void) {
	return getenv("ALIF_RUST_TRACE") != nullptr ? 1 : 0;
}

// --- fault diagnostics --------------------------------------------------------
// The first real run of the Rust loop dies with SIGSEGV/SIGBUS before executing
// an instruction. gdb is not executable on this box, so the handler prints the
// faulting address and the instruction pointer, relative to a known symbol, and
// nm on the binary turns that back into a function name.
//
// The whole section is x86-64 Linux only: it reads uc_mcontext.gregs, REG_RIP and
// uses execinfo.h's backtrace. Neither exists on arm64 or on Android, where the
// build must still produce the install function the crate calls.
#if defined(__x86_64__) && defined(__linux__)
#include <csignal>
#include <cstdio>
#include <cstdlib>
#include <unistd.h>
#include <ucontext.h>
#include <execinfo.h>

extern "C" void alifRustC_eval_installFaultHandler(void);

static void alifRustFaultHandler(int _sig, siginfo_t* _info, void* _ctx) {
	ucontext_t* uc = (ucontext_t*)_ctx;
	unsigned long rip = (unsigned long)uc->uc_mcontext.gregs[REG_RIP];
	unsigned long here = (unsigned long)&alifRustFaultHandler;
	char buf[200];
	int n = snprintf(buf, sizeof buf, "\n[fault] sig=%d addr=%p rip=%p rel=%ld base=%p\n",
		_sig, _info->si_addr, (void*)rip, (long)(rip - here),
		(void*)&alifRustC_eval_installFaultHandler);
	{
		char b2[96];
		int k = snprintf(b2, sizeof b2, "[fault] bytecodeCalls=%d\n", g_bcCalls);
		if (k > 0) { ssize_t ig = write(2, b2, (size_t)k); (void)ig; }
	}
	if (n > 0) {
		ssize_t ignored = write(2, buf, (size_t)n);
		(void)ignored;
	}
	{
		void* frames[24];
		int nf = backtrace(frames, 24);
		write(2, "[fault] bt:\n", 13);
		backtrace_symbols_fd(frames, nf, 2);
	}
#if defined(__x86_64__)
	{
		char b3[260];
		int k = snprintf(b3, sizeof b3,
			"[fault] rax=%lx rbx=%lx rcx=%lx rdx=%lx rsi=%lx rdi=%lx r8=%lx r9=%lx r10=%lx r11=%lx r12=%lx r13=%lx\n",
			(unsigned long)uc->uc_mcontext.gregs[REG_RAX],
			(unsigned long)uc->uc_mcontext.gregs[REG_RBX],
			(unsigned long)uc->uc_mcontext.gregs[REG_RCX],
			(unsigned long)uc->uc_mcontext.gregs[REG_RDX],
			(unsigned long)uc->uc_mcontext.gregs[REG_RSI],
			(unsigned long)uc->uc_mcontext.gregs[REG_RDI],
			(unsigned long)uc->uc_mcontext.gregs[REG_R8],
			(unsigned long)uc->uc_mcontext.gregs[REG_R9],
			(unsigned long)uc->uc_mcontext.gregs[REG_R10],
			(unsigned long)uc->uc_mcontext.gregs[REG_R11],
			(unsigned long)uc->uc_mcontext.gregs[REG_R12],
			(unsigned long)uc->uc_mcontext.gregs[REG_R13]);
		if (k > 0) { ssize_t ig2 = write(2, b3, (size_t)k); (void)ig2; }
	}
#endif
	_exit(139);
}

extern "C" void alifRustC_eval_installFaultHandler(void) {
	struct sigaction sa{};
	sa.sa_sigaction = alifRustFaultHandler;
	sa.sa_flags = SA_SIGINFO;
	sigemptyset(&sa.sa_mask);
	sigaction(SIGSEGV, &sa, nullptr);
	sigaction(SIGBUS, &sa, nullptr);
}

#else

// Not x86-64 Linux: no register or backtrace support here, so the handler is not
// installed. The symbol stays because the crate calls it unconditionally.
extern "C" void alifRustC_eval_installFaultHandler(void) {}

#endif

// The Rust mirror reads these fields directly; these accessors exist so a fault
// can be told apart from a miscompiled mirror read.
extern "C" AlifCodeUnit* alifRustC_eval_instrPtr(AlifInterpreterFrame* _frame) {
	return _frame->instrPtr;
}

extern "C" AlifStackRef* alifRustC_eval_stackPointerOf(AlifInterpreterFrame* _frame) {
	return _frame->stackPointer;
}

// Reads the next instruction from C++ and prints it: if this faults, the frame
// or the bytecode is bad; if it prints and the Rust read then faults, the two
// disagree about the same address.
extern "C" int alifRustC_eval_peekOpcode(AlifInterpreterFrame* _frame) {
	AlifCodeUnit* ip = _frame->instrPtr;
	unsigned op = ip->op.code;
	unsigned arg = ip->op.arg;
	char buf[64];
	int n = snprintf(buf, sizeof buf, "[peek] ip=%p op=%u arg=%u\n", (void*)ip, op, arg);
	if (n > 0) {
		ssize_t ignored = write(2, buf, (size_t)n);
		(void)ignored;
	}
	return (int)op;
}

// BUILD_SLICE: the eval loop needs the slice builder but must not name the objects
// crate's symbol directly - the freezemodule link does not carry that crate, and a
// direct reference broke it. This bridge is linked into both targets.
#include "SliceObject.h"

extern "C" AlifObject* alifRustC_eval_buildSlice(AlifObject* _start, AlifObject* _stop, AlifObject* _step) {
	return alifSlice_new(_start, _stop, _step);
}

// المرحلة ٧ من `initialize_locals`: القيم الافتراضية. القرار في رست، والرسالة هنا.
// `missing_arguments` ثابتة داخل AlifEval.cpp، فالبورت بينادي الغلاف المصدَّر هناك.
extern "C" void alifEval_missingArguments(AlifThread* _thread, void* _co,
		long _missing, long _defcount, void* _localsPlus, void* _qualname);
extern "C" long alifRustC_eval_defaultsLen(void* _func) {
	AlifFunctionObject* f = (AlifFunctionObject*)_func;
	return (f->defaults == nullptr) ? 0 : (long)ALIFTUPLE_GET_SIZE(f->defaults);
}

// `ALIFSTACKREF_ISNULL` معناها bits == 1 بالظبط؛ و`borrow == nullptr` معناها
// bits ∈ {0,1}. الفرق عند bits == 0 (مؤشر فارغ حقيقي) هو اللي يخلي الجسرين
// الاتنين لازمين: الأولى تعدّ الناقص، والتانية تسأل قبل نسخ الافتراضي.
extern "C" int alifRustC_eval_stackRefIsNull(void* _localsPlus, long _idx) {
	return ALIFSTACKREF_ISNULL(((AlifStackRef*)_localsPlus)[_idx]) ? 1 : 0;
}

extern "C" int alifRustC_eval_stackRefBorrowIsNull(void* _localsPlus, long _idx) {
	return (alifStackRef_asAlifObjectBorrow(((AlifStackRef*)_localsPlus)[_idx]) == nullptr) ? 1 : 0;
}

extern "C" void alifRustC_eval_missingArguments(AlifThread* _thread, void* _func,
		void* _localsPlus, long _missing, long _defcount) {
	AlifFunctionObject* f = (AlifFunctionObject*)_func;
	alifEval_missingArguments(_thread, (AlifCodeObject*)f->code, (AlifSizeT)_missing,
		(AlifSizeT)_defcount, (AlifStackRef*)_localsPlus, f->qualname);
}

extern "C" void alifRustC_eval_copyDefaultAt(void* _func, void* _localsPlus, long _m, long _i) {
	AlifFunctionObject* f = (AlifFunctionObject*)_func;
	((AlifStackRef*)_localsPlus)[_m + _i] =
		ALIFSTACKREF_FROMALIFOBJECTNEW(ALIFTUPLE_GET_ITEM(f->defaults, _i));
}

// المرحلة ٣ من `initialize_locals`: `*args`.
extern "C" int alifRustC_eval_isVarArgs(void* _co) {
	return (((AlifCodeObject*)_co)->flags & CO_VARARGS) ? 1 : 0;
}

extern "C" void* alifRustC_eval_tupleEmptySingleton() {
	return (void*)&ALIF_SINGLETON(tupleEmpty);
}

extern "C" void* alifRustC_eval_buildTupleAt(void* _args, long _offset, long _n) {
	return (void*)_alifTuple_fromStackRefSteal((AlifStackRef*)_args + _offset, (AlifSizeT)_n);
}

extern "C" void alifRustC_eval_setStackRefAt(void* _localsPlus, long _idx, size_t _bits) {
	((AlifStackRef*)_localsPlus)[_idx].bits = (uintptr_t)_bits;
}

extern "C" void alifRustC_eval_closeStackRefAt(void* _args, long _idx) {
	ALIFSTACKREF_CLOSE(((AlifStackRef*)_args)[_idx]);
}

// المرحلة ١ من `initialize_locals`: `**kwargs`.
extern "C" int alifRustC_eval_isVarKeywords(void* _co) {
	return (((AlifCodeObject*)_co)->flags & CO_VARKEYWORDS) ? 1 : 0;
}

extern "C" void* alifRustC_eval_dictNew() {
	return (void*)alifDict_new();
}

// المرحلة ٥و: إدخال الكلمة في القاموس ثم إغلاق مرجع القيمة، بنفس ترتيب ++C.
extern "C" int alifRustC_eval_dictSetItemAndClose(void* _dict, void* _key, size_t _bits) {
	AlifStackRef v{};
	v.bits = (uintptr_t)_bits;
	if (alifDict_setItem((AlifObject*)_dict, (AlifObject*)_key,
			alifStackRef_asAlifObjectBorrow(v)) == -1) {
		return -1;
	}
	ALIFSTACKREF_CLOSE(v);
	return 0;
}
