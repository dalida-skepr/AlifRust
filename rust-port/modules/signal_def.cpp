// تعريف وحدة الإشارة: الجسران الخارجيان اللذان يناديهما نواة ++C
// (`_alifSignal_init` من AlifLifeCycle.cpp و`_alifOS_isMainThread` من الترويسة).
// المنطق كله في modules/src/signal.rs؛ هذا الملف وصف توقيع فقط.

#include "alif.h"

#include "AlifCore_State.h"

extern "C" {

int alifRustSignal_init(int _installSignalHandlers);
int alifRustSignal_isMainThread(void);

} // end extern "C" - anything below declares its own linkage

AlifIntT _alifSignal_init(AlifIntT _installSignalHandlers) { // 1956
	return (AlifIntT)alifRustSignal_init((int)_installSignalHandlers);
}

AlifIntT _alifOS_isMainThread(void) { // 2046
	return (AlifIntT)alifRustSignal_isMainThread();
}
