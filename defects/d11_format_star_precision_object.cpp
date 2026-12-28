// عيب ٢٤: دقة سالبة عبر * مع تحويل كائن نصي (%.*U) تُفسد الكومة وتُجهض البرنامج.
//
// الدقة السالبة من * تُخزَّن في uStr_fromFormatArg كقيمة -2 (علامة «دقة سالبة»)،
// وuStr_fromFormatWriteStr لا يعرف إلا -1 («بلا دقة»)، فيصير
//   length = ALIF_MIN(-2, طول_النص) = -2
// ثم يمرّر طولًا سالبًا إلى PREPARE وfastCopyCharacters وalifUStr_fill.
//
// البناء: المنسّق ++C لم يبق في الشجرة، فكائنُه يُبنى من الالتزام eb163a5b
// (آخر التزام يحمل uStr_fromFormatArg بجسم ++C)، ويُستبدل به كائن الشجرة.
//   cd /workspace/AlifRust
//   git show eb163a5b:source/AlifCore/Objects/UStrObject.cpp > /tmp/ref.cpp
//   c++ -std=c++20 -O2 -w $INC -I $SRC/AlifCore/Objects -c /tmp/ref.cpp -o /tmp/ref.o
//   cd linuxBuild
//   OBJS=$(find build/obj -name '*.o' | grep -v 'Alif/alif.o' | grep -v FreezeModule/FreezeModule.o \
//          | grep -v AlifCore/Objects/GetPath.o | grep -v 'obj/AlifCore/Objects/UStrObject.o')
//   c++ -std=c++20 -O1 -w $INC ../defects/d11_format_star_precision_object.cpp /tmp/ref.o $OBJS \
//       -Wl,--allow-multiple-definition -rdynamic -ldl -lpthread -lm -o /tmp/d11
// التشغيل: /tmp/d11
//   %. *s  → يطبع "نجح" بلا انهيار (والناتج نص فارغ)
//   %. *U  → SIGSEGV (139). بربط سابق للمسبار نفسه ظهر free(): invalid pointer ثم 134،
//            وكلاهما فساد كومة لا خروج خاطئ.
// والسلوك الصحيح في C: الدقة السالبة عبر * تعني «لا دقة»، أي النص كاملًا.

#include "alif.h"
#include "AlifCore_UStrObject.h"
#include "UStrObject.h"
#include "AlifCore_LifeCycle.h"
#include "AlifCore_State.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_PathConfig.h"
#include <cstdio>

int main() {
	char arg0[] = "alif";
	char* argv[] = { arg0, nullptr };
	_alifRuntime_initialize();
	alif_mainMemoryInit();
	AlifPreConfig preconfig{};
	alifPreConfig_initAlifConfig(&preconfig);
	AlifArgv args{};
	args.argc = 1; args.useBytesArgv = 1; args.bytesArgv = argv;
	_alif_preInitializeFromAlifArgv(&preconfig, &args);
	AlifConfig config{};
	alifConfig_initAlifConfig(&config);
	alifConfig_setBytesArgv(&config, 1, argv);
	alif_initFromConfig(&config);

	AlifObject* s = alifUStr_fromString("abc");
	if (s == nullptr) {
		printf("تعذّر إنشاء النص\n");
		return 1;
	}

	// بلا انهيار: الدقة السالبة على نص C تخرج نصًا فارغًا (وهو خلاف C أيضًا)
	AlifObject* a = alifUStr_fromFormat("%.*s|", -1, "abcdef");
	printf("دقة سالبة على %%s: %s\n", a ? "نجح" : "فشل");
	fflush(stdout);

	// هنا يقع الفساد
	AlifObject* b = alifUStr_fromFormat("%.*U|", -1, s);
	printf("دقة سالبة على %%U: %s\n", b ? "نجح" : "فشل");
	fflush(stdout);

	AlifObject* c = alifUStr_fromFormat("%.*ls|", -1, L"abc");
	printf("دقة سالبة على %%ls: %s\n", c ? "نجح" : "فشل");
	return 0;
}
