// مُقارن حقول التكوين: يُبنى مرّة مع المسار ++C ومرّة مع مسار رست، ويجب أن
// يطبع السطر نفسه في الحالتين. يقارن **نوع** القيمة لا قيمتها فقط، لأن `عدم`
// مقابل قائمة فارغة فرق يمرّ صامتًا ثم يظهر لاحقًا كخطأ استيراد.
//
// يُشغَّل من مجلد ليس جذر المستودع، وبسكربت ذي مسار نسبي (انظر scripts/check-config.sh).

#include "alif.h"

#include "InitConfig.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_Memory.h"
#include "AlifCore_Runtime.h"
#include "AlifDebug.h"
#include "AlifCore_PathConfig.h"

#include <cstdio>
#include <cstring>
#include <cwchar>

// غير معلنة في ترويسة عامة، لكنها غير ساكنة في InitConfig.cpp.
extern void _alifConfig_initCompatConfig(AlifConfig*);

static int failures = 0;

static const char* wideType(const wchar_t* _value) {
	if (_value == nullptr) {
		return "عدم";
	}
	if (_value[0] == L'\0') {
		return "نص_فارغ";
	}
	return "نص";
}

static void checkWide(const char* _field, const wchar_t* _actual, const char* _expected) {
	const char* actualType = wideType(_actual);
	if (strcmp(actualType, _expected) == 0) {
		return;
	}
	printf("FAIL: field=%s expected=%s actual=%s\n", _field, _expected, actualType);
	if (_actual != nullptr) {
		printf("      actual value: %ls\n", _actual);
	}
	failures++;
}

static void checkType(const char* _field, const AlifStatus& _status, AlifIntT _expected) {
	if ((AlifIntT)_status.type == _expected) {
		return;
	}
	printf("FAIL: field=%s.type expected=%lld actual=%lld\n",
		_field, (long long)_expected, (long long)_status.type);
	failures++;
}

static void checkText(const char* _field, const char* _actual, const char* _expected) {
	const char* actual = (_actual == nullptr) ? "<null>" : _actual;
	if (strcmp(actual, _expected) == 0) {
		return;
	}
	printf("FAIL: field=%s expected=%s actual=%s\n", _field, _expected, actual);
	failures++;
}

static void checkWideText(const char* _field, const wchar_t* _actual, const wchar_t* _expected) {
	if (_actual != nullptr and wcscmp(_actual, _expected) == 0) {
		return;
	}
	printf("FAIL: field=%s expected=%ls actual=%ls\n",
		_field, _expected, _actual == nullptr ? L"<null>" : _actual);
	failures++;
}

static void checkInt(const char* _field, AlifIntT _actual, AlifIntT _expected) {
	if (_actual == _expected) {
		return;
	}
	printf("FAIL: field=%s expected=%lld actual=%lld\n",
		_field, (long long)_expected, (long long)_actual);
	failures++;
}

static void checkList(const char* _field, const AlifWStringList* _list, const char* _expected) {
	const char* actualType = (_list->items == nullptr and _list->length == 0)
		? "عدم"
		: (_list->length == 0 ? "قائمة_فارغة" : "قائمة");
	if (strcmp(actualType, _expected) == 0) {
		return;
	}
	printf("FAIL: field=%s expected=%s actual=%s (length=%lld)\n",
		_field, _expected, actualType, (long long)_list->length);
	failures++;
}

