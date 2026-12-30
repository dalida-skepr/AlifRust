// The C++ side of the type-object switch.
//
// Compiled into the binary only when USE_RUST_TYPES=1. It owns the names the
// Rust crate takes over; the C++ definitions live on in TypeObject_rustc.o as
// <name>_cpp, so the C++ path is still reachable and still the default.
#include "alif.h"

extern "C" AlifObject* alifRustTypes_alifType_genericNew(AlifTypeObject*, AlifObject*, AlifObject*);
extern "C" AlifIntT alifRustTypes_alifStaticType_initBuiltin(AlifInterpreter*, AlifTypeObject*);
extern "C" AlifIntT alifRustTypes_alifType_isSubType(AlifTypeObject*, AlifTypeObject*);
extern "C" void alifRustTypes_clear_slots_port(AlifTypeObject*, AlifObject*);
extern "C" AlifObject* alifRustTypes_type_repr_port(AlifObject*);
extern "C" AlifObject* alifRustTypes__alifType_lookupRef(AlifTypeObject*, AlifObject*);
extern "C" AlifObject* alifRustTypes__alifType_lookupRef_port(AlifTypeObject*, AlifObject*);

AlifObject* alifType_genericNew(AlifTypeObject* _type, AlifObject* _args, AlifObject* _kwds) {
	return alifRustTypes_alifType_genericNew(_type, _args, _kwds);
}

AlifIntT alifType_isSubType(AlifTypeObject* _a, AlifTypeObject* _b) {
	return alifRustTypes_alifType_isSubType(_a, _b);
}

AlifIntT alifStaticType_initBuiltin(AlifInterpreter* _interp, AlifTypeObject* _type) {
	return alifRustTypes_alifStaticType_initBuiltin(_interp, _type);
}

// هذه الثلاث موجودة لأن TypeObject.o يُستبعد من رابط المفسّر حين تملك حزمة
// رست جسمه (TYPES_FILTER على لينكس). فوجودها مشروط بـ ALIF_RUST_TYPES لا
// بالمنصة: حيث لا تكون العائلة رست يترجم TypeObject.cpp ويوفّرها بنفسه.
#ifdef ALIF_RUST_TYPES
void clear_slots_port(AlifTypeObject* _type, AlifObject* _self) {
	alifRustTypes_clear_slots_port(_type, _self);
}

AlifObject* type_repr_port(AlifObject* _self) {
	return alifRustTypes_type_repr_port(_self);
}
#endif

AlifObject* _alifType_lookupRef(AlifTypeObject* _type, AlifObject* _name) {
	return alifRustTypes__alifType_lookupRef(_type, _name);
}

AlifObject* _alifType_lookupRef_port(AlifTypeObject* _type, AlifObject* _name) {
	return alifRustTypes__alifType_lookupRef_port(_type, _name);
}

extern "C" void alifRustTypes_inherit_special_port(AlifTypeObject*, AlifTypeObject*);

#ifdef ALIF_RUST_TYPES
void inherit_special_port(AlifTypeObject* _type, AlifTypeObject* _base) {
	alifRustTypes_inherit_special_port(_type, _base);
}
#endif