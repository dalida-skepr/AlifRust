#include "alif.h"

#include "AlifCore_FileUtils.h"
#include "AlifCore_Long.h"
#include <locale.h>


static void unknown_presentationType(AlifUCS4 _presentationType,
	const char* _typeName) { // 13
	/* %c might be out-of-range, hence the two cases. */
	if (_presentationType > 32 and _presentationType < 128)
		alifErr_format(_alifExcValueError_,
			"رمز تنسيق غير معروف '%c' "
			"لكائن من النوع '%.200s'",
			(char)_presentationType,
			_typeName);
	else
		alifErr_format(_alifExcValueError_,
			"رمز تنسيق غير معروف '\\x%x' "
			"لكائن من النوع '%.200s'",
			(unsigned int)_presentationType,
			_typeName);
}



/* الشوارد الثلاثة هذه تُستدعى فقط من جسم C++ للمحلّل (المحجوب تحت ALIF_RUST_RUNTIME)،
   فهي ميتة في بناء رست: تخريبها لا يحرّك بصمة الثنائي (04d1ec6b قبل وبعد). */
#include "AlifCore_FormatSpec.h"

#ifndef ALIF_RUST_RUNTIME
static AlifIntT get_integer(AlifObject* str, AlifSizeT* ppos, AlifSizeT end,
	AlifSizeT* result) { // 59
	AlifSizeT accumulator, digitval, pos = *ppos;
	AlifIntT numdigits{};
	AlifIntT kind = ALIFUSTR_KIND(str);
	const void* data = ALIFUSTR_DATA(str);

	accumulator = numdigits = 0;
	for (; pos < end; pos++, numdigits++) {
		digitval = ALIF_USTR_TODECIMAL(ALIFUSTR_READ(kind, data, pos));
		if (digitval < 0)
			break;
		if (accumulator > (ALIF_SIZET_MAX - digitval) / 10) {
			alifErr_format(_alifExcValueError_,
				"تم تمرير الكثير من الأرقام في النص المنسق");
			*ppos = pos;
			return -1;
		}
		accumulator = accumulator * 10 + digitval;
	}
	*ppos = pos;
	*result = accumulator;
	return numdigits;
}

ALIF_LOCAL_INLINE(AlifIntT) is_alignmentToken(AlifUCS4 _c) { // 97
	switch (_c) {
	case '<': case '>': case '=': case '^':
		return 1;
	default:
		return 0;
	}
}

/* returns true if this character is a sign element */
ALIF_LOCAL_INLINE(AlifIntT) is_signElement(AlifUCS4 _c) { // 109
	switch (_c) {
	case ' ': case '+': case '-':
		return 1;
	default:
		return 0;
	}
}



#endif /* ALIF_RUST_RUNTIME */

#ifndef ALIF_RUST_RUNTIME
static AlifIntT parseInternal_renderFormatSpec(AlifObject* _obj,
	AlifObject* _formatSpec, AlifSizeT _start, AlifSizeT _end,
	InternalFormatSpec* _format,
	wchar_t _defaultType /* //* alif */,
	char _defaultAlign) { // 148
	AlifSizeT pos = _start;
	AlifIntT kind = ALIFUSTR_KIND(_formatSpec);
	const void* data = ALIFUSTR_DATA(_formatSpec);
#define READ_spec(index) ALIFUSTR_READ(kind, data, index)

	AlifSizeT consumed{};
	AlifIntT align_specified = 0;
	AlifIntT fill_char_specified = 0;

	_format->fillChar = ' ';
	_format->align = _defaultAlign;
	_format->alternate = 0;
	_format->noNeg0 = 0;
	_format->sign = '\0';
	_format->width = -1;
	_format->thousandsSeparators = LocaleType::LT_NO_LOCALE;
	_format->precision = -1;
	_format->type = _defaultType;

	if (_end - pos >= 2 and is_alignmentToken(READ_spec(pos + 1))) {
		_format->align = READ_spec(pos + 1);
		_format->fillChar = READ_spec(pos);
		fill_char_specified = 1;
		align_specified = 1;
		pos += 2;
	}
	else if (_end - pos >= 1 and is_alignmentToken(READ_spec(pos))) {
		_format->align = READ_spec(pos);
		align_specified = 1;
		++pos;
	}

	if (_end - pos >= 1 and is_signElement(READ_spec(pos))) {
		_format->sign = READ_spec(pos);
		++pos;
	}

	if (_end - pos >= 1 and READ_spec(pos) == 'z') {
		_format->noNeg0 = 1;
		++pos;
	}

	if (_end - pos >= 1 and READ_spec(pos) == '#') {
		_format->alternate = 1;
		++pos;
	}

	if (!fill_char_specified and _end - pos >= 1 and READ_spec(pos) == '0') {
		_format->fillChar = '0';
		if (!align_specified and _defaultAlign == '>') {
			_format->align = '=';
		}
		++pos;
	}

	consumed = get_integer(_formatSpec, &pos, _end, &_format->width);
	if (consumed == -1)
		/* Overflow error. Exception already set. */
		return 0;

	if (consumed == 0)
		_format->width = -1;

	if (_end - pos and READ_spec(pos) == ',') {
		_format->thousandsSeparators = LT_DEFAULT_LOCALE;
		++pos;
	}
	if (_end - pos and READ_spec(pos) == '_') {
		if (_format->thousandsSeparators != LT_NO_LOCALE) {
			//invalid_commaAndUnderscore();
			return 0;
		}
		_format->thousandsSeparators = LT_UNDERSCORE_LOCALE;
		++pos;
	}
	if (_end - pos and READ_spec(pos) == ',') {
		if (_format->thousandsSeparators == LT_UNDERSCORE_LOCALE) {
			//invalid_commaAndUnderscore();
			return 0;
		}
	}

	/* Parse field precision */
	if (_end - pos and READ_spec(pos) == '.') {
		++pos;

		consumed = get_integer(_formatSpec, &pos, _end, &_format->precision);
		if (consumed == -1)
			/* Overflow error. Exception already set. */
			return 0;

		if (consumed == 0) {
			alifErr_format(_alifExcValueError_,
				"قيمة معرف التنسيق مفقودة");
			return 0;
		}

	}

	/* Finally, parse the type field. */

	if (_end - pos > 1) {
		AlifObject* actual_format_spec = alifUStr_fromKindAndData(kind,
			(char*)data + kind * _start,
			_end - _start);
		if (actual_format_spec != nullptr) {
			//alifErr_format(_alifExcValueError_,
			//	"Invalid format specifier '%U' for object of type '%.200s'",
			//	actual_format_spec, ALIF_TYPE(_obj)->name);
			ALIF_DECREF(actual_format_spec);
		}
		return 0;
	}

	if (_end - pos == 1) {
		_format->type = READ_spec(pos);
		++pos;
	}


	if (_format->thousandsSeparators) {
		switch (_format->type) { //* alif
		case L'ف':
		case L'ه':
		case L'ط':
		case L'ع':
		//case 'd':
		//case 'e':
		//case 'f':
		//case 'g':
		//case 'E':
		//case 'G':
		case '%':
		//case 'F':
		case '\0':
			/* These are allowed.*/
			break;
		case L'ث':
		case L'م':
		case L'س':
		//case 'b':
		//case 'o':
		//case 'x':
		//case 'X':
			if (_format->thousandsSeparators == LocaleType::LT_UNDERSCORE_LOCALE) {
				_format->thousandsSeparators = LocaleType::LT_UNDER_FOUR_LOCALE;
				break;
			}
			ALIF_FALLTHROUGH;
		default:
			//invalid_thousandsSeparatorType(_format->thousandsSeparators, _format->type);
			return 0;
		}
	}

	return 1;
}
#else /* ALIF_RUST_RUNTIME */
//
// المحلّل في رست (rust-port/runtime/src/formatspec.rs). الباقي في هذا الملف
// لم يُنقل بعد: التوزيع بحسب النوع والكتابة.

