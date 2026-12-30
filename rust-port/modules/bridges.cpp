// جسور وحدة الرياضيات: كل دالة هنا غلاف بترابط C حول دالة AlifCore أو دالة
// مكتبة الرياضيات في النظام، حتى يستدعيها الكود المنقول إلى رست بنفس الأنواع
// ونفس دلالة errno التي كان ++C يراها.

#include "alif.h"

#include "AlifCore_Abstract.h"
#include "AlifCore_BitUtils.h"
#include "AlifCore_Codecs.h"
#include "AlifCore_LifeCycle.h"
#include "AlifTime.h"
#include "AlifCore_Call.h"
#include "AlifCore_Long.h"
#include "AlifCore_ModSupport.h"
#include "AlifCore_ModuleObject.h"
#include "AlifCore_Object.h"
#include "AlifErrors.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_Signal.h"
#include "AlifCore_State.h"
#include "FloatObject.h"
#include "LongObject.h"

#include <cerrno>
// MSVC has no unistd.h. This bridge's whole POSIX surface is the two calls below
// and they both have an underscore twin; ssize_t is MSVC's SSIZE_T.
#if defined(_WIN32) || defined(_WINDOWS)
#include <io.h>
#include <BaseTsd.h>
typedef SSIZE_T ssize_t;
#define write _write
#define isatty _isatty
#define fileno _fileno
#else
#include <unistd.h>
#endif
#include <cmath>

