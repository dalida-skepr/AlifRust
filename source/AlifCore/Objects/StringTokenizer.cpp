#include "alif.h"
#include "ErrorCode.h"

#include "Helpers.h"
#include "AlifTokenState.h"


static AlifIntT tok_underflowString(TokenState* _tokState) {
	char* end = strchr(_tokState->inp, '\n');
	if (end != nullptr) {
		end++;
	}
	else {
		end = strchr(_tokState->inp, '\0');
		if (end == _tokState->inp) {
			_tokState->done = E_EOF;
			return 0;
		}
	}
	if (_tokState->start == nullptr) {
		_tokState->buf = _tokState->cur;
	}
	_tokState->lineStart = _tokState->cur;
	LINE_ADVANCE();
	_tokState->inp = end;
	return 1;
}


static AlifIntT buf_getc(TokenState* tok) {
	return ALIF_CHARMASK(*tok->string++);
}

/* Unfetch a byte from TOK, using the string buffer. */
static void buf_ungetc(AlifIntT c, TokenState* tok) {
	tok->string--;
}

/* Set the readline function for TOK to ENC. For the string-based
   tokenizer, this means to just record the encoding. */
static AlifIntT buf_setreadl(TokenState* tok, const char* enc) {
	tok->enc = enc;
	return 1;
}


extern "C" void* alifRustTokenizer_decodeStr(const char*, int32_t, void*, int32_t);

static char* decode_str(const char* input, AlifIntT single,
	TokenState* tok, AlifIntT preserve_crlf) {
	/* القرار كله في رست (`rust-port/runtime/src/tokenizer.rs`)؛ الحقول تُقرأ وتُكتب
	   عبر جسور عنوان (وصول لا نسخ)، والدوال المساعدة تُنادى بجسور. */
	return (char*)alifRustTokenizer_decodeStr(input, (int32_t)single, (void*)tok,
		(int32_t)preserve_crlf);
}


TokenState* _alifTokenizer_fromString(const char* _str,
	AlifIntT _execInput, AlifIntT _preserveCRIF) {
	TokenState* tok = alifTokenizer_tokNew();
	char* decoded{};

	if (tok == nullptr)
		return nullptr;
	decoded = decode_str(_str, _execInput, tok, _preserveCRIF);
	if (decoded == nullptr) {
		alifTokenizer_free(tok);
		return nullptr;
	}

	tok->buf = tok->cur = tok->inp = decoded;
	tok->end = decoded;
	tok->underflow = &tok_underflowString;
	return tok;
}

/* --- جسور رست لـ`decode_str` (الحالة والدوال المساعدة ملفّية هنا) --- */
extern "C" void* alifRustC_tokInputAddr(void* _t) { return (void*)&((TokenState*)_t)->input; }
extern "C" void* alifRustC_tokStringAddr(void* _t) { return (void*)&((TokenState*)_t)->string; }
extern "C" void* alifRustC_tokEncAddr(void* _t) { return (void*)&((TokenState*)_t)->enc; }
extern "C" void* alifRustC_tokDecodingBufferAddr(void* _t) {
	return (void*)&((TokenState*)_t)->decodingBuffer;
}
extern "C" int32_t alifRustC_tokDecodingState(void* _t) {
	return (int32_t)((TokenState*)_t)->decodingState;
}
extern "C" char* alifRustC_tokTranslateNewlines(const char* _in, int32_t _single,
		int32_t _preserve, void* _t) {
	return _alifTokenizer_translateNewlines(_in, _single, _preserve, (TokenState*)_t);
}
extern "C" int32_t alifRustC_tokCheckBom(void* _t) {
	return _alifTokenizer_checkBom(buf_getc, buf_ungetc, buf_setreadl, (TokenState*)_t) ? 1 : 0;
}
extern "C" void* alifRustC_tokTranslateIntoUtf8(char* _s, const char* _enc) {
	return (void*)_alifTokenizer_translateIntoUTF8(_s, _enc);
}
extern "C" int32_t alifRustC_tokCheckCodingSpec(const char* _s, int64_t _len, void* _t) {
	return _alifTokenizer_checkCodingSpec(_s, (AlifSizeT)_len, (TokenState*)_t,
		buf_setreadl) ? 1 : 0;
}
extern "C" char* alifRustC_tokErrorRet(void* _t) { return _alifTokenizer_errorRet((TokenState*)_t); }
extern "C" char* alifRustC_tokBytesAsString(void* _o) {
	return alifBytes_asString((AlifObject*)_o);
}