extern "C" int32_t alifRustFormat_parseSpec(AlifObject*, AlifObject*, int64_t, int64_t,
	uint32_t, uint32_t, InternalFormatSpec*);

static AlifIntT parseInternal_renderFormatSpec(AlifObject* _obj,
	AlifObject* _formatSpec, AlifSizeT _start, AlifSizeT _end,
	InternalFormatSpec* _format,
	wchar_t _defaultType /* //* alif */,
	char _defaultAlign) { // 148
	return (AlifIntT)alifRustFormat_parseSpec(_obj, _formatSpec, (int64_t)_start,
		(int64_t)_end, (uint32_t)_defaultType, (uint32_t)(unsigned char)_defaultAlign, _format);
}
#endif /* ALIF_RUST_RUNTIME */




/* Calculate the padding needed. */
static void calc_padding(AlifSizeT _nchars, AlifSizeT _width, AlifUCS4 _align,
	AlifSizeT *_nLPadding, AlifSizeT* _nRPadding, AlifSizeT* _nTotal) { // 336
	if (_width >= 0) {
		if (_nchars > _width)
			*_nTotal = _nchars;
		else
			*_nTotal = _width;
	}
	else {
		/* not specified, use all of the chars and no more */
		*_nTotal = _nchars;
	}

	/* Figure out how much leading space we need, based on the
	aligning */
	if (_align == '>')
		*_nLPadding = *_nTotal - _nchars;
	else if (_align == '^')
		*_nLPadding = (*_nTotal - _nchars) / 2;
	else if (_align == '<' || _align == '=')
		*_nLPadding = 0;
	else {
		/* We should never have an unspecified alignment. */
		ALIF_UNREACHABLE();
	}

	*_nRPadding = *_nTotal - _nchars - *_nLPadding;
}

/* Do the padding, and return a pointer to where the caller-supplied
content goes. */
/* جسر الحشو الفعلي: `_alifUStr_fastFill` تكتب في مخزن النص. المنطق (أي جهة
   وأي موضع) في رست، والكتابة نفسها هنا. */
extern "C" void alifRustC_ustrFastFill(AlifObject* _o, int64_t _pos, int64_t _n, uint32_t _ch) {
	_alifUStr_fastFill(_o, (AlifSizeT)_pos, (AlifSizeT)_n, (AlifUCS4)_ch);
}

#if defined(ALIF_RUST_USTR)
extern "C" int32_t alifRustUStr_fillPadding(void*, int64_t, uint32_t, int64_t, int64_t);
#endif

static AlifIntT fill_padding(AlifUStrWriter* _writer,
	AlifSizeT _nchars, AlifUCS4 _fillChar,
	AlifSizeT _nLPadding, AlifSizeT _nRPadding) { // 368
#if defined(ALIF_RUST_USTR)
	/* المنقول: المواضع والعدّ في رست، والكتابة عبر جسر واحد. */
	return (AlifIntT)alifRustUStr_fillPadding((void*)_writer, (int64_t)_nchars,
		(uint32_t)_fillChar, (int64_t)_nLPadding, (int64_t)_nRPadding);
#else
	AlifSizeT pos{};

	/* Pad on left. */
	if (_nLPadding) {
		pos = _writer->pos;
		_alifUStr_fastFill(_writer->buffer, pos, _nLPadding, _fillChar);
	}

	/* Pad on right. */
	if (_nRPadding) {
		pos = _writer->pos + _nchars + _nLPadding;
		_alifUStr_fastFill(_writer->buffer, pos, _nRPadding, _fillChar);
	}

	/* Pointer to the user content. */
	_writer->pos += _nLPadding;
	return 0;
#endif
}




/************************************************************************/
/*********** common routines for numeric formatting *********************/
/************************************************************************/

/* Locale info needed for formatting integers and the part of floats
before and including the decimal. Note that locales only support
8-bit chars, not unicode. */
class LocaleInfo { // 402
public:
	AlifObject* decimalPoint{};
	AlifObject* thousandsSep{};
	const char* grouping{};
	char* groupingBuffer{};
};

#define LOCALEINFO_STATIC_INIT {0, 0, 0, 0}

class NumberFieldWidths { // 413
public:
	AlifSizeT nLPadding{};
	AlifSizeT nPrefix{};
	AlifSizeT nSPadding{};
	AlifSizeT nRPadding{};
	char sign{};
	AlifSizeT nSign{};      /* number of digits needed for sign (0/1) */
	AlifSizeT nGroupedDigits{}; /* Space taken up by the digits, including
	any grouping chars. */
	AlifSizeT nDecimal{};   /* 0 if only an integer */
	AlifSizeT nRemainder{}; /* Digits in decimal and/or exponent part,
	excluding the decimal itself, if
	present. */

	/* These 2 are not the widths of fields, but are needed by
	STRINGLIB_GROUPING. */
	AlifSizeT nDigits{};    /* The number of digits before a decimal
	or exponent. */
	AlifSizeT nMinWidth{}; /* The min_width we used when we computed
	the n_grouped_digits width. */
};

static void parse_number(AlifObject* _s, AlifSizeT _pos, AlifSizeT _end,
	AlifSizeT *_nRemainder, AlifIntT* _hasDecimal) { // 446
	AlifSizeT remainder{};
	AlifIntT kind = ALIFUSTR_KIND(_s);
	const void *data = ALIFUSTR_DATA(_s);

	while (_pos<_end and ALIF_ISDIGIT(ALIFUSTR_READ(kind, data, _pos)))
		++_pos;
	remainder = _pos;

	/* Does remainder start with a decimal point? */
	*_hasDecimal = _pos<_end and ALIFUSTR_READ(kind, data, remainder) == '.';

	/* Skip the decimal point. */
	if (*_hasDecimal)
		remainder++;

	*_nRemainder = _end - remainder;
}

#ifdef ALIF_RUST_RUNTIME
extern "C" int64_t alifRustFormat_calcNumberWidths(void*, int64_t, uint32_t,
	int64_t, int64_t, int64_t, int32_t, void*, const InternalFormatSpec*, uint32_t*);
#endif

