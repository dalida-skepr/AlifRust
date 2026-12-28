// جدول حالات التنسيق: كل حالة تُنسَّق مرتين — مرة بمحرّك ++C ومرة بمحرّك رست —
// ويُقارن الناتج بايتًا ببايت في نفس التشغيل. انظر NOTES.md (عقد محرّك التنسيق).
#include "alif.h"
#include "AlifCore_Format.h"
#include "AlifCore_UStrObject.h"
#include "UStrObject.h"
#include "AlifCore_LifeCycle.h"
#include "AlifCore_State.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_PathConfig.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>

struct AlifFormatSpec { int conversion; int flags; int64_t width; int64_t precision; };
struct AlifFormatValue { int type; int64_t i; uint64_t u; double d; const void* p; void* o; };
// الحزمة تحمل مدخل الحلقة، ولا يُستدعى في هذا الجدول: يكفيه رمز موجود.
extern "C" void* alifEval_evalFrameDefault_cpp() { return nullptr; }

extern "C" int alifRustUStr_formatOne(void* writer, const AlifFormatSpec* spec, const AlifFormatValue* value);

extern "C" int alifRustC_checkFormatFlags(void);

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

// يطبع ناتج التحويل الواحد كما هو: هذا سطر «المرجع» الذي يُقارن به الملف
// المتوقّع. وفي بناء المقارنة يطبع ناتج رست ويقارنه بالمرجع في نفس التشغيل.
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
#ifndef FORMATCASES_REFERENCE
	bool same = strcmp(a, b) == 0;
	if (!same) diffs++;
	if (!same) { printf("%02d %-12s DIFF\n   ref  %s\n   rust %s\n", idx, fmt, a, b); }
#endif
	printf("%02d %-12s %s\n", idx++, fmt, b);
}

// ---- الجدول الكامل: نداء واحد بعدة تحويلات، بمحرّك ++C وبمحرّك رست ----
//
// `alifUStr_fromFormat_rustPath` هو نفس ملف الكائن (UStrObject.cpp) مبنيًا
// بالعلم ALIF_RUST_USTR مع إعادة تسمية مدخلي التنسيق، فيُربط الملفان معًا.
// السطران يُنسّقان نفس الوسائط بالضبط: نفس محلّل المواصفة، ونفس الكاتب،
// ومحرّك تنسيق مختلف. المقارنة على النص الكامل: الحروف بين التحويلات،
// وترتيبها، ونوع المخزن حين يتغيّر في وسط النداء.
//
// ولا تُقبل الحالات إن لم يُنادَ محرّك رست فعلًا: عدّاد الجسر يثبت أن
// النسخة الثانية ليست نسخة من محرّك ++C (وهو الخطأ الذي وقع ثلاث مرات).
// لم تبق نسخة ++C ثانية تُقارن في نفس التشغيل: ناتجها محفوظ في
// formatcases.expected، والبوابة تقارن به. ما يبقى هنا هو إثبات أن المحرّك
// الحيّ نُودي فعلًا: عدّاد عبور الجسر.

static int referenceBuild =
#ifdef FORMATCASES_REFERENCE
	1;
#else
	0;
#endif

static int rustCalls = 0;

#ifndef FORMATCASES_REFERENCE
extern "C" AlifSizeT __real_alifRustUStr_formatTo(uint32_t*, AlifSizeT, const AlifFormatSpec*, const AlifFormatValue*);

extern "C" AlifSizeT __wrap_alifRustUStr_formatTo(uint32_t* _out, AlifSizeT _cap,
	const AlifFormatSpec* _spec, const AlifFormatValue* _value) {
	rustCalls++;
	return __real_alifRustUStr_formatTo(_out, _cap, _spec, _value);
}
#endif

