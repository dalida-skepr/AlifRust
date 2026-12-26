// Compares the C++ interpreter structs with the Rust mirrors in src/frame.rs.
// 16 numbers, printed one per line, plus a count of mismatches.
#include "alif.h"
#include "AlifCore_Frame.h"
#include "AlifCore_Code.h"
#include <cstdio>
#include <cstddef>

extern "C" void alifRustEval_layout(size_t*);
extern "C" void alifRustEval_objectLayout(size_t*);

int main() {
    size_t c[16];
    size_t i = 0;
    c[i++] = sizeof(AlifStackRef);
    c[i++] = sizeof(AlifCodeUnit);
    c[i++] = sizeof(AlifInterpreterFrame);
    c[i++] = offsetof(AlifInterpreterFrame, executable);
    c[i++] = offsetof(AlifInterpreterFrame, previous);
    c[i++] = offsetof(AlifInterpreterFrame, funcObj);
    c[i++] = offsetof(AlifInterpreterFrame, globals);
    c[i++] = offsetof(AlifInterpreterFrame, builtins);
    c[i++] = offsetof(AlifInterpreterFrame, locals);
    c[i++] = offsetof(AlifInterpreterFrame, frameObj);
    c[i++] = offsetof(AlifInterpreterFrame, instrPtr);
    c[i++] = offsetof(AlifInterpreterFrame, tlbcIndex);
    c[i++] = offsetof(AlifInterpreterFrame, stackPointer);
    c[i++] = offsetof(AlifInterpreterFrame, returnOffset);
    c[i++] = offsetof(AlifInterpreterFrame, owner);
    c[i++] = offsetof(AlifInterpreterFrame, localsPlus);

    size_t r[16] = {0};
    alifRustEval_layout(r);
    int bad = 0;
    for (size_t k = 0; k < 16; k++) {
        if (c[k] != r[k]) { printf("MISMATCH %zu: cpp=%zu rust=%zu\n", k, c[k], r[k]); bad++; }
    }
    printf("%d/%d match\n", 16 - bad, 16);

    // The object offsets the loop reads: type pointer and the three slots.
    size_t oc[7];
    size_t j = 0;
    oc[j++] = offsetof(AlifObject, type);
    oc[j++] = offsetof(AlifTypeObject, asNumber);
    oc[j++] = offsetof(AlifTypeObject, asSequence);
    oc[j++] = offsetof(AlifTypeObject, asMapping);
    oc[j++] = offsetof(AlifNumberMethods, bool_);
    oc[j++] = offsetof(AlifSequenceMethods, length);
    oc[j++] = offsetof(AlifMappingMethods, length);
    size_t orr[7] = {0};
    alifRustEval_objectLayout(orr);
    int obad = 0;
    for (size_t k = 0; k < 7; k++) {
        if (oc[k] != orr[k]) { printf("OBJ MISMATCH %zu: cpp=%zu rust=%zu\n", k, oc[k], orr[k]); obad++; }
    }
    printf("%d/%d object match\n", 7 - obad, 7);
    return (bad != 0) || (obad != 0);
}