static AlifSizeT calc_numberWidths(NumberFieldWidths* _spec, AlifSizeT _nPrefix,
	AlifUCS4 _signChar, AlifSizeT _nStart,
	AlifSizeT _nEnd, AlifSizeT _nRemainder,
	AlifIntT _hasDecimal, const LocaleInfo* _locale,
	const InternalFormatSpec* _format, AlifUCS4* _maxChar) { // 473
#ifdef ALIF_RUST_RUNTIME
	/* الحساب في رست؛ التجميع نفسه ما زال هنا خلف جسر. */
	return (AlifSizeT)alifRustFormat_calcNumberWidths((void*)_spec, (int64_t)_nPrefix,
		(uint32_t)_signChar, (int64_t)_nStart, (int64_t)_nEnd, (int64_t)_nRemainder,
		(int32_t)_hasDecimal, (void*)_locale, _format, (uint32_t*)_maxChar);
#else // 473
	AlifSizeT nNonDigitNonPadding{};
	AlifSizeT nPadding{};

	_spec->nDigits = _nEnd - _nStart - _nRemainder - (_hasDecimal?1:0);
	_spec->nLPadding = 0;
	_spec->nPrefix = _nPrefix;
	_spec->nDecimal = _hasDecimal ? ALIFUSTR_GET_LENGTH(_locale->decimalPoint) : 0;
	_spec->nRemainder = _nRemainder;
	_spec->nSPadding = 0;
	_spec->nRPadding = 0;
	_spec->sign = '\0';
	_spec->nSign = 0;

	/* compute the various parts we're going to write */
	switch (_format->sign) {
	case '+':
		/* always put a + or - */
		_spec->nSign = 1;
		_spec->sign = (_signChar == '-' ? '-' : '+');
		break;
	case ' ':
		_spec->nSign = 1;
		_spec->sign = (_signChar == '-' ? '-' : ' ');
		break;
	default:
		/* Not specified, or the default (-) */
		if (_signChar == '-') {
			_spec->nSign = 1;
			_spec->sign = '-';
		}
	}

	/* The number of chars used for non-digits and non-padding. */
	nNonDigitNonPadding = _spec->nSign + _spec->nPrefix + _spec->nDecimal +
		_spec->nRemainder;

	/* min_width can go negative, that's okay. format->width == -1 means
	we don't care. */
	if (_format->fillChar == '0' and _format->align == '=')
		_spec->nMinWidth = _format->width - nNonDigitNonPadding;
	else
		_spec->nMinWidth = 0;

	if (_spec->nDigits == 0)
		_spec->nGroupedDigits = 0;
	else {
		AlifUCS4 groupingMaxchar{};
		_spec->nGroupedDigits = _alifUStr_insertThousandsGrouping(
			nullptr, 0,
			nullptr, 0, _spec->nDigits,
			_spec->nMinWidth,
			_locale->grouping, _locale->thousandsSep, &groupingMaxchar);
		if (_spec->nGroupedDigits == -1) {
			return -1;
		}
		*_maxChar = ALIF_MAX(*_maxChar, groupingMaxchar);
	}

	nPadding = _format->width -
		(nNonDigitNonPadding + _spec->nGroupedDigits);
	if (nPadding > 0) {
		/* Some padding is needed. Determine if it's left, space, or right. */
		switch (_format->align) {
		case '<':
			_spec->nRPadding = nPadding;
			break;
		case '^':
			_spec->nLPadding = nPadding / 2;
			_spec->nRPadding = nPadding - _spec->nLPadding;
			break;
		case '=':
			_spec->nSPadding = nPadding;
			break;
		case '>':
			_spec->nLPadding = nPadding;
			break;
		default:
			/* Shouldn't get here */
			ALIF_UNREACHABLE();
		}
	}

	if (_spec->nLPadding or _spec->nSPadding or _spec->nRPadding)
		*_maxChar = ALIF_MAX(*_maxChar, _format->fillChar);

	if (_spec->nDecimal)
		*_maxChar = ALIF_MAX(*_maxChar, ALIFUSTR_MAX_CHAR_VALUE(_locale->decimalPoint));

	return _spec->nLPadding + _spec->nSign + _spec->nPrefix +
		_spec->nSPadding + _spec->nGroupedDigits + _spec->nDecimal +
		_spec->nRemainder + _spec->nRPadding;
#endif
}


#ifdef ALIF_RUST_RUNTIME
extern "C" int32_t alifRustFormat_fillNumber(void*, const void*, AlifObject*, int64_t,
	AlifObject*, int64_t, uint32_t, void*, int32_t);
#endif

static AlifIntT fill_number(AlifUStrWriter* _writer, const NumberFieldWidths* _spec,
	AlifObject* _digits, AlifSizeT _dStart,
	AlifObject* prefix, AlifSizeT _pStart,
	AlifUCS4 _fillChar, LocaleInfo* _locale, AlifIntT _toupper) {
#ifdef ALIF_RUST_RUNTIME
	/* الترتيب في رست؛ الكتابة نفسها هنا خلف جسور. */
	return (AlifIntT)alifRustFormat_fillNumber((void*)_writer, (const void*)_spec, _digits,
		(int64_t)_dStart, prefix, (int64_t)_pStart, (uint32_t)_fillChar, (void*)_locale,
		(int32_t)_toupper);
#else // 602
	/* Used to keep track of digits, decimal, and remainder. */
	AlifSizeT dPos = _dStart;
	const int kind = _writer->kind;
	const void *data = _writer->data;
	AlifSizeT r{};

	if (_spec->nLPadding) {
		_alifUStr_fastFill(_writer->buffer,
			_writer->pos, _spec->nLPadding, _fillChar);
		_writer->pos += _spec->nLPadding;
	}
	if (_spec->nSign == 1) {
		ALIFUSTR_WRITE(kind, data, _writer->pos, _spec->sign);
		_writer->pos++;
	}
	if (_spec->nPrefix) {
		_alifUStr_fastCopyCharacters(_writer->buffer, _writer->pos,
			prefix, _pStart,
			_spec->nPrefix);
		if (_toupper) {
			AlifSizeT t;
			for (t = 0; t < _spec->nPrefix; t++) {
				AlifUCS4 c = ALIFUSTR_READ(kind, data, _writer->pos + t);
				c = ALIF_TOUPPER(c);
				ALIFUSTR_WRITE(kind, data, _writer->pos + t, c);
			}
		}
		_writer->pos += _spec->nPrefix;
	}
	if (_spec->nSPadding) {
		_alifUStr_fastFill(_writer->buffer,
			_writer->pos, _spec->nSPadding, _fillChar);
		_writer->pos += _spec->nSPadding;
	}

	if (_spec->nDigits != 0) {
		/* Fill the digits with InsertThousandsGrouping. */
		r = _alifUStr_insertThousandsGrouping(
			_writer, _spec->nGroupedDigits,
			_digits, dPos, _spec->nDigits,
			_spec->nMinWidth,
			_locale->grouping, _locale->thousandsSep, nullptr);
		if (r == -1)
			return -1;
		dPos += _spec->nDigits;
	}
	if (_toupper) {
		AlifSizeT t{};
		for (t = 0; t < _spec->nGroupedDigits; t++) {
			AlifUCS4 c = ALIFUSTR_READ(kind, data, _writer->pos + t);
			c = ALIF_TOUPPER(c);
			if (c > 127) {
				alifErr_setString(_alifExcSystemError_, "non-ascii grouped digit");
				return -1;
			}
			ALIFUSTR_WRITE(kind, data, _writer->pos + t, c);
		}
	}
	_writer->pos += _spec->nGroupedDigits;

	if (_spec->nDecimal) {
		_alifUStr_fastCopyCharacters(
			_writer->buffer, _writer->pos,
			_locale->decimalPoint, 0, _spec->nDecimal);
		_writer->pos += _spec->nDecimal;
		dPos += 1;
	}

	if (_spec->nRemainder) {
		_alifUStr_fastCopyCharacters(
			_writer->buffer, _writer->pos,
			_digits, dPos, _spec->nRemainder);
		_writer->pos += _spec->nRemainder;
		/* d_pos += spec->n_remainder; */
	}

	if (_spec->nRPadding) {
		_alifUStr_fastFill(_writer->buffer,
			_writer->pos, _spec->nRPadding,
			_fillChar);
		_writer->pos += _spec->nRPadding;
	}
	return 0;
#endif
}

static const char _noGrouping_[1] = {CHAR_MAX};

#ifdef ALIF_RUST_RUNTIME
extern "C" int32_t alifRustFormat_getLocaleInfo(int32_t, void*);
#endif

