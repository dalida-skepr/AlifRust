// جدول حالات التنسيق: كل حالة تُنسَّق مرتين — مرة بمحرّك ++C ومرة بمحرّك رست —
// ويُقارن الناتج بايتًا ببايت في نفس التشغيل. انظر NOTES.md (عقد محرّك التنسيق).
#include "alif.h"
#include "AlifCore_UStrObject.h"
#include "UStrObject.h"
#include "AlifCore_LifeCycle.h"
#include "AlifCore_State.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_PathConfig.h"
#include <cstdio>
#include <cstring>

struct AlifFormatSpec { int conversion; int flags; int64_t width; int64_t precision; };
struct AlifFormatValue { int type; int64_t i; uint64_t u; double d; const void* p; void* o; };
// الحزمة تحمل مدخل الحلقة، ولا يُستدعى في هذا الجدول: يكفيه رمز موجود.
extern "C" void* alifEval_evalFrameDefault_cpp() { return nullptr; }

extern "C" int alifRustUStr_formatOne(void* writer, const AlifFormatSpec* spec, const AlifFormatValue* value);

static int idx = 0;
static int diffs = 0;

static void units(AlifObject* o, char* out, size_t outSize) {
	out[0] = 0;
	if (!o) { snprintf(out, outSize, "null"); return; }
	long long len = (long long)ALIFUSTR_GET_LENGTH(o);
	int kind = (int)ALIFUSTR_KIND(o);
	const void* d = ALIFUSTR_DATA(o);
	size_t used = (size_t)snprintf(out, outSize, "");
	for (long long i = 0; i < len and used + 5 < outSize; i++) {
		unsigned u = (kind == 1) ? ((const unsigned char*)d)[i] : (kind == 2) ? ((const unsigned short*)d)[i] : ((const unsigned int*)d)[i];
		if (u < 0x80) { out[used++] = (char)u; }
		else if (u < 0x800) { out[used++] = (char)(0xC0 | (u >> 6)); out[used++] = (char)(0x80 | (u & 0x3F)); }
		else if (u < 0x10000) { out[used++] = (char)(0xE0 | (u >> 12)); out[used++] = (char)(0x80 | ((u >> 6) & 0x3F)); out[used++] = (char)(0x80 | (u & 0x3F)); }
		else { out[used++] = (char)(0xF0 | (u >> 18)); out[used++] = (char)(0x80 | ((u >> 12) & 0x3F)); out[used++] = (char)(0x80 | ((u >> 6) & 0x3F)); out[used++] = (char)(0x80 | (u & 0x3F)); }
	}
	out[used] = 0;
}

