// جسور لين الأرقام (RangeObject وLongObject وFloatObject) — ملفه وحده، ولا أحد يضيف في غيره.
//
// يُضمّ إلى `bridges.cpp` في آخره، فالبناء لا يحتاج سطرًا جديدًا في Makefile، وذيل
// `bridges.cpp` يتوقف عن استقبال الإضافات: لا تعارض في الذيل ولا فخّ القوس المشترك.
// كل كتلة هنا تقفل نفسها بقوسها، ولا تعتمد على قوس في ملف آخر.

// The lane file is included at the end of bridges.cpp, so it must carry the headers its
// blocks need instead of relying on the includer: `LongIntRepr.h` is only valid after
// `AlifPort.h` has defined ALIFLONG_BITS_IN_DIGIT.
#include "alif.h"
#include "AlifPort.h"
#include "AlifCore_Eval.h"
#include "AlifCore_Errors.h"
#include "LongObject.h"
#include "AlifCore_Long.h"
#include "AlifCore_ModSupport.h"
#include "AlifCore_Abstract.h"

// LongObject.cpp: the digit readers. The tag that packs sign and digit count stays in
// `LongIntRepr.h`, so Rust asks for the fields instead of decoding them a second time.
#include "LongIntRepr.h"
extern "C" {
	AlifObject* alifRustC_objects_numberIndex(AlifObject* _o) { return _alifNumber_index(_o); }
	AlifIntT alifRustC_objects_longIsCompact(AlifObject* _o) { return alifLong_isCompact((AlifLongObject*)_o); }
	AlifSizeT alifRustC_objects_longCompactValue(AlifObject* _o) { return alifLong_compactValue((AlifLongObject*)_o); }
	AlifSizeT alifRustC_objects_longDigitCount(AlifObject* _o) { return _alifLong_digitCount((AlifLongObject*)_o); }
	AlifIntT alifRustC_objects_longNonCompactSign(AlifObject* _o) { return alifLong_nonCompactSign((AlifLongObject*)_o); }
	uint32_t alifRustC_objects_longDigit(AlifObject* _o, AlifSizeT _i) { return ((AlifLongObject*)_o)->longValue.digit[_i]; }
}

// LongObject.cpp, second slice: the digit shift (the one number that exists in both
// languages, compared at startup) and the two error objects the size_t door reports with.
extern "C" {
	AlifIntT alifRustC_objects_longShift() { return ALIFLONG_SHIFT; }
	void alifRustC_objects_errSetString(AlifObject* _exc, const char* _msg) {
		alifErr_setString(_exc, _msg);
	}
	AlifObject* alifRustC_objects_overflowError() { return _alifExcOverflowError_; }
	AlifObject* alifRustC_objects_typeError() { return _alifExcTypeError_; }
}

