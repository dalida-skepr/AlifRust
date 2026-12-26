// codebench: time parse+compile only, in one process, so process start-up does
// not drown the measurement. Same init as codedump; N repetitions per file.
#include "alif.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <chrono>

#include "AlifCore_AST.h"
#include "AlifCore_Parser.h"
#include "AlifCore_ASTState.h"
#include "AlifCore_Compile.h"
#include "AlifCore_Code.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_Memory.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_LifeCycle.h"
#include "AlifLifeCycle.h"

int main(int argc, char** argv) {
    if (argc < 3) { fprintf(stderr, "usage: codebench <reps> <file>...\n"); return 2; }
    if (ALIFSTATUS_EXCEPTION(_alifRuntime_initialize())) { fprintf(stderr, "runtime init failed\n"); return 2; }
    if (alif_mainMemoryInit() < 1) { fprintf(stderr, "mem init failed\n"); return 2; }
    AlifConfig config{};
    alifConfig_initAlifConfig(&config);
    // Only the program name: argv[1] here is the repetition count, and the
    // config validator rejects anything that is not a .alif file.
    if (ALIFSTATUS_EXCEPTION(alifConfig_setBytesArgv(&config, 1, argv))) return 2;
    if (ALIFSTATUS_EXCEPTION(alif_initFromConfig(&config))) return 2;

    int reps = atoi(argv[1]);
    double totalBest = 0;
    for (int f = 2; f < argc; f++) {
        FILE* fp = fopen(argv[f], "rb");
        if (!fp) { perror("open"); return 2; }
        fseek(fp, 0, SEEK_END); long size = ftell(fp); fseek(fp, 0, SEEK_SET);
        char* buf = (char*)malloc(size + 1);
        if (fread(buf, 1, size, fp) != (size_t)size) { fprintf(stderr, "read failed\n"); return 2; }
        buf[size] = 0; fclose(fp);

        double best = 1e18, sum = 0; int ok = 0;
        for (int r = 0; r < reps; r++) {
            AlifASTMem* astMem = alifASTMem_new();
            AlifObject* name = alifUStr_fromString(argv[f]);
            auto t0 = std::chrono::steady_clock::now();
            ModuleTy mod = _alifParser_astFromString(buf, name, 257, nullptr, astMem);
            AlifCompilerFlags flags{};
            AlifCodeObject* co = mod ? _alifAST_compile((Module*)mod, name, &flags, 1, astMem) : nullptr;
            auto t1 = std::chrono::steady_clock::now();
            double ms = std::chrono::duration<double, std::milli>(t1 - t0).count();
            if (!co) { fprintf(stderr, "%s: compile failed\n", argv[f]); return 1; }
            if (ms < best) best = ms;
            sum += ms; ok++;
        }
        printf("%-28s best %7.3f ms  mean %7.3f ms  (%d reps)\n", argv[f], best, sum / ok, ok);
        totalBest += best;
    }
    printf("%-28s best %7.3f ms\n", "TOTAL", totalBest);
    fflush(stdout);
    _Exit(0);
}
