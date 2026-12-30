// جسور dtoa: أربعة رموز ++C تُفوَّض إلى رست.
//
// المصدر الأصلي `source/AlifCore/Objects/dtoa/DoubleToASCII.cpp` يبقى كما هو،
// ويُستبعد كائنُه من الربط (DTOA_FILTER في Makefile) فتصل التعريفات من هنا.
//
// عقد الحجز: `alifRustDtoa_dtoa` يعيد مؤشّرًا إلى ذاكرة يملكها رست، و
// `_alif_dgFreeDoubleToASCII` يعيدها إلى رست عبر `alifRustDtoa_free`. لا
// يُحرَّر مؤشّر رست بـfree، ولا مؤشّر ++C بـRust - وهو الفخّ الذي وقع فيه
// جسر العائم سابقًا.

#include "alif.h"

#include "AlifCore_DoubleToASCII.h"
#include "AlifCore_InitConfig.h"

extern "C" {
	double alifRustDtoa_strtod(const char* s, size_t len, size_t* consumed);
	char* alifRustDtoa_dtoa(double dd, int mode, int ndigits,
		int* decpt, int* sign, char** rve);
	void alifRustDtoa_free(char* text);
} // end extern "C" - anything below declares its own linkage

// طول النص حتى الصفر، لأن رست لا يرى مؤشّر ++C كسلسلة.
static size_t dtoa_strlen(const char* s) {
	size_t n = 0;
	while (s[n]) n++;
	return n;
}

double _alif_dgStrToDouble(const char* s00, char** se) {
	size_t consumed = 0;
	double v = alifRustDtoa_strtod(s00, dtoa_strlen(s00), &consumed);
	if (se) {
		*se = (char*)s00 + consumed;
	}
	return v;
}

char* _alif_dgDoubletoASCII(double dd, int mode, int ndigits,
	AlifIntT* decpt, AlifIntT* sign, char** rve) {
	int d = 0, sg = 0;
	char* text = alifRustDtoa_dtoa(dd, mode, ndigits, &d, &sg, rve);
	if (decpt) {
		*decpt = (AlifIntT)d;
	}
	if (sign) {
		*sign = (AlifIntT)sg;
	}
	return text;
}

void _alif_dgFreeDoubleToASCII(char* s) {
	alifRustDtoa_free(s);
}

// عمدًا فارغة. كانت تملأ interp->dtoa: قائمة حرة للمخصِّص، وذاكرة محجوزة
// مسبقًا، وقوى 5 في p5s. نسخة رست لا تحتاج أيًّا منها - تحسب قوى 5 عند الطلب
// وتملك مخزونها - فلم يبقَ ما يُهيَّأ. تبقى الدالة لأن alifLifeCycle.cpp
// يناديها، ومن يضيف نداءً ثانيًا يجب أن يعرف أنها لا تفعل شيئًا، وأن قراءة
// interp->dtoa اليوم قراءة لحالة لم يعد أحد يملؤها.
AlifStatus _alifDtoa_init(AlifInterpreter* interp) {
	(void)interp;
	return ALIFSTATUS_OK();
}
