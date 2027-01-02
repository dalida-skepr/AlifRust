// جسور النص (UStrObject): التخطيط، والقراءة، والإنشاء، والبصمة.
//
// رست لا يرى `AlifASCIIObject` كاملًا (فيه حقل بتّي)، فكل قراءة تمر بدالة هنا.
// والإزاحات التي يعرفها رست تُقارن بإزاحات ++C قبل أول استعمال، فلا تُقرأ ذاكرة
// خاطئة لو تغيّر التخطيط.
//
// كل دالة هنا غلاف رقيق حول دالة AlifCore أو ماكرو منها؛ لا منطق جديد.

#include "alif.h"

#include "AlifCore_Abstract.h"
#include "AlifCore_CriticalSection.h"
#include "AlifCore_Errors.h"
#include "AlifCore_Format.h"
#include "AlifCore_Object.h"
#include "AlifCore_BytesObject.h"
#include "AlifCore_FileUtils.h"
#include "AlifCore_Hash.h"
#include "AlifCore_UStrObject.h"
#include "UStrObject.h"

#include <cstddef>
#include <new>

/* دالتان معرَّفتان في UStrObject.cpp بلا تصريح في ترويسة */
extern AlifObject* alifUStr_fromObject(AlifObject*);
extern void _alifBytes_lower(char*, const char*, AlifSizeT);
extern AlifObject* alifUStr_new(AlifSizeT, AlifUCS4);
extern AlifObject* _alifUStr_copy(AlifObject*);

/* بذرة البصمة من مصدرها الوحيد في ++C. تصريحها هنا لا داخل extern "C":
   المتغيّر معرَّف في AlifHash.cpp برباطة ++C، وMSVC يبكّر أسماء المتغيّرات
   (GCC لا يفعل)، فتصريحها داخل extern "C" يطلب رمزًا آخر ويبقى معلَّقًا عند
   الربط على ويندوز وحده. */
extern AlifHashSecretT _alifHashSecret_;