int main(void) {
	// نفس ترتيب alif.cpp: وقت التشغيل، ثم الذاكرة العامة، ثم الإعداد المسبق.
	AlifStatus init = _alifRuntime_initialize();
	if (ALIFSTATUS_EXCEPTION(init)) {
		printf("FAIL: _alifRuntime_initialize returned a non-OK status\n");
		return 1;
	}
	if (alif_mainMemoryInit() < 1) {
		printf("FAIL: alif_mainMemoryInit failed\n");
		return 1;
	}

	AlifPreConfig preconfig{};
	alifPreConfig_initAlifConfig(&preconfig);

	AlifConfig config{};
	alifConfig_initAlifConfig(&config);

	wchar_t name[] = L"alif";
	wchar_t* argv[1] = { name };
	AlifStatus status = alifConfig_setArgv(&config, 1, argv);
	if (ALIFSTATUS_EXCEPTION(status)) {
		printf("FAIL: alifConfig_setArgv returned a non-OK status\n");
		return 1;
	}

	// بلا حساب مسارات: القيم الأربعة تُقرأ من البيئة وحدها، وحساب المسارات
	// يحتاج مُفسِّرًا كاملًا وهذا خارج نطاق هذا المُقارن.
	status = _alifConfig_read(&config, 0);
	if (ALIFSTATUS_EXCEPTION(status)) {
		printf("FAIL: _alifConfig_read returned a non-OK status\n");
		return 1;
	}

	// المسارات الأربعة التي تأتي من البيئة: لا شيء منها مضبوط في هذا التشغيل.
	checkWide("programName", config.programName, "عدم");
	checkWide("alifPathEnv", config.alifPathEnv, "عدم");
	checkWide("home", config.home, "عدم");
	checkWide("platLibDir", config.platLibDir, "عدم");

	// مخرجات المسارات: لم تُحسب هنا، فيجب أن تكون عدم لا قائمة فارغة.
	checkList("moduleSearchPaths", &config.moduleSearchPaths, "عدم");

	// المسار العام (نتيجة GetPath) يجب أن يكون بلا قيمة أيضًا.
	checkWide("moduleSearchPath", _alifPathConfig_getGlobalModuleSearchPath(), "عدم");

	// أثر `_alifConfig_read` نفسه: يجب أن يكون قد نسخ argv إلى origArgv.
	checkList("origArgv", &config.origArgv, "قائمة");
	if (config.origArgv.length == 1 and config.origArgv.items != nullptr) {
		if (wcscmp(config.origArgv.items[0], L"alif") != 0) {
			printf("FAIL: field=origArgv[0] expected=alif actual=%ls\n", config.origArgv.items[0]);
			failures++;
		}
	}
	else if (config.origArgv.length != 1) {
		printf("FAIL: field=origArgv.length expected=1 actual=%lld\n",
			(long long)config.origArgv.length);
		failures++;
	}

	// ---- ما تضبطه config_getGlobalVars ----
	// لا يكفي أن نعرف أن الدالة موجودة: نضبط المتغيرات العامة التي تقرأها،
	// ثم نتأكد أن التكوين أخذها. حذف النداء من المسار المنقول يُسقط هذا الفحص،
	// فيصبح للكود المنتج اختبار يسقط عند حذفه.
	AlifIntT savedVerbose = _alifVerboseFlag_;
	AlifIntT savedOptimize = _alifOptimizeFlag_;
	AlifIntT savedNoSite = _alifNoSiteFlag_;
	_alifVerboseFlag_ = 1;
	_alifOptimizeFlag_ = 2;
	_alifNoSiteFlag_ = 1;

	AlifConfig compat{};
	_alifConfig_initCompatConfig(&compat);
	AlifStatus compatStatus = alifConfig_setArgv(&compat, 1, argv);
	if (ALIFSTATUS_EXCEPTION(compatStatus)) {
		printf("FAIL: alifConfig_setArgv (compat) returned a non-OK status\n");
		return 1;
	}
	compatStatus = _alifConfig_read(&compat, 0);
	if (ALIFSTATUS_EXCEPTION(compatStatus)) {
		printf("FAIL: _alifConfig_read (compat) returned a non-OK status\n");
		return 1;
	}

	printf("globals: verbose=%d optimizationLevel=%d siteImport=%d\n",
		(int)compat.verbose, (int)compat.optimizationLevel, (int)compat.siteImport);

	checkInt("verbose", compat.verbose, 1);
	checkInt("optimizationLevel", compat.optimizationLevel, 2);
	// siteImport مقلوب: _alifNoSiteFlag_ = 1 يعني siteImport = 0
	checkInt("siteImport", compat.siteImport, 0);

	_alifVerboseFlag_ = savedVerbose;
	_alifOptimizeFlag_ = savedOptimize;
	_alifNoSiteFlag_ = savedNoSite;


	// ---- دوالّ الحالة ----
	{
		AlifStatus ok = alifStatus_ok();
		checkType("alifStatus_ok", ok, 0);
		if (alifStatus_exception(ok) != 0) {
			printf("FAIL: field=alifStatus_exception(ok) expected=0 actual=%lld\n",
				(long long)alifStatus_exception(ok));
			failures++;
		}

		AlifStatus err = alifStatus_error("رسالة_اختبار");
		checkType("alifStatus_error", err, 1);
		// المرجع لا يضبط func: alifStatus_error يبني type وerrMsg فقط،
		// وALIFSTATUS_ERR (الذي يضبط __func__) ليس ما تستعمله.
		if (err.func != nullptr) {
			printf("FAIL: field=alifStatus_error.func expected=<null> actual=%s\n", err.func);
			failures++;
		}
		checkText("alifStatus_error.errMsg", err.errMsg, "رسالة_اختبار");
		if (alifStatus_exception(err) == 0) {
			printf("FAIL: field=alifStatus_exception(error) expected=1 actual=0\n");
			failures++;
		}

		AlifStatus nomem = alifStatus_noMemory();
		checkType("alifStatus_noMemory", nomem, 1);
		checkText("alifStatus_noMemory.errMsg", nomem.errMsg, "لم يتمكن من الحجز في الذاكرة");

		AlifStatus exitStatus = alifStatus_exit(7);
		checkType("alifStatus_exit", exitStatus, 2);
		checkInt("alifStatus_exit.exitcode", exitStatus.exitcode, 7);
	}

	// ---- قائمة النصوص ----
	{
		AlifWStringList list = ALIFWIDESTRINGLIST_INIT;
		alifWStringList_append(&list, L"a");
		alifWStringList_append(&list, L"b");
		checkInt("append.length", list.length, 2);
		if (list.length > 0) {
			checkWideText("append[0]", list.items[0], L"a");
		}

		alifWStringList_insert(&list, 0, L"z");
		checkInt("insert.length", list.length, 3);
		if (list.length > 1) {
			checkWideText("insert[0]", list.items[0], L"z");
			checkWideText("insert[1]", list.items[1], L"a");
		}

		AlifWStringList other = ALIFWIDESTRINGLIST_INIT;
		alifWStringList_append(&other, L"c");
		_alifWStringList_extend(&list, &other);
		checkInt("extend.length", list.length, 4);
		if (list.length > 3) {
			checkWideText("extend[3]", list.items[3], L"c");
		}

		_alifWStringList_copy(&other, &list);
		checkInt("copy.length", other.length, 4);
		if (other.length > 3) {
			checkWideText("copy[3]", other.items[3], L"c");
		}

		_alifWStringList_clear(&list);
		checkInt("clear.length", list.length, 0);
		if (list.items != nullptr) {
			printf("FAIL: field=clear.items expected=<null> actual=<not null>\n");
			failures++;
		}
		_alifWStringList_clear(&other);
	}

	if (failures != 0) {
		printf("config: FAILED (%d)\n", failures);
		return 1;
	}
	printf("config: OK (6 fields, all عدم; origArgv; globals; status ok/error/noMemory/exit; wstrlist append/insert/extend/copy/clear)\n");
	return 0;
}
