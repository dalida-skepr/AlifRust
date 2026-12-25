// Switches the C++ lexer entry point over to the Rust one.
//
// AlifLexer.h declares alifTokenizer_get with C++ linkage, so callers reference
// the mangled symbol. This file defines that same function (same signature, so
// the same mangled name) and forwards to the Rust implementation, which the
// crate exports as extern "C" alifRustTokenizer_get. Building with
// USE_RUST_LEXER=1 leaves AlifLexer.o out of the link and compiles this instead.
#include "alif.h"
#include "AlifLexer.h"

extern "C" int alifRustTokenizer_get(TokenState* _state, AlifToken* _token);

AlifIntT alifTokenizer_get(TokenState* _state, AlifToken* _token) {
    return alifRustTokenizer_get(_state, _token);
}