extern "C" {

/* ---- التخطيط ---- */

uint32_t alifRustC_ustrLengthOffset(void) {
	return (uint32_t)offsetof(AlifASCIIObject, length);
}

uint32_t alifRustC_ustrHashOffset(void) {
	return (uint32_t)offsetof(AlifASCIIObject, hash);
}

uint32_t alifRustC_ustrObjectSize(void) {
	return (uint32_t)sizeof(AlifObject);
}

/* ---- عقد محرّك التنسيق ---- */

/* أعلام ++C تصل إلى رست كما هي، فلازمها أن تتطابق قيمًا. ترجع 0 عند التطابق،
   وعدد الأعلام المختلفة غير ذلك. تُستدعى قبل أول جدول تنسيق، لا في المسار الحيّ. */
extern "C" int alifRustC_formatFlags(void);

int alifRustC_checkFormatFlags(void) {
	int32_t r = alifRustC_formatFlags();
	int32_t c = (int32_t)(F_LJUST | (F_SIGN << 4) | (F_BLANK << 8) | (F_ALT << 12) | (F_ZERO << 16));
	int bad = 0;
	for (int k = 0; k < 5; k++) {
		if (((r >> (4 * k)) & 0xF) != ((c >> (4 * k)) & 0xF)) bad++;
	}
	return bad;
}

int64_t* alifRustC_ustrHashField(AlifObject* _o) {
	return (int64_t*)&ALIFASCIIOBJECT_CAST(_o)->hash;
}

/* ---- القراءة ---- */

int64_t alifRustC_ustrLen(AlifObject* _o) {
	return (int64_t)ALIFUSTR_GET_LENGTH(_o);
}

int alifRustC_ustrKind(AlifObject* _o) {
	return (int)ALIFUSTR_KIND(_o);
}

const void* alifRustC_ustrData(AlifObject* _o) {
	return (const void*)ALIFUSTR_DATA(_o);
}

void* alifRustC_systemError(void) {
	return (void*)_alifExcSystemError_;
}

void* alifRustC_ustrDataMut(AlifObject* _o) {
	return (void*)ALIFUSTR_DATA(_o);
}

/* المرجع ++C للمقارنة التفاضلية وحدها (يُستدعى من فحص مؤقت) */
extern "C++" AlifObject* alifUStr_decodeUTF8StatefulCpp(const char*, AlifSizeT, const char*, AlifSizeT*);

const void* alifRustC_decodeUTF8Ref(const char* _s, int64_t _size, int64_t* _consumed) {
	return (const void*)alifUStr_decodeUTF8StatefulCpp(_s, (AlifSizeT)_size, nullptr, (AlifSizeT*)_consumed);
}

/* ---- عقد محرّك التنسيق (انظر NOTES.md) ---- */
/* ++C يقرأ المواصفة والوسيط، ورست يحوّل ويكتب. هذه دوال الكتابة التي يعبر منها
   رست إلى المخزن، ضيقةً حتى لا يُعرَف تخطيط المخزن في رست ولا يُعبر الجسر لكل بايت. */

struct AlifFormatSpec {
	int conversion;
	int flags;
	int64_t width;
	int64_t precision;
};

struct AlifFormatValue {
	int type;
	int64_t i;
	uint64_t u;
	double d;
	const void* p;
	void* o;
};

/* نداء واحد لكل تحويل: رست يبني وحدات التحويل كاملة في مخزنه، ثم تُكتب هنا
   دفعة واحدة. لا نداء جسر لكل محرف ولا لكل بايت. */
void* alifRustC_objectRepr(void* _obj) {
	return (void*)alifObject_repr((AlifObject*)_obj);
}

void* alifRustC_objectStr(void* _obj) {
	return (void*)alifObject_str((AlifObject*)_obj);
}

/* نداء واحد يعطي المؤشر والنوع معًا: الحلقة الساخنة لا تعبر الجسر لكل محرف */
const void* alifRustC_ustrDataKind(AlifObject* _o, int* _kind) {
	*_kind = (int)ALIFUSTR_KIND(_o);
	return (const void*)ALIFUSTR_DATA(_o);
}

int alifRustC_ustrIsAscii(AlifObject* _o) {
	return ALIFUSTR_IS_ASCII(_o) ? 1 : 0;
}

// [removed duplicate: alifRustC_excTypeError lives in modules/bridges.cpp or UStrObject.cpp]

// The type's name, for the message the language already uses in the direction
// that works (`5 + "ا"`). Read through the type slot so the port does not have
// to know the layout.
extern "C" const char* alifRustC_typeName(void* _o) {
	AlifTypeObject* t = ALIF_TYPE((AlifObject*)_o);
	return t and t->name ? t->name : "?";
}

extern "C" void* alifRustC_ustrNotImplemented(void) {
	return (void*)ALIF_NOTIMPLEMENTED;
}

int alifRustC_ustrCheck(AlifObject* _o) {
	return ALIFUSTR_CHECK(_o) ? 1 : 0;
}


/* ---- الحرف الواحد ---- */

/* الكاش والنوع والكتابة في أول خانة: ثلاث بدائيات تمثيل، لا منطق. القرار
   (أقل من ٢٥٦؟ أي نوع؟ أي خانة؟) صار في رست في alifRustUStr_char. */
AlifObject* alifRustC_ustrLatin1Char(unsigned char _ch) {
	return ALIF_LATIN1_CHR(_ch);
}

void alifRustC_ustrSetFirst2Byte(AlifObject* _o, uint32_t _ch) {
	ALIFUSTR_2BYTE_DATA(_o)[0] = (AlifUCS2)_ch;
}

void alifRustC_ustrSetFirst4Byte(AlifObject* _o, uint32_t _ch) {
	ALIFUSTR_4BYTE_DATA(_o)[0] = (AlifUCS4)_ch;
}

/* قراءة وكتابة خانة بموضعها: تمثيل لا منطق - الحلقة ونوع التمثيل في رست. */
uint32_t alifRustC_ustrReadChar(AlifObject* _o, int64_t _i) {
	return (uint32_t)ALIFUSTR_READ(ALIFUSTR_KIND(_o), ALIFUSTR_DATA(_o), (AlifSizeT)_i);
}

void alifRustC_ustrWriteChar(AlifObject* _o, int64_t _i, uint32_t _ch) {
	ALIFUSTR_WRITE(ALIFUSTR_KIND(_o), ALIFUSTR_DATA(_o), (AlifSizeT)_i, (AlifUCS4)_ch);
}

/* ---- الإنشاء ---- */

AlifObject* alifRustC_ustrNew(int64_t _len, uint32_t _maxChar) {
	return alifUStr_new((AlifSizeT)_len, (AlifUCS4)_maxChar);
}

/* ---- إنشاء كائن نص جديد: القرار في رست والتخطيط هنا ---- */

uint32_t alifRustC_ustrAsciiSize(void) { return (uint32_t)sizeof(AlifASCIIObject); }
uint32_t alifRustC_ustrCompactSize(void) { return (uint32_t)sizeof(AlifCompactUStrObject); }

/* تخصيص وتهيئة الرأس فقط. الحجم الكلي يصل محسوبًا من رست، فلا يُعاد حسابه هنا. */
AlifObject* alifRustC_ustrAllocCompact(int64_t _size, int32_t _charSize, uint32_t _structSize) {
	void* obj = alifMem_objAlloc((size_t)_structSize + (size_t)(_size + 1) * (size_t)_charSize);
	if (obj == nullptr) {
		return nullptr;
	}
	alifObject_init((AlifObject*)obj, &_alifUStrType_);
	return (AlifObject*)obj;
}

/* حقول التخطيط: الطول والبصمة والحالة. لا قرار في هذه الدالة، ولا قراءة لغير ما تكتبه. */
void alifRustC_ustrSetState(AlifObject* _o, int64_t _size, int32_t _kind, int32_t _ascii) {
	AlifCompactUStrObject* u = (AlifCompactUStrObject*)_o;
	/* الحقول مباشرة: ماكروات ALIFUSTR_LENGTH/HASH/STATE معرَّفة داخل UStrObject.cpp
	   لا في الترويسة، فاستعمالها هنا لا يُصرَّف. */
	u->base.length = (AlifSizeT)_size;
	u->base.hash = -1;
	u->base.state.interned = 0;
	u->base.state.kind = (AlifUIntT)_kind;
	u->base.state.compact = 1;
	u->base.state.ascii = (AlifUIntT)_ascii;
	u->base.state.staticallyAllocated = 0;
	if (_ascii == 0) {
		u->utf8 = nullptr;
		u->utf8Length = 0;
	}
}

AlifObject* alifRustC_ustrFromAscii(const char* _s, int64_t _len) {
	return _alifUStr_fromASCII(_s, (AlifSizeT)_len);
}

AlifObject* alifRustC_ustrFromKindAndData(int _kind, const void* _data, int64_t _len) {
	return alifUStr_fromKindAndData((AlifIntT)_kind, _data, (AlifSizeT)_len);
}

AlifObject* alifRustC_ustrFromObject(AlifObject* _o) {
	return alifUStr_fromObject(_o);
}

/* النقل: `alifUStr_fromObject` صار غلافًا ينادي رست، فهذان الجسران يخدمان
   النسخة المنقولة: مرجع جديد للنص التام، ونسخة حقيقية للنص الفرعي. */
AlifObject* alifRustC_ustrNewRef(AlifObject* _o) {
	return alif_newRef(_o);
}

AlifObject* alifRustC_ustrCopy(AlifObject* _o) {
	return _alifUStr_copy(_o);
}

/* النقل: مسار المسارات (فتح). الترميز يبقى في ++C خلف جسر، والقرار في رست. */
AlifObject* alifRustC_ustrEncodeFSDefault(AlifObject* _o) {
	return alifUStr_encodeFSDefault(_o);
}

int64_t alifRustC_bytesSize(AlifObject* _o) {
	return (int64_t)ALIFBYTES_GET_SIZE(_o);
}

const char* alifRustC_bytesData(AlifObject* _o) {
	return ALIFBYTES_AS_STRING(_o);
}

// [removed duplicate: alifRustC_ustrEmpty lives in modules/bridges.cpp or UStrObject.cpp]

AlifObject* alifRustC_ustrResultUnchanged(AlifObject* _o) {
	return (AlifObject*)ALIF_NEWREF(_o);
}

int alifRustC_ustrEnsure(AlifObject* _o) {
	return ALIFUSTR_CHECK(_o) ? 0 : -1;
}

void alifRustC_ustrFastCopy(AlifObject* _dst, int64_t _dstStart, AlifObject* _src,
	int64_t _srcStart, int64_t _len) {
	_alifUStr_fastCopyCharacters(_dst, (AlifSizeT)_dstStart, _src,
		(AlifSizeT)_srcStart, (AlifSizeT)_len);
}

/* ---- البصمة ---- */

void alifRustC_hashSecret(uint64_t* _k0, uint64_t* _k1, uint64_t* _suffix) {
	*_k0 = (uint64_t)_alifHashSecret_.sipHash.k0;
	*_k1 = (uint64_t)_alifHashSecret_.sipHash.k1;
	*_suffix = (uint64_t)_alifHashSecret_.djbx33a.suffix;
}

/* ALIF_HASH_CUTOFF غير معرَّف في الشجرة كلها، فشرط `#if ALIF_HASH_CUTOFF > 0`
   في ++C يساوي صفرًا ومسار djbx33a ميت. نُبلّغ بالصفر كما هو الواقع. */
int alifRustC_hashCutoff(void) {
	return 0;
}

uint64_t alifRustC_hashBuffer(const void* _data, int64_t _len) {
	return (uint64_t)alif_hashBuffer(_data, (AlifUSizeT)_len);
}

/* ---- الأخطاء والثوابت ---- */

AlifObject* alifRustC_excIndexError(void) {
	return _alifExcIndexError_;
}

// [removed duplicate: alifRustC_excOverflowError lives in modules/bridges.cpp or UStrObject.cpp]

void alifRustC_errSetString(AlifObject* _exc, const char* _message) {
	alifErr_setString(_exc, _message);
}

int64_t alifRustC_sizeTMax(void) {
	return (int64_t)ALIF_SIZET_MAX;
}

/* ---- الطرف (startswith/endswith) ---- */

int alifRustC_ustrCheck(AlifObject* _o);

/* ALIF_TUPLE_CHECK وقراءة عناصر المترابطة: المترابطة لا تُقرأ من رست. */
int alifRustC_isTuple(AlifObject* _o) {
	return ALIFTUPLE_CHECK(_o) ? 1 : 0;
}

/* حجم المترابطة: كرّته هنا لأن كرت هذا الملف هو الذي يُصرَّف مع أرشيف رست دائمًا.
   نسخة modules/bridges.cpp لا تُصرَّف في مسار «المحلل وحده» (USE_RUST_LEXER=1)،
   والأرشيف يُسحب فيه لأن المحلل داخله، فحذف هذه النسخة يترك الرمز غير معرَّف. */
int64_t alifRustC_tupleSize(AlifObject* _o) {
	return (int64_t)ALIFTUPLE_GET_SIZE(_o);
}

// [removed duplicate: alifRustC_tupleItem lives in modules/bridges.cpp or UStrObject.cpp]

/* رسائل ++C نفسها: النوع غير النصي في المعامل أو في المترابطة. */
void alifRustC_affixTypeError(AlifObject* _o, int _isTuple, int _isStart) {
	const char* msg;
	if (_isTuple) {
		msg = _isStart ? "المترابطة الخاصة بـ يبدا_ب() يجب أن تحتوي فقط نص, وليس %.100s"
		               : "لاستخدام ينتهي_ب مع مترابطة يجب أن تكون كل محتوياتها نصوص, وليس %.100s";
	}
	else {
		msg = _isStart ? "اول معامل في يبدا_ب() يجب ان يكون نص او مترابطة من النصوص, وليس %.100s"
		               : "اول معامل ل ينتهي_ب يجب أن يكون نص او مترابطة من النصوص, وليس %.100s";
	}
	alifErr_format(_alifExcTypeError_, msg, ALIF_TYPE(_o)->name);
}

/* ---- الاستعلام (isascii/isalnum) ---- */

AlifObject* alifRustC_boolFromLong(int _v) {
	return alifBool_fromLong((AlifIntT)_v);
}

int alifRustC_ustrIsAlnum(uint32_t _ch) {
	return alifUStr_isalnum((AlifUCS4)_ch) ? 1 : 0;
}

/* ---- التقسيم إلى قائمة (split) ---- */

/* قائمة من مراجع مسروقة: العناصر تُوضع كما هي، بلا نسخ ولا INCREF إضافي. */
AlifObject* alifRustC_listFromSteal(AlifObject* const* _items, int64_t _n) {
	AlifObject* list = alifList_new((AlifSizeT)_n);
	if (list == nullptr) {
		return nullptr;
	}
	for (int64_t i = 0; i < _n; i++) {
		ALIFLIST_SET_ITEM(list, i, _items[i]);
	}
	return list;
}

/* ---- التجريد (strip) ---- */

/* isSpace ومسافة آسكي كما في ++C بالضبط: الأول يعرف الفراغ اليونيكودي،
   والثاني جدول _alifASCIIWhitespace_ في UStrObject.cpp. */
int alifRustC_ustrIsSpace(uint32_t _ch) {
	return alifUStr_isSpace((AlifUCS4)_ch) ? 1 : 0;
}

int alifRustC_asciiIsSpace(uint32_t _ch) {
	// The declaration comes from UStrObject.h, which marks it ALIFAPI_DATA. A
	// local `extern const unsigned char` here re-declares it without the export
	// attribute: gcc accepts that, clang rejects it with "previous declaration is
	// here", so the object compiled on linux and failed on the android cross build.
	return (_ch < 128 and _alifASCIIWhitespace_[_ch]) ? 1 : 0;
}

/* ---- التقسيم (partition) ---- */

/* ثلاثية تأخذ المراجع كما هي (SET_ITEM يسرق)، مثل ++C تمامًا. */
AlifObject* alifRustC_tuple3Steal(AlifObject* _a, AlifObject* _b, AlifObject* _c) {
	AlifObject* t = alifTuple_new(3);
	if (t == nullptr) {
		return nullptr;
	}
	ALIFTUPLE_SET_ITEM(t, 0, _a);
	ALIFTUPLE_SET_ITEM(t, 1, _b);
	ALIFTUPLE_SET_ITEM(t, 2, _c);
	return t;
}

/* ---- الحشو (fill) ---- */

/* نفس شروط uStr_modifiable في UStrObject.cpp، وهي دالة static هناك لا تُرى من
   هنا: مرجع واحد، وبلا بصمة محفوظة، وغير مُقيمة، ونصّ بالضبط. */
int alifRustC_ustrModifiable(AlifObject* _o) {
	if (ALIF_REFCNT(_o) != 1) return 0;
	/* ALIFUSTR_HASH ماكرو خاص بـUStrObject.cpp، فالحقل يُقرأ من الجسر نفسه. */
	if (alifAtomic_loadSizeRelaxed((AlifSizeT*)&ALIFASCIIOBJECT_CAST(_o)->hash) != -1) return 0;
	if (ALIFUSTR_CHECK_INTERNED(_o)) return 0;
	if (!ALIFUSTR_CHECKEXACT(_o)) return 0;
	return 1;
}

AlifObject* alifRustC_excValueError(void) {
	return _alifExcValueError_;
}

AlifObject* alifRustC_excUnicodeError(void) {
	return _alifExcUnicodeError_;
}

/* ---- الضم (join) ---- */

int alifRustC_ustrCheckExact(AlifObject* _o) {
	return ALIFUSTR_CHECKEXACT(_o) ? 1 : 0;
}

extern "C" AlifObject* alifRustUStr_fromOrdinal(int32_t); // rust-port/ustr/src/lib.rs

AlifObject* alifRustC_ustrFromOrdinal(int32_t _ordinal) {
	/* `alifUStr_fromOrdinal` نفسها صارت غلافًا لرست، فالنداء المباشر بيوفّر دورة. */
	return alifRustUStr_fromOrdinal(_ordinal);
}

// [removed duplicate: alifRustC_incref lives in modules/bridges.cpp or UStrObject.cpp]

/* DECREF لا XDECREF: هذا هو الاسم الذي يعني التحرير غير الآمن في المرجع،
   ومن يحتاج احتمال nullptr ينادي alifRustC_xdecref صراحةً. كان هنا XDECREF
   فصار الاسم يخالف معناه. */
void alifRustC_decref(AlifObject* _o) {
	ALIF_DECREF(_o);
}

/* نفس المعنى بالاسمين الذين تناديهما حزم أخرى: XDECREF صريحًا، وINCREF وحده
   حين لا يقابله تحرير. كانت نسخًا في compiler/bridges_extra.cpp فصارت هنا،
   لأن الواجهة الواحدة تُعرَّف في مكان واحد. */
void alifRustC_xdecref(AlifObject* _o) {
	ALIF_XDECREF(_o);
}

void alifRustC_increfOnly(AlifObject* _o) {
	ALIF_INCREF(_o);
}

/* الحاوية تُفتح هنا: alifSequence_fast والقسم الحرج (يُقفل للقائمة بالضبط
   وحدها)، ويبقى المقبض مفتوحًا ما دامت العناصر تُقرأ، لأن القفل هو ما يحميها.
   المنطق كله - الطول والنسخ - في رست. */
struct AlifJoinCtx {
	AlifObject* fSeq;
	AlifCriticalSection cs;
	bool locked;
};

void* alifRustC_joinBegin(AlifObject* _seq, int64_t* _len, const void*** _items) {
	AlifObject* fSeq = alifSequence_fast(_seq,
		"يمكن ربط أنواع يمكن التكرار عليها فقط مثل الحاويات 'مصفوفة، مترابطة ...'");
	if (fSeq == nullptr) {
		return nullptr;
	}
	AlifJoinCtx* ctx = new (std::nothrow) AlifJoinCtx{};
	if (ctx == nullptr) {
		ALIF_DECREF(fSeq);
		/* لا كائن استثناء للذاكرة في الشجرة (انظر تعليقي الموضعين في
		   AlifEval.cpp)؛ الخطأ هنا نادر ولا يخصّ اللغة. */
		alifErr_setString(_alifExcRuntimeError_, "نقص في الذاكرة عند تجهيز ضم");
		return nullptr;
	}
	ctx->fSeq = fSeq;
	ctx->locked = ALIFLIST_CHECKEXACT(ALIFOBJECT_CAST(_seq));
	if (ctx->locked) {
		_alifCriticalSection_begin(&ctx->cs, ALIFOBJECT_CAST(_seq));
	}
	*_items = (const void**)ALIFSEQUENCE_FAST_ITEMS(fSeq);
	*_len = (int64_t)ALIFSEQUENCE_FAST_GET_SIZE(fSeq);
	return (void*)ctx;
}

void alifRustC_joinEnd(void* _token) {
	AlifJoinCtx* ctx = (AlifJoinCtx*)_token;
	if (ctx == nullptr) {
		return;
	}
	if (ctx->locked) {
		alifCriticalSection_end(&ctx->cs);
	}
	ALIF_DECREF(ctx->fSeq);
	delete ctx;
}

/* الرسائل التي كانت معلَّقة في ++C: العنصر والفاصل غير النصيّين. */
void alifRustC_joinSepTypeError(AlifObject* _sep) {
	alifErr_format(_alifExcTypeError_, "الفاصل: متوقع نص، وُجد %.80s",
		ALIF_TYPE(_sep)->name);
}

/* معامل الجرد: نص أو عدم، وإلا الرسالة نفسها التي كان ++C يرفعها. */
void alifRustC_stripArgTypeError(int32_t _stripType, AlifObject* _sep) {
	static const char* names[] = {"جرد_يسار", "جرد_يمين", "جرد"};
	const char* name = (_stripType >= 0 and _stripType <= 2) ? names[_stripType] : "جرد";
	alifErr_format(_alifExcTypeError_, "%s المعامل يجب أن يكون نص او عدم", name);
	(void)_sep;
}

// [removed duplicate: alifRustC_none lives in modules/bridges.cpp or UStrObject.cpp]

void alifRustC_joinItemTypeError(int64_t _i, AlifObject* _item) {
	alifErr_format(_alifExcTypeError_, "عنصر المتسلسلة %zd: متوقع نص، وُجد %.80s",
		(AlifSizeT)_i, ALIF_TYPE(_item)->name);
}

/* ---- حرف_صغير ---- */

/* جدول الهبوط الكامل في ++C هو المرجع الوحيد للمخطوطات؛ الجسر يمرّره كما هو،
   فلا نسخة ثانية من الجدول في رست تحتاج مزامنة. */

int32_t alifRustC_ustrToLowerFull(uint32_t _c, uint32_t* _mapped) {
	return (int32_t)_alifUStr_toLowerFull((AlifUCS4)_c, (AlifUCS4*)_mapped);
}

int32_t alifRustC_ustrIsCaseIgnorable(uint32_t _c) {
	return (int32_t)_alifUStr_isCaseIgnorable((AlifUCS4)_c);
}

int32_t alifRustC_ustrIsCased(uint32_t _c) {
	return (int32_t)_alifUStr_isCased((AlifUCS4)_c);
}

/* المسار الأسكي في ++C جدول 256 مدخلًا لا حلقة حساب؛ نمرّره كما هو. */
void alifRustC_bytesLower(char* _dst, const char* _src, int64_t _len) {
	_alifBytes_lower(_dst, _src, (AlifSizeT)_len);
}

} // end extern "C" - anything below declares its own linkage

