// عيب ١٥: عرض الحرف في التنسيق (%5c) يُنهي البرنامج بانهيار.
// البناء (من جذر الشجرة، بعد make release):
//   cd linuxBuild && c++ -std=c++20 -O1 -w $INC ../defects/d10_format_width_char.cpp \
//       $(find build/obj -name '*.o' | grep -v 'Alif/alif.o' | grep -v FreezeModule/FreezeModule.o \
//         | grep -v AlifCore/Objects/GetPath.o) -rdynamic -ldl -lpthread -lm -o /tmp/d10
// التشغيل: /tmp/d10   → SIGSEGV (139). وبإزالة العرض (%c) يعمل ويطبع A|.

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

	AlifObject* ok = alifUStr_fromFormat("%c|", 65);
	printf("بلا عرض: %s\n", ok ? "نجح" : "فشل");

	AlifObject* bad = alifUStr_fromFormat("%5c|", 65);
	printf("بعرض: %s\n", bad ? "نجح" : "فشل بلا انهيار");
	return 0;
}
