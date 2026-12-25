// extern "C" shims so the Rust tokenizer can reach AlifCore's C++ helpers.
#include "alif.h"
#include "AlifTokenState.h"
#include "Helpers.h"
#include "AlifLexer.h"

extern "C" int alifRust_syntaxError(TokenState* s, const char* msg) {
    return alifTokenizer_syntaxError(s, "%s", msg);
}
extern "C" int alifRust_indentError(TokenState* s) {
    return _alifTokenizer_indentError(s);
}
extern "C" int alifRust_updateFStringExpr(TokenState* s, int c) {
    return alifLexer_updateFStringExpr(s, c);
}