extern "C" {


uint32_t alifRustC_ustrMaxChar(AlifObject* _o) {
	return (uint32_t)ALIFUSTR_MAX_CHAR_VALUE(_o);
}

void alifRustC_ustrWriteAt(AlifObject* _o, int64_t _pos, uint32_t _c) {
	ALIFUSTR_WRITE(ALIFUSTR_KIND(_o), ALIFUSTR_DATA(_o), (AlifSizeT)_pos, (AlifUCS4)_c);
}

}

extern "C" {

int32_t alifRustC_ustrWriterLayout(uint64_t* _out, int32_t _n) {
	if (_n < 11) return -1;
	AlifUStrWriter w{};
	_out[0] = (uint64_t)((char*)&w.buffer - (char*)&w);
	_out[1] = (uint64_t)((char*)&w.data - (char*)&w);
	_out[2] = (uint64_t)((char*)&w.kind - (char*)&w);
	_out[3] = (uint64_t)((char*)&w.maxChar - (char*)&w);
	_out[4] = (uint64_t)((char*)&w.size - (char*)&w);
	_out[5] = (uint64_t)((char*)&w.pos - (char*)&w);
	_out[6] = (uint64_t)((char*)&w.minLength - (char*)&w);
	_out[7] = (uint64_t)((char*)&w.minChar - (char*)&w);
	_out[8] = (uint64_t)((char*)&w.overAllocate - (char*)&w);
	_out[9] = (uint64_t)((char*)&w.readOnly - (char*)&w);
	_out[10] = (uint64_t)sizeof(AlifUStrWriter);
	return 0;
}

int32_t alifRustC_ustrWriterPrepare(void* _w, int64_t _len, uint32_t _maxChar) {
	return (int32_t)ALIFUSTRWRITER_PREPARE((AlifUStrWriter*)_w, (AlifSizeT)_len, (AlifUCS4)_maxChar);
}

}

