// Tokenizer-only benchmark harness: lex a .alif source, no parse, no execution.
//
// The counterpart of rust-port/lexer's alif-lex, built so the two lexers can be
// measured on the same input through the same entry point the interpreter uses:
// _alifTokenizer_fromUTF8 + alifTokenizer_get, which is what the C++ path of the
// interpreter calls. It reports the same two numbers alif-lex reports in its
// bench mode - milliseconds per run and the token count - so a difference in the
// numbers cannot come from a difference in what was counted.
//
//   cd linuxBuild/build && ./lexbench-cpp /tmp/lexbench.alif 5
//
// Build: make -C linuxBuild lexbench-cpp
#include "alif.h"
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <chrono>

#include "AlifCore_InitConfig.h"
#include "AlifCore_Memory.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_LifeCycle.h"
#include "AlifLifeCycle.h"
#include "AlifLexer.h"
#include "Tokenizer.h"
#include "AlifCore_Token.h"

int main(int argc, char** argv) {
    if (argc < 3) {
        fprintf(stderr, "usage: lexbench-cpp <file> <reps>\n");
        return 2;
    }
    int reps = atoi(argv[2]);
    if (reps < 1) { reps = 1; }
    if (ALIFSTATUS_EXCEPTION(_alifRuntime_initialize())) { fprintf(stderr, "runtime init failed\n"); return 2; }
    if (alif_mainMemoryInit() < 1) { fprintf(stderr, "mem init failed\n"); return 2; }
    AlifConfig config{};
    alifConfig_initAlifConfig(&config);
    if (ALIFSTATUS_EXCEPTION(alifConfig_setBytesArgv(&config, (AlifSizeT)argc, argv))) return 2;
    if (ALIFSTATUS_EXCEPTION(alif_initFromConfig(&config))) return 2;

    FILE* fp = fopen(argv[1], "rb");
    if (!fp) { perror("open"); return 2; }
    fseek(fp, 0, SEEK_END);
    long size = ftell(fp);
    fseek(fp, 0, SEEK_SET);
    char* buf = (char*)malloc(size + 1);
    if (fread(buf, 1, size, fp) != (size_t)size) { fprintf(stderr, "read failed\n"); return 2; }
    buf[size] = 0;
    fclose(fp);

    double best = 0;
    long count = 0;
    for (int r = 0; r < reps; r++) {
        auto t0 = std::chrono::steady_clock::now();
        TokenState* tok = _alifTokenizer_fromUTF8(buf, size, 0);
        if (!tok) { fprintf(stderr, "tokenizer init failed\n"); return 2; }
        count = 0;
        AlifToken token{};
        while (true) {
            AlifIntT type = alifTokenizer_get(tok, &token);
            if (type < 0) { break; }
            count++;
            if (type == ENDMARKER || type == ERRORTOKEN) { break; }
        }
        alifTokenizer_free(tok);
        auto t1 = std::chrono::steady_clock::now();
        double ms = std::chrono::duration<double, std::milli>(t1 - t0).count();
        if (r == 0 || ms < best) { best = ms; }
        printf("run %d: %.1f ms (%ld tokens)\n", r + 1, ms, count);
    }
    printf("best %.1f ms, tokens %ld\n", best, count);
    return 0;
}
