// Bridges for the exceptions family. This lane's own file: the build compiles every `.cpp` in
// this directory on its own, so it carries its own includes and closes every block it opens.
#include "alif.h"
#include "AlifCore_Errors.h"

extern "C" {
	// `offsetof` on the real struct, never a number copied by hand.
	void alifRustC_exceptions_layout(unsigned long* _out) {
		_out[0] = sizeof(AlifBaseExceptionObject);
		_out[1] = offsetof(AlifBaseExceptionObject, dict);
		_out[2] = offsetof(AlifBaseExceptionObject, args);
		_out[3] = offsetof(AlifBaseExceptionObject, traceback);
		_out[4] = offsetof(AlifBaseExceptionObject, context);
		_out[5] = offsetof(AlifBaseExceptionObject, cause);
		_out[6] = offsetof(AlifBaseExceptionObject, suppressContext);
		_out[7] = sizeof(AlifObject);
	}
}
