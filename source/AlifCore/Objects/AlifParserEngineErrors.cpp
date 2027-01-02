#include "alif.h"
#include "ErrorCode.h"

#include "AlifCore_Errors.h"
#include "AlifTokenState.h"
#include "AlifLexer.h"
#include "AlifParserEngine.h"





static inline void raise_unclosedParenthesesError(AlifParser* p) { // 51
	AlifIntT errorLineno = p->tok->parenLineNoStack[p->tok->level - 1];
	AlifIntT errorCol = p->tok->parenColStack[p->tok->level - 1];
	_raiseError_knownLocation(p, _alifExcSyntaxError_,
		errorLineno, errorCol, errorLineno, -1,
		"'%c' لم يتم إغلاق القوس",
		p->tok->parenStack[p->tok->level - 1]);
}


AlifIntT _alifParserEngine_tokenizerError(AlifParser* p) { // 61
	if (alifErr_occurred()) {
		return -1;
	}

	const char* msg = nullptr;
	AlifObject* errtype = _alifExcSyntaxError_;
	AlifSizeT col_offset = -1;
	p->errorIndicator = 1;
	switch (p->tok->done) {
	case E_TOKEN:
		msg = "invalid token";
		break;
	case E_EOF:
		if (p->tok->level) {
			//raiseUnclosedParentheses_error(p);
		}
		else {
			//RAISE_SYNTAX_ERROR("unexpected EOF while parsing");
		}
		return -1;
	case E_DEDENT:
		//RAISE_INDENTATION_ERROR("unindent does not match any outer indentation level");
		return -1;
	case E_INTR:
		if (!alifErr_occurred()) {
			//alifErr_setNone(_alifExcKeyboardInterrupt_);
		}
		return -1;
	case E_NOMEM:
		//alifErr_noMemory();
		return -1;
	case E_TABSPACE:
		//errtype = _alifExcTabError_;
		msg = "inconsistent use of tabs and spaces in indentation";
		break;
	case E_TOODEEP:
		errtype = _alifExcIndentationError_;
		msg = "تم إضافة مستويات كثيرة من المسافة البادئة";
		break;
	case E_LINECONT: {
		col_offset = p->tok->cur - p->tok->buf - 1;
		msg = "حرف غير متوقع بعد حرف استمرار السطر";
		break;
	}
	case E_COLUMNOVERFLOW:
		alifErr_setString(_alifExcOverflowError_,
			"عمود إزاحة المحلل تجاوز الحد المسموح - سطر المصدر كبير جدًا");
		return -1;
	default:
		msg = "خطأ في المحلل غير معروف";
	}

	_raiseError_knownLocation(p, errtype, p->tok->lineNo,
		col_offset >= 0 ? col_offset : 0,
		p->tok->lineNo, -1, msg);
	return -1;
}



static AlifIntT _alifParserEngine_tokenizeFullSourceToCheckForErrors(AlifParser* _p) { // 155
	// Tokenize the whole input to see if there are any tokenization
	// errors such as mismatching parentheses. These will get priority
	// over generic syntax errors only if the line number of the error is
	// before the one that we had for the generic error.

	// We don't want to tokenize to the end for interactive input
	if (_p->tok->prompt != nullptr) {
		return 0;
	}

	AlifObject* type{}, * value{}, * traceback{};
	alifErr_fetch(&type, &value, &traceback);

	AlifPToken* currentToken = _p->knownErrToken != nullptr
		? _p->knownErrToken : _p->tokens[_p->fill - 1];
	AlifSizeT currentErrLine = currentToken->lineNo;

	AlifIntT ret = 0;
	AlifToken new_token{};
	//_alifToken_init(&new_token); ?!

	for (;;) {
		switch (alifTokenizer_get(_p->tok, &new_token)) {
		case ERRORTOKEN:
			if (alifErr_occurred()) {
				ret = -1;
				goto exit;
			}
			if (_p->tok->level != 0) {
				AlifIntT errorLineno = _p->tok->parenLineNoStack[_p->tok->level - 1];
				if (currentErrLine > errorLineno) {
					raise_unclosedParenthesesError(_p);
					ret = -1;
					goto exit;
				}
			}
			break;
		case ENDMARKER:
			break;
		default:
			continue;
		}
		break;
	}


exit:
	_alifToken_free(&new_token);
	if (alifErr_occurred() and _p->tok->tokModeStackIndex <= 0) {
		ALIF_XDECREF(value);
		ALIF_XDECREF(type);
		ALIF_XDECREF(traceback);
	}
	else {
		alifErr_restore(type, value, traceback);
	}
	return ret;
}