// ---- ويندوز: حُذفت الستة من هنا نهائيًا ----
//
// أُعيدت هذه الستة سابقًا تحت #ifdef _WINDOWS لأن مشروع Visual Studio لم يكن
// يربط الكائن الذي يوفّرها، ففشل الربط بستة رموز غير محلولة. اليوم صار
// modules/bridges.cpp يُترجم على ويندوز (ربط حزمة الموديولات، 2026-12-30)،
// فصار التعريفان معًا ورفض MSVC التكرار بـLNK2005 - وهو ما كان
// --allow-multiple-definition يخفيه على لينكس. الجسمان متطابقان سلوكيًا
// (الفرق حصرًا في تحويل (void*) صريح واسم معامل)، فلا قرار سلوك هنا:
// يملك modules/bridges.cpp الأسماء على المنصتين.

/* جسور `uStr_subScript` الكاملة (القرار والتنفيذ في `alifRustUStr_subScript`).
   كلها من الـAPI العام، فتُعرَّف هنا مرة واحدة (الملف ده بيتصرّف مرة واحدة). */
extern "C" int32_t alifRustC_ustrIndexCheck(AlifObject* _o) { return _alifIndex_check(_o) ? 1 : 0; }
extern "C" int64_t alifRustC_ustrIdxAsSizeT(AlifObject* _o) {
	return (int64_t)alifNumber_asSizeT(_o, _alifExcIndexError_);
}
extern "C" int32_t alifRustC_ustrSliceCheck(AlifObject* _o) { return ALIFSLICE_CHECK(_o) ? 1 : 0; }
extern "C" int32_t alifRustC_ustrSliceUnpack(AlifObject* _o, int64_t* _s, int64_t* _e, int64_t* _st) {
	return (int32_t)alifSlice_unpack(_o, (AlifSizeT*)_s, (AlifSizeT*)_e, (AlifSizeT*)_st);
}
extern "C" int64_t alifRustC_ustrSliceAdjust(int64_t _len, int64_t* _s, int64_t* _e, int64_t _st) {
	return (int64_t)alifSlice_adjustIndices((AlifSizeT)_len, (AlifSizeT*)_s, (AlifSizeT*)_e, (AlifSizeT)_st);
}
extern "C" void* alifRustC_ustrSubString(AlifObject* _o, int64_t _a, int64_t _b) {
	return (void*)alifUStr_subString(_o, (AlifSizeT)_a, (AlifSizeT)_b);
}
extern "C" int32_t alifRustC_ustrErrHappened(void) { return alifErr_occurred() ? 1 : 0; }
extern "C" void alifRustC_ustrBadSubScriptType(AlifObject* _o) {
	alifErr_format(_alifExcTypeError_, "مؤشرات النص يجب أن تكون اعداد صحيحة, وليس '%.200s'",
		ALIF_TYPE(_o)->name);
}
extern "C" void alifRustC_ustrIndexOutOfRange(void) {
	alifErr_setString(_alifExcIndexError_, "مؤشر النص خارج النطاق");
}