static void both(const char* fmt, AlifObject* cpp, AlifFormatSpec spec, AlifFormatValue value) {
	char a[1024], b[1024];
	units(cpp, a, sizeof(a));
	AlifUStrWriter* w = alifUStrWriter_create(64);
	if (w == nullptr) { printf("%02d %-12s writer null\n", idx++, fmt); diffs++; return; }
	w->minLength += 100;
	w->overAllocate = 1;
	if (alifUStrWriter_prepareInternal(w, 256, 0xFFFF) < 0) { printf("%02d %-12s prepare failed\n", idx++, fmt); diffs++; return; }
	int rc = alifRustUStr_formatOne((void*)w, &spec, &value);
	AlifObject* rust = (rc == 0) ? _alifUStrWriter_finish(w) : nullptr;
	units(rust, b, sizeof(b));
	bool same = strcmp(a, b) == 0;
	if (!same) diffs++;
	printf("%02d %-12s %s\n", idx++, fmt, same ? "SAME" : "DIFF");
	if (!same) { printf("   cpp  %s\n   rust %s\n", a, b); }
}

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
	{
		AlifObject* cpp = alifUStr_fromFormat("%d", 42);
		AlifFormatSpec spec{ 'd', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 42; value.u = 42;
		both("%d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%d", -42);
		AlifFormatSpec spec{ 'd', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = -42; value.u = -42;
		both("%d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%i", 0);
		AlifFormatSpec spec{ 'i', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 0; value.u = 0;
		both("%i|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%u", 4294967295u);
		AlifFormatSpec spec{ 'u', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 4294967295u; value.u = 4294967295u;
		both("%u|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%o", 8);
		AlifFormatSpec spec{ 'o', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 8u; value.u = 8u;
		both("%o|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%x", 255);
		AlifFormatSpec spec{ 'x', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 255u; value.u = 255u;
		both("%x|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%X", 255);
		AlifFormatSpec spec{ 'X', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 255u; value.u = 255u;
		both("%X|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%#x", 255);
		AlifFormatSpec spec{ 'x', 4, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 255u; value.u = 255u;
		both("%#x|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%#o", 8);
		AlifFormatSpec spec{ 'o', 4, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 8u; value.u = 8u;
		both("%#o|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%5d", 42);
		AlifFormatSpec spec{ 'd', 0, 5, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 42; value.u = 42;
		both("%5d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%-5d", 42);
		AlifFormatSpec spec{ 'd', 1, 5, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 42; value.u = 42;
		both("%-5d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%05d", 42);
		AlifFormatSpec spec{ 'd', 2, 5, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 42; value.u = 42;
		both("%05d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%.3d", 7);
		AlifFormatSpec spec{ 'd', 0, -1, 3 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 7; value.u = 7;
		both("%.3d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%.0d", 0);
		AlifFormatSpec spec{ 'd', 0, -1, 0 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 0; value.u = 0;
		both("%.0d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%8.3d", 7);
		AlifFormatSpec spec{ 'd', 0, 8, 3 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 7; value.u = 7;
		both("%8.3d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%-8.3d", 7);
		AlifFormatSpec spec{ 'd', 1, 8, 3 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 7; value.u = 7;
		both("%-8.3d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%*d", 6, 42);
		AlifFormatSpec spec{ 'd', 0, 6, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 42; value.u = 42;
		both("%*d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%-*d", 6, 42);
		AlifFormatSpec spec{ 'd', 1, 6, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 42; value.u = 42;
		both("%-*d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%.*d", 3, 7);
		AlifFormatSpec spec{ 'd', 0, -1, 3 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 7; value.u = 7;
		both("%.*d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%zd", (long)123456);
		AlifFormatSpec spec{ 'd', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 4;
		value.i = (int64_t)123456; value.u = (int64_t)123456;
		both("%zd|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%lld", (long long)-7);
		AlifFormatSpec spec{ 'd', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 3;
		value.i = (int64_t)-7; value.u = (int64_t)-7;
		both("%lld|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%ld", (long)-7);
		AlifFormatSpec spec{ 'd', 0, -1, -1 };
		AlifFormatValue value{};
		value.type = 2;
		value.i = (int64_t)-7; value.u = (int64_t)-7;
		both("%ld|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%s", "abc");
		AlifFormatSpec spec{ 's', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 8; value.p = "abc";
		both("%s", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%5s", "abc");
		AlifFormatSpec spec{ 's', 0, 5, -1 };
		AlifFormatValue value{}; value.type = 8; value.p = "abc";
		both("%5s", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%-5s", "abc");
		AlifFormatSpec spec{ 's', 1, 5, -1 };
		AlifFormatValue value{}; value.type = 8; value.p = "abc";
		both("%-5s", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%.2s", "abc");
		AlifFormatSpec spec{ 's', 0, -1, 2 };
		AlifFormatValue value{}; value.type = 8; value.p = "abc";
		both("%.2s", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%s", "مرحبا");
		AlifFormatSpec spec{ 's', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 8; value.p = "مرحبا";
		both("%s-ar", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%c", 65);
		AlifFormatSpec spec{ 'c', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 1; value.i = 65;
		both("%c", cpp, spec, value);
	}
	{
		AlifObject* obj = alifUStr_fromString("نص");
		AlifObject* cpp = alifUStr_fromFormat("%U", obj);
		AlifFormatSpec spec{ 'U', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 10; value.o = (void*)obj;
		both("%U", cpp, spec, value);
	}
	{
		AlifObject* obj = alifUStr_fromString("42");
		AlifObject* cpp = alifUStr_fromFormat("%S", obj);
		AlifFormatSpec spec{ 'S', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 10; value.o = (void*)obj;
		both("%S", cpp, spec, value);
	}
	{
		AlifObject* obj = alifUStr_fromString("مرحبا");
		AlifObject* cpp = alifUStr_fromFormat("%S", obj);
		AlifFormatSpec spec{ 'S', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 10; value.o = (void*)obj;
		both("%S-ar", cpp, spec, value);
	}
	{
		void* p = (void*)0x1234abcdULL;
		AlifObject* cpp = alifUStr_fromFormat("%p", p);
		AlifFormatSpec spec{ 'p', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 11; value.p = p;
		both("%p", cpp, spec, value);
	}
	{
		void* p = nullptr;
		AlifObject* cpp = alifUStr_fromFormat("%p", p);
		AlifFormatSpec spec{ 'p', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 11; value.p = p;
		both("%p-null", cpp, spec, value);
	}
	{
		AlifObject* obj = alifUStr_fromString("نص");
		AlifObject* cpp = alifUStr_fromFormat("%V", obj, "x");
		AlifFormatSpec spec{ 'V', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 10; value.o = (void*)obj; value.p = "x";
		both("%V-obj", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%V", nullptr, "abc");
		AlifFormatSpec spec{ 'V', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 10; value.o = nullptr; value.p = "abc";
		both("%V-str", cpp, spec, value);
	}
	{
		const wchar_t* w = L"abc";
		AlifObject* cpp = alifUStr_fromFormat("%ls", w);
		AlifFormatSpec spec{ 's', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 9; value.p = (const void*)w;
		both("%ls", cpp, spec, value);
	}
	{
		const wchar_t* w = L"abc";
		AlifObject* cpp = alifUStr_fromFormat("%5ls", w);
		AlifFormatSpec spec{ 's', 0, 5, -1 };
		AlifFormatValue value{}; value.type = 9; value.p = (const void*)w;
		both("%5ls", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%-08d", 42);
		AlifFormatSpec spec{ 'd', 1 | 2, 8, -1 };
		AlifFormatValue value{}; value.type = 1; value.i = 42;
		both("%-08d", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%08.3d", 7);
		AlifFormatSpec spec{ 'd', 2, 8, 3 };
		AlifFormatValue value{}; value.type = 1; value.i = 7;
		both("%08.3d", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%#X", 255);
		AlifFormatSpec spec{ 'X', 4, -1, -1 };
		AlifFormatValue value{}; value.type = 1; value.u = 255;
		both("%#X", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%.5x", 255);
		AlifFormatSpec spec{ 'x', 0, -1, 5 };
		AlifFormatValue value{}; value.type = 1; value.u = 255;
		both("%.5x", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%o", 0);
		AlifFormatSpec spec{ 'o', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 1; value.u = 0;
		both("%o-0", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%x", 0);
		AlifFormatSpec spec{ 'x', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 1; value.u = 0;
		both("%x-0", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%5.2s", "abcdef");
		AlifFormatSpec spec{ 's', 0, 5, 2 };
		AlifFormatValue value{}; value.type = 8; value.p = "abcdef";
		both("%5.2s", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%-8s", "مرحبا");
		AlifFormatSpec spec{ 's', 1, 8, -1 };
		AlifFormatValue value{}; value.type = 8; value.p = "مرحبا";
		both("%-8s-ar", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%10.3s", "مرحبا");
		AlifFormatSpec spec{ 's', 0, 10, 3 };
		AlifFormatValue value{}; value.type = 8; value.p = "مرحبا";
		both("%10.3s-ar", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%d", (int)0x7fffffff);
		AlifFormatSpec spec{ 'd', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 1; value.i = 0x7fffffff;
		both("%d-max", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%lld", (long long)0x8000000000000000ULL);
		AlifFormatSpec spec{ 'd', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 3; value.i = (int64_t)0x8000000000000000ULL;
		both("%lld-min", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%.0x", 0);
		AlifFormatSpec spec{ 'x', 0, -1, 0 };
		AlifFormatValue value{}; value.type = 1; value.u = 0;
		both("%.0x-0", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%*d", -6, 42);
		AlifFormatSpec spec{ 'd', 1, 6, -1 };
		AlifFormatValue value{}; value.type = 1; value.i = 42;
		both("%*d-neg", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%*.*d", 8, 4, 7);
		AlifFormatSpec spec{ 'd', 0, 8, 4 };
		AlifFormatValue value{}; value.type = 1; value.i = 7;
		both("%*.*d", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%5.0d", 0);
		AlifFormatSpec spec{ 'd', 0, 5, 0 };
		AlifFormatValue value{}; value.type = 1; value.i = 0;
		both("%5.0d", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%20d", 123456789);
		AlifFormatSpec spec{ 'd', 0, 20, -1 };
		AlifFormatValue value{}; value.type = 1; value.i = 123456789;
		both("%20d", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%5s", "");
		AlifFormatSpec spec{ 's', 0, 5, -1 };
		AlifFormatValue value{}; value.type = 8; value.p = "";
		both("%5s-empty", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%c", 0x10FFFF);
		AlifFormatSpec spec{ 'c', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 1; value.i = 0x10FFFF;
		both("%c-max", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%c", 0x65E5);
		AlifFormatSpec spec{ 'c', 0, -1, -1 };
		AlifFormatValue value{}; value.type = 1; value.i = 0x65E5;
		both("%c-cjk", cpp, spec, value);
	}
	{
		AlifObject* obj = alifUStr_fromString("مرحبا");
		AlifObject* cpp = alifUStr_fromFormat("%.2U", obj);
		AlifFormatSpec spec{ 'U', 0, -1, 2 };
		AlifFormatValue value{}; value.type = 10; value.o = (void*)obj;
		both("%.2U", cpp, spec, value);
	}
	{
		AlifObject* obj = alifUStr_fromString("abc");
		AlifObject* cpp = alifUStr_fromFormat("%6U", obj);
		AlifFormatSpec spec{ 'U', 0, 6, -1 };
		AlifFormatValue value{}; value.type = 10; value.o = (void*)obj;
		both("%6U", cpp, spec, value);
	}
	printf("diffs=%d\n", diffs);
	return diffs == 0 ? 0 : 1;
}
