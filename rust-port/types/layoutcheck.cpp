// Compares the C++ struct offsets with the Rust constants in src/layout.rs.
// A wrong offset is a wrong answer, not a crash, so this runs before the hot
// primitives are used: 10 numbers, printed, plus a count of mismatches.
#include "alif.h"
#include "AlifCore_Object.h"
#include "TupleObject.h"
#include "DescrObject.h"
#include <cstdio>
#include <cstddef>

extern "C" void alifRustTypes_layout(size_t*);

int main() {
    size_t c[29];
    size_t i = 0;
    c[i++] = sizeof(AlifObject);
    c[i++] = offsetof(AlifObject, type);
    c[i++] = offsetof(AlifTypeObject, basicSize);
    c[i++] = offsetof(AlifTypeObject, itemSize);
    c[i++] = offsetof(AlifTypeObject, flags);
    c[i++] = offsetof(AlifTypeObject, alloc);
    c[i++] = (size_t)ALIF_TPFLAGS_PREHEADER;
    c[i++] = (size_t)ALIF_TPFLAGS_INLINE_VALUES;
    c[i++] = (size_t)ALIF_TPFLAGS_HAVE_GC;
    c[i++] = (size_t)SIZEOF_VOID_P;
    c[i++] = offsetof(AlifTypeObject, base);
    c[i++] = offsetof(AlifTypeObject, mro);
    c[i++] = offsetof(AlifVarObject, objSize);
    c[i++] = offsetof(AlifTupleObject, item);
    c[i++] = sizeof(AlifMemberDef);
    c[i++] = offsetof(AlifMemberDef, type);
    c[i++] = offsetof(AlifMemberDef, offset);
    c[i++] = offsetof(AlifMemberDef, flags);
    c[i++] = sizeof(TypeCacheEntry);
    c[i++] = offsetof(TypeCacheEntry, version);
    c[i++] = offsetof(TypeCacheEntry, sequence);
    c[i++] = offsetof(TypeCacheEntry, name);
    c[i++] = offsetof(TypeCacheEntry, value);
    c[i++] = offsetof(AlifTypeObject, versionTag);
    c[i++] = offsetof(AlifTypeObject, traverse);
    c[i++] = offsetof(AlifTypeObject, weakListOffset);
    c[i++] = offsetof(AlifTypeObject, dictOffset);

    size_t r[29] = {0};
    alifRustTypes_layout(r);
    int bad = 0;
    for (size_t k = 0; k < 29; k++) {
        if (c[k] != r[k]) { printf("MISMATCH %zu: cpp=%zu rust=%zu\n", k, c[k], r[k]); bad++; }
    }
    printf("%d/%d match\n", 29 - bad, 29);
    return bad ? 1 : 0;
}