/* مخصص الذاكرة نفسه اللي بيحرّر بيه ++C: `alifMem_dataAlloc`/`alifMem_dataFree`. */
extern "C" void* alifRustC_ustrMemAlloc(size_t _n) {
	return alifMem_dataAlloc(_n);
}

/* تحرير مرجع يملكه ++C بناءً على طلب رست (الملكية تُطلب لا تُنسخ). */
AlifObject* uStr_char(AlifUCS4);
extern "C" void* alifRustC_ustrChar(uint32_t _ch) { return (void*)uStr_char((AlifUCS4)_ch); }

/* --- كاتب الثمانيات لمُرمِّز UTF-8 المنقول (وصول لا نسخ) --- */
extern "C" void alifRustC_bytesWriterInit(void* _w) {
	_alifBytesWriter_init((AlifBytesWriter*)_w);
}
extern "C" uint8_t* alifRustC_bytesWriterAlloc(void* _w, int64_t _n) {
	return (uint8_t*)_alifBytesWriter_alloc((AlifBytesWriter*)_w, (AlifSizeT)_n);
}

/* --- فكّ UTF-8 المنقول (`unicode_decodeUTF8Impl`): أنماط الخطأ ومعالجه --- */
extern "C" int32_t alifRustC_ustrGetErrorHandler(const char* _errors) {
	return (int32_t)alif_getErrorHandler(_errors);
}