// LongObject.cpp, third slice: the compact/negative predicates and the bit counter. All
// three are reads of the tag or of the top digit; none allocates and none changes a count.
#include "AlifCore_BitUtils.h"
extern "C" {
	AlifIntT alifRustC_objects_longIsNonNegativeCompact(AlifObject* _o) { return _alifLong_isNonNegativeCompact((AlifLongObject*)_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_longIsNegative(AlifObject* _o) { return _alifLong_isNegative((AlifLongObject*)_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_bitLength(uint64_t _x) { return alifBit_length((unsigned long long)_x); }
}

// LongObject.cpp, fourth slice: comparison and hashing. Two readers of the packed tag and
// the two hash constants, which are exported here so Rust can compare them at startup.
extern "C" {
	AlifIntT alifRustC_objects_longBothAreCompact(AlifObject* _a, AlifObject* _b) {
		return _alifLong_bothAreCompact((AlifLongObject*)_a, (AlifLongObject*)_b) ? 1 : 0;
	}
	AlifSizeT alifRustC_objects_longSignedDigitCount(AlifObject* _o) {
		return _alifLong_signedDigitCount((AlifLongObject*)_o);
	}
	AlifIntT alifRustC_objects_hashBits() { return ALIFHASH_BITS; }
	uint64_t alifRustC_objects_hashModulus() { return (uint64_t)ALIFHASH_MODULUS; }
}

// LongObject.cpp, fifth slice: the byte-array writer stays in C++ (108 lines of two's-complement
// shifting), so the two long-long doors cross it as one bridge each.
extern "C" {
	AlifIntT alifRustC_objects_longAsByteArray(AlifObject* _o, unsigned char* _bytes, AlifUSizeT _n,
			AlifIntT _littleEndian, AlifIntT _isSigned, AlifIntT _withExceptions) {
		return _alifLong_asByteArray((AlifLongObject*)_o, _bytes, _n, _littleEndian, _isSigned, _withExceptions);
	}
}

// LongObject.cpp, sixth slice: the digit array base pointer. `frexp` walks it directly because
// the alternative is one bridge call per digit.
extern "C" {
	const uint32_t* alifRustC_objects_longDigitPtr(AlifObject* _o) {
		return (const uint32_t*)((AlifLongObject*)_o)->longValue.digit;
	}
}

// `ALIF_ISSPACE` يقرأ `_alifCppTypeTable_`؛ الجدول لا يُنسخ في رست.
#include "AlifCppType.h"
extern "C" {
	AlifIntT alifRustC_objects_isSpace(AlifIntT _c) { return ALIF_ISSPACE(_c) ? 1 : 0; }
	AlifObject* alifRustC_objects_valueError() { return _alifExcValueError_; }
}

// alifNumber_long: the conversion door. Every entry below is one call or one field read;
// the ordering and the branches live in Rust (`alifRustLong_numberLong`). The slot table
// and the `AlifBuffer` layout are C++ data, so Rust asks for them instead of mirroring them.
extern "C" {
	AlifIntT alifRustC_objects_numberHasIntSlot(AlifObject* _o) {
		AlifNumberMethods* m = ALIF_TYPE(_o)->asNumber;
		return (m and m->int_) ? 1 : 0;
	}
	AlifObject* alifRustC_objects_numberIntSlot(AlifObject* _o) {
		return ALIF_TYPE(_o)->asNumber->int_(_o);
	}
	AlifIntT alifRustC_objects_numberHasIndexSlot(AlifObject* _o) {
		AlifNumberMethods* m = ALIF_TYPE(_o)->asNumber;
		return (m and m->index) ? 1 : 0;
	}
	AlifIntT alifRustC_objects_numUStrCheck(AlifObject* _o) { return ALIFUSTR_CHECK(_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_numBytesCheck(AlifObject* _o) { return ALIFBYTES_CHECK(_o) ? 1 : 0; }
	AlifIntT alifRustC_objects_numByteArrayCheck(AlifObject* _o) { return ALIFBYTEARRAY_CHECK(_o) ? 1 : 0; }
	const char* alifRustC_objects_numBytesData(AlifObject* _o) { return ALIFBYTES_AS_STRING(_o); }
	AlifSizeT alifRustC_objects_numBytesSize(AlifObject* _o) { return ALIFBYTES_GET_SIZE(_o); }
	const char* alifRustC_objects_numByteArrayData(AlifObject* _o) { return ALIFBYTEARRAY_AS_STRING(_o); }
	AlifSizeT alifRustC_objects_numByteArraySize(AlifObject* _o) { return ALIFBYTEARRAY_GET_SIZE(_o); }
	AlifObject* alifRustC_objects_longFromUStr(AlifObject* _o, AlifIntT _base) {
		return alifLong_fromUStrObject(_o, _base);
	}
	AlifObject* alifRustC_objects_longFromBytesRaw(const char* _s, AlifSizeT _n, AlifIntT _base) {
		return _alifLong_fromBytes(_s, _n, _base);
	}
	AlifIntT alifRustC_objects_getBufferSimple(AlifObject* _o, void* _view) {
		return alifObject_getBuffer(_o, (AlifBuffer*)_view, ALIFBUF_SIMPLE);
	}
	void alifRustC_objects_bufferReleaseView(void* _view) { alifBuffer_release((AlifBuffer*)_view); }
	unsigned long long alifRustC_objects_bufferViewSize(void) { return (unsigned long long)sizeof(AlifBuffer); }
	void* alifRustC_objects_bufferViewBuf(void* _view) { return ((AlifBuffer*)_view)->buf; }
	AlifSizeT alifRustC_objects_bufferViewLen(void* _view) { return ((AlifBuffer*)_view)->len; }
}

// alifLong_fromString: the three things the string door needs and cannot read itself.
// Each is one call: the C string length, the uStr the error message is built from, and
// the message itself, whose format string belongs to C++ (`%d` and `%.200R` are C
// conversions, and a Rust-side format would be a second definition of the message).
extern "C" {
	unsigned long long alifRustC_objects_cStrLen(const char* _s) {
		return (unsigned long long)strlen(_s);
	}
	AlifObject* alifRustC_objects_uStrFromStringAndSize(const char* _s, AlifSizeT _n) {
		return alifUStr_fromStringAndSize(_s, _n);
	}
	void alifRustC_objects_intFromStringErr(AlifIntT _base, AlifObject* _str) {
		// رسالة مستخدم: لا اسم نوع داخلي فيها، وفيها الحل. للأساس ١٠ الكسر
		// هو السبب الغالب، فنوجّه إلى عشري().
		const char* txt = alifUStr_asUTF8(_str);
		bool looksFraction = (txt != nullptr) and
			(strchr(txt, '.') != nullptr or strchr(txt, 'e') != nullptr or
				strchr(txt, 'E') != nullptr);
		if (_base == 10 and looksFraction) {
			alifErr_format(_alifExcValueError_,
				"%.200R مش عدد صحيح — استخدم عشري() للكسور", _str);
		}
		else if (_base == 10) {
			alifErr_format(_alifExcValueError_, "%.200R مش عدد صحيح", _str);
		}
		else {
			alifErr_format(_alifExcValueError_,
				"%.200R مش عدد صحيح للأساس %d", _str, _base);
		}
	}
}

// alifLong_fromDouble: the digit write and the two C math functions the extraction uses.
// `frexp` and `ldexp` are one call each; a Rust-side re-derivation of them would be a
// second definition of the split that this conversion depends on bit for bit.
extern "C" {
	void alifRustC_objects_longSetDigit(AlifObject* _o, AlifSizeT _i, uint32_t _v) {
		((AlifLongObject*)_o)->longValue.digit[_i] = _v;
	}
	double alifRustC_objects_frexp(double _x, AlifIntT* _expo) { return frexp(_x, (int*)_expo); }
	double alifRustC_objects_ldexp(double _x, AlifIntT _e) { return ldexp(_x, _e); }
}
