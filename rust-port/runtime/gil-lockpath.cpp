// بوابة مسار القفل: take_gil وdrop_gil لا يُنفَّذان في أي تشغيل عادي.
//
// المُنادي الوحيد لهما هو حفظ/استعادة حالة الخيط في AlifState.cpp، ولا خيوط في
// الشجرة؛ و`enabled` في GILRuntimeState يبقى صفرًا لأن سطر تمكينه معلَّق في
// create_gil. فالبوابة تُشعل enabled صراحةً، تنادي المسارين على خيط حيّ، وتؤكّد
// الأثر: أن المسار المنقول إلى رست نُفِّذ فعلًا، وأن الحالة عادت كما يجب.
//
// يُربط بالثنائي الحقيقي عبر -Wl,--wrap=alifEval_initGIL، فلا تُعدَّل الشيفرة
// المُختبَرة.
#include "alif.h"

#include "AlifCore_Eval.h"
#include "AlifCore_State.h"
#include "AlifCore_Thread.h"

#include <cstdio>

extern "C" void gilInitReal(AlifThread*, AlifIntT)
	__asm__("__real__Z16alifEval_initGILP10AlifThreadi");

extern "C" void gilInitWrap(AlifThread*, AlifIntT)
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
		fprintf(stdout, "LOCKPATH: SKIP - no gil after init\n");
		return;
	}
	GILRuntimeState* gil = interp->eval.gil_;

	// الشجرة لا تُشعل الـGIL: سطر التمكين معلَّق، وtake_gil يعود من أول فحص.
	// البوابة تُشعله هنا، وإلا قاست دالة لا تفعل شيئًا.
	gil->enabled = 1;

	alifEval_acquireLock(_thread);
	if (alifAtomic_loadIntRelaxed(&gil->locked) != 1 or _thread->status.holdsGIL != 1) {
		fprintf(stdout, "LOCKPATH: FAIL - acquire did not take the lock (locked=%d holds=%d)\n",
			(int)alifAtomic_loadIntRelaxed(&gil->locked), (int)_thread->status.holdsGIL);
		gil->enabled = 0;
		return;
	}

	alifEval_releaseLock(interp, _thread, 0);
	if (alifAtomic_loadIntRelaxed(&gil->locked) != 0 or _thread->status.holdsGIL != 0) {
		fprintf(stdout, "LOCKPATH: FAIL - release did not drop the lock (locked=%d holds=%d)\n",
			(int)alifAtomic_loadIntRelaxed(&gil->locked), (int)_thread->status.holdsGIL);
		gil->enabled = 0;
		return;
	}

	gil->enabled = 0;
	fprintf(stdout, "LOCKPATH: OK - acquired and released, lastHolder=%p switchNumber=%lu\n",
		(void*)gil->lastHolder, gil->switchNumber);
}
