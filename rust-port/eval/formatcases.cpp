#include "alif.h"
#include "AlifCore_UStrObject.h"
#include "UStrObject.h"
#include "AlifCore_LifeCycle.h"
#include "AlifCore_State.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_PathConfig.h"
#include <cstdio>

static int idx = 0;

static void dump(const char* fmt, AlifObject* o) {
	printf("%02d %-14s", idx++, fmt);
	if (o == nullptr) { printf(" null\n"); return; }
	long long len = (long long)ALIFUSTR_GET_LENGTH(o);
	int kind = (int)ALIFUSTR_KIND(o);
	printf(" len=%lld kind=%d max=%u units=", len, kind, (unsigned)ALIFUSTR_MAX_CHAR_VALUE(o));
	const void* d = ALIFUSTR_DATA(o);
	for (long long i = 0; i < len; i++) {
		unsigned u = (kind == 1) ? ((const unsigned char*)d)[i] : (kind == 2) ? ((const unsigned short*)d)[i] : ((const unsigned int*)d)[i];
		printf("%04x", u);
	}
	printf("\n"); fflush(stdout);
}

#define CASE(fmtlit, ...) dump(fmtlit, alifUStr_fromFormat(fmtlit, __VA_ARGS__))
#define CASE0(fmtlit) dump(fmtlit, alifUStr_fromFormat(fmtlit))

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
	CASE("%d|", 42);
	CASE("%d|", -42);
	CASE("%i|", 0);
	CASE("%u|", 4294967295u);
	CASE("%o|", 8);
	CASE("%x|", 255);
	CASE("%X|", 255);
	CASE("%#x|", 255);
	CASE("%#o|", 8);
	CASE("%5d|", 42);
	CASE("%-5d|", 42);
	CASE("%05d|", 42);
	CASE("%.3d|", 7);
	CASE("%.0d|", 0);
	CASE("%8.3d|", 7);
	CASE("%-8.3d|", 7);
	CASE("%*d|", 6, 42);
	CASE("%-*d|", 6, 42);
	CASE("%.*d|", 3, 7);
	CASE("%zd|", (long)123456);
	CASE("%lld|", (long long)-7);
	CASE("%ld|", (long)-7);
	CASE("%c|", 65);
	/* %5c مع العرض: ينهار في ++C — العيب مسجَّل في defects/ ولا يُختبَر هنا. */
	CASE("%s|", "abc");
	CASE("%5s|", "abc");
	CASE("%-5s|", "abc");
	CASE("%.2s|", "abc");
	CASE("%U|", alifUStr_fromString("نص"));
	CASE0("%%|");
	CASE("a%db%sc|", 1, "x");
	CASE("%d %d %d|", 1, 2, 3);
	return 0;
}
