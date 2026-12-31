// Bridges for the exceptions family. This lane's own file: the build compiles every `.cpp` in
// this directory on its own, so it carries its own includes and closes every block it opens.
#include "alif.h"
#include "AlifCore_Errors.h"

extern "C" {
	// `offsetof` on the real struct, never a number copied by hand.
	// `size_t` لا `unsigned long`: الثانية ٣٢ بت على MSVC و٦٤ على LP64، ورست تقرأ
	// `[usize; 8]`. فكان ++C يكتب ثمانية أعداد ٣٢ بت في مصفوفة خطوتها ٦٤ بت، وقرأت
	// رست `88 | (32 << 32)` = ١٣٧٤٣٨٩٥٣٥٦٠ بدل ٨٨. `size_t` هو نظير `usize` بالتعريف.
	void alifRustC_exceptions_layout(size_t* _out) {
		_out[0] = sizeof(AlifBaseExceptionObject);
		_out[1] = offsetof(AlifBaseExceptionObject, dict);
		_out[2] = offsetof(AlifBaseExceptionObject, args);
		_out[3] = offsetof(AlifBaseExceptionObject, traceback);
		_out[4] = offsetof(AlifBaseExceptionObject, context);
		_out[5] = offsetof(AlifBaseExceptionObject, cause);
		_out[6] = offsetof(AlifBaseExceptionObject, suppressContext);
		_out[7] = sizeof(AlifObject);
	}

	// The tuple macros are the authority on a tuple's layout; Rust asks through these rather
	// than mirroring a layout it does not own.
	long long alifRustC_excTupleSize(AlifObject* _t) {
		return (long long)ALIFTUPLE_GET_SIZE(_t);
	}
	AlifObject* alifRustC_excTupleItem(AlifObject* _t, long long _i) {
		return ALIFTUPLE_GET_ITEM(_t, (AlifSizeT)_i);
	}
	// `alifObject_str` and `alif_getConstant` are C++ linkage; Rust reaches them through these.
	AlifObject* alifRustC_excObjectStr(AlifObject* _o) {
		return alifObject_str(_o);
	}
	AlifObject* alifRustC_excObjectRepr(AlifObject* _o) {
		return alifObject_repr(_o);
	}
	AlifObject* alifRustC_excConstant(unsigned int _c) {
		return alif_getConstant((AlifUIntT)_c);
	}
	// The ImportError layout and the ustr check stay in C++: Rust asks, it does not mirror.
	AlifObject* alifRustC_excImportMsg(AlifObject* _o) {
		return ((AlifImportErrorObject*)_o)->msg;
	}
	int alifRustC_excUStrCheckExact(AlifObject* _o) {
		return ALIFUSTR_CHECKEXACT(_o) ? 1 : 0;
	}
	unsigned int alifRustC_excEmptyStrConstant(void) {
		return (unsigned int)ALIF_CONSTANT_EMPTY_STR;
	}
}
