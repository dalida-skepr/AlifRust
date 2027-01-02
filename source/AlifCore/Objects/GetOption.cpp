#include "alif.h"
#include "AlifCore_GetOption.h"

// هذا المتغير يحتوي الاحرف التي قد يتم إستخدامها في سطر الطرفية
#define SHORT_OPTS L"ص:مك:ن"

static const LongOption _longOpts_[] = {
	{L"", 1, 0},
	{L"help-all", 0, 1},
	{L"help-env", 0, 2},
	{L"", 0, 3},
	{nullptr, 0, -1},
};

/*
	هنا يتم عمل تحليل لسطر الطرفية
*/

AlifIntT _alifOSOptErr_ = 1;
AlifSizeT _alifOSOptInd_ = 1;
static const wchar_t* _optPtr_ = L"";
const wchar_t* _alifOSOptArg_ = nullptr;


void _alifOS_resetGetOpt(void) { // 52
	_alifOSOptErr_ = 1;
	_alifOSOptInd_ = 1;
	_alifOSOptArg_ = nullptr;
	_optPtr_ = L"";
}


extern "C" int32_t alifRustOS_getOpt(int64_t, const int32_t* const*, int32_t*);

AlifIntT _alifOS_getOpt(AlifSizeT _argc, wchar_t* const* _argv, AlifIntT* _longIndex) { // 60
	/* المنطق كله في رست (`rust-port/runtime/src/getopt.rs`)؛ الرسائل هنا بنفس حرفيات ++C. */
	return (AlifIntT)alifRustOS_getOpt((int64_t)_argc, (const int32_t* const*)_argv, (int32_t*)_longIndex);
}

/* --- جسور رست لـ`_alifOS_getOpt` (الحالة ملفّية هنا، فالملاذ في هذا الملف) --- */
extern "C" int64_t alifRustC_osOptInd(void) { return (int64_t)_alifOSOptInd_; }
extern "C" void alifRustC_osSetOptInd(int64_t _v) { _alifOSOptInd_ = (AlifSizeT)_v; }
extern "C" const wchar_t* alifRustC_osOptPtr(void) { return _optPtr_; }
extern "C" void alifRustC_osSetOptPtr(const wchar_t* _p) { _optPtr_ = _p; }
extern "C" void alifRustC_osSetOptArg(const wchar_t* _p) { _alifOSOptArg_ = _p; }
extern "C" const wchar_t* alifRustC_osShortOpts(void) { return SHORT_OPTS; }
extern "C" int alifRustC_osLongOpt(int32_t _i, const wchar_t** _name, int32_t* _hasArg, int32_t* _val) {
	const LongOption* o = &_longOpts_[_i];
	if (!o->name) {
		return 0;
	}
	*_name = o->name;
	*_hasArg = o->hasArg;
	*_val = o->val;
	return 1;
}
extern "C" int32_t alifRustC_osSpecialOpt(const wchar_t* _a) {
	if (wcscmp(_a, L"--نسخة") == 0) {
		return (int32_t)L'ن';
	}
	if (wcscmp(_a, L"--مساعدة") == 0) {
		return (int32_t)L'م';
	}
	// الأسماء اللاتينية المعتادة: أي حد جاي من لغة تانية بيكتب --help أولا.
	// نفس الخيار ونفس المخرج، فالانحراف لفظي لا سلوكي.
	if (wcscmp(_a, L"--help") == 0) {
		return (int32_t)L'م';
	}
	if (wcscmp(_a, L"--version") == 0) {
		return (int32_t)L'ن';
	}
	return 0;
}
extern "C" void alifRustC_osErrLong(void) { fprintf(stderr, "يتوقع وجود خيار طويل\n"); }
extern "C" void alifRustC_osErrUnknownLong(const wchar_t* _a) {
	fprintf(stderr, "خيار غير معروف %ls\n", _a);
}
extern "C" void alifRustC_osErrArgExpected(const wchar_t* _a) {
	fprintf(stderr, "يتوقع وجود وسيط للخيار %ls\n", _a);
}
extern "C" void alifRustC_osErrUnknownShort(wchar_t _c) {
	// `%wc` مش محدد تنسيق صالح في C: fwprintf كان بيطبع "%wc" حرفيًا في رسالة
	// «خيار غير معروف». الصح للحرف العريض `%lc`.
	fwprintf(stderr, L"خيار غير معروف: -%lc\n", _c);
}
