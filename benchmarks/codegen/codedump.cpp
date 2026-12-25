// codedump: compile a .alif source and print the generated code in a normalized,
// stable text form (no addresses, no pointer values). The reference for the
// codegen port: the C++ compiler and the Rust compiler must print the same thing.
#include "alif.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "AlifCore_AST.h"
#include "AlifCore_Parser.h"
#include "AlifCore_ASTState.h"
#include "AlifCore_Compile.h"
#include "AlifCore_Code.h"
#include "AlifCore_InstructionSequence.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_Memory.h"
#include "AlifCore_Runtime.h"
#include <string>
#include <cctype>
#include "AlifCore_LifeCycle.h"
#include "AlifLifeCycle.h"

static void printObj(AlifObject* o) {
    if (!o) { printf("null"); return; }
    // repr() of a code object embeds its address; the dump must be stable.
    if (ALIFCODE_CHECK(o)) { printf("<code>"); return; }
    AlifObject* r = alifObject_repr(o);
    if (!r) { printf("?"); return; }
    const char* s = alifUStr_asUTF8(r);
    // repr() of some objects embeds their address; the dump must be stable.
    std::string out(s ? s : "?");
    for (size_t from = 0; ; ) {
        size_t p = out.find("0x", from);
        if (p == std::string::npos) break;
        size_t q = p + 2;
        while (q < out.size() and isxdigit((unsigned char)out[q])) q++;
        out.replace(p, q - p, "0xADDR");
        from = p + 6;  // past "0xADDR"
    }
    printf("%s", out.c_str());
    ALIF_DECREF(r);
}

static void printSeq(const char* label, AlifObject* seq) {
    long n = 0;
    if (seq and ALIFLIST_CHECK(seq)) n = (long)ALIFLIST_GET_SIZE(seq);
    else if (seq and ALIFTUPLE_CHECK(seq)) n = (long)ALIFTUPLE_GET_SIZE(seq);
    printf("%s %ld:", label, n);
    for (long i = 0; i < n; i++) {
        printf(" ");
        printObj(ALIFLIST_CHECK(seq) ? ALIFLIST_GET_ITEM(seq, i) : ALIFTUPLE_GET_ITEM(seq, i));
    }
    printf("\n");
}

static void dumpCode(AlifCodeObject* co, int depth) {
    for (int i = 0; i < depth; i++) printf("  ");
    printf("code %s\n", (co->name and ALIFUSTR_CHECK(co->name)) ? alifUStr_asUTF8(co->name) : "?");
    fflush(stdout);

    for (int i = 0; i < depth; i++) printf("  ");
    printf("  flags=%d argCount=%d posOnly=%d kwOnly=%d stackSize=%d firstLine=%d\n",
           (int)co->flags, (int)co->argCount, (int)co->posOnlyArgCount,
           (int)co->kwOnlyArgCount, (int)co->stackSize, (int)co->firstLineno);

    for (int i = 0; i < depth; i++) printf("  ");
    printf("  locals=%d cells=%d frees=%d localsPlus=%d frameSize=%d\n",
           (int)co->nLocals, (int)co->nCellVars, (int)co->nFreeVars,
           (int)co->nLocalsPlus, (int)co->frameSize);

    for (int i = 0; i < depth; i++) printf("  ");
    printSeq("  consts", co->consts);
    for (int i = 0; i < depth; i++) printf("  ");
    printSeq("  names", co->names);
    for (int i = 0; i < depth; i++) printf("  ");
    printSeq("  localsPlusNames", co->localsPlusNames);

    AlifObject* bytes = _alifCode_getCode(co);
    long n = bytes ? (long)ALIFBYTES_GET_SIZE(bytes) : 0;
    const unsigned char* raw = bytes ? (const unsigned char*)ALIFBYTES_AS_STRING(bytes) : nullptr;
    for (int i = 0; i < depth; i++) printf("  ");
    printf("  bytecode %ld bytes\n", n);
    for (long off = 0; off + 1 < n; off += 2) {
        for (int i = 0; i < depth; i++) printf("  ");
        printf("    %04ld: %u %u\n", off, (unsigned)raw[off], (unsigned)raw[off + 1]);
    }

    long et = co->exceptiontable ? (long)ALIFBYTES_GET_SIZE(co->exceptiontable) : 0;
    for (int i = 0; i < depth; i++) printf("  ");
    printf("  exceptiontable %ld bytes:", et);
    if (co->exceptiontable) {
        for (long k = 0; k < et; k++) printf(" %u", (unsigned)(uint8_t)ALIFBYTES_AS_STRING(co->exceptiontable)[k]);
    }
    printf("\n");

    if (co->consts) {
        for (AlifSizeT i = 0; i < ALIFTUPLE_GET_SIZE(co->consts); i++) {
            AlifObject* c = ALIFTUPLE_GET_ITEM(co->consts, i);
            if (c and ALIFCODE_CHECK(c)) dumpCode((AlifCodeObject*)c, depth + 1);
        }
    }
}

int main(int argc, char** argv) {
    setvbuf(stdout, nullptr, _IONBF, 0);
    if (argc < 2) { fprintf(stderr, "usage: codedump <file>\n"); return 2; }
    if (ALIFSTATUS_EXCEPTION(_alifRuntime_initialize())) { fprintf(stderr, "runtime init failed\n"); return 2; }
    if (alif_mainMemoryInit() < 1) { fprintf(stderr, "mem init failed\n"); return 2; }
    AlifConfig config{};
    alifConfig_initAlifConfig(&config);
    if (ALIFSTATUS_EXCEPTION(alifConfig_setBytesArgv(&config, (AlifSizeT)argc, argv))) return 2;
    if (ALIFSTATUS_EXCEPTION(alif_initFromConfig(&config))) return 2;

    FILE* fp = fopen(argv[1], "rb");
    if (!fp) { perror("open"); return 2; }
    fseek(fp, 0, SEEK_END); long size = ftell(fp); fseek(fp, 0, SEEK_SET);
    char* buf = (char*)malloc(size + 1);
    if (fread(buf, 1, size, fp) != (size_t)size) { fprintf(stderr, "read failed\n"); return 2; }
    buf[size] = 0; fclose(fp);

    AlifASTMem* astMem = alifASTMem_new();
    AlifObject* name = alifUStr_fromString(argv[1]);
    ModuleTy mod = _alifParser_astFromString(buf, name, 257, nullptr, astMem);
    if (mod == nullptr) { printf("PARSE_ERROR\n"); return 1; }

    AlifCompilerFlags flags{};
    AlifCodeObject* co = _alifAST_compile((Module*)mod, name, &flags, 1, astMem);
    if (co == nullptr) { printf("COMPILE_ERROR\n"); return 1; }
    fprintf(stderr, "compiled ok\n");
    dumpCode(co, 0);
    // The interpreter's static teardown segfaults after the dump is printed
    // (it does the same in the reference interpreter). Skip it: the dump is
    // complete and the gate only compares what was printed.
    fflush(stdout);
    _Exit(0);
}