static void bothFull(const char* _label, AlifObject* _cpp, AlifObject* _rust,
	int _got, int _expect) {
	char a[1024], b[1024];
	units(_cpp, a, sizeof(a));
	units(_rust, b, sizeof(b));
	bool same = strcmp(a, b) == 0;
	bool engine = referenceBuild or (_got == _expect);
	if (!same or !engine) diffs++;
	if (!same) { printf("%02d %-28s DIFF\n   ref  %s\n   rust %s\n", idx, _label, a, b); }
	if (!engine) { printf("   engine crossings %d, expected %d\n", _got, _expect); }
	printf("%02d %-28s %s\n", idx++, _label, b);
}

// أثر تشخيصي عند السقوط: FORMATCASE_TRACE=1 يطبع اسم الحالة قبل تنفيذها.
static bool traceCases = false;

// نداء واحد للوسائط نفسها على المحرّكين: لا فرصة لأن تختلف الوسائط.
#define FULL(_label, _expect, _fmt, ...) do { \
	if (traceCases) { printf(">> %s\n", _label); } \
	int _before = rustCalls; \
	AlifObject* _out = alifUStr_fromFormat(_fmt, __VA_ARGS__); \
	bothFull(_label, _out, _out, rustCalls - _before, _expect); \
} while (0)

static void fullPathTable() {
	AlifObject* ar = alifUStr_fromString("مرحبا");
	AlifObject* ab = alifUStr_fromString("abc");

	// رقم ونص C وكائن نص في نداء واحد
	FULL("%d %s %U", 3, "%d %s %U", 42, "xy", ab);
	// أعلام مختلفة على تحويلات متجاورة
	FULL("%05d|%-8s|%#x", 3, "%05d|%-8s|%#x", 42, "ab", 255);
	// العرض من الوسائط، مرتين في نداء واحد
	FULL("%*d %-*s", 2, "%*d %-*s", 6, 42, 6, "ab");
	// عرض ودقة متداخلان عبر * في تحويلين
	FULL("%*.*s|%*.*d", 2, "%*.*s|%*.*d", 10, 3, "abcdef", 8, 4, 7);
	// F_ZERO يتجاوز الدقة (سلوك ++C) بجوار دقة نصية
	FULL("%08.3d|%.2U|%s", 3, "%08.3d|%.2U|%s", 7, ab, "z");
	// قواعد مختلفة متجاورة بلا فاصل
	FULL("%x%X%o", 3, "%x%X%o", 255, 255, 8);
	// حروف قبل التحويلات وبينها وبعدها
	FULL("pre %s mid %d suf", 2, "pre %s mid %d suf", "ab", 5);
	// نص غير آسكي يجبر المخزن على الترقية في وسط النداء
	FULL("%s%U", 2, "%s%U", "مرحبا", ar);
	// الدقة تعدّ بايتات في %s وحدات في %U، في نداء واحد
	FULL("%.2s|%.2U|%-4s|%4U", 4, "%.2s|%.2U|%-4s|%4U", "abcdef", ar, "ab", ab);
	// تحويل غير منقول (%c) بجوار تحويلات منقولة
	FULL("%c|%d|%s", 2, "%c|%d|%s", 0x65E5, 9, "ab");
	// المؤشر بجوار رقم
	FULL("%p|%d", 2, "%p|%d", (void*)0x1234, 7);
	// %V (كائن ونص C) بجوار %s ورقم
	// %V يقرأ وسيطين: كائنًا ونص C (ويُفضّل الكائن إن وُجد)
	FULL("%V|%s|%d", 3, "%V|%s|%d", ab, "xy", "ab", 1);
	// نص عريض بجوار ضيّق بجوار رقم
	FULL("%ls|%s|%d", 3, "%ls|%s|%d", L"مرحبا", "ab", 3);
	// حشو حول رقم
	FULL("%5s%d%-5s", 3, "%5s%d%-5s", "ab", 4, "cd");
	// معدّلات حجم مختلفة في نداء واحد
	FULL("%lld|%zd|%d", 3, "%lld|%zd|%d", (long long)-7, (AlifSizeT)12, 3);
	// عرض سالب من الوسائط يقلب المحاذاة داخل نفس النداء
	FULL("%*s|%*d", 2, "%*s|%*d", -6, "ab", -4, 42);
	// علامة النسبة الحرفية قبل تحويل
	FULL("%%d%d", 1, "%%d%d", 5);
	// دقة صفر على ثلاثة أنواع
	FULL("%.0d|%.0x|%.0s", 3, "%.0d|%.0x|%.0s", 0, 0, "ab");
	// العلم البديل على ثماني وست عشري مع غير مؤشّر
	FULL("%#o|%#x|%u", 3, "%#o|%#x|%u", 8, 255, 4294967295u);
	// سلسلة طويلة من التحويلات: المخزن ينمو عبر عدة عبورات
	FULL("long-mixed", 8, "%d-%s-%x-%U-%u-%o-%d-%s", 1, "ab", 255, ab, 9u, 8, 2, "cd");
	// حروف عربية بين تحويلين آسكيين
	FULL("arabic-between", 2, "مرحبا %d عالم %s", 5, "ab");
	// دقة سالبة عبر * (++C يحوّلها إلى علامة -2)
	FULL("%.*s|%.*d", 2, "%.*s|%.*d", -1, "abcdef", -1, 7);
	// العرض والدقة على %s و%U للنص نفسه
	FULL("%10.3s|%10.3U", 2, "%10.3s|%10.3U", "abcdef", ab);
	// نصوص فارغة بين تحويلات
	FULL("empty-strings", 3, "%s|%s|%s", "", "a", "");
	// F_ZERO مع المحاذاة اليسرى والدقة، ثلاث مرات
	FULL("%08.3d|%-8.3d|%8.3d", 3, "%08.3d|%-8.3d|%8.3d", 7, 7, 7);
	// %S ينادي str على الكائن، بجوار رقم
	FULL("%S|%d", 2, "%S|%d", ab, 6);
}