static AlifIntT get_localeInfo(LocaleType _type, LocaleInfo* _localeInfo) { // 703
#ifdef ALIF_RUST_RUNTIME
	/* الجدول في رست، والمسار الذي يقرأ libc خلف جسر واحد هناك. */
	return (AlifIntT)alifRustFormat_getLocaleInfo((int32_t)_type, _localeInfo);
#else
	switch (_type) {
	case LT_CURRENT_LOCALE: {
		struct lconv *lc = localeconv();
		if (_alif_getLocaleConvNumeric(lc,
			&_localeInfo->decimalPoint,
			&_localeInfo->thousandsSep) < 0) {
			return -1;
		}

		_localeInfo->groupingBuffer = alifMem_strDup(lc->grouping);
		if (_localeInfo->groupingBuffer == nullptr) {
			//alifErr_noMemory();
			return -1;
		}
		_localeInfo->grouping = _localeInfo->groupingBuffer;
		break;
	}
	case LT_DEFAULT_LOCALE:
	case LT_UNDERSCORE_LOCALE:
	case LT_UNDER_FOUR_LOCALE:
		_localeInfo->decimalPoint = alifUStr_fromOrdinal('.');
		_localeInfo->thousandsSep = alifUStr_fromOrdinal(
			_type == LT_DEFAULT_LOCALE ? ',' : '_');
		if (!_localeInfo->decimalPoint or !_localeInfo->thousandsSep)
			return -1;
		if (_type != LT_UNDER_FOUR_LOCALE)
			_localeInfo->grouping = "\3"; /* Group every 3 characters.  The
		(implicit) trailing 0 means repeat
		infinitely. */
		else
			_localeInfo->grouping = "\4"; /* Bin/oct/hex group every four. */
		break;
	case LT_NO_LOCALE:
		_localeInfo->decimalPoint = alifUStr_fromOrdinal('.');
		_localeInfo->thousandsSep = alif_getConstant(ALIF_CONSTANT_EMPTY_STR);
		if (!_localeInfo->decimalPoint or !_localeInfo->thousandsSep)
			return -1;
		_localeInfo->grouping = _noGrouping_;
		break;
	}
	return 0;
#endif
}

static void free_localeInfo(LocaleInfo* _localeInfo) { // 752
	ALIF_XDECREF(_localeInfo->decimalPoint);
	ALIF_XDECREF(_localeInfo->thousandsSep);
	alifMem_dataFree(_localeInfo->groupingBuffer);
}




/************************************************************************/
/*********** string formatting ******************************************/
/************************************************************************/

/* مستدعاه الوحيد (سطر ~1279) جوّه #ifndef ALIF_RUST_RUNTIME، فهو ميت في بناء رست:
   حجبه لا يحرّك بصمة الثنائي. */
#ifndef ALIF_RUST_RUNTIME
static AlifIntT format_stringInternal(AlifObject* _value,
	const InternalFormatSpec* _format,
	AlifUStrWriter* _writer) { // 764
	AlifSizeT lpad{};
	AlifSizeT rpad{};
	AlifSizeT total{};
	AlifSizeT len{};
	AlifIntT result = -1;
	AlifUCS4 maxchar{};

	len = ALIFUSTR_GET_LENGTH(_value);

	/* sign is not allowed on strings */
	if (_format->sign != '\0') {
		if (_format->sign == ' ') {
			alifErr_setString(_alifExcValueError_,
				"المسافة غير مسموح بها في محدد التنسيق النصي");
		}
		else {
			alifErr_setString(_alifExcValueError_,
				"الإشارة غير مسموح بها في محدد التنسيق النصي");
		}
		goto done;
	}

	/* negative 0 coercion is not allowed on strings */
	if (_format->noNeg0) {
		alifErr_setString(_alifExcValueError_,
			"الصفر السالب القسري (ز) غير مسموح به في محدد التنسيق النصي");
		goto done;
	}

	/* alternate is not allowed on strings */
	if (_format->alternate) {
		alifErr_setString(_alifExcValueError_,
			"الشكل البديل (#) غير مسموح به في محدد التنسيق النصي");
		goto done;
	}

	/* '=' alignment not allowed on strings */
	if (_format->align == '=') {
		alifErr_setString(_alifExcValueError_,
			"'=' المحاذاة باستخدام "
			"غير مسموح بها في محدد التنسيق النصي");
		goto done;
	}

	if ((_format->width == -1 or _format->width <= len)
		&& (_format->precision == -1 or _format->precision >= len)) {
		/* Fast path */
		return _alifUStrWriter_writeStr(_writer, _value);
	}

	/* if precision is specified, output no more that format.precision
	characters */
	if (_format->precision >= 0 && len >= _format->precision) {
		len = _format->precision;
	}

	calc_padding(len, _format->width, _format->align, &lpad, &rpad, &total);

	maxchar = _writer->maxChar;
	if (lpad != 0 or rpad != 0)
		maxchar = ALIF_MAX(maxchar, _format->fillChar);
	if (ALIFUSTR_MAX_CHAR_VALUE(_value) > maxchar) {
		AlifUCS4 valmaxchar = _alifUStr_findMaxChar(_value, 0, len);
		maxchar = ALIF_MAX(maxchar, valmaxchar);
	}

	/* allocate the resulting string */
	if (ALIFUSTRWRITER_PREPARE(_writer, total, maxchar) == -1)
		goto done;

	/* Write into that space. First the padding. */
	result = fill_padding(_writer, len, _format->fillChar, lpad, rpad);
	if (result == -1)
		goto done;

	/* Then the source string. */
	if (len) {
		_alifUStr_fastCopyCharacters(_writer->buffer, _writer->pos,
			_value, 0, len);
	}
	_writer->pos += (len + rpad);
	result = 0;

done:
	return result;
}


/************************************************************************/
/*********** long formatting ********************************************/
/************************************************************************/

#ifndef ALIF_RUST_RUNTIME
#endif /* ALIF_RUST_RUNTIME */

