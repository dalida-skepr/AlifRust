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