extern "C" {

/* ---- الكائنات ---- */

AlifObject* alifRustC_floatFromDouble(double _v) {
	return alifFloat_fromDouble(_v);
}

double alifRustC_floatAsDouble(AlifObject* _o) {
	return alifFloat_asDouble(_o);
}

double alifRustC_floatValue(AlifObject* _o) {
	return ALIFFLOAT_AS_DOUBLE(_o);
}

int alifRustC_floatCheckExact(AlifObject* _o) {
	return ALIFFLOAT_CHECKEXACT(_o) ? 1 : 0;
}

int alifRustC_longCheck(AlifObject* _o) {
	return ALIFLONG_CHECK(_o) ? 1 : 0;
}

int alifRustC_longCheckExact(AlifObject* _o) {
	return ALIFLONG_CHECKEXACT(_o) ? 1 : 0;
}

AlifObject* alifRustC_longFromLong(int64_t _v) {
	/* fromLongLong لا fromLong: long في MSVC عرضه 32 بت، فأي قيمة 64 بت
	   تُقصّ في صمت على ويندوز (كشفها objfun04_recursion: 2432902008176640000
	   صارت -2102132736 = القيمة mod 2^32). */
	return alifLong_fromLongLong((long long)_v);
}

AlifObject* alifRustC_longFromUnsignedLong(uint64_t _v) {
	/* نفس فخّ الشقيق أعلاه، من الجهة غير الموقّعة: `(unsigned long)_v` يُقصّ إلى
	   ٣٢ بت على MSVC. كشفه mod01_math: ٢٠! رجع 2192834560 = ٢٠! بقيّة ٢^٣٢، وهو
	   الصحيح على لينكس. الجدول في رست `[u64; 21]` كامل (المرجع ++C يحرسه بـ
	   `#if SIZEOF_LONG >= 8`)، فالقصّ هنا لا هناك. */
	return alifLong_fromUnsignedLongLong((unsigned long long)_v);
}

AlifObject* alifRustC_longFromDouble(double _v) {
	return alifLong_fromDouble(_v);
}

double alifRustC_longAsDouble(AlifObject* _o) {
	return alifLong_asDouble(_o);
}

int64_t alifRustC_longAsLongAndOverflow(AlifObject* _o, int32_t* _overflow) {
	AlifIntT overflow = 0;
	long result = alifLong_asLongAndOverflow(_o, &overflow);
	*_overflow = (int32_t)overflow;
	return (int64_t)result;
}

AlifObject* alifRustC_longGcd(AlifObject* _a, AlifObject* _b) {
	return alifLong_gcd(_a, _b);
}

AlifObject* alifRustC_longLShift(AlifObject* _o, int64_t _shift) {
	return _alifLong_lShift(_o, (int64_t)_shift);
}

double alifRustC_longFrexp(AlifObject* _o, int64_t* _exponent) {
	return _alifLong_frexp((AlifLongObject*)_o, _exponent);
}

int alifRustC_longIsZero(AlifObject* _o) {
	return _alifLong_isZero((const AlifLongObject*)_o) ? 1 : 0;
}

int alifRustC_longIsPositive(AlifObject* _o) {
	return _alifLong_isPositive((const AlifLongObject*)_o) ? 1 : 0;
}

AlifObject* alifRustC_longOne(void) {
	return _alifLong_getOne();
}

AlifObject* alifRustC_longZero(void) {
	return _alifLong_getZero();
}

AlifObject* alifRustC_numberIndex(AlifObject* _o) {
	return alifNumber_index(_o);
}

AlifObject* alifRustC_numberAbsolute(AlifObject* _o) {
	return alifNumber_absolute(_o);
}

AlifObject* alifRustC_numberFloorDivide(AlifObject* _a, AlifObject* _b) {
	return alifNumber_floorDivide(_a, _b);
}

AlifObject* alifRustC_numberMultiply(AlifObject* _a, AlifObject* _b) {
	return alifNumber_multiply(_a, _b);
}

AlifObject* alifRustC_numberTrueDivide(AlifObject* _a, AlifObject* _b) {
	return alifNumber_trueDivide(_a, _b);
}



/* ---- الأخطاء ---- */


AlifObject* alifRustC_errOccurred(void) {
	return alifErr_occurred();
}

void alifRustC_errClear(void) {
	alifErr_clear();
}

int alifRustC_errExceptionMatches(AlifObject* _exc) {
	return alifErr_exceptionMatches(_exc) ? 1 : 0;
}



/* ---- الوسائط ---- */

int alifRustC_argCheckPositional(const char* _name, int64_t _nargs, int64_t _min, int64_t _max) {
	return _ALIFARG_CHECKPOSITIONAL(_name, (AlifSizeT)_nargs, (AlifSizeT)_min, (AlifSizeT)_max) ? 1 : 0;
}

/* ---- البحث والنداء ---- */

AlifObject* alifRustC_lookupSpecial(AlifObject* _o, AlifObject* _name) {
	return _alifObject_lookupSpecial(_o, _name);
}

AlifObject* alifRustC_callNoArgs(AlifObject* _func) {
	return _alifObject_callNoArgs(_func);
}

AlifObject* alifRustC_internFromString(const char* _s) {
	return alifUStr_internFromString(_s);
}

/* ---- المترابطات ---- */

int alifRustC_tupleCheck(AlifObject* _o) {
	return ALIFTUPLE_CHECK(_o) ? 1 : 0;
}

/* التعريف في ustr/bridges.cpp وحده: الملفان يُصرَّفان في الهدف نفسه على ويندوز،
   فتعريفان كانا يمرّان على لينكس بـ--allow-multiple-definition ويظهران هناك
   LNK2005: alifRustC_tupleSize already defined. النسخة الباقية هي التي تُصرَّف في
   مسار «المحلل وحده» أيضًا، فالحذف من هنا لا يترك رمزًا غير معرَّف. */
extern int64_t alifRustC_tupleSize(AlifObject* _o);


AlifObject* alifRustC_sequenceTuple(AlifObject* _o) {
	return alifSequence_tuple(_o);
}

/* ---- الوحدة ---- */

void* alifRustC_moduleState(AlifObject* _module) {
	return _alifModule_getState(_module);
}

int alifRustC_moduleAdd(AlifObject* _module, const char* _name, AlifObject* _value) {
	return (int)alifModule_add(_module, _name, _value);
}

/* ---- الترميزات ---- */

int alifRustC_codecRegister(AlifObject* _searchFunction) {
	return (int)alifCodec_register(_searchFunction);
}


/* ---- عشوائي ---- */

int alifRustC_uRandomNonBlock(void* _buf, int64_t _size) {
	return (int)_alifOS_uRandomNonBlock(_buf, (AlifSizeT)_size);
}

int alifRustC_timeNow(int64_t* _out) {
	AlifTimeT now = 0;
	if (alifTime_time(&now) < 0) {
		return -1;
	}
	*_out = (int64_t)now;
	return 0;
}

int alifRustC_monotonic(int64_t* _out) {
	AlifTimeT now = 0;
	if (alifTime_monotonic(&now) < 0) {
		return -1;
	}
	*_out = (int64_t)now;
	return 0;
}

int alifRustC_getpid(void) {
#ifdef HAVE_GETPID
	return (int)getpid();
#else
	return 0;
#endif
}

int64_t alifRustC_objectHash(AlifObject* _o) {
	return (int64_t)alifObject_hash(_o);
}

AlifObject* alifRustC_callOneArg(AlifObject* _func, AlifObject* _arg) {
	return alifObject_callOneArg(_func, _arg);
}

AlifObject* alifRustC_longFromSizeT(int64_t _v) {
	return alifLong_fromSizeT((AlifSizeT)_v);
}

int64_t alifRustC_longNumBits(AlifObject* _o) {
	return (int64_t)_alifLong_numBits(_o);
}

int alifRustC_longAsByteArrayLittle(AlifObject* _o, unsigned char* _buf, uint64_t _size) {
	return (int)_alifLong_asByteArray((AlifLongObject*)_o, _buf, (AlifUSizeT)_size,
		ALIF_LITTLE_ENDIAN, 0, 1);
}

AlifObject* alifRustC_longFromByteArray(const unsigned char* _buf, uint64_t _size,
		int _little, int _signed) {
	return _alifLong_fromByteArray(_buf, (AlifUSizeT)_size,
		_little ? ALIF_LITTLE_ENDIAN : 0, _signed);
}

int alifRustC_longAsInt(AlifObject* _o) {
	return (int)alifLong_asInt(_o);
}


int alifRustC_noKeywords(const char* _name, AlifObject* _kwds) {
	return _ALIFARG_NOKEYWORDS(_name, _kwds) ? 1 : 0;
}

int alifRustC_moduleAddType(AlifObject* _module, AlifObject* _type) {
	return (int)alifModule_addType(_module, (AlifTypeObject*)_type);
}

/* ---- متفرقات ---- */

int alifRustC_bitLength(uint64_t _v) {
	return (int)alifBit_length((unsigned long long)_v);
}

int alifRustC_errno(void) {
	return errno;
}

void alifRustC_setErrno(int _v) {
	errno = _v;
}

int alifRustC_edom(void) {
	return EDOM;
}

int alifRustC_erange(void) {
	return ERANGE;
}

/* ---- مكتبة الرياضيات ---- */

double alifRustC_sin(double _x) { return sin(_x); }
double alifRustC_cos(double _x) { return cos(_x); }
double alifRustC_tan(double _x) { return tan(_x); }
double alifRustC_exp(double _x) { return exp(_x); }
double alifRustC_sqrt(double _x) { return sqrt(_x); }
double alifRustC_log(double _x) { return log(_x); }
double alifRustC_ceil(double _x) { return ceil(_x); }
double alifRustC_floor(double _x) { return floor(_x); }
double alifRustC_fabs(double _x) { return fabs(_x); }
double alifRustC_fma(double _x, double _y, double _z) { return fma(_x, _y, _z); }
double alifRustC_frexp(double _x, int* _e) { return frexp(_x, _e); }
double alifRustC_ldexp(double _x, int _e) { return ldexp(_x, _e); }


/* ---- الإشارة ---- */

AlifObject* alifRustC_longFromVoidPtr(void* _p) {
	return alifLong_fromVoidPtr(_p);
}

AlifObject** alifRustC_defaultHandlerSlot(void) {
	return &_alifRuntime_.signals.defaultHandler;
}

AlifObject** alifRustC_ignoreHandlerSlot(void) {
	return &_alifRuntime_.signals.ignoreHandler;
}

int alifRustC_nsig(void) {
	return (int)ALIF_NSIG;
}

int* alifRustC_handlerTripped(int _signum) {
	if (_signum < 0 or _signum >= (int)ALIF_NSIG) {
		return nullptr;
	}
	return (int*)&_alifRuntime_.signals.handlers[_signum].tripped;
}

void alifRustC_atomicStoreIntRelaxed(int* _p, int _v) {
	alifAtomic_storeIntRelaxed(_p, (AlifIntT)_v);
}

/* القيمة 0 هي SIG_DFL و1 هي SIG_IGN، كما تمرّ إلى alifOS_setSig */
int alifRustC_setSig(int _signum, int _handlerValue) {
	alifOS_setSig((AlifIntT)_signum, (AlifOSSigHandlerT)(intptr_t)_handlerValue);
	return 0;
}

int alifRustC_sigPipe(void) {
#ifdef SIGPIPE
	return SIGPIPE;
#else
	return -1;
#endif
}

int alifRustC_sigXfz(void) {
#ifdef SIGXFZ
	return SIGXFZ;
#else
	return -1;
#endif
}

int alifRustC_sigXfsz(void) {
#ifdef SIGXFSZ
	return SIGXFSZ;
#else
	return -1;
#endif
}

void* alifRustC_interpreterGet(void) {
	return (void*)_alifInterpreter_get();
}

int alifRustC_threadCanHandleSignals(void* _interp) {
	return (int)alif_threadCanHandleSignals((AlifInterpreter*)_interp);
}

} /* extern "C" */ // end extern "C" - anything below declares its own linkage