static AlifIntT format_longInternal(AlifObject* _value, const InternalFormatSpec* _format,
	AlifUStrWriter* _writer) { // 863
	int result = -1;
	AlifUCS4 maxchar = 127;
	AlifObject *tmp = nullptr;
	AlifSizeT inumericChars{};
	AlifUCS4 signChar = '\0';
	AlifSizeT nDigits{};       /* count of digits need from the computed
	string */
	AlifSizeT nRemainder = 0; /* Used only for 'c' formatting, which
	produces non-digits */
	AlifSizeT nPrefix = 0;   /* Count of prefix chars, (e.g., '0x') */
	AlifSizeT nTotal{};
	AlifSizeT prefix = 0;
	NumberFieldWidths spec{};
	long x{};

	/* Locale settings, either from the actual locale or
	from a hard-code pseudo-locale */
	LocaleInfo locale = LOCALEINFO_STATIC_INIT;

	/* no precision allowed on integers */
	if (_format->precision != -1) {
		alifErr_setString(_alifExcValueError_,
			"الفاصلة غير مسموح بها في تركيب تنسيق العدد الصحيح");
		goto done;
	}
	/* no negative zero coercion on integers */
	if (_format->noNeg0) {
		alifErr_setString(_alifExcValueError_,
			"لا يُسمح بالتحويل القسري للصفر السالب (ص) في تركيب تنسيق الأعداد الصحيحة");
		goto done;
	}

	/* special case for character formatting */
	if (_format->type == 'c') {
		/* error to specify a sign */
		if (_format->sign != '\0') {
			alifErr_setString(_alifExcValueError_,
				"لا يسمح للإشارة مع العدد الصحيح"
				" للمركب التنسيقي 'ر'");
			goto done;
		}
		/* error to request alternate format */
		if (_format->alternate) {
				alifErr_setString(_alifExcValueError_,
				"البديل من (#) غير مسموح مع العدد الصحيح"
				" للمركب التنسيقي 'ر'");
			goto done;
		}

		/* taken from uStrobject.cpp formatchar() */
		/* Integer input truncated to a character */
		x = alifLong_asLong(_value);
		if (x == -1 and alifErr_occurred())
			goto done;
		if (x < 0 or x > 0x10ffff) {
			alifErr_setString(_alifExcOverflowError_,
				"المعامل %c ليس في مدى(0x110000)");
			goto done;
		}
		tmp = alifUStr_fromOrdinal(x);
		inumericChars = 0;
		nDigits = 1;
		maxchar = ALIF_MAX(maxchar, (AlifUCS4)x);

		nRemainder = 1;
	}
	else {
		AlifIntT base{};
		AlifIntT leading_chars_to_skip = 0; 

		/* Compute the base and how many characters will be added by
		alifNumber_toBase */
		switch (_format->type) { // DONT TOUCH!
		case 'b':
			base = 2;
			leading_chars_to_skip = 2; /* 0b */
			break;
		case 'o':
			base = 8;
			leading_chars_to_skip = 2; /* 0o */
			break;
		case 'x':
		case 'X':
			base = 16;
			leading_chars_to_skip = 2; /* 0x */
			break;
		default:  /* shouldn't be needed, but stops a compiler warning */
		case 'd':
		case 'n':
			base = 10;
			break;
		}

		if (_format->sign != '+' and _format->sign != ' '
			and _format->width == -1
			and _format->type != 'X' and _format->type != 'n'
			and !_format->thousandsSeparators
			and ALIFLONG_CHECKEXACT(_value))
		{
			/* Fast path */
			return _alifLong_formatWriter(_writer, _value, base, _format->alternate);
		}

		/* The number of prefix chars is the same as the leading
		chars to skip */
		if (_format->alternate)
			nPrefix = leading_chars_to_skip;

		/* Do the hard part, converting to a string in a given base */
		tmp = _alifLong_format(_value, base,
			0/* هذا المعامل يحدد طباعة النظام العددي بالأحرف العربية أم اللاتينية */); //* alif //* todo
		if (tmp == nullptr)
			goto done;

		/* _alifLong_format with Arabic numerals returns a BYTE string that holds the
		UTF-8 encoding: long_formatBinary prepares a byte buffer and adds an extra
		byte for every Arabic digit. Its length is therefore a byte count, while the
		rest of this function indexes characters - skipping the two prefix bytes cut
		a multi-byte digit in half and wrote the trailing byte alone, which is the
		stray b3 in م"{255:>8س}". Decode to characters before counting them. */
		if (ALIFUSTR_KIND(tmp) == 1) {
			const char *bytes = (const char *)ALIFUSTR_DATA(tmp);
			AlifSizeT nBytes = ALIFUSTR_GET_LENGTH(tmp);
			AlifSizeT i = 0;
			for (i = 0; i < nBytes; i++) {
				if ((unsigned char)bytes[i] >= 0x80)
					break;
			}
			if (i < nBytes) {
				AlifObject *wide = alifUStr_decodeUTF8(bytes, nBytes, "strict");
				if (wide == nullptr)
					goto done;
				ALIF_DECREF(tmp);
				tmp = wide;
			}
		}

		inumericChars = 0;
		nDigits = ALIFUSTR_GET_LENGTH(tmp);
		/* الأرقام العربية محارف فوق 255، ومخزن العرض يُختار من maxchar: بدون
		رفعه إلى أكبر محرف في النص يبقى المخزن بايتًا واحدًا لكل محرف فيُقصّ
		ح (0x62d) إلى 0x2d أي '-'. */
		maxchar = ALIF_MAX(maxchar, (AlifUCS4)ALIFUSTR_MAX_CHAR_VALUE(tmp));

		prefix = inumericChars;

		/* Is a sign character present in the output?  If so, remember it
		and skip it */
		if (ALIFUSTR_READ_CHAR(tmp, inumericChars) == '-') {
			signChar = '-';
			++prefix;
			++leading_chars_to_skip;
		}

		/* Skip over the leading chars (0x, 0b, etc.) */
		nDigits -= leading_chars_to_skip;
		inumericChars += leading_chars_to_skip;
	}

	/* Determine the grouping, separator, and decimal point, if any. */
	if (get_localeInfo(_format->type == 'n' ? LT_CURRENT_LOCALE :
		_format->thousandsSeparators,
		&locale) == -1)
		goto done;

	/* Calculate how much memory we'll need. */
	nTotal = calc_numberWidths(&spec, nPrefix, signChar, inumericChars,
		inumericChars + nDigits, nRemainder, 0,
		&locale, _format, &maxchar);
	if (nTotal == -1) {
		goto done;
	}

	/* Allocate the memory. */
	if (ALIFUSTRWRITER_PREPARE(_writer, nTotal, maxchar) == -1)
		goto done;

	/* Populate the memory. */
	result = fill_number(_writer, &spec,
		tmp, inumericChars,
		tmp, prefix, _format->fillChar,
		&locale, _format->type == 'X');

done:
	ALIF_XDECREF(tmp);
	free_localeInfo(&locale);
	return result;
}
#else /* ALIF_RUST_RUNTIME */
//
// المسار الصحيح في رست. معلومات اللغة وحساب العرض والكتابة والتحويل إلى نص
// تبقى هنا: هذه الجسور حدّ الشريحة.

