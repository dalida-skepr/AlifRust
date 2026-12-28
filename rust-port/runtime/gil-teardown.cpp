// اختبار مسار الإنهاء الذي لا يبلغه أي مُنادٍ في الشجرة.
//
// الشجرة تنادي alifEval_finiGIL مرة واحدة فقط، قبل alifEval_initGIL، على مفسّر
// حديث تكون فيه gil_ = nullptr، فترجع من أول فحص. أي أن destroy_gil وتأكيد
// الإنهاء لم يُنفَّذا قط. هذا الاختبار يقلب الترتيب: يترك التهيئة تكتمل، ثم
// ينادي الإنهاء على مفسّر حيّ ويؤكّد الحالة بعده.
//
// يُربط بالثنائي الحقيقي عبر -Wl,--wrap=alifEval_initGIL، فلا تُعدَّل الشيفرة
// المُختبَرة: المُغلِّف يعمل بعد التهيئة الحقيقية مباشرة.
#include "alif.h"

#include "AlifCore_Eval.h"
#include "AlifCore_State.h"
#include "AlifCore_Thread.h"

#include <cstdio>

extern "C" void alifRustC_gilCreate(void*);

extern "C" void gilInitReal(AlifThread*, AlifIntT)
	__asm__("__real__Z16alifEval_initGILP10AlifThreadi");

extern "C" void gilInitWrap(AlifThread* _thread, AlifIntT _ownGIL)
	__asm__("__wrap__Z16alifEval_initGILP10AlifThreadi");

extern "C" void gilInitWrap(AlifThread* _thread, AlifIntT _ownGIL) {
	gilInitReal(_thread, _ownGIL);

	static AlifIntT done = 0;
	if (done) {
		return;
	}
	done = 1;

	AlifInterpreter* interp = _thread->interpreter;
	if (interp == nullptr or interp->eval.gil_ == nullptr) {
		fprintf(stdout, "TEARDOWN: SKIP - no gil after init\n");
		return;
	}
	if (interp->eval.ownGIL != 1) {
		fprintf(stdout, "TEARDOWN: SKIP - shared gil, nothing to destroy\n");
		return;
	}

	void* before = (void*)interp->eval.gil_;

	// المسار الذي لا يبلغه أحد: destroy_gil ثم تأكيد أن gil_ مُسح.
	alifEval_finiGIL(interp);

	if (interp->eval.gil_ != nullptr) {
		fprintf(stdout, "TEARDOWN: FAIL - gil_ not cleared after finiGIL\n");
		return;
	}

	// إعادة الحالة كما كانت، بدون إعادة ربط الخيط: create_gil على البنية
	// المدمجة نفسها، والمؤشر إليها.
	alifRustC_gilCreate((void*)&interp->gil_);
	interp->eval.gil_ = &interp->gil_;
	interp->eval.ownGIL = 1;

	fprintf(stdout, "TEARDOWN: OK - destroyed %p, cleared, recreated %p\n",
		before, (void*)interp->eval.gil_);
}
