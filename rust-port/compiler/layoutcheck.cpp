// Compares the C++ compiler struct layout with the Rust mirror's.
#include "alif.h"
#include <cstdio>
#include <cstddef>
#include "AlifCore_Compile.h"
#include "AlifCore_SymTable.h"
#include "AlifCore_InstructionSequence.h"

// The private structs live in AlifCompile.cpp; repeat them here for the check.
class CompilerUnitCheck {
public:
	AlifSTEntryObject* ste{};
	AlifIntT scopeType{};
	AlifObject* private_{};
	AlifObject* staticAttributes{};
	AlifObject* deferredAnnotations{};
	AlifInstructionSequence* instrSequence{};
	AlifIntT nfBlocks{};
	AlifIntT inInlinedComp{};
	AlifCompileFBlockInfo fBlock[21]{};
	AlifCompileCodeUnitMetadata metadata{};
};
class AlifCompilerCheck {
public:
	AlifObject* filename{};
	AlifSymTable* st{};
	AlifFutureFeatures future{};
	AlifCompilerFlags flags{};
	AlifIntT optimize{};
	AlifIntT interactive{};
	AlifObject* constCache{};
	CompilerUnitCheck* u_{};
	AlifObject* stack{};
	bool saveNestedSeqs{};
};

extern "C" void alifRustCompiler_layout(size_t*);

int main() {
    size_t c[33];
    int i = 0;
    c[i++] = sizeof(AlifSourceLocation);
    c[i++] = sizeof(AlifJumpTargetLabel);
    c[i++] = sizeof(AlifFutureFeatures);
    c[i++] = sizeof(AlifCompilerFlags);
    c[i++] = sizeof(AlifCompileCodeUnitMetadata);
    c[i++] = sizeof(AlifCompileFBlockInfo);
    c[i++] = sizeof(CompilerUnitCheck);
    c[i++] = sizeof(AlifCompilerCheck);
    c[i++] = alignof(AlifCompilerCheck);
    c[i++] = offsetof(AlifCompilerCheck, filename);
    c[i++] = offsetof(AlifCompilerCheck, st);
    c[i++] = offsetof(AlifCompilerCheck, future);
    c[i++] = offsetof(AlifCompilerCheck, flags);
    c[i++] = offsetof(AlifCompilerCheck, optimize);
    c[i++] = offsetof(AlifCompilerCheck, interactive);
    c[i++] = offsetof(AlifCompilerCheck, constCache);
    c[i++] = offsetof(AlifCompilerCheck, u_);
    c[i++] = offsetof(AlifCompilerCheck, stack);
    c[i++] = offsetof(AlifCompilerCheck, saveNestedSeqs);
    c[i++] = offsetof(CompilerUnitCheck, ste);
    c[i++] = offsetof(CompilerUnitCheck, scopeType);
    c[i++] = offsetof(CompilerUnitCheck, private_);
    c[i++] = offsetof(CompilerUnitCheck, staticAttributes);
    c[i++] = offsetof(CompilerUnitCheck, deferredAnnotations);
    c[i++] = offsetof(CompilerUnitCheck, instrSequence);
    c[i++] = offsetof(CompilerUnitCheck, nfBlocks);
    c[i++] = offsetof(CompilerUnitCheck, inInlinedComp);
    c[i++] = offsetof(CompilerUnitCheck, fBlock);
    c[i++] = offsetof(CompilerUnitCheck, metadata);
    c[i++] = offsetof(AlifCompileCodeUnitMetadata, consts);
    c[i++] = offsetof(AlifCompileCodeUnitMetadata, argCount);
    c[i++] = offsetof(AlifCompileCodeUnitMetadata, firstLineno);
    c[i++] = offsetof(AlifCompileFBlockInfo, datum);

    size_t r[33];
    alifRustCompiler_layout(r);
    int bad = 0;
    for (int k = 0; k < 33; k++) {
        if (c[k] != r[k]) { printf("MISMATCH at %d: cpp=%zu rust=%zu\n", k, c[k], r[k]); bad++; }
    }
    printf("%d/%d match\n", 33 - bad, 33);
    return bad ? 1 : 0;
}