extern "C" {
int32_t alifRustFormat_longInternal(AlifObject*, const InternalFormatSpec*, void*);

int64_t alifRustC_fmtNfwSize(void) { return (int64_t)sizeof(NumberFieldWidths); }
int64_t alifRustC_fmtLocaleSize(void) { return (int64_t)sizeof(LocaleInfo); }

void alifRustC_fmtLocaleInit(void* _locale) {
	LocaleInfo* l = (LocaleInfo*)_locale;
	l->decimalPoint = nullptr;
	l->thousandsSep = nullptr;
	l->grouping = nullptr;
	l->groupingBuffer = nullptr;
}

int32_t alifRustC_fmtLocaleCurrent(void* _locale) {
	struct lconv *lc = localeconv();
	LocaleInfo* l = (LocaleInfo*)_locale;
	if (_alif_getLocaleConvNumeric(lc, &l->decimalPoint, &l->thousandsSep) < 0) {
		return -1;
	}
	l->groupingBuffer = alifMem_strDup(lc->grouping);
	if (l->groupingBuffer == nullptr) {
		return -1;
	}
	l->grouping = l->groupingBuffer;
	return 0;
}

AlifObject* alifRustC_fmtEmptyStr(void) {
	return alif_getConstant(ALIF_CONSTANT_EMPTY_STR);
}

int32_t alifRustC_fmtLocaleLayoutOffsets(uint64_t* _out, int32_t _n) {
	if (_n < 5) return -1;
	_out[0] = (uint64_t)sizeof(LocaleInfo);
	_out[1] = (uint64_t)offsetof(LocaleInfo, decimalPoint);
	_out[2] = (uint64_t)offsetof(LocaleInfo, thousandsSep);
	_out[3] = (uint64_t)offsetof(LocaleInfo, grouping);
	_out[4] = (uint64_t)offsetof(LocaleInfo, groupingBuffer);
	return 0;
}

void alifRustC_fmtFreeLocale(void* _locale) {
	free_localeInfo((LocaleInfo*)_locale);
}

uint32_t alifRustC_fmtMaxCharOf(AlifObject* _o) {
	return (uint32_t)ALIFUSTR_MAX_CHAR_VALUE(_o);
}

int32_t alifRustC_fmtNfwLayoutOffsets(uint64_t* _out, int32_t _n) {
	if (_n < 12) return -1;
	_out[0] = (uint64_t)sizeof(NumberFieldWidths);
	_out[1] = (uint64_t)offsetof(NumberFieldWidths, nLPadding);
	_out[2] = (uint64_t)offsetof(NumberFieldWidths, nPrefix);
	_out[3] = (uint64_t)offsetof(NumberFieldWidths, nSPadding);
	_out[4] = (uint64_t)offsetof(NumberFieldWidths, nRPadding);
	_out[5] = (uint64_t)offsetof(NumberFieldWidths, sign);
	_out[6] = (uint64_t)offsetof(NumberFieldWidths, nSign);
	_out[7] = (uint64_t)offsetof(NumberFieldWidths, nGroupedDigits);
	_out[8] = (uint64_t)offsetof(NumberFieldWidths, nDecimal);
	_out[9] = (uint64_t)offsetof(NumberFieldWidths, nRemainder);
	_out[10] = (uint64_t)offsetof(NumberFieldWidths, nDigits);
	_out[11] = (uint64_t)offsetof(NumberFieldWidths, nMinWidth);
	return 0;
}

void alifRustC_fmtFillAt(void* _w, int64_t _pos, int64_t _n, uint32_t _fill) {
	AlifUStrWriter* w = (AlifUStrWriter*)_w;
	_alifUStr_fastFill(w->buffer, (AlifSizeT)_pos, (AlifSizeT)_n, (AlifUCS4)_fill);
}

void alifRustC_fmtCopyAt(void* _w, int64_t _pos, AlifObject* _src, int64_t _srcStart, int64_t _n) {
	AlifUStrWriter* w = (AlifUStrWriter*)_w;
	_alifUStr_fastCopyCharacters(w->buffer, (AlifSizeT)_pos, _src, (AlifSizeT)_srcStart,
		(AlifSizeT)_n);
}

void alifRustC_fmtWriteAt(void* _w, int64_t _pos, uint32_t _c) {
	AlifUStrWriter* w = (AlifUStrWriter*)_w;
	ALIFUSTR_WRITE(w->kind, w->data, (AlifSizeT)_pos, (AlifUCS4)_c);
}

uint32_t alifRustC_fmtReadAt(void* _w, int64_t _pos) {
	AlifUStrWriter* w = (AlifUStrWriter*)_w;
	return (uint32_t)ALIFUSTR_READ(w->kind, w->data, (AlifSizeT)_pos);
}

uint32_t alifRustC_fmtToUpperChar(uint32_t _c) {
	return (uint32_t)ALIF_TOUPPER((AlifUCS4)_c);
}

int64_t alifRustC_fmtWriterPos(void* _w) { return (int64_t)((AlifUStrWriter*)_w)->pos; }
void alifRustC_fmtSetWriterPos(void* _w, int64_t _pos) { ((AlifUStrWriter*)_w)->pos = (AlifSizeT)_pos; }

void alifRustC_fmtSetSystemError(const char* _msg) {
	alifErr_setString(_alifExcSystemError_, _msg);
}

AlifObject* alifRustC_fmtLongToBase(AlifObject* _o, int32_t _base) {
	return _alifLong_format(_o, (AlifIntT)_base, 0);
}

int64_t alifRustC_fmtLongAsLong(AlifObject* _o) {
	return (int64_t)alifLong_asLong(_o);
}

int32_t alifRustC_fmtErrOccurred(void) {
	return alifErr_occurred() != nullptr ? 1 : 0;
}

AlifObject* alifRustC_fmtFromOrdinal(int64_t _x) {
	return alifUStr_fromOrdinal((AlifUCS4)_x);
}

void alifRustC_fmtDecref(AlifObject* _o) {
	ALIF_DECREF(_o);
}

uint32_t alifRustC_fmtUnit(AlifObject* _o, int64_t _i) {
	return (uint32_t)ALIFUSTR_READ(ALIFUSTR_KIND(_o), ALIFUSTR_DATA(_o), (AlifSizeT)_i);
}

int64_t alifRustC_fmtLen(AlifObject* _o) {
	return (int64_t)ALIFUSTR_GET_LENGTH(_o);
}
}

static AlifIntT format_longInternal(AlifObject* _value, const InternalFormatSpec* _format,
	AlifUStrWriter* _writer) { // 863
	return (AlifIntT)alifRustFormat_longInternal(_value, _format, _writer);
}
#endif /* ALIF_RUST_RUNTIME */


/************************************************************************/
/*********** float formatting *******************************************/
/************************************************************************/

/* much of this is taken from uStrobject.cpp */
/* هذا الجسم يُصرَّف ويُربَط ولا يُنفَّذ - المسار الحيّ `alifRustFormat_formatFloatInternal` في رست.
   أُثبت بالقياس: تخريب `val *= 100` لم يغيّر سلوكًا ولا بصمة، مع تصريف كائن جديد وربط مؤكَّد. */
static AlifIntT format_floatInternal(AlifObject* _value,
	const InternalFormatSpec* _format,
	AlifUStrWriter* writer) { // 1041
	char *buf = nullptr;       /* buffer returned from alifOS_doubleToString */
	AlifSizeT nDigits{};
	AlifSizeT nRemainder{};
	AlifSizeT nTotal{};
	AlifIntT hasDecimal{};
	double val{};
	AlifIntT precision{}, defaultPrecision = 6;
	AlifUCS4 type = _format->type;
	AlifIntT addPCT = 0;
	AlifSizeT index{};
	NumberFieldWidths spec{};
	AlifIntT flags = 0;
	AlifIntT result = -1;
	AlifUCS4 maxchar = 127;
	AlifUCS4 signChar = '\0';
	AlifIntT float_type; /* Used to see if we have a nan, inf, or regular float. */
	AlifObject* uStrTmp = nullptr;

	/* Locale settings, either from the actual locale or
	from a hard-code pseudo-locale */
	LocaleInfo locale = LOCALEINFO_STATIC_INIT;

	if (_format->precision > INT_MAX) {
		alifErr_setString(_alifExcValueError_, "العدد كبير جداً");
		goto done;
	}
	precision = (AlifIntT)_format->precision;

	if (_format->alternate)
		flags |= ALIF_DTSF_ALT;
	if (_format->noNeg0)
		flags |= ALIF_DTSF_NO_NEG_0;

	if (type == '\0') {
		flags |= ALIF_DTSF_ADD_DOT_0;
		type = 'r';
		defaultPrecision = 0;
	}

	if (type == 'n')
		type = 'g';

	val = alifFloat_asDouble(_value);
	if (val == -1.0 and alifErr_occurred())
		goto done;

	if (type == '%') {
		type = 'f';
		val *= 100;
		addPCT = 1;
	}

	if (precision < 0)
		precision = defaultPrecision;
	else if (type == 'r')
		type = 'g';

	/* Cast "type", because if we're in unicode we need to pass an
	8-bit char. This is safe, because we've restricted what "type"
	can be. */
	buf = alifOS_doubleToString(val, (char)type, precision, flags,
		&float_type);
	if (buf == nullptr)
		goto done;
	nDigits = strlen(buf);

	if (addPCT) {
		buf[nDigits] = '%';
		nDigits += 1;
	}

	if (_format->sign != '+' and _format->sign != ' '
		and _format->width == -1
		and _format->type != 'n'
		and !_format->thousandsSeparators)
	{
		/* Fast path */
		result = alifUStrWriter_writeASCIIString(writer, buf, nDigits);
		alifMem_dataFree(buf);
		return result;
	}

	uStrTmp = _alifUStr_fromASCII(buf, nDigits);
	alifMem_dataFree(buf);
	if (uStrTmp == nullptr)
		goto done;

	/* Is a sign character present in the output?  If so, remember it
	and skip it */
	index = 0;
	if (ALIFUSTR_READ_CHAR(uStrTmp, index) == '-') {
		signChar = '-';
		++index;
		--nDigits;
	}

	parse_number(uStrTmp, index, index + nDigits, &nRemainder, &hasDecimal);

	/* Determine the grouping, separator, and decimal point, if any. */
	if (get_localeInfo(_format->type == 'n' ? LT_CURRENT_LOCALE :
		_format->thousandsSeparators,
		&locale) == -1)
		goto done;

	/* Calculate how much memory we'll need. */
	nTotal = calc_numberWidths(&spec, 0, signChar, index,
		index + nDigits, nRemainder, hasDecimal,
		&locale, _format, &maxchar);
	if (nTotal == -1) {
		goto done;
	}

	/* Allocate the memory. */
	if (ALIFUSTRWRITER_PREPARE(writer, nTotal, maxchar) == -1)
		goto done;

	/* Populate the memory. */
	result = fill_number(writer, &spec,
		uStrTmp, index,
		nullptr, 0, _format->fillChar,
		&locale, 0);

done:
	ALIF_XDECREF(uStrTmp);
	free_localeInfo(&locale);
	return result;
}



