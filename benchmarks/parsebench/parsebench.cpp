// Parse-only benchmark harness: tokenize + parse a .alif source, no execution.
// Same shape as tokbench: prints per-run times and the best, plus a checksum of
// the produced AST so a faster run that parsed something different is visible.
#include "alif.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <chrono>

#include "AlifCore_AST.h"
#include "AlifCore_Parser.h"
#include "AlifCore_ASTState.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_Memory.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_LifeCycle.h"
#include "AlifLifeCycle.h"
#include "AlifParserEngine.h"
#include "AlifCore_Compile.h"
#include "AlifCore_Code.h"
#include "AlifLexer.h"
#include "Tokenizer.h"

static unsigned long long g_hash = 1469598103934665603ULL;   // FNV-1a
static void mix(unsigned long long v) {
    g_hash ^= v;
    g_hash *= 1099511628211ULL;
}

static void walkStmtSeq(ASDLStmtSeq* seq, int depth);
static void walkExpr(ExprTy e, int depth);

static void walkStmtSeq(ASDLStmtSeq* seq, int depth) {
    if (!seq || depth > 400) return;
    mix((unsigned long long)seq->size);
    for (AlifSizeT i = 0; i < seq->size; i++) {
        StmtTy s = seq->typedElements[i];
        if (!s) { mix(0xFFFF); continue; }
        mix((unsigned long long)s->type);
        mix((unsigned long long)s->lineNo);
        switch (s->type) {
        case FunctionDefK: walkStmtSeq(s->V.functionDef.body, depth + 1); break;
        case ClassDefK: walkStmtSeq(s->V.classDef.body, depth + 1); break;
        case ForK: walkStmtSeq(s->V.for_.body, depth + 1); walkStmtSeq(s->V.for_.then, depth + 1); break;
        case WhileK: walkStmtSeq(s->V.while_.body, depth + 1); walkStmtSeq(s->V.while_.then, depth + 1); break;
        case IfK: walkStmtSeq(s->V.if_.body, depth + 1); walkStmtSeq(s->V.if_.else_, depth + 1); break;
        case WithK: walkStmtSeq(s->V.with_.body, depth + 1); break;
        case TryK: walkStmtSeq(s->V.try_.body, depth + 1); walkStmtSeq(s->V.try_.else_, depth + 1);
                   walkStmtSeq(s->V.try_.finalBody, depth + 1); break;
        default: break;
        }
    }
}

#ifdef ALIF_RUST_PARSER
// Only the USE_RUST_PARSER build links these; in a plain C++ build the symbols do
// not exist, and declaring them unconditionally is what stopped this harness from
// building the C++ side at all.
extern "C" void* alifRustParser_parseFile(AlifParser*);
extern "C" void alifRustP_initKeywords(AlifParser*);
#endif

int main(int argc, char** argv) {
    int rustMode = 0;
    int compileMode = 0;
    while (argc >= 2 and argv[1][0] == '-') {
        if (strcmp(argv[1], "--rust") == 0) { rustMode = 1; }
        else if (strcmp(argv[1], "--compile") == 0) { compileMode = 1; }
        else { fprintf(stderr, "unknown flag %s\n", argv[1]); return 2; }
        argc--; argv++;
    }
    if (argc < 3) { fprintf(stderr, "usage: parsebench [--rust] <file> <reps>\n"); return 2; }
    int reps = atoi(argv[2]);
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

    AlifObject* name = alifUStr_fromString(argv[1]);
    double best = 0;
    unsigned long long hash = 0;
    long stmts = 0;
    for (int r = 0; r < reps; r++) {
        AlifASTMem* astMem = alifASTMem_new();
        g_hash = 1469598103934665603ULL;
        auto t0 = std::chrono::steady_clock::now();
        ModuleTy mod{};
#ifdef ALIF_RUST_PARSER
        if (rustMode) {
            TokenState* tok = _alifTokenizer_fromUTF8(buf, size, 0);
            if (!tok) { fprintf(stderr, "tokenizer init failed\n"); return 2; }
            AlifParser* p = (AlifParser*)alifParserEngine_parserNew(tok, 257, 0, 4, nullptr, astMem);
            alifRustP_initKeywords(p);
            mod = (ModuleTy)alifRustParser_parseFile(p);
            alifParserEngine_parserFree(p);
            alifTokenizer_free(tok);
        }
        else
#endif
        {
            // The configuration's own file-input entry point: in a USE_RUST_PARSER
            // build this is already the Rust parser, so one driver measures both.
            mod = _alifParser_astFromString(buf, name, 257 /*file input*/, nullptr, astMem);
        }
        auto t1 = std::chrono::steady_clock::now();
        double ms = std::chrono::duration<double, std::milli>(t1 - t0).count();
        if (mod == nullptr) { printf("run %d: PARSE_ERROR\n", r + 1); return 1; }
        if (compileMode) {
            AlifCompilerFlags cflags{};
            AlifCodeObject* co = _alifAST_compile((Module*)mod, name, &cflags, 1, astMem);
            if (co == nullptr) { printf("run %d: COMPILE_ERROR\n", r + 1); return 1; }
            mix((unsigned long long)co->stackSize);
            mix((unsigned long long)co->frameSize);
        }
        walkStmtSeq(mod->V.module.body, 0);
        stmts = mod->V.module.body ? mod->V.module.body->size : 0;
        printf("run %d: %.1f ms, %ld statements, asthash=%llu\n", r + 1, ms, stmts, g_hash);
        hash = g_hash;
        if (r == 0 || ms < best) best = ms;
    }
    printf("file=%s bytes=%ld statements=%ld best=%.1f ms asthash=%llu\n", argv[1], size, stmts, best, hash);
    return 0;
}
