// تعريف وحدة الوقت: نوع struct_time، وجدول الدوال، ووصف الوحدة، والجسور
// إلى مكتبة النظام (struct tm، والنوم، وفك الوسائط المتغيّرة).
// المنطق كله في modules/src/time.rs.

#include "alif.h"

#include "AlifCore_ModuleObject.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_Time.h"

#include <cerrno>
#include <ctime>
#include <cstring>

extern "C" {

AlifObject* alifRustTime_time(AlifObject*, AlifObject*);
AlifObject* alifRustTime_sleep(AlifObject*, AlifObject*);
AlifObject* alifRustTime_localtime(AlifObject*, AlifObject*);
AlifObject* alifRustTime_asctime(AlifObject*, AlifObject*);
AlifIntT alifRustTime_exec(AlifObject*);

} // end extern "C" - anything below declares its own linkage

class RustTimeState {
public:
	AlifTypeObject* structTimeType{};
};

static AlifStructSequenceField _alifRustStructTimeFields_[] = {
	{"السنة", "year, for example, 1993"},
	{"الشهر", "month of year, range [1, 12]"},
	{"اليوم", "day of month, range [1, 31]"},
	{"الساعة", "hours, range [0, 23]"},
	{"الدقيقة", "minutes, range [0, 59]"},
	{"الثانية", "seconds, range [0, 61])"},
	{"اليوم_من_الاسبوع", "day of week, range [0, 6], Monday is 0"},
	{"اليو_من_السنة", "day of year, range [1, 366]"},
	{"النظام_الصيفي", "1 if summer time is in effect, 0 if not, and -1 if unknown"},
	{"tm_zone", "abbreviation of timezone name"},
	{"tm_gmtoff", "offset from UTC in seconds"},
	{0}
};

static AlifStructSequenceDesc _alifRustStructTimeDesc_ = {
	"time.struct_time",
	"",
	_alifRustStructTimeFields_,
	9,
};

static AlifMethodDef _alifRustTimeMethods_[] = {
	{"الان", ALIF_CPPFUNCTION_CAST(alifRustTime_time), METHOD_NOARGS},
	{"غفوة", ALIF_CPPFUNCTION_CAST(alifRustTime_sleep), METHOD_O},
	{"وقت", ALIF_CPPFUNCTION_CAST(alifRustTime_localtime), METHOD_VARARGS},
	{"منسق", ALIF_CPPFUNCTION_CAST(alifRustTime_asctime), METHOD_VARARGS},
	{nullptr, nullptr}
};

static AlifModuleDefSlot _alifRustTimeSlots_[] = {
	{ALIF_MOD_EXEC, (void*)alifRustTime_exec},
	{ALIF_MOD_MULTIPLE_INTERPRETERS, ALIF_MOD_PER_INTERPRETER_GIL_SUPPORTED},
	{ALIF_MOD_GIL, ALIF_MOD_GIL_NOT_USED},
	{0, nullptr}
};

static AlifModuleDef _alifRustTimeModule_ = {
	.base = ALIFMODULEDEF_HEAD_INIT,
	.name = "الوقت",
	.size = sizeof(RustTimeState),
	.methods = _alifRustTimeMethods_,
	.slots = _alifRustTimeSlots_,
};

