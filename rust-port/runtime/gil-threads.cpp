// سائق تنازع داخل العملية: خيطان أو أكثر يتنازعان على قفل الـGIL الحقيقي.
//
// الحقيقة على الأرض التي بُني عليها هذا الملف:
//   * لا توجد في الشجرة أي دالة تُنشئ خيطًا: لا pthread_create ولا CreateThread
//     ولا std::thread، وتخصيص الخيوط كله في alloc_thread داخل AlifState.cpp.
//   * ولهذا لا يتنازع خيطان على الـGIL في أي تشغيل عادي.
//   * وgil->enabled لا يُكتب أبدًا: السطر الوحيد الذي يضبطه معلَّق في
//     init_ownGIL (AlifEvalGIL.cpp:336)، فتبقى القيمة صفرًا، وtake_gil ترجع من
//     أول فحص، وdrop_gil من أول فحص. القفل كله لا يفعل شيئًا.
//
// فيُشغّل السائق المسارين معًا: يُنشئ خيوطًا حقيقية بـ_alifThreadState_newBound،
// ويُشعل enabled من داخل السائق (لا من داخل الشيفرة المُختبَرة)، ثم يتنازع
// الخيوط على قفل واحد. النجاح يعني أن المنطقة الحرجة لم يدخلها خيطان معًا.
//
// يُربط بالثنائي الحقيقي عبر -Wl,--wrap على الاسم المُشوَّه لـalifEval_initGIL،
// فيعمل بعد اكتمال التهيئة، ولا تُعدَّل شيفرة تحت الاختبار.
#include "alif.h"

#include "AlifCore_Eval.h"
#include "AlifCore_GIL.h"
#include "AlifCore_State.h"
#include "AlifCore_Thread.h"

#include <pthread.h>
#include <cstdio>

extern "C" void alifRustC_gilCreate(void*);

// الاسم الحقيقي للمغلِّف: الربط يمرّر --wrap على الاسم المُشوَّه، فيُعلَن
// المغلِّف والنداء الحقيقي بالاسمين اللذين يكتبهما المحوِّل.
extern "C" void gilInitReal(AlifThread*, AlifIntT)
	__asm__("__real__Z16alifEval_initGILP10AlifThreadi");

extern "C" void gilInitWrap(AlifThread* _thread, AlifIntT _ownGIL)
	__asm__("__wrap__Z16alifEval_initGILP10AlifThreadi");

#define THREADS 2
#define ITERS 2000

static AlifInterpreter* g_interp = nullptr;
static volatile int g_inCritical = 0;
static volatile long g_entered = 0;
static volatile long g_violations = 0;
static volatile long g_attachFail = 0;

static void* worker(void*) {
	AlifThread* thread = _alifThreadState_newBound(g_interp);
	if (thread == nullptr) {
		__atomic_add_fetch(&g_attachFail, 1, __ATOMIC_RELAXED);
		return nullptr;
	}
	for (int i = 0; i < ITERS; i++) {
		_alifThread_attach(thread);

		// المنطقة الحرجة: خيط واحد فقط في الداخل إن كان القفل يعمل.
		if (__atomic_exchange_n(&g_inCritical, 1, __ATOMIC_ACQ_REL) != 0) {
			__atomic_add_fetch(&g_violations, 1, __ATOMIC_RELAXED);
		}
		__atomic_add_fetch(&g_entered, 1, __ATOMIC_RELAXED);
		__atomic_store_n(&g_inCritical, 0, __ATOMIC_RELEASE);

		_alifThread_detach(thread);
	}
	return nullptr;
}

extern "C" void gilInitWrap(AlifThread* _thread, AlifIntT _ownGIL) {
	gilInitReal(_thread, _ownGIL);

	static AlifIntT done = 0;
	if (done) {
		return;
	}
	done = 1;

	AlifInterpreter* interp = _thread->interpreter;
	if (interp == nullptr or interp->eval.gil_ == nullptr) {
		fprintf(stdout, "THREADS: SKIP - no gil after init\n");
		return;
	}

	g_interp = interp;

	// السائق يُشعل القفل: في الشجرة يبقى صفرًا فلا يُقفل شيء أبدًا.
	interp->eval.gil_->enabled = 1;

	pthread_t ids[THREADS];
	int started = 0;
	for (int i = 0; i < THREADS; i++) {
		if (pthread_create(&ids[i], nullptr, worker, nullptr) != 0) {
			break;
		}
		started++;
	}
	for (int i = 0; i < started; i++) {
		pthread_join(ids[i], nullptr);
	}

	interp->eval.gil_->enabled = 0;

	long want = (long)THREADS * ITERS;
	if (started != THREADS or g_attachFail != 0) {
		fprintf(stdout, "THREADS: FAIL - started=%d attachFail=%ld\n", started, g_attachFail);
		return;
	}
	if (g_entered != want) {
		fprintf(stdout, "THREADS: FAIL - entered=%ld want=%ld\n", g_entered, want);
		return;
	}
	if (g_violations != 0) {
		fprintf(stdout, "THREADS: FAIL - %ld critical-section violations in %ld entries\n",
			g_violations, g_entered);
		return;
	}
	fprintf(stdout, "THREADS: OK - %d threads, %ld entries, 0 violations\n",
		THREADS, g_entered);
}