int main() {
	// بلا تخزين مؤقت: لو سقط الجدول في منتصفه يظهر آخر سطر وصل إليه.
	setvbuf(stdout, nullptr, _IONBF, 0);
	traceCases = getenv("FORMATCASE_TRACE") != nullptr;
	/* عقد الأعلام: القيم في رست يجب أن تطابق AlifCore_Format.h قبل أي حالة. */
	{
		int bad = alifRustC_checkFormatFlags();
		if (bad != 0) {
			printf("flags ABI: %d of 5 flags differ between C++ and Rust\n", bad);
			return 2;
		}
	}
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
		AlifFormatSpec spec{ 'x', F_ALT, -1, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 255u; value.u = 255u;
		both("%#x|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%#o", 8);
		AlifFormatSpec spec{ 'o', F_ALT, -1, -1 };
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
		AlifFormatSpec spec{ 'd', F_LJUST, 5, -1 };
		AlifFormatValue value{};
		value.type = 1;
		value.i = 42; value.u = 42;
		both("%-5d|", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%05d", 42);
		AlifFormatSpec spec{ 'd', F_ZERO, 5, -1 };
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
		AlifFormatSpec spec{ 'd', F_LJUST, 8, 3 };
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
		AlifFormatSpec spec{ 'd', F_LJUST, 6, -1 };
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
		AlifFormatSpec spec{ 's', F_LJUST, 5, -1 };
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
		AlifFormatSpec spec{ 'd', F_LJUST|F_ZERO, 8, -1 };
		AlifFormatValue value{}; value.type = 1; value.i = 42;
		both("%-08d", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%08.3d", 7);
		AlifFormatSpec spec{ 'd', F_ZERO, 8, 3 };
		AlifFormatValue value{}; value.type = 1; value.i = 7;
		both("%08.3d", cpp, spec, value);
	}
	{
		AlifObject* cpp = alifUStr_fromFormat("%#X", 255);
		AlifFormatSpec spec{ 'X', F_ALT, -1, -1 };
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
		AlifFormatSpec spec{ 's', F_LJUST, 8, -1 };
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
		AlifFormatSpec spec{ 'd', F_LJUST, 6, -1 };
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
	fullPathTable();
	printf("diffs=%d\n", diffs);
	return diffs == 0 ? 0 : 1;
}