extern "C" {

/* ---- الأعداد والنوم ---- */

double alifRustC_secondsDouble(int64_t _t) {
	return alifTime_asSecondsDouble((AlifTimeT)_t);
}

int alifRustC_fromSecondsObject(AlifObject* _o, int64_t* _out) {
	AlifTimeT t{};
	if (_alifTime_fromSecondsObject(&t, _o, AlifTimeRoundT::AlifTime_Round_TIMEOUT)) {
		return 1;
	}
	*_out = (int64_t)t;
	return 0;
}

int alifRustC_asTimeSpec(int64_t _t, int64_t* _sec, int64_t* _nsec) {
	struct timespec spec{};
	if (_alifTime_asTimeSpec((AlifTimeT)_t, &spec) < 0) {
		return -1;
	}
	*_sec = (int64_t)spec.tv_sec;
	*_nsec = (int64_t)spec.tv_nsec;
	return 0;
}

/* نداء نوم واحد بمهلة مطلقة، مع تحرير القفل العام حوله كما في ++C */
int alifRustC_clockNanosleepAbs(int64_t _sec, int64_t _nsec) {
	struct timespec spec{};
	spec.tv_sec = (time_t)_sec;
	spec.tv_nsec = (long)_nsec;
	AlifIntT ret{};
	ALIF_BEGIN_ALLOW_THREADS
	ret = clock_nanosleep(CLOCK_MONOTONIC, TIMER_ABSTIME, &spec, nullptr);
	ALIF_END_ALLOW_THREADS
	if (ret == 0) {
		return 0;
	}
	return (int)ret;
}

int alifRustC_eintr(void) {
	return EINTR;
}

/* ---- فك وسائط الوقت ---- */

int alifRustC_parseTimeTArg(AlifObject* _args, int64_t* _out) {
	AlifObject* ot = nullptr;
	time_t when{};
	if (!alifArg_parseTuple(_args, "|O:localtime", &ot)) {
		return 0;
	}
	if (ot == nullptr or ot == ALIF_NONE) {
		when = time(nullptr);
	}
	else if (_alifTime_objectToTimeT(ot, &when, AlifTimeRoundT::AlifTime_Round_FLOOR) == -1) {
		return 0;
	}
	*_out = (int64_t)when;
	return 1;
}

int alifRustC_localtime(int64_t _when, void* _tm) {
	return _alifTime_localtime((time_t)_when, (struct tm*)_tm) == 0 ? 0 : -1;
}

int alifRustC_unpackOneArg(AlifObject* _args, const char* _name, AlifObject** _out) {
	AlifObject* tup = nullptr;
	if (!alifArg_unpackTuple(_args, _name, 0, 1, &tup)) {
		return 0;
	}
	*_out = tup;
	return 1;
}

int alifRustC_unpackTmFields(AlifObject* _args, int32_t* _out, int _withMessage) {
	AlifIntT y = 0, mon = 0, mday = 0, hour = 0, min = 0, sec = 0, wday = 0, yday = 0, isdst = 0;
	int ok;
	if (_withMessage) {
		ok = alifArg_parseTuple(_args, "iiiiiiiii;asctime(): معاملات مترابطة الوقت غير صحيحة",
			&y, &mon, &mday, &hour, &min, &sec, &wday, &yday, &isdst);
	}
	else {
		ok = alifArg_parseTuple(_args, "iiiiiiiii",
			&y, &mon, &mday, &hour, &min, &sec, &wday, &yday, &isdst);
	}
	if (!ok) {
		return 0;
	}
	_out[0] = y;
	_out[1] = mon;
	_out[2] = mday;
	_out[3] = hour;
	_out[4] = min;
	_out[5] = sec;
	_out[6] = wday;
	_out[7] = yday;
	_out[8] = isdst;
	return 1;
}

/* ---- بنية struct tm ---- */

int64_t alifRustC_tmSize(void) {
	return (int64_t)sizeof(struct tm);
}

void alifRustC_tmZero(void* _tm) {
	memset(_tm, 0, sizeof(struct tm));
}

int64_t alifRustC_tmField(void* _tm, int32_t _field) {
	struct tm* p = (struct tm*)_tm;
	switch (_field) {
	case 0: return (int64_t)(p->tm_year + 1900);
	case 1: return (int64_t)(p->tm_mon + 1);
	case 2: return (int64_t)p->tm_mday;
	case 3: return (int64_t)p->tm_hour;
	case 4: return (int64_t)p->tm_min;
	case 5: return (int64_t)p->tm_sec;
	case 6: return (int64_t)((p->tm_wday + 6) % 7);
	case 7: return (int64_t)(p->tm_yday + 1);
	case 8: return (int64_t)p->tm_isdst;
	default: return 0;
	}
}

void alifRustC_tmSet(void* _tm, int32_t _field, int64_t _value) {
	struct tm* p = (struct tm*)_tm;
	switch (_field) {
	case 1: p->tm_mon = (AlifIntT)_value; break;
	case 2: p->tm_mday = (AlifIntT)_value; break;
	case 3: p->tm_hour = (AlifIntT)_value; break;
	case 4: p->tm_min = (AlifIntT)_value; break;
	case 5: p->tm_sec = (AlifIntT)_value; break;
	case 6: p->tm_wday = (AlifIntT)_value; break;
	case 7: p->tm_yday = (AlifIntT)_value; break;
	default: break;
	}
}

void alifRustC_tmSetRaw(void* _tm, int32_t _field, int64_t _value) {
	struct tm* p = (struct tm*)_tm;
	switch (_field) {
	case 0: p->tm_year = (AlifIntT)_value; break;
	case 1: p->tm_mon = (AlifIntT)_value; break;
	case 2: p->tm_mday = (AlifIntT)_value; break;
	case 3: p->tm_hour = (AlifIntT)_value; break;
	case 4: p->tm_min = (AlifIntT)_value; break;
	case 5: p->tm_sec = (AlifIntT)_value; break;
	case 6: p->tm_wday = (AlifIntT)_value; break;
	case 7: p->tm_yday = (AlifIntT)_value; break;
	case 8: p->tm_isdst = (AlifIntT)_value; break;
	default: break;
	}
}

/* اسم النطاق كما في فرع time_localtimeDict غير المزوَّد بـ tm_zone */
AlifObject* alifRustC_tmZoneName(void* _tm) {
	char zone[100]{};
	strftime(zone, sizeof(zone), "%Z", (struct tm*)_tm);
	return alifUStr_decodeLocale(zone, "surrogateescape");
}

int64_t alifRustC_tmGmtoffDiff(void* _tm, int64_t _when) {
	return (int64_t)(timegm((struct tm*)_tm) - (time_t)_when);
}

int alifRustC_hasTmZone(void) {
#ifdef HAVE_STRUCT_TM_TM_ZONE
	return 1;
#else
	return 0;
#endif
}

AlifObject* alifRustC_tmZone(void* _tm) {
	struct tm* p = (struct tm*)_tm;
	return alifUStr_decodeLocale(p->tm_zone, "surrogateescape");
}

int64_t alifRustC_tmRawField(void* _tm, int32_t _field) {
	struct tm* p = (struct tm*)_tm;
	switch (_field) {
	case 0: return (int64_t)p->tm_year;
	case 1: return (int64_t)p->tm_mon;
	case 2: return (int64_t)p->tm_mday;
	case 3: return (int64_t)p->tm_hour;
	case 4: return (int64_t)p->tm_min;
	case 5: return (int64_t)p->tm_sec;
	case 6: return (int64_t)p->tm_wday;
	case 7: return (int64_t)p->tm_yday;
	case 8: return (int64_t)p->tm_isdst;
	default: return 0;
	}
}

int64_t alifRustC_tmGmtoff(void* _tm) {
	struct tm* p = (struct tm*)_tm;
	return (int64_t)p->tm_gmtoff;
}

int alifRustC_tmSetZone(void* _tm, AlifObject* _o) {
	struct tm* p = (struct tm*)_tm;
	char* zone = (char*)alifUStr_asUTF8(_o);
	if (zone == nullptr) {
		return 0;
	}
	p->tm_zone = zone;
	return 1;
}

int alifRustC_tmSetGmtoff(void* _tm, AlifObject* _o) {
	struct tm* p = (struct tm*)_tm;
	long value = alifLong_asLong(_o);
	if (alifErr_occurred()) {
		return 0;
	}
	p->tm_gmtoff = value;
	return 1;
}

/* ---- نوع struct_time ---- */

AlifObject* alifRustC_timeStructTimeType(void) {
	return (AlifObject*)alifStructSequence_newType(&_alifRustStructTimeDesc_);
}

int alifRustC_isStructTime(AlifObject* _o) {
	AlifObject* module = alifType_getModuleByDef(ALIF_TYPE(_o), &_alifRustTimeModule_);
	if (module == nullptr) {
		return 0;
	}
	RustTimeState* state = (RustTimeState*)_alifModule_getState(module);
	if (state == nullptr or state->structTimeType == nullptr) {
		return 0;
	}
	return ALIF_IS_TYPE(_o, state->structTimeType) ? 1 : 0;
}

AlifObject* alifRustC_structSeqItem(AlifObject* _o, int64_t _index) {
	return ALIFSTRUCTSEQUENCE_GET_ITEM(_o, (AlifSizeT)_index);
}

/* ---- القواميس والنصوص ---- */

AlifObject* alifRustC_dictNew(void) {
	return alifDict_new();
}

int alifRustC_dictSetItemString(AlifObject* _dict, const char* _key, AlifObject* _value) {
	return (int)alifDict_setItemString(_dict, _key, _value);
}

AlifObject* alifRustC_uStrFromRustStr(const char* _ptr, int64_t _len) {
	return alifUStr_fromStringAndSize(_ptr, (AlifSizeT)_len);
}

}

ALIFMODINIT_FUNC alifInit_time(void) {
	return alifModuleDef_init(&_alifRustTimeModule_);
}