static AlifIntT format_obj(AlifObject* _obj, AlifUStrWriter* _writer) { // 1436
	AlifObject* str{};
	AlifIntT err{};

	str = alifObject_str(_obj);
	if (str == nullptr)
		return -1;
	err = _alifUStrWriter_writeStr(_writer, str);
	ALIF_DECREF(str);
	return err;
}

#ifndef ALIF_RUST_RUNTIME
AlifIntT _alifUStr_formatAdvancedWriter(AlifUStrWriter* _writer,
	AlifObject* _obj, AlifObject* _formatSpec,
	AlifSizeT _start, AlifSizeT _end) {
	InternalFormatSpec format{};

	/* check for the special case of zero length format spec, make
	it equivalent to str(obj) */
	if (_start == _end) {
		if (ALIFUSTR_CHECKEXACT(_obj))
			return _alifUStrWriter_writeStr(_writer, _obj);
		else
			return format_obj(_obj, _writer);
	}

	/* parse the format_spec */
	if (!parseInternal_renderFormatSpec(_obj, _formatSpec, _start, _end,
		&format, 's', '<'))
		return -1;

	/* type conversion? */
	switch (format.type) {
	case 's':
		/* no type conversion needed, already a string.  do the formatting */
		return format_stringInternal(_obj, &format, _writer);
	default:
		/* unknown */
		unknown_presentationType(format.type, ALIF_TYPE(_obj)->name);
		return -1;
	}
}
#else /* ALIF_RUST_RUNTIME */
//
// التوزيع وعرض النص في رست (rust-port/runtime/src/formatspec.rs). المخزن
// والكتابة فيه يبقيان هنا، والجسور أدناه هي الحدّ: رست لا يعرف تخطيط المخزن.

extern "C" {
int32_t alifRustFormat_stringWriter(void* _writer, AlifObject* _obj, AlifObject* _spec,
	int64_t _start, int64_t _end);

int32_t alifRustC_fmtIsExactStr(AlifObject* _o) {
	return ALIFUSTR_CHECKEXACT(_o) ? 1 : 0;
}

int32_t alifRustC_fmtWriteStr(void* _w, AlifObject* _o) {
	return (int32_t)_alifUStrWriter_writeStr((AlifUStrWriter*)_w, _o);
}

int32_t alifRustC_fmtFormatObj(AlifObject* _o, void* _w) {
	return (int32_t)format_obj(_o, (AlifUStrWriter*)_w);
}

void alifRustC_fmtUnknownType(uint32_t _t, AlifObject* _o) {
	unknown_presentationType((AlifUCS4)_t, ALIF_TYPE(_o)->name);
}

uint32_t alifRustC_fmtWriterMaxChar(void* _w) {
	return (uint32_t)((AlifUStrWriter*)_w)->maxChar;
}

int32_t alifRustC_fmtWriterPrepare(void* _w, int64_t _total, uint32_t _maxchar) {
	return (int32_t)ALIFUSTRWRITER_PREPARE((AlifUStrWriter*)_w, (AlifSizeT)_total, (AlifUCS4)_maxchar);
}

int32_t alifRustC_fmtFillPadding(void* _w, int64_t _nchars, uint32_t _fill,
		int64_t _lpad, int64_t _rpad) {
	return (int32_t)fill_padding((AlifUStrWriter*)_w, (AlifSizeT)_nchars, (AlifUCS4)_fill,
		(AlifSizeT)_lpad, (AlifSizeT)_rpad);
}

void alifRustC_fmtFastCopyChars(void* _w, AlifObject* _value, int64_t _len) {
	AlifUStrWriter* w = (AlifUStrWriter*)_w;
	_alifUStr_fastCopyCharacters(w->buffer, w->pos, _value, 0, (AlifSizeT)_len);
}

void alifRustC_fmtWriterAdvance(void* _w, int64_t _delta) {
	((AlifUStrWriter*)_w)->pos += (AlifSizeT)_delta;
}

uint32_t alifRustC_fmtStrMaxCharValue(AlifObject* _o) {
	return (uint32_t)ALIFUSTR_MAX_CHAR_VALUE(_o);
}

/* `_alifLong_format` with Arabic numerals returns a BYTE string holding the UTF-8
encoding, so its length is a byte count while the format code indexes characters.
Decoding stays on the C++ side of the bridge; the object comes back with a new
reference, decoded or unchanged. */
AlifObject* alifRustC_fmtDecodeDigits(AlifObject* _o) {
	if (_o == nullptr)
		return nullptr;
	if (ALIFUSTR_KIND(_o) != 1) {
		ALIF_INCREF(_o);
		return _o;
	}
	const char* bytes = (const char*)ALIFUSTR_DATA(_o);
	AlifSizeT n = ALIFUSTR_GET_LENGTH(_o);
	for (AlifSizeT i = 0; i < n; i++) {
		if ((unsigned char)bytes[i] >= 0x80)
			return alifUStr_decodeUTF8(bytes, n, "strict");
	}
	ALIF_INCREF(_o);
	return _o;
}

uint32_t alifRustC_fmtFindMaxChar(AlifObject* _o, int64_t _start, int64_t _end) {
	return (uint32_t)_alifUStr_findMaxChar(_o, (AlifSizeT)_start, (AlifSizeT)_end);
}
}

AlifIntT _alifUStr_formatAdvancedWriter(AlifUStrWriter* _writer,
	AlifObject* _obj, AlifObject* _formatSpec,
	AlifSizeT _start, AlifSizeT _end) {
	return (AlifIntT)alifRustFormat_stringWriter(_writer, _obj, _formatSpec,
		(int64_t)_start, (int64_t)_end);
}
#endif /* ALIF_RUST_RUNTIME */

