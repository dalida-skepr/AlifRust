// The C++ entry points for the slice family: one line each, forwarding to Rust.
//
// The C++ bodies stay in the binary as <name>_cpp, renamed by switch_prep.sh, so
// the reference behaviour remains reachable from the same executable while the
// Rust version is proven. No logic lives here on purpose.
#include "alif.h"
#include "SliceObject.h"

extern "C" {
	AlifObject* alifRustObjects_sliceNew(AlifObject*, AlifObject*, AlifObject*);
	AlifIntT alifRustObjects_sliceUnpack(AlifObject*, AlifSizeT*, AlifSizeT*, AlifSizeT*);
	AlifSizeT alifRustObjects_sliceAdjustIndices(AlifSizeT, AlifSizeT*, AlifSizeT*, AlifSizeT);
}

AlifObject* alifSlice_new(AlifObject* _start, AlifObject* _stop, AlifObject* _step) {
	return alifRustObjects_sliceNew(_start, _stop, _step);
}

AlifIntT alifSlice_unpack(AlifObject* _r, AlifSizeT* _start, AlifSizeT* _stop, AlifSizeT* _step) {
	return alifRustObjects_sliceUnpack(_r, _start, _stop, _step);
}

AlifSizeT alifSlice_adjustIndices(AlifSizeT _length, AlifSizeT* _start, AlifSizeT* _stop, AlifSizeT _step) {
	return alifRustObjects_sliceAdjustIndices(_length, _start, _stop, _step);
}
