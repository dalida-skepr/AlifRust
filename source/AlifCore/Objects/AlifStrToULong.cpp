#include "alif.h"

#include "AlifCore_Long.h"





static const unsigned long _smallMax_[] = { // 26
	0, /* bases 0 and 1 are invalid */
	0,
	ULONG_MAX / 2,
	ULONG_MAX / 3,
	ULONG_MAX / 4,
	ULONG_MAX / 5,
	ULONG_MAX / 6,
	ULONG_MAX / 7,
	ULONG_MAX / 8,
	ULONG_MAX / 9,
	ULONG_MAX / 10,
	ULONG_MAX / 11,
	ULONG_MAX / 12,
	ULONG_MAX / 13,
	ULONG_MAX / 14,
	ULONG_MAX / 15,
	ULONG_MAX / 16,
	ULONG_MAX / 17,
	ULONG_MAX / 18,
	ULONG_MAX / 19,
	ULONG_MAX / 20,
	ULONG_MAX / 21,
	ULONG_MAX / 22,
	ULONG_MAX / 23,
	ULONG_MAX / 24,
	ULONG_MAX / 25,
	ULONG_MAX / 26,
	ULONG_MAX / 27,
	ULONG_MAX / 28,
	ULONG_MAX / 29,
	ULONG_MAX / 30,
	ULONG_MAX / 31,
	ULONG_MAX / 32,
	ULONG_MAX / 33,
	ULONG_MAX / 34,
	ULONG_MAX / 35,
	ULONG_MAX / 36,
};






 // 70
#if SIZEOF_LONG == 4
static const AlifIntT _digitLimit_[] = {
	0,  0, 32, 20, 16, 13, 12, 11, 10, 10,  /*  0 -  9 */
	9,  9,  8,  8,  8,  8,  8,  7,  7,  7,  /* 10 - 19 */
	7,  7,  7,  7,  6,  6,  6,  6,  6,  6,  /* 20 - 29 */
	6,  6,  6,  6,  6,  6,  6 };             /* 30 - 36 */
#elif SIZEOF_LONG == 8
/* [int(math.floor(math.log(2**64, i))) for i in range(2, 37)] */
static const AlifIntT _digitLimit_[] = {
		 0,   0, 64, 40, 32, 27, 24, 22, 21, 20,  /*  0 -  9 */
	19,  18, 17, 17, 16, 16, 16, 15, 15, 15,  /* 10 - 19 */
	14,  14, 14, 14, 13, 13, 13, 13, 13, 13,  /* 20 - 29 */
	13,  12, 12, 12, 12, 12, 12 };             /* 30 - 36 */
#else
#  error "Need table for SIZEOF_LONG"
#endif






// ==== شيمات النقل: الجداول والماكروز static في هذا الملف ====
extern "C" {
	// `alifRustC_objects_digitValue` موجود في LongObject.cpp - لا نكرره.
	AlifIntT alifRustC_objects_digitLimit(AlifIntT _base) { return _digitLimit_[_base]; }
	unsigned long alifRustC_objects_smallMax(AlifIntT _base) { return _smallMax_[_base]; }
	AlifIntT alifRustC_objects_isSpaceC(AlifIntT _c) { return ALIF_ISSPACE(_c) ? 1 : 0; }
	// أثر جانبي على حالة عامة: الترتيب (errno ثم الإرجاع) هو العقد.
	void alifRustC_objects_setErrnoRange(void) { errno = ERANGE; }
}
// ==== نهاية الشيمات ====

extern "C" unsigned long alifRustObjects_strToULong(const char*, char**, AlifIntT);

// تحويل النص إلى عدد صحيح انتقل إلى رست. غلاف فقط.
unsigned long alifOS_strToULong(const char* _str, char** _ptr, AlifIntT _base) { // 100
	return alifRustObjects_strToULong(_str, _ptr, _base);
}




#define ALIF_ABS_LONG_MIN         (0-(unsigned long)LONG_MIN)

long alifOS_strToLong(const char* _str, char** _ptr, AlifIntT _base) { // 268
	long result{};
	unsigned long uresult{};
	char sign{};

	while (*_str and ALIF_ISSPACE(*_str))
		_str++;

	sign = *_str;
	if (sign == '+' or sign == '-')
		_str++;

	uresult = alifOS_strToULong(_str, _ptr, _base);

	if (uresult <= (unsigned long)LONG_MAX) {
		result = (long)uresult;
		if (sign == '-')
			result = -result;
	}
	else if (sign == '-' and uresult == ALIF_ABS_LONG_MIN) {
		result = LONG_MIN;
	}
	else {
		errno = ERANGE;
		result = LONG_MAX;
	}
	return result;
}
