// Prints every field offset the Rust mirrors depend on, one line per field:
//   <struct>|<field>|<offset>|<field size>|<struct size>
// Run once per platform; scripts/gen-layout-header.py turns the dumps into the
// static_assert header. A field that cannot be printed here must not be read
// from Rust.
#include "alif.h"
#include "AlifCore_Frame.h"
#include "AlifCore_Code.h"
#include <cstdio>
#include <cstddef>

#define F(T, f) printf("%s|%s|%zu|%zu|%zu\n", #T, #f, offsetof(T, f), sizeof(((T*)0)->f), sizeof(T))
#define S(T)    printf("%s|(sizeof)|0|%zu|%zu\n", #T, sizeof(T), sizeof(T))

int main() {
    S(AlifStackRef);
    S(AlifCodeUnit);
    S(AlifInterpreterFrame);
    F(AlifInterpreterFrame, executable);
    F(AlifInterpreterFrame, previous);
    F(AlifInterpreterFrame, funcObj);
    F(AlifInterpreterFrame, globals);
    F(AlifInterpreterFrame, builtins);
    F(AlifInterpreterFrame, locals);
    F(AlifInterpreterFrame, frameObj);
    F(AlifInterpreterFrame, instrPtr);
    F(AlifInterpreterFrame, tlbcIndex);
    F(AlifInterpreterFrame, stackPointer);
    F(AlifInterpreterFrame, returnOffset);
    F(AlifInterpreterFrame, owner);
    F(AlifInterpreterFrame, localsPlus);
    S(AlifObject);
    F(AlifObject, type);
    S(AlifTypeObject);
    F(AlifTypeObject, basicSize);
    F(AlifTypeObject, itemSize);
    F(AlifTypeObject, flags);
    F(AlifTypeObject, alloc);
    F(AlifTypeObject, base);
    F(AlifTypeObject, mro);
    F(AlifTypeObject, versionTag);
    F(AlifTypeObject, traverse);
    F(AlifTypeObject, weakListOffset);
    F(AlifTypeObject, dictOffset);
    F(AlifTypeObject, asNumber);
    F(AlifTypeObject, asSequence);
    F(AlifTypeObject, asMapping);
    return 0;
}