void* _alifParserEngine_raiseError(AlifParser* _p, AlifObject* _errtype,
	AlifIntT _useMark, const char* _errmsg, ...) { // 219
	if (_p->errorIndicator and alifErr_occurred()) {
		return nullptr;
	}
	if (_p->fill == 0) {
		va_list va;
		va_start(va, _errmsg);
		_alifParserEngine_raiseErrorKnownLocation(_p, _errtype, 0, 0, 0, -1, _errmsg, va);
		va_end(va);
		return nullptr;
	}
	if (_useMark and _p->mark == _p->fill
		and alifParserEngine_fillToken(_p) < 0)
	{
		_p->errorIndicator = 1;
		return nullptr;
	}
	AlifPToken* t = _p->knownErrToken != nullptr
		? _p->knownErrToken
		: _p->tokens[_useMark ? _p->mark : _p->fill - 1];
	AlifSizeT colOffset;
	AlifSizeT endColOffset = -1;
	if (t->colOffset == -1) {
		if (_p->tok->cur == _p->tok->buf) {
			colOffset = 0;
		}
		else {
			const char* start = _p->tok->buf ? _p->tok->lineStart : _p->tok->buf;
			colOffset = ALIF_SAFE_DOWNCAST(_p->tok->cur - start, intptr_t, int);
		}
	}
	else {
		colOffset = t->colOffset + 1;
	}

	if (t->endColOffset != -1) {
		endColOffset = t->endColOffset + 1;
	}

	va_list va;
	va_start(va, _errmsg);
	_alifParserEngine_raiseErrorKnownLocation(_p, _errtype, t->lineNo,
		colOffset, t->endLineNo, endColOffset, _errmsg, va);
	va_end(va);

	return nullptr;
}


static AlifObject* getErrorLine_fromTokenizerBuffers(AlifParser* _p, AlifSizeT _lineno) { // 265
	/* If the file descriptor is interactive, the source lines of the current
	 * (multi-line) statement are stored in p->tok->interactive_src_start.
	 * If not, we're parsing from a string, which means that the whole source
	 * is stored in p->tok->str. */
	char* curLine = _p->tok->interactive ? _p->tok->interactiveSrcStart : _p->tok->string;
	if (curLine == nullptr) {
		return alif_getConstant(ALIF_CONSTANT_EMPTY_STR);
	}

	AlifSizeT relativeLineno = _p->startingLineNo ? _lineno - _p->startingLineNo + 1 : _lineno;
	const char* bufEnd = _p->tok->interactive ? _p->tok->interactiveSrcEnd : _p->tok->inp;

	if (bufEnd < curLine) {
		bufEnd = curLine + strlen(curLine);
	}

	for (int i = 0; i < relativeLineno - 1; i++) {
		char* new_line = strchr(curLine, '\n');
		if (new_line == nullptr or new_line + 1 > bufEnd) {
			break;
		}
		curLine = new_line + 1;
	}

	char* next_newline;
	if ((next_newline = strchr(curLine, '\n')) == nullptr) { // This is the last line
		next_newline = curLine + strlen(curLine);
	}
	return alifUStr_decodeUTF8(curLine, next_newline - curLine, "replace");
}


