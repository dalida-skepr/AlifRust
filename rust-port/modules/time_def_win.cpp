// تعريف وحدة الوقت: الجزء الذي يحتاج ويندوز وحده.
//
// time_def.cpp يحتاج POSIX (clock_nanosleep، timegm، tm_zone، tm_gmtoff)، فلا
// يُصرَّف على ويندوز. ورست تطلب alifRustC_timeStructTimeType على **كل** المنصات
// (`U` في أرشيفات لينكس أيضًا)، فتعريفه هنا بدل أن يبقى رمزًا غير محلول في الربط.
// الجدولان أدناه نسخة حرفية من نظيريهما في time_def.cpp، والفصل بالمنصة كفصل
// posix_def_posix.cpp / posix_def_win.cpp: ملف واحد يُصرَّف لكل منصة، فلا تعريفان.

#include "alif.h"

#include "AlifCore_ModuleObject.h"
#include "AlifCore_Runtime.h"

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

AlifObject* alifRustC_timeStructTimeType(void) {
	return (AlifObject*)alifStructSequence_newType(&_alifRustStructTimeDesc_);
}
