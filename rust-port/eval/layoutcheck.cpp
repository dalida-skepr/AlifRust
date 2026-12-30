// Compares the C++ interpreter structs with the Rust mirrors in src/frame.rs.
// 16 numbers, printed one per line, plus a count of mismatches.
#include "alif.h"
#include "AlifCore_Frame.h"
#include "AlifCore_Code.h"
#include "LongIntRepr.h"
#include "ListObject.h"
#include "AlifCore_Range.h"
#include <cstdio>
#include <cstddef>
// One static_assert per field offset, generated from layout_dumps/linux.txt.
// The runtime comparison below covers the 16 numbers the loop reads; this covers
// every field the mirrors name, including the ones the runtime check never asks for.
#include "layout_generated.h"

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
    size_t oc[25];
    size_t j = 0;
    oc[j++] = offsetof(AlifObject, type);
    oc[j++] = offsetof(AlifTypeObject, asNumber);
    oc[j++] = offsetof(AlifTypeObject, asSequence);
    oc[j++] = offsetof(AlifTypeObject, asMapping);
    oc[j++] = offsetof(AlifNumberMethods, bool_);
    oc[j++] = offsetof(AlifSequenceMethods, length);
    oc[j++] = offsetof(AlifMappingMethods, length);
    oc[j++] = offsetof(AlifTypeObject, getAttr);
    oc[j++] = offsetof(AlifTypeObject, setAttr);
    oc[j++] = offsetof(AlifTypeObject, call);
    oc[j++] = offsetof(AlifTypeObject, richCompare);
    oc[j++] = offsetof(AlifMappingMethods, subscript);
    oc[j++] = offsetof(AlifMappingMethods, assSubscript);
    oc[j++] = offsetof(AlifSequenceMethods, item);
    oc[j++] = offsetof(AlifLongObject, longValue);
    oc[j++] = offsetof(AlifLongValue, digit);
    oc[j++] = offsetof(AlifVarObject, objSize);
    oc[j++] = offsetof(AlifListObject, item);
    oc[j++] = offsetof(AlifListObject, allocated);
    // The refcount fast path in evalLoop.rs reads these directly.
    oc[j++] = offsetof(AlifObject, threadID);
    oc[j++] = offsetof(AlifObject, refLocal);
    oc[j++] = offsetof(AlifObject, refShared);
    // The range-iterator fast path in evalLoop.rs reads these directly.
    oc[j++] = offsetof(AlifRangeIterObject, start);
    oc[j++] = offsetof(AlifRangeIterObject, step);
    oc[j++] = offsetof(AlifRangeIterObject, len);
    size_t orr[25] = {0};
    alifRustEval_objectLayout(orr);
    int obad = 0;
    for (size_t k = 0; k < 25; k++) {
        if (oc[k] != orr[k]) { printf("OBJ MISMATCH %zu: cpp=%zu rust=%zu\n", k, oc[k], orr[k]); obad++; }
    }
    printf("%d/%d object match\n", 25 - obad, 25);
    return (bad != 0) || (obad != 0);
}
