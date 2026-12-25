// extern "C" bridges so the Rust parser rules can call AlifCore's parser engine.
#include "alif.h"
#include "AlifParserEngine.h"
#include "AlifCore_AST.h"

extern "C" int alifRustP_fillToken(AlifParser* p) { return alifParserEngine_fillToken(p); }
extern "C" void* alifRustP_nameToken(AlifParser* p) { return (void*)alifParserEngine_nameToken(p); }
extern "C" void* alifRustP_parserNew(void* tok, int startRule, int flags, int featureVersion,
        int* errCode, void* astMem) {
    return (void*)alifParserEngine_parserNew((TokenState*)tok, startRule, flags, featureVersion, errCode, (AlifASTMem*)astMem);
}
extern "C" void alifRustP_parserFree(void* p) { alifParserEngine_parserFree((AlifParser*)p); }
extern "C" void* alifRustP_numberToken(AlifParser* p) { return (void*)alifParserEngine_numberToken(p); }
extern "C" void* alifRustP_expectToken(AlifParser* p, int type) { return (void*)alifParserEngine_expectToken(p, type); }
extern "C" void* alifRustP_lastNonWhitespace(AlifParser* p) { return (void*)alifParserEngine_getLastNonWhitespaceToken(p); }
extern "C" void* alifRustP_constant(void* val, void* type, int a, int b, int c, int d, void* astMem) {
    return (void*)alifAST_constant((Constant)val, (String)type, a, b, c, d, (AlifASTMem*)astMem);
}
extern "C" void* alifRustP_alifTrue() { return ALIF_TRUE; }
extern "C" void* alifRustP_alifFalse() { return ALIF_FALSE; }
extern "C" void* alifRustP_alifNone() { return ALIF_NONE; }
extern "C" void alifRustP_initKeywords(AlifParser* p);