// --- _io: أغلفة فحص القدرة -----------------------------------------------
extern "C" {
void* alifRustC_ioIdSeekable(void) { return (void*)&ALIF_ID(Seekable); }
void* alifRustC_ioIdReadable(void) { return (void*)&ALIF_ID(Readable); }
void* alifRustC_ioIdWritable(void) { return (void*)&ALIF_ID(Writable); }
void* alifRustC_truePtr(void) { return (void*)ALIF_TRUE; }
void* alifRustC_callMethodNoArgs(void* _o, void* _id) {
	return (void*)alifObject_callMethodNoArgs((AlifObject*)_o, (AlifObject*)_id);
}
// _io: الحالة والإغلاق
void* alifRustC_ioIdClosed(void) { return (void*)&ALIF_ID(Closed); }
void* alifRustC_ioIdIOBaseClosed(void) { return (void*)&ALIF_ID(__IOBaseClosed); }
void* alifRustC_ioStrClose(void) { return (void*)&ALIF_STR(Close); }
void* alifRustC_ioNonePtr(void) { return (void*)ALIF_NONE; }
int32_t alifRustC_ioHasAttrWithError(void* _o, void* _id) {
	return alifObject_hasAttrWithError((AlifObject*)_o, (AlifObject*)_id);
}
int32_t alifRustC_ioGetOptionalAttr(void* _o, void* _id, void** _res) {
	return alifObject_getOptionalAttr((AlifObject*)_o, (AlifObject*)_id, (AlifObject**)_res);
}
int32_t alifRustC_ioIsTrue(void* _o) { return alifObject_isTrue((AlifObject*)_o); }
int32_t alifRustC_ioSetAttr(void* _o, void* _id, void* _v) {
	return alifObject_setAttr((AlifObject*)_o, (AlifObject*)_id, (AlifObject*)_v);
}
void* alifRustC_ioGetRaisedException(void) { return (void*)alifErr_getRaisedException(); }
void alifRustC_ioChainExceptions1(void* _e) { _alifErr_chainExceptions1((AlifObject*)_e); }
void alifRustC_ioSetValueError(const char* _m) { alifErr_setString(_alifExcValueError_, _m); }
/* ---- نصوص: ما تحتاجه _textIOWrapper_readline ---------------------------- */
/* DATA والطول وKIND على الكائن مباشرة، والباقي عبر دوال ++C نفسها. */
const char* alifRustC_uStrData(void* _s) {
	return (const char*)ALIFUSTR_DATA((AlifObject*)_s);
}
int64_t alifRustC_uStrLen(void* _s) { return (int64_t)ALIFUSTR_GET_LENGTH((AlifObject*)_s); }
int32_t alifRustC_uStrKind(void* _s) { return (int32_t)ALIFUSTR_KIND((AlifObject*)_s); }
void* alifRustC_uStrConcat(void* _a, void* _b) {
	return (void*)alifUStr_concat((AlifObject*)_a, (AlifObject*)_b);
}
void* alifRustC_uStrSubString(void* _s, int64_t _start, int64_t _end) {
	return (void*)alifUStr_subString((AlifObject*)_s, (AlifSizeT)_start, (AlifSizeT)_end);
}
void* alifRustC_uStrJoin(void* _sep, void* _seq) {
	return (void*)alifUStr_join((AlifObject*)_sep, (AlifObject*)_seq);
}
/* النص الفارغ المشترك: مرجع مستعار، لا يُنقص */
void* alifRustC_strEmpty(void) { return (void*)&ALIF_STR(Empty); }
} /* extern "C" */