extern "C" int32_t alifRustC_ustrWriterPrepareKind(void* _w, int32_t _kind) {
	return (AlifIntT)ALIFUSTRWRITER_PREPAREKIND((AlifUStrWriter*)_w, (AlifIntT)_kind);
}

/* مُعلَنة في `UStrObject.cpp` بلا `static` عشان الجسر ده (نفس نمط `uStr_char`). */
AlifIntT uStrDecode_callErrorHandlerWriter(const char*, AlifObject**, const char*, const char*,
	const char**, const char**, AlifSizeT*, AlifSizeT*, AlifObject**, const char**,
	AlifUStrWriter*);

extern "C" int32_t alifRustC_ustrDecodeCallErrorHandlerWriter(
	const char* _errors, void** _errorHandler, const char* _encoding, const char* _reason,
	const char** _input, const char** _inend, int64_t* _startInPos, int64_t* _endInPos,
	void** _exc, const char** _inPtr, void* _writer) {
	return (AlifIntT)uStrDecode_callErrorHandlerWriter(_errors, (AlifObject**)_errorHandler,
		_encoding, _reason, _input, _inend, (AlifSizeT*)_startInPos, (AlifSizeT*)_endInPos,
		(AlifObject**)_exc, _inPtr, (AlifUStrWriter*)_writer);
}

