// مؤقت: اختبار سلبي لحارس عرض الجسور في CI - يُحذف في الـcommit التالي
#include "alif.h"
extern "C" {
	void alifRustC_probe_guardWidth(unsigned long* _out) {
		_out[0] = 1;
	}
}
