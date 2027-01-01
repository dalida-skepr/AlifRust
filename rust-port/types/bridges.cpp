// The C++ side of the type-object slice: the slot call the Rust functions make.
#include "alif.h"
#include "AlifCore_Object.h"
#include "AlifCore_UStrObject.h"
#include "AlifCore_GlobalString.h"
#include "AlifCore_Runtime.h"

// تخطيط AlifTypeObject يُعكس في rust-port/types/src/layout.rs كثوابت، ولينكس
// وحده كان يقيسها وقت التشغيل. على ويندوز قرأت رست `mro` بإزاحة خطأ فسقط
// المفسّر عند التهيئة بـ 0xC0000005 (المكدّس: alifType_isSubType من
// convert_simple). هنا تُثبَّت الإزاحات وقت البناء على المنصتين، فالفارق يفشل
// البناء باسم الحقل بدل أن يقرأ مؤشّرًا فاسدًا.
#define ALIF_TYPES_AT(NAME, EXPECTED) \
	static_assert(offsetof(AlifTypeObject, NAME) == (EXPECTED), \
		"إزاحة AlifTypeObject." #NAME " تخالف layout.rs: حدّث الثابت أو الحقل")

static_assert(sizeof(AlifObject) == 32, "sizeof(AlifObject) يخالف OBJECT_SIZE في layout.rs");
static_assert(offsetof(AlifObject, type) == 24, "AlifObject.type يخالف TYPE_OFFSET في layout.rs");
ALIF_TYPES_AT(basicSize, 48);
ALIF_TYPES_AT(itemSize, 56);
ALIF_TYPES_AT(flags, 176);
ALIF_TYPES_AT(base, 264);
ALIF_TYPES_AT(alloc, 312);
ALIF_TYPES_AT(mro, 352);

#undef ALIF_TYPES_AT

// AlifTypeObject::alloc, called through the slot the type carries.
extern "C" void* alifRustTypes_alloc(void* _type, AlifSizeT _nitems) {
	AlifTypeObject* type = (AlifTypeObject*)_type;
	return (void*)type->alloc(type, _nitems);
}

// &_alifBaseObjectType_: the root of every base chain.
extern "C" void* alifRustTypes_baseObjectType() {
	return (void*)&_alifBaseObjectType_;
}

// ---- the creation chain --------------------------------------------------
// The C++ alifType_ready, reachable after the switch takes the name over.
// On Linux objcopy renames the mangled symbol to this plain name, and a literal
// rename changes the linkage too - which is why this is extern "C" there. MSVC has
// no such rename: /D renames the identifier and the compiler still mangles it as
// C++, so on Windows the declaration has to be C++ linkage or it names a symbol
// nothing defines. Same source, same intent, two symbols - and the linker was
// right about the difference.
#if defined(_WIN32) || defined(_WINDOWS)
AlifIntT alifStaticType_initBuiltin_cpp(AlifInterpreter*, AlifTypeObject*);
#else
extern "C" AlifIntT alifStaticType_initBuiltin_cpp(AlifInterpreter*, AlifTypeObject*);
#endif

extern "C" AlifIntT alifRustTypes_initBuiltinCpp(void* _interp, void* _t) {
	return alifStaticType_initBuiltin_cpp((AlifInterpreter*)_interp, (AlifTypeObject*)_t);
}

// Bind the call slot of the type type to the Rust implementation, and prove it
// took: a hook that silently loses to a later assignment is the same dead port
// one layer up, so a mismatch aborts rather than shipping a slower C++ path.
extern "C" int alifRustTypes_bindTypeCall(void* _fn) {
	_alifTypeType_.call = (TernaryFunc)_fn;
	if (_alifTypeType_.call != (TernaryFunc)_fn) {
		fprintf(stderr, "types: the call slot did not take - refusing to continue\n");
		abort();
	}
	return 1;
}

// These carry C++ linkage in the tree (the symbols are mangled).
AlifThread* alifThread_get(void);
AlifObject* _alif_checkFunctionResult(AlifThread*, AlifObject*, AlifObject*, const wchar_t*);

extern "C" void* alifRustTypes_thread() { return (void*)alifThread_get(); }

extern "C" int alifRustTypes_isTypeType(void* _t) { return ((AlifTypeObject*)_t) == &_alifTypeType_; }

extern "C" AlifSizeT alifRustTypes_dictSize(void* _d) {
	if (_d == nullptr or !ALIFDICT_CHECK((AlifObject*)_d)) return 0;
	return ALIFDICT_GET_SIZE((AlifObject*)_d);
}

extern "C" void* alifRustTypes_newRef(void* _o) { return (void*)ALIF_NEWREF((AlifObject*)_o); }

extern "C" int alifRustTypes_hasNew(void* _t) { return ((AlifTypeObject*)_t)->new_ != nullptr; }

extern "C" void* alifRustTypes_callNew(void* _t, void* _args, void* _kwds) {
	AlifTypeObject* type = (AlifTypeObject*)_t;
	return (void*)type->new_(type, (AlifObject*)_args, (AlifObject*)_kwds);
}

extern "C" void* alifRustTypes_checkFunctionResult(void* _thread, void* _type, void* _obj) {
	return (void*)_alif_checkFunctionResult((AlifThread*)_thread, (AlifObject*)_type,
		(AlifObject*)_obj, nullptr);
}

extern "C" int alifRustTypes_typeCheck(void* _obj, void* _type) {
	return (int)alifObject_typeCheck((AlifObject*)_obj, (AlifTypeObject*)_type);
}

extern "C" int alifRustTypes_hasInit(void* _t) { return ((AlifTypeObject*)_t)->init != nullptr; }

extern "C" int alifRustTypes_callInit(void* _t, void* _obj, void* _args, void* _kwds) {
	AlifTypeObject* type = (AlifTypeObject*)_t;
	return (int)type->init((AlifObject*)_obj, (AlifObject*)_args, (AlifObject*)_kwds);
}

extern "C" void alifRustTypes_decrefObj(void* _o) { ALIF_DECREF((AlifObject*)_o); }

extern "C" void* alifRustTypes_members(void* _t) {
	return (void*)alifObject_getItemData((AlifObject*)_t);
}

extern "C" void* alifTypes_typeModuleOf(void* _t);
extern "C" void* alifTypes_typeQualnameOf(void* _t);

extern "C" int alifRustTypes_typeNameIsNull(void* _t) { return ((AlifTypeObject*)_t)->name == nullptr; }
extern "C" void* alifRustTypes_typeModule(void* _t) { return alifTypes_typeModuleOf(_t); }
extern "C" void* alifRustTypes_typeQualname(void* _t) { return alifTypes_typeQualnameOf(_t); }
extern "C" int alifRustTypes_isUStr(void* _o) { return (int)ALIFUSTR_CHECK((AlifObject*)_o); }
extern "C" int alifRustTypes_isBuiltins(void* _o) {
	return (int)_alifUStr_equal((AlifObject*)_o, &ALIF_STR(Builtins));
}
extern "C" void alifRustTypes_errClear(void) { alifErr_clear(); }
extern "C" void* alifRustTypes_reprOfPtr(void* _t) {
	return (void*)alifUStr_fromFormat("<صنف في %p>", _t);
}
extern "C" void* alifRustTypes_reprOfModName(void* _mod, void* _name) {
	return (void*)alifUStr_fromFormat("<صنف '%U.%U'>", (AlifObject*)_mod, (AlifObject*)_name);
}
extern "C" void* alifRustTypes_reprOfName(void* _t) {
	return (void*)alifUStr_fromFormat("<صنف '%s'>", ((AlifTypeObject*)_t)->name);
}

// The attribute cache: the fast probe is Rust, the miss path is C++.
extern "C" void* alifTypes_typeCacheOf(void);
extern "C" void* alifTypes_lookupRefSlowOf(void*, void*, void*);

extern "C" void* alifRustTypes_typeCache(void) { return alifTypes_typeCacheOf(); }
extern "C" void* alifRustTypes_lookupRefSlow(void* _t, void* _name, void* _entry) {
	return alifTypes_lookupRefSlowOf(_t, _name, _entry);
}
extern "C" int alifRustTypes_tryIncRef(void* _o) { return (int)alif_tryIncRef((AlifObject*)_o); }

extern "C" const size_t* alifRustTypes_inheritTable(void) {
	static const size_t table[] = {
		(size_t)_alifExcBaseException_, (size_t)ALIF_TPFLAGS_BASE_EXC_SUBCLASS, 0,
		(size_t)&_alifTypeType_,        (size_t)ALIF_TPFLAGS_TYPE_SUBCLASS, 0,
		(size_t)&_alifLongType_,        (size_t)ALIF_TPFLAGS_LONG_SUBCLASS, 0,
		(size_t)&_alifBytesType_,       (size_t)ALIF_TPFLAGS_BYTES_SUBCLASS, 0,
		(size_t)&_alifUStrType_,        (size_t)ALIF_TPFLAGS_UNICODE_SUBCLASS, 0,
		(size_t)&_alifTupleType_,       (size_t)ALIF_TPFLAGS_TUPLE_SUBCLASS, 0,
		(size_t)&_alifListType_,        (size_t)ALIF_TPFLAGS_LIST_SUBCLASS, 0,
		(size_t)&_alifDictType_,        (size_t)ALIF_TPFLAGS_DICT_SUBCLASS, 0,
		0, (size_t)_ALIF_TPFLAGS_MATCH_SELF, 1,
		0, (size_t)ALIF_TPFLAGS_ITEMS_AT_END, 1,
		0, 0, 0,
	};
	return table;
}

// نداء نوع أو صنف بلا مسار خطأ: رست بتقرر الحالة، والرسالة تُصاغ هنا لأن
// تنسيق النصوص العربي في ++C. ترجّع -1 دائمًا، فالمستدعي بيرجّع nullptr.
extern "C" int alifRustTypes_errNoNew(void* _thread, void* _type) {
	(void)_thread;
	alifErr_format(_alifExcTypeError_,
		"الصنف '%.200s' مش بيسمح بإنشاء كائنات (مفيش __جديد__)",
		((AlifTypeObject*)_type)->name);
	return -1;
}

extern "C" int alifRustTypes_errTypeCallArity(void* _thread) {
	(void)_thread;
	alifErr_setString(_alifExcTypeError_,
		"النوع بياخد وسيطًا واحدًا (نوع الكائن) أو ثلاثة (اسم، اساسات، قاموس)");
	return -1;
}
