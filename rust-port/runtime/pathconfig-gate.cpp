// بوابة PathConfig: تقارن المسار المحسوب من النسختين، بايتًا ببايت، على إقلاع
// حقيقي لا على إعداد صناعي - فالمسار يُحسب من AlifConfig الحقيقي في alif.cpp.
//
// المسار ليس تفصيلًا: فاصل زائد أو مسار نسبي بدل مطلق يكسر البحث عن الوحدات
// لاحقًا، ولا يظهر ذلك في «البرنامج يعمل». يُربط بالثنائي الحقيقي بـ
// -Wl,--wrap على alifEval_initGIL، فلا تُعدَّل الشيفرة المُختبَرة.
#include "alif.h"

#include "AlifCore_Eval.h"
#include "AlifCore_PathConfig.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_Thread.h"

#include <cstdio>

extern "C" const wchar_t* _alifPathConfig_getCalculatedPath(void);

// نقطة القياس بعد updateGlobal: alif.cpp ينادي updateGlobal ثم computeSysPath0،
// فالتغليف على الثانية يضمن أن المسار حُسب فعلًا. التغليف على alifEval_initGIL
// يقيس قبل ذلك، ويعطي nullptr من الجهتين - وهي مقارنة صحيحة ولا تعني شيئًا.
extern "C" AlifIntT sysPathReal(const AlifWStringList*, AlifObject**)
	__asm__("__real__Z31_alifPathConfig_computeSysPath0PK15AlifWStringListPP10AlifObject");

extern "C" AlifIntT sysPathWrap(const AlifWStringList*, AlifObject**)
	__asm__("__wrap__Z31_alifPathConfig_computeSysPath0PK15AlifWStringListPP10AlifObject");

extern "C" AlifIntT sysPathWrap(const AlifWStringList* _argv, AlifObject** _path0P) {
	AlifIntT res = sysPathReal(_argv, _path0P);

	static AlifIntT done = 0;
	if (done) {
		return res;
	}
	done = 1;

	const wchar_t* computed = _alifPathConfig_getCalculatedPath();
	const wchar_t* global = _alifPathConfig_getGlobalModuleSearchPath();

	fprintf(stdout, "PATHCONFIG: computed=[%ls]\n", computed ? computed : L"<null>");
	fprintf(stdout, "PATHCONFIG: global=[%ls]\n", global ? global : L"<null>");

	// readGlobal: إعداد فارغ يُملأ من الحالة، وإعداد غير فارغ لا يُمَس.
	AlifConfig fresh{};
	AlifConfig untouched{};
	untouched.prefix = (wchar_t*)L"/already/set";
	AlifStatus s1 = _alifPathConfig_readGlobal(&fresh);
	AlifStatus s2 = _alifPathConfig_readGlobal(&untouched);
	fprintf(stdout, "PATHCONFIG: readGlobal rc=%d,%d prefix=[%ls] exec=[%ls] program=[%ls] keep=[%ls] isBuild=%d\n",
		(int)ALIFSTATUS_EXCEPTION(s1), (int)ALIFSTATUS_EXCEPTION(s2),
		fresh.prefix ? fresh.prefix : L"<null>",
		fresh.executable ? fresh.executable : L"<null>",
		fresh.programName ? fresh.programName : L"<null>",
		untouched.prefix ? untouched.prefix : L"<null>",
		(int)fresh.isAlifBuild);
	return res;
}
