// The C++ side of the type-object slice: the slot call the Rust functions make.
#include "alif.h"

// AlifTypeObject::alloc, called through the slot the type carries.
extern "C" void* alifRustTypes_alloc(void* _type, AlifSizeT _nitems) {
	AlifTypeObject* type = (AlifTypeObject*)_type;
	return (void*)type->alloc(type, _nitems);
}

// &_alifBaseObjectType_: the root of every base chain.
extern "C" void* alifRustTypes_baseObjectType() {
	return (void*)&_alifBaseObjectType_;
}