void* _alifParserEngine_raiseErrorKnownLocation(AlifParser* _p, AlifObject* _errtype,
	AlifSizeT _lineno, AlifSizeT _colOffset,
	AlifSizeT _endLineno, AlifSizeT _endColOffset,
	const char* _errmsg, va_list _va) { // 308
	// Bail out if we already have an error set.
	if (_p->errorIndicator and alifErr_occurred()) {
		return nullptr;
	}
	AlifObject* value = nullptr;
	AlifObject* errstr = nullptr;
	AlifObject* errorLine = nullptr;
	AlifObject* tmp = nullptr;
	_p->errorIndicator = 1;

	if (_endLineno == CURRENT_POS) {
		_endLineno = _p->tok->lineNo;
	}
	if (_endColOffset == CURRENT_POS) {
		_endColOffset = _p->tok->cur - _p->tok->lineStart;
	}

	errstr = alifUStr_fromFormatV(_errmsg, _va);
	if (!errstr) {
		goto error;
	}

	if (_p->tok->interactive and _p->tok->interactiveSrcStart != nullptr) {
		errorLine = getErrorLine_fromTokenizerBuffers(_p, _lineno);
	}
	else if (_p->startRule == ALIF_FILE_INPUT) {
		errorLine = _alifErr_programDecodedTextObject(_p->tok->fn,
			(AlifIntT)_lineno, _p->tok->encoding);
	}

	if (!errorLine) {
		if (_p->tok->lineNo <= _lineno and _p->tok->inp > _p->tok->buf) {
			AlifSizeT size = _p->tok->inp - _p->tok->buf;
			errorLine = alifUStr_decodeUTF8(_p->tok->buf, size, "replace");
		}
		else if (_p->tok->fp == nullptr or _p->tok->fp == stdin) {
			errorLine = getErrorLine_fromTokenizerBuffers(_p, _lineno);
		}
		else {
			errorLine = alif_getConstant(ALIF_CONSTANT_EMPTY_STR);
		}
		if (!errorLine) {
			goto error;
		}
	}

	AlifSizeT colNumber;
	colNumber = _colOffset;
	AlifSizeT endColNumber;
	endColNumber = _endColOffset;

	colNumber = _alifParserEngine_byteOffsetToCharacterOffset(errorLine, _colOffset);
	if (colNumber < 0) {
		goto error;
	}

	if (_endColOffset > 0) {
		endColNumber = _alifParserEngine_byteOffsetToCharacterOffset(errorLine, _endColOffset);
		if (endColNumber < 0) {
			goto error;
		}
	}

	/* رسالة بشرية: السطر والعمود، ثم سطر المصدر، ثم مؤشر. لا tuple ولا أرقام بايتات. */
	{
		const char* msgUtf8 = alifUStr_asUTF8(errstr);
		const char* lineUtf8 = alifUStr_asUTF8(errorLine);
		const char* hint = nullptr;
		AlifSizeT caret = colNumber > 0 ? (AlifSizeT)(colNumber - 1) : 0;
		char* pad{};

		/* تلميح واحد فقط. الأول من نص الرسالة، والثاني من محرف المصدر عند العمود:
		   '%' ليست عملية في ألف، والباقي بـ'\\' — ورسالتها العامة لا تقول ذلك. */
		if (msgUtf8 != nullptr and strstr(msgUtf8, "استمرار السطر") != nullptr) {
			hint = " — القسمة بـ'\\'، و'/' استمرار سطر، والتعليق بـ'#'";
		}
		else if (lineUtf8 != nullptr and colNumber > 0) {
			/* نمشي بالمحارف لا بالبايتات، فالنص عربي. */
			AlifSizeT want = colNumber - 1;
			AlifSizeT seen = 0;
			const char* p = lineUtf8;
			while (*p != '\0' and seen < want) {
				unsigned char ch = (unsigned char)*p;
				p += ((ch & 0xC0) == 0x80) ? 1 : (((ch & 0xE0) == 0xC0) ? 2 : (((ch & 0xF0) == 0xE0) ? 3 : (((ch & 0xF8) == 0xF0) ? 4 : 1)));
				seen++;
			}
			if (*p == '%') {
				hint = " — '%' مش موجود — الباقي بـ'\\'";
			}
		}
		/* سطر المصدر قد يحمل سطرًا جديدًا في آخره؛ نقطعه وإلا ظهر سطر فاضٍ بين النص والمؤشر. */
		char* lineTrim = nullptr;
		if (lineUtf8 != nullptr) {
			size_t n = strcspn(lineUtf8, "\r\n");
			lineTrim = (char*)alifMem_dataAlloc(n + 1);
			if (lineTrim != nullptr) {
				memcpy(lineTrim, lineUtf8, n);
				lineTrim[n] = '\0';
			}
		}
		pad = (char*)alifMem_dataAlloc((caret + 1) * sizeof(char));
		if (pad == nullptr) {
			goto error;
		}
		memset(pad, ' ', caret);
		pad[caret] = '\0';
		const char* fileUtf8 = _p->tok->fn != nullptr ? alifUStr_asUTF8(_p->tok->fn) : nullptr;
		value = alifUStr_fromFormat(
			"%s%s%sالسطر %ld، العمود %ld: %s%s\n    %s\n    %s^",
			fileUtf8 ? "الملف \"" : "", fileUtf8 ? fileUtf8 : "",
			fileUtf8 ? "\"، " : "",
			(long)_lineno, (long)colNumber,
			msgUtf8 ? msgUtf8 : "خطأ في النسق",
			hint ? hint : "",
			lineTrim ? lineTrim : "",
			pad);
		alifMem_dataFree(pad);
		if (lineTrim != nullptr) {
			alifMem_dataFree(lineTrim);
		}
		if (!value) {
			goto error;
		}
	}
	alifErr_setObject(_errtype, value);

	ALIF_DECREF(errstr);
	ALIF_DECREF(value);
	return nullptr;

error:
	ALIF_XDECREF(errstr);
	ALIF_XDECREF(errorLine);
	return nullptr;
}