/* --- مدخل فكّ UTF-8 المنقول (`unicode_decodeUTF8`) --- */
extern "C" void* alifRustC_ustrWriterFinish(void* _w) {
	return (void*)_alifUStrWriter_finish((AlifUStrWriter*)_w);
}

extern "C" void alifRustC_ustrWriterDealloc(void* _w) {
	_alifUStrWriter_dealloc((AlifUStrWriter*)_w);
}

extern "C" void* alifRustC_ustr1ByteData(void* _o) {
	return (void*)ALIFUSTR_1BYTE_DATA((AlifObject*)_o);
}

/* `_alifUStrWriter_initWithBuffer` (كانت `static inline`، بقيت جسرًا لا نسخة) */
void _alifUStrWriter_initWithBuffer(AlifUStrWriter*, AlifObject*);

extern "C" void alifRustC_ustrWriterInitWithBuffer(void* _w, void* _o) {
	_alifUStrWriter_initWithBuffer((AlifUStrWriter*)_w, (AlifObject*)_o);
}

/* --- ترميز لاتيني-١ المنقول (`_alifUStr_asLatin1String`) --- */
/* الاسم مسبوق بـCUStr: `alifRustC_bytesFromStringAndSize` موجود عند مسلك الوحدات. */
extern "C" void* alifRustCUStr_bytesFromStringAndSize(const char* _s, int64_t _n) {
	return (void*)alifBytes_fromStringAndSize(_s, (AlifSizeT)_n);
}

AlifObject* uStr_encodeUcs1(AlifObject*, const char*, AlifUCS4);

extern "C" void* alifRustC_ustrEncodeUcs1(void* _o, const char* _errors, uint32_t _maxChar) {
	return (void*)uStr_encodeUcs1((AlifObject*)_o, _errors, (AlifUCS4)_maxChar);
}

/* --- مُرمِّز UCS1 (`uStr_encodeUcs1`) ---
   المساعدات الأربع كانت `static` وبقت عامة، والجسور تحت أغلفة رقيقة حولها بلا
   منطق جديد. `AlifBytesWriter` كتلة بايتات غير شفّافة لرست، فكل تعامل معها من هنا. */
AlifObject* uStr_encodeCallErrorhandler(const char*, AlifObject**, const char*, const char*,
	AlifObject*, AlifObject**, AlifSizeT, AlifSizeT, AlifSizeT*);
char* backSlash_replace(AlifBytesWriter*, char*, AlifObject*, AlifSizeT, AlifSizeT);
char* xmlCharRef_replace(AlifBytesWriter*, char*, AlifObject*, AlifSizeT, AlifSizeT);
void raise_encodeException(AlifObject**, const char*, AlifObject*, AlifSizeT, AlifSizeT, const char*);

extern "C" void* alifRustCUStr_encodeCallErrorhandler(const char* _errors, void** _errorHandler,
	const char* _encoding, const char* _reason, void* _unicode, void** _exc,
	int64_t _start, int64_t _end, int64_t* _newpos) {
	return (void*)uStr_encodeCallErrorhandler(_errors, (AlifObject**)_errorHandler, _encoding,
		_reason, (AlifObject*)_unicode, (AlifObject**)_exc,
		(AlifSizeT)_start, (AlifSizeT)_end, (AlifSizeT*)_newpos);
}

extern "C" char* alifRustCUStr_backslashReplace(void* _writer, char* _str, void* _unicode,
	int64_t _start, int64_t _end) {
	return backSlash_replace((AlifBytesWriter*)_writer, _str, (AlifObject*)_unicode,
		(AlifSizeT)_start, (AlifSizeT)_end);
}

extern "C" char* alifRustCUStr_xmlCharRefReplace(void* _writer, char* _str, void* _unicode,
	int64_t _start, int64_t _end) {
	return xmlCharRef_replace((AlifBytesWriter*)_writer, _str, (AlifObject*)_unicode,
		(AlifSizeT)_start, (AlifSizeT)_end);
}

extern "C" void alifRustCUStr_raiseEncodeException(void** _exc, const char* _encoding,
	void* _unicode, int64_t _start, int64_t _end, const char* _reason) {
	raise_encodeException((AlifObject**)_exc, _encoding, (AlifObject*)_unicode,
		(AlifSizeT)_start, (AlifSizeT)_end, _reason);
}

extern "C" void* alifRustCUStr_bytesWriterPrepare(void* _writer, void* _str, int64_t _n) {
	return _alifBytesWriter_prepare((AlifBytesWriter*)_writer, _str, (AlifSizeT)_n);
}

extern "C" void* alifRustCUStr_bytesWriterWriteBytes(void* _writer, void* _ptr,
	const char* _data, int64_t _n) {
	return _alifBytesWriter_writeBytes((AlifBytesWriter*)_writer, _ptr, _data, (AlifSizeT)_n);
}

extern "C" void* alifRustCUStr_bytesWriterFinish(void* _writer, void* _str) {
	return _alifBytesWriter_finish((AlifBytesWriter*)_writer, _str);
}

extern "C" void alifRustCUStr_bytesWriterDealloc(void* _writer) {
	_alifBytesWriter_dealloc((AlifBytesWriter*)_writer);
}

extern "C" void alifRustCUStr_bytesWriterSetOverallocate(void* _writer, int32_t _v) {
	((AlifBytesWriter*)_writer)->overAllocate = _v;
}