#ifndef ALIF_RUST_RUNTIME
AlifIntT _alifLong_formatAdvancedWriter(AlifUStrWriter* _writer,
	AlifObject* _obj, AlifObject* _formatSpec,
	AlifSizeT _start, AlifSizeT _end) { // 1486
	AlifObject* tmp = nullptr;
	InternalFormatSpec format;
	AlifIntT result = -1;

	/* check for the special case of zero length format spec, make
	it equivalent to str(obj) */
	if (_start == _end) {
		if (ALIFLONG_CHECKEXACT(_obj))
			return _alifLong_formatWriter(_writer, _obj, 10, 0);
		else
			return format_obj(_obj, _writer);
	}

	/* parse the format_spec */
	if (!parseInternal_renderFormatSpec(_obj, _formatSpec, _start, _end,
		&format, L'ع', '>'))
		goto done;

	//* alif
	switch (format.type) {
	case L'ث':
		format.type = 'b';
		break;
	case L'ز':
		format.type = 'c';
		break;
	case L'ع':
		format.type = 'd';
		break;
	case L'م':
		format.type = 'o';
		break;
	case L'س':
		format.type = 'x';
		break;
	case L'ر':
		format.type = 'n';
		break;

	// for floats
	case L'ه':
		format.type = 'e';
		break;
	case L'ف':
		format.type = 'f';
		break;
	case L'ط':
		format.type = 'g';
		break;

	default:
		/* unknown */
		unknown_presentationType(format.type, ALIF_TYPE(_obj)->name);
		return -1;
	}
	//* alif

	/* type conversion? */
	switch (format.type) {
	case 'b':
	case 'c':
	case 'd':
	case 'o':
	case 'x':
	//case 'X':
	case 'n':
		/* no type conversion needed, already an int.  do the formatting */
		result = format_longInternal(_obj, &format, _writer);
		break;

	case 'e':
	//case 'E':
	case 'f':
	//case 'F':
	case 'g':
	//case 'G':
	case '%':
		/* convert to float */
		tmp = alifNumber_float(_obj);
		if (tmp == nullptr)
			goto done;
		result = format_floatInternal(tmp, &format, _writer);
		break;

	default:
		/* unknown */
		unknown_presentationType(format.type, ALIF_TYPE(_obj)->name);
		goto done;
	}

done:
	ALIF_XDECREF(tmp);
	return result;
}
#else /* ALIF_RUST_RUNTIME */
//
// مدخل الأعداد الصحيحة في رست: المواصفة الفارغة، والمحلّل، وخريطة الحروف
// العربية، والتوزيع. الجوهر الرقمي (format_longInternal وfill_number ومعلومات
// اللغة) ما زال هنا، والجسور أدناه هي الحدّ.

extern "C" {
int32_t alifRustFormat_longWriter(void*, AlifObject*, AlifObject*, int64_t, int64_t);

int32_t alifRustC_fmtLongExact(AlifObject* _o) {
	return ALIFLONG_CHECKEXACT(_o) ? 1 : 0;
}

int32_t alifRustC_fmtLongWriter(void* _w, AlifObject* _o, int32_t _base, int32_t _alternate) {
	return (int32_t)_alifLong_formatWriter((AlifUStrWriter*)_w, _o, (AlifIntT)_base, (AlifIntT)_alternate);
}

int32_t alifRustC_fmtLongInternal(AlifObject* _o, const InternalFormatSpec* _f, void* _w) {
	return (int32_t)format_longInternal(_o, _f, (AlifUStrWriter*)_w);
}

/* معلومات اللغة بأي رمز: LT_CURRENT_LOCALE أو رمز فواصل الآلاف. */
int32_t alifRustC_fmtGetLocale(void* _locale, int32_t _which) {
	return (int32_t)get_localeInfo((LocaleType)_which, (LocaleInfo*)_locale);
}

double alifRustC_fmtFloatAsDouble(AlifObject* _o) {
	return alifFloat_asDouble(_o);
}

AlifObject* alifRustC_fmtNumberFloat(AlifObject* _o) {
	return alifNumber_float(_o);
}

/* alifOS_doubleToString مؤجَّلة باسمها (dtoa): تبقى في ++C خلف هذين الجسرين. */
char* alifRustC_fmtDoubleToString(double _v, int32_t _type, int32_t _precision,
		int32_t _flags, int32_t* _floatType) {
	return alifOS_doubleToString(_v, (char)_type, (AlifIntT)_precision,
		(AlifIntT)_flags, _floatType);
}

void alifRustC_fmtDataFree(void* _p) {
	alifMem_dataFree(_p);
}

int32_t alifRustC_fmtWriteAsciiString(void* _w, const char* _s, int64_t _n) {
	return (int32_t)alifUStrWriter_writeASCIIString((AlifUStrWriter*)_w, _s,
		(AlifSizeT)_n);
}

AlifObject* alifRustC_fmtUStrFromAscii(const char* _s, int64_t _n) {
	return _alifUStr_fromASCII(_s, (AlifSizeT)_n);
}

}

AlifIntT _alifLong_formatAdvancedWriter(AlifUStrWriter* _writer,
	AlifObject* _obj, AlifObject* _formatSpec,
	AlifSizeT _start, AlifSizeT _end) { // 1486
	return (AlifIntT)alifRustFormat_longWriter(_writer, _obj, _formatSpec,
		(int64_t)_start, (int64_t)_end);
}
#endif /* ALIF_RUST_RUNTIME */


#ifdef ALIF_RUST_RUNTIME
extern "C" int32_t alifRustFormat_formatFloatInternal(AlifObject*, const InternalFormatSpec*, void*);
#endif

AlifIntT _alifFloat_formatAdvancedWriter(AlifUStrWriter* _writer,
	AlifObject* _obj, AlifObject* _formatSpec,
	AlifSizeT _start, AlifSizeT _end) { // 1548

	InternalFormatSpec format{};

	if (_start == _end)
		return format_obj(_obj, _writer);

	/* parse the format_spec */
	if (!parseInternal_renderFormatSpec(_obj, _formatSpec, _start, _end,
		&format, '\0', '>'))
		return -1;

	/* type conversion? */
	switch (format.type) {
	case '\0': /* No format code: like 'g', but with at least one decimal. */
	case L'ف': //* alif //* todo
		// بما أنه يقبل حروف ذات ترميز عريض فبعد التحقق هنا
		// تم إستبدال القيمة بالقيمة المفترضة وهي 'f'
		// وذلك أفضل من تعديل كامل النظام بعد هذه النقطة
		// حيث أنه لا يدعم الترميز العريض للنص
		format.type = 'f';
		break;
	case L'ه':
		format.type = 'e';
		break;
	case L'ط':
		format.type = 'g';
	//case 'e':
	//case 'E':
	//case 'f':
	//case 'F':
	//case 'g':
	//case 'G':
	//case 'n':
	case '%':
		/* no conversion, already a float.  do the formatting */
		//return format_floatInternal(_obj, &format, _writer);
		break;

	default:
		/* unknown */
		unknown_presentationType(format.type, ALIF_TYPE(_obj)->name);
		return -1;
	}

	/* no conversion, already a float.  do the formatting */
#ifdef ALIF_RUST_RUNTIME
	return (AlifIntT)alifRustFormat_formatFloatInternal(_obj, &format, _writer);
#else
	return format_floatInternal(_obj, &format, _writer);
#endif
}

/* جسور long_formatBinary: قراءة أرقام العدد الصحيح، وإنشاء النص من بايتاته. */
extern "C" {
int64_t alifRustC_fmtLongSizeA(AlifObject* _o) {
	return (int64_t)_alifLong_digitCount((AlifLongObject*)_o);
}

int32_t alifRustC_fmtLongIsNegative(AlifObject* _o) {
	return _alifLong_isNegative((AlifLongObject*)_o) ? 1 : 0;
}

uint32_t alifRustC_fmtLongDigitAt(AlifObject* _o, int64_t _i) {
	return (uint32_t)((AlifLongObject*)_o)->longValue.digit[_i];
}

int32_t alifRustC_fmtLongShift(void) {
	return (int32_t)ALIFLONG_SHIFT;
}

int32_t alifRustC_fmtLongDecimalShift(void) {
	return (int32_t)ALIFLONG_DECIMAL_SHIFT;
}

uint32_t alifRustC_fmtLongDecimalBase(void) {
	return (uint32_t)ALIFLONG_DECIMAL_BASE;
}

int32_t alifRustC_fmtLongStrDigitsError(int32_t _max) {
	alifErr_format(_alifExcValueError_,
		"تحويل عدد صحيح إلى نص يتجاوز الحد المسموح (%d رقمًا)", (int)_max);
	return -1;
}

AlifObject* alifRustC_fmtUStrFromBytes(const uint8_t* _p, int64_t _n) {
	return alifUStr_fromKindAndData(AlifUStrKind_::AlifUStr_1Byte_Kind, _p, (AlifSizeT)_n);
}
}