void _alifParserEngine_setSyntaxError(AlifParser* _p, AlifPToken* _lastToken) { // 405
	// Existing syntax error
	if (alifErr_occurred()) {
		AlifIntT is_tok_ok = (_p->tok->done == E_DONE or _p->tok->done == E_OK);
		if (is_tok_ok and alifErr_exceptionMatches(_alifExcSyntaxError_)) {
			_alifParserEngine_tokenizeFullSourceToCheckForErrors(_p);
		}
		// Propagate the existing syntax error.
		return;
	}
	// Initialization error
	if (_p->fill == 0) {
		RAISE_SYNTAX_ERROR("حدث خطأ قبل البدأ بعملية المطابقة");
	}

	if (_lastToken->type == ERRORTOKEN and _p->tok->done == E_EOF) {
		if (_p->tok->level) {
			raise_unclosedParenthesesError(_p);
		}
		else {
			RAISE_SYNTAX_ERROR("نهاية الملف غير صحيحة اثناء عملية المطابقة");
		}
		return;
	}

	if (_lastToken->type == INDENT or _lastToken->type == DEDENT) {
		RAISE_INDENTATION_ERROR(_lastToken->type == INDENT ? "مسافة_طويلة غير صحيحة" : "مسافة_راجعة غير صحيحة");
		return;
	}
	// Unknown error (generic case)

	/* اسم فيه حركة تشكيل: الحركة ليست جزءًا من المُعرِّف، فتقع الرسالة العامة
	   والمؤشر على حرف لا يُرى. الشرط أن يكون الاسم في موضع اسم: بعد '=' إسناد،
	   أو داخل رأس تعريف (دالة/صنف/خلل) قبل ':' الذي ينهي الرأس. اسم مشكَّل داخل
	   تعبير يبقى على الرسالة العامة: استبدال رسالة عامة برسالة غلط أسوأ. */
	if (_lastToken->colOffset >= 0 and _p->tok->lineStart != nullptr) {
		const char* p = _p->tok->lineStart + _lastToken->colOffset;
		/* حركات العربية: U+064B..U+065F تُرمَّز 0xD9 ثم 0x8B..0x9F */
		if ((unsigned char)p[0] == 0xD9 and (unsigned char)p[1] >= 0x8B
			and (unsigned char)p[1] <= 0x9F) {
			AlifIntT namePos = 0;
			const char* q = p + 2;
			while (*q != '\0' and *q != '\n') {
				if (*q == '=' and q[1] != '='
					and (q == _p->tok->lineStart or (q[-1] != '!' and q[-1] != '<'
						and q[-1] != '>' and q[-1] != '='))) {
					namePos = 1;
					break;
				}
				q++;
			}
			if (!namePos) {
				const char* s = _p->tok->lineStart;
				while (*s == ' ' or *s == '\t') {
					s++;
				}
				/* دالة، صنف، خلل — بايتات مأخوذة من المصدر لا مكتوبة من الذاكرة */
				static const char* declKw[] = {"\xD8\xAF\xD8\xA7\xD9\x84\xD8\xA9",
					"\xD8\xB5\xD9\x86\xD9\x81", "\xD8\xAE\xD9\x84\xD9\x84"};
				AlifIntT isDecl = 0;
				for (AlifIntT k = 0; k < 3; k++) {
					AlifSizeT kl = strlen(declKw[k]);
					if (memcmp(s, declKw[k], kl) == 0
						and (s[kl] == ' ' or s[kl] == '\t')) {
						isDecl = 1;
						break;
					}
				}
				if (isDecl) {
					/* نهاية الرأس: أول ':' على عمق أقواس صفر */
					const char* h = s;
					AlifIntT depth = 0;
					while (*h != '\0' and *h != '\n') {
						if (*h == '(') {
							depth++;
						}
						else if (*h == ')') {
							if (depth > 0) {
								depth--;
							}
						}
						else if (*h == ':' and depth == 0) {
							break;
						}
						h++;
					}
					if (p < h) {
						namePos = 1;
					}
				}
			}
			if (namePos) {
				const char* wStart = _p->tok->lineStart;
				const char* r = _p->tok->lineStart;
				while (r < p) {
					if (*r == ' ' or *r == '\t' or *r == '(' or *r == ')' or *r == ','
						or *r == ':' or *r == '=' or *r == '[' or *r == ']') {
						wStart = r + 1;
					}
					r++;
				}
				const char* wEnd = p + 2;
				while (*wEnd != '\0' and *wEnd != '\n' and *wEnd != ' ' and *wEnd != '\t'
					and *wEnd != '(' and *wEnd != ')' and *wEnd != ',' and *wEnd != ':'
					and *wEnd != '=') {
					wEnd++;
				}
				{
					AlifSizeT wlen = wEnd - wStart;
					char* word = (char*)alifMem_dataAlloc(wlen + 1);
					if (word != nullptr) {
						memcpy(word, wStart, wlen);
						word[wlen] = '\0';
						RAISE_SYNTAX_ERROR_KNOWN_LOCATION(_lastToken,
							"اسم فيه تشكيل: '%s' — اكتبه بدون حركات", word);
						alifMem_dataFree(word);
						return;
					}
				}
			}
		}
	}

	/* اسم محجوز في موضع اسم
: 'ك' و'و' حرف واحد فتبدوان كأي اسم، والرسالة العامة
	   «خطأ في النسق» لا تقول إن الكلمة محجوزة، فيظن المستخدم أن الصياغة غلط
	   ويغيّر سطرًا آخر. الشرط أن الكلمة من جدول المحجوزات **وأنها في موضع اسم**
	   (التالي إسناد)، وإلا بقيت الرسالة العامة: نفس الكلمة في موضع تعبير خطأ
	   آخر، واستبدال رسالة عامة برسالة غلط أسوأ من الأول. */
	{
		AlifIntT idx = -1;
		for (AlifIntT i = 0; i < _p->fill; i++) {
			if (_p->tokens[i] == _lastToken) {
				idx = i;
				break;
			}
		}
		/* «موضع اسم» = الكلمة تبدأ عبارة (أول توكن، أو بعد سطر/مسافة/فاصلة منقوطة).
		   الكلمة نفسها آخر توكن في المخزن عند الخطأ، فلا يمكن قراءة التالي؛ والتوكن
		   السابق متاح. الكلمة داخل تعبير (اطبع(ك)) لا تبدأ عبارة فتبقى رسالتها عامة. */
		AlifIntT prevType = -1;
		if (idx > 0) {
			prevType = _p->tokens[idx - 1]->type;
		}
		/* الحارس الثاني: بعد الكلمة لازم '=' فعليًا. كلمة محجوزة تبدأ عبارة وتليها ':'
		   هي بداية كتلة (والا:) لا اسمًا، ورسالتها العامة أصحّ من «اسم محجوز». */
		AlifIntT assignFollows = 0;
		if (_lastToken->endColOffset > 0 and _p->tok->lineStart != nullptr) {
			const char* after = _p->tok->lineStart + _lastToken->endColOffset;
			while (*after == ' ' or *after == '\t') {
				after++;
			}
			assignFollows = (*after == '=');
		}
		if (idx >= 0 and _lastToken->type >= 501 and _lastToken->type <= 602
			and (idx == 0 or prevType == NEWLINE or prevType == INDENT
				or prevType == DEDENT)
			and assignFollows
			and _lastToken->bytes != nullptr) {
			const char* word = ALIFBYTES_AS_STRING(_lastToken->bytes);
			if (word != nullptr) {
				RAISE_SYNTAX_ERROR_KNOWN_LOCATION(_lastToken,
					"اسم محجوز: '%s' — مش ممكن يتستخدم كاسم متغير", word);
				return;
			}
		}
	}

	RAISE_SYNTAX_ERROR_KNOWN_LOCATION(_lastToken, "خطأ في النسق");

	_alifParserEngine_tokenizeFullSourceToCheckForErrors(_p);
}




void alifParserEngineError_stackOverflow(AlifParser* _p) { // 448
	_p->errorIndicator = 1;
	//alifErr_setString(_alifExcMemoryError_,
	//	"Parser stack overflowed - Alif source too complex to parse");
}