extern "C" void alifRustCUStr_bytesWriterAddMinSize(void* _writer, int64_t _delta) {
	((AlifBytesWriter*)_writer)->minSize += (AlifSizeT)_delta;
}

/* --- نقل `_alifUStr_encodeUTF32` --- */
extern "C" void* alifRustCUStr_bytesDataMut(void* _o) {
	return (void*)ALIFBYTES_AS_STRING((AlifObject*)_o);
}

extern "C" int32_t alifRustCUStr_bytesResize(void** _o, int64_t _n) {
	return (int32_t)_alifBytes_resize((AlifObject**)_o, (AlifSizeT)_n);
}

extern "C" int32_t alifRustCUStr_bytesCheck(void* _o) {
	return ALIFBYTES_CHECK((AlifObject*)_o) ? 1 : 0;
}

extern "C" int32_t alifRustCUStr_byteArrayCheck(void* _o) {
	return ALIFBYTEARRAY_CHECK((AlifObject*)_o) ? 1 : 0;
}

extern "C" void* alifRustCUStr_byteArrayData(void* _o) {
	return (void*)ALIFBYTEARRAY_AS_STRING((AlifObject*)_o);
}

extern "C" int64_t alifRustCUStr_byteArraySize(void* _o) {
	return (int64_t)ALIFBYTEARRAY_GET_SIZE((AlifObject*)_o);
}

/* --- تحضير نقل موزّعَي الترميز (`alifUStr_decode` · `alifUStr_asEncodedString`) --- */
extern "C" void* alifRustCUStr_decodeUTF8Stateful(const char* _s, int64_t _size,
	const char* _errors, int64_t* _consumed) {
	return (void*)alifUStr_decodeUTF8Stateful(_s, (AlifSizeT)_size, _errors, (AlifSizeT*)_consumed);
}

extern "C" void* alifRustCUStr_decodeUTF16(const char* _s, int64_t _size,
	const char* _errors, int32_t* _byteOrder) {
	return (void*)alifUStr_decodeUTF16(_s, (AlifSizeT)_size, _errors, (AlifIntT*)_byteOrder);
}

extern "C" void* alifRustCUStr_decodeUTF32(const char* _s, int64_t _size,
	const char* _errors, int32_t* _byteOrder) {
	return (void*)alifUStr_decodeUTF32(_s, (AlifSizeT)_size, _errors, (AlifIntT*)_byteOrder);
}

extern "C" void* alifRustCUStr_codecDecodeText(void* _bytes, const char* _encoding, const char* _errors) {
	return (void*)_alifCodec_decodeText((AlifObject*)_bytes, _encoding, _errors);
}

extern "C" void* alifRustCUStr_codecEncodeText(void* _uStr, const char* _encoding, const char* _errors) {
	return (void*)_alifCodec_encodeText((AlifObject*)_uStr, _encoding, _errors);
}

/* --- تحضير نقل `alifUStr_decodeUStrEscapeInternal` ---
   الكاتب `AlifUStrWriter` كتلة غير شفّافة لرست؛ كل تعامل مع حقولها من هنا. */
extern "C" void alifRustCUStr_writerInit(void* _w) {
	_alifUStrWriter_init((AlifUStrWriter*)_w);
}

extern "C" int32_t alifRustCUStr_writerPrepare(void* _w, int64_t _length, uint32_t _maxChar) {
	return (int32_t)alifUStrWriter_prepareInternal((AlifUStrWriter*)_w, (AlifSizeT)_length, (AlifUCS4)_maxChar);
}

extern "C" void alifRustCUStr_writerSetMinLength(void* _w, int64_t _n) {
	((AlifUStrWriter*)_w)->minLength = (AlifSizeT)_n;
}

extern "C" int64_t alifRustCUStr_writerPos(void* _w) {
	return (int64_t)((AlifUStrWriter*)_w)->pos;
}

extern "C" void alifRustCUStr_writerSetPos(void* _w, int64_t _pos) {
	((AlifUStrWriter*)_w)->pos = (AlifSizeT)_pos;
}

extern "C" uint32_t alifRustCUStr_writerMaxChar(void* _w) {
	return (uint32_t)((AlifUStrWriter*)_w)->maxChar;
}

/* `ALIFUSTR_WRITE(kind, data, pos, ch)`: كتابة وحدة واحدة حسب عرض النوع. */
extern "C" void alifRustCUStr_writerWriteUnit(void* _w, int64_t _pos, uint32_t _ch) {
	AlifUStrWriter* w = (AlifUStrWriter*)_w;
	switch (w->kind) {
	case 1: ((AlifUCS1*)w->data)[_pos] = (AlifUCS1)_ch; break;
	case 2: ((AlifUCS2*)w->data)[_pos] = (AlifUCS2)_ch; break;
	case 4: ((AlifUCS4*)w->data)[_pos] = (AlifUCS4)_ch; break;
	default: ALIF_UNREACHABLE();
	}
}

extern "C" int32_t alifRustCUStr_writerWriteCharInline(void* _w, uint32_t _ch) {
	return (int32_t)alifUStrWriter_writeChar((AlifUStrWriter*)_w, (AlifUCS4)_ch);
}

extern "C" void* alifRustCUStr_writerFinish(void* _w) {
	return (void*)_alifUStrWriter_finish((AlifUStrWriter*)_w);
}

extern "C" void alifRustCUStr_writerDealloc(void* _w) {
	_alifUStrWriter_dealloc((AlifUStrWriter*)_w);
}
