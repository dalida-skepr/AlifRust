// The C++ side of the eval-loop switch.
//
// Compiled into the binary only when USE_RUST_EVAL=1. It owns the names the
// Rust crate takes over; the C++ definitions live on in AlifEval_rustc.o as
// <name>_cpp, so the C++ interpreter is still reachable and still the default.
//
// The first thing the Rust entry does is call the C++ loop back
// (alifEval_evalFrameDefault_cpp). That passthrough is deliberate: it proves
// the wiring end to end - the binary links, runs, and prints exactly what the
// C++ build prints - before a single opcode handler moves across. Each ported
// handler replaces part of the passthrough, and the six benchmark outputs are
// the gate at every step.
#include "alif.h"
#include "AlifCore_Eval.h"

extern "C" AlifObject* alifRustEval_alifEval_evalFrameDefault(AlifThread*, AlifInterpreterFrame*, int);

AlifObject* alifEval_evalFrameDefault(AlifThread* _thread, AlifInterpreterFrame* _frame, int _throwFlag) {
	return alifRustEval_alifEval_evalFrameDefault(_thread, _frame, _throwFlag);
}

extern "C" int alifRustC_eval_installEvalFrame(void*);

// Install the evalFrame hook as early as the first frame evaluation instead of
// waiting for the Rust entry to install it. Without this, a frame entered from
// C++ before the hook exists runs the whole frame in the C++ loop: the call goes
// through alifEval_evalFrame, whose fallback is alifEval_evalFrameDefault, and in
// this build that symbol resolves to the renamed C++ loop inside AlifEval_rustc.o.
// Measured on an empty program before this: six frames entered the C++ loop, from
// alifEval_evalCode (2), builtin___buildClass__ (3) and alifObject_callFunctionVa
// (1), all with throwflag 0.
extern "C" void alifEval_setRustHook(void (*)(void));
extern "C" void alifEvalRust_ensureHook(void);

// Registered by a static constructor, which runs before main on both compilers.
// A weak symbol was how this used to work; MSVC cannot express it, and compiling
// the call out on one platform is how the Windows build lost the hook entirely.
namespace {
struct HookRegistration {
	HookRegistration() { alifEval_setRustHook(&alifEvalRust_ensureHook); }
};
HookRegistration hookRegistration;
}

extern "C" void alifEvalRust_ensureHook(void) {
	static bool done = false;
	if (done) {
		return;
	}
	if (alifRustC_eval_installEvalFrame((void*)alifRustEval_alifEval_evalFrameDefault) == 0) {
		done = true;
	}
}
