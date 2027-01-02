// تعريف وحدة نظام_التشغيل: جدول الدوال، ووصف الوحدة، ووصف نتيجة الحالة،
// وجسور نداءات النظام. المنطق كله في modules/src/posix.rs.
// ملاحظة: هذه الوحدة على لينكس خمس دوال؛ _المسار_افصل_الجذر موجودة في ++C
// داخل #if defined(_WINDOWS) فقط، فلا تُنقل.

#include "alif.h"

#include "AlifCore_ModuleObject.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_Long.h"
#include "AlifCore_ModSupport.h"
#include "AlifCore_Object.h"
#include "OSModule.h"
#include "AlifCore_Time.h"

#include <cerrno>
#include <climits>
#include <cstdint>
#include <cstring>
#include <string>
#include <cstdio>

extern "C" {

AlifObject* alifRustPosix_cpuCount(AlifObject*, AlifObject*);
AlifObject* alifRustPosix_getcwd(AlifObject*, AlifObject*);
AlifObject* alifRustPosix_mkdir(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_exists(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_remove(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_dirname(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_stat(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_listdir(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_fsPath(AlifObject*);
AlifIntT alifRustPosix_exec(AlifObject*);

} // end extern "C" - anything below declares its own linkage

class RustPosixState {
public:
	AlifObject* statResultType{};
	AlifObject* billion{};
};

static AlifStructSequenceField _alifRustStatResultFields_[] = {
	{"الوضع",    "ثمانيات الحماية"},
	{"st_ino",     "inode"},
	{"st_dev",     "جهاز"},
	{"st_nlink",   "عدد الروابط المتينة"},
	{"st_uid",     "هوية المالك"},
	{"st_gid",     "هوية المجموعة المالكة"},
	{"الحجم",    "الحجم الكلي, بالثمانية"},
	{nullptr,   "integer time of last access"},
	{nullptr,   "integer time of last modification"},
	{nullptr,   "integer time of last change"},
	{"st_atime",   "time of last access"},
	{"زمن_التعديل",   "time of last modification"},
	{"st_ctime",   "time of last change"},
	{"st_atime_ns",   "time of last access in nanoseconds"},
	{"st_mtime_ns",   "time of last modification in nanoseconds"},
	{"st_ctime_ns",   "time of last change in nanoseconds"},
	{"st_blksize", "blocksize for filesystem I/O"},
	{"st_blocks",  "number of blocks allocated"},
	{"st_rdev",    "device type (if inode device)"},
	{0}
};

static AlifStructSequenceDesc _alifRustStatResultDesc_ = {
	"نتيجة_الحالة",
	nullptr,
	_alifRustStatResultFields_,
	10
};

static AlifMethodDef _alifRustPosixMethods_[] = {
	{"حالة", ALIF_CPPFUNCTION_CAST(alifRustPosix_stat), METHOD_FASTCALL | METHOD_KEYWORDS},
	{"محتويات_المجلد", ALIF_CPPFUNCTION_CAST(alifRustPosix_listdir), METHOD_FASTCALL | METHOD_KEYWORDS},
	{"اجلب_مسار_العمل", (AlifCPPFunction)alifRustPosix_getcwd, METHOD_NOARGS},
	{"اوجد_مجلد", ALIF_CPPFUNCTION_CAST(alifRustPosix_mkdir), METHOD_FASTCALL | METHOD_KEYWORDS},
	{"عدد_المعالجات", (AlifCPPFunction)alifRustPosix_cpuCount, METHOD_NOARGS},
	{"موجود", ALIF_CPPFUNCTION_CAST(alifRustPosix_exists), METHOD_FASTCALL | METHOD_KEYWORDS},
	{"ازل", ALIF_CPPFUNCTION_CAST(alifRustPosix_remove), METHOD_FASTCALL | METHOD_KEYWORDS},
	{"اسم_المجلد", ALIF_CPPFUNCTION_CAST(alifRustPosix_dirname), METHOD_FASTCALL | METHOD_KEYWORDS},
	{nullptr, nullptr}
};

static AlifModuleDefSlot _alifRustPosixSlots_[] = {
	{ALIF_MOD_EXEC, (void*)alifRustPosix_exec},
	{ALIF_MOD_MULTIPLE_INTERPRETERS, ALIF_MOD_PER_INTERPRETER_GIL_SUPPORTED},
	{ALIF_MOD_GIL, ALIF_MOD_GIL_NOT_USED},
	{0, nullptr}
};

static AlifModuleDef _alifRustPosixModule_ = {
	.base = ALIFMODULEDEF_HEAD_INIT,
	#ifdef POSIX_DEF_DUMMY
	.name = "واجهة_نظام_يونكس_غير_مستخدمة",
#else
	.name = "واجهة_نظام_يونكس",
#endif
	.size = sizeof(RustPosixState),
	.methods = _alifRustPosixMethods_,
	.slots = _alifRustPosixSlots_,
};

extern "C" {

long alifRustC_cpuCountConfig(void) {
	const AlifConfig* config = _alif_getConfig();
	return (long)config->cpuCount;
}


int64_t alifRustC_strlen(const char* _s) {
	return (int64_t)strlen(_s);
}

int alifRustC_enoent(void) {
	return ENOENT;
}


/* نفس path_objectError في ++C: اسم الملف يمرّر كما هو، والفارغ يعني بلا اسم */
AlifObject* alifRustC_osErrorArabic(const char* _msg) {
	alifErr_setString(_alifExcOSError_, _msg);
	return nullptr;
}

/* نفس الشيء لكن بنوع مشتق من errno: ENOENT ⇒ خطأ_ملف_غير_موجود وهكذا. */
extern "C" AlifObject* alifExc_forErrno(int);

AlifObject* alifRustC_osErrorArabicErrno(int _errno, const char* _msg) {
	alifErr_setString(alifExc_forErrno(_errno), _msg);
	return nullptr;
}

AlifObject* alifRustC_dirDot(void) {
	return alifUStr_fromString(".");
}

AlifObject* alifRustC_pathObjectError(AlifObject* _path) {
	return alifErr_setFromErrnoWithFilenameObject(_alifExcOSError_, _path);
}

void* alifRustC_posixState(AlifObject* _module) {
	return _alifModule_getState(_module);
}

/* أوصاف الأنواع البسيطة، منقولة كما هي من `PosixModule.cpp` (غير المربوط في
   بناء وحدات رست) — نفس أسماء الحقول ونفس النصوص، فلا ينشأ نوعان مختلفان. */
static AlifStructSequenceField _rustTerminalFields_[] = {
	{"columns", "width of the terminal window in characters"},
	{"lines", "height of the terminal window in characters"},
	{nullptr, nullptr}
};

static AlifStructSequenceField _rustTimesFields_[] = {
	{"user", "user time"},
	{"system", "system time"},
	{"children_user", "user time of children"},
	{"children_system", "system time of children"},
	{"elapsed", "elapsed time since an arbitrary point in the past"},
	{nullptr}
};

static AlifStructSequenceField _rustUnameFields_[] = {
	{"sysname", "operating system name"},
	{"nodename", "name of machine on network (implementation-defined)"},
	{"release", "operating system release"},
	{"version", "operating system version"},
	{"machine", "hardware identifier"},
	{nullptr}
};

static AlifStructSequenceField _rustStatVfsFields_[] = {
	{"f_bsize", nullptr},
	{"f_frsize", nullptr},
	{"f_blocks", nullptr},
	{"f_bfree", nullptr},
	{"f_bavail", nullptr},
	{"f_files", nullptr},
	{"f_ffree", nullptr},
	{"f_favail", nullptr},
	{"f_flag", nullptr},
	{"f_namemax", nullptr},
	{"f_fsid", nullptr},
	{nullptr, nullptr}
};

static AlifStructSequenceDesc _rustStatVfsDesc_ = {
	"نظام_التشغيل.نتيجة_حالة_ملف_النظام_الافتراضي", nullptr, _rustStatVfsFields_, 10
};

static AlifStructSequenceDesc _rustTerminalDesc_ = {"نظام_التشغيل.حجم_الطرفية", nullptr, _rustTerminalFields_, 2};
static AlifStructSequenceDesc _rustTimesDesc_ = {"نظام_التشغيل.نتيجة_الوقت", nullptr, _rustTimesFields_, 5};
static AlifStructSequenceDesc _rustUnameDesc_ = {"نظام_التشغيل.نتيجة_بدون_اسم", nullptr, _rustUnameFields_, 5};

AlifObject* alifRustC_posixNewSimpleType(int32_t _which) {
	switch (_which) {
	case 0: return (AlifObject*)alifStructSequence_newType(&_rustTerminalDesc_);
	case 1: return (AlifObject*)alifStructSequence_newType(&_rustTimesDesc_);
	case 2: return (AlifObject*)alifStructSequence_newType(&_rustUnameDesc_);
	case 3: return (AlifObject*)alifStructSequence_newType(&_rustStatVfsDesc_);
	}
	return nullptr;
}

typedef struct {
	ALIFOBJECT_HEAD;
	AlifObject* name;
	AlifObject* path;
	AlifObject* stat;
	AlifObject* lstat;
	ino_t d_ino;
	AlifIntT dir_fd;
} RustDirEntry;

static AlifMemberDef _rustDirEntryMembers_[] = {
	{"اسم", ALIF_T_OBJECT_EX, offsetof(RustDirEntry, name), ALIF_READONLY},
	{"مسار", ALIF_T_OBJECT_EX, offsetof(RustDirEntry, path), ALIF_READONLY},
	{nullptr}
};

static AlifMethodDef _rustDirEntryMethods_[] = {
	{nullptr}
};

static AlifTypeSlot _rustDirEntrySlots_[] = {
	{ALIF_TP_METHODS, _rustDirEntryMethods_},
	{ALIF_TP_MEMBERS, _rustDirEntryMembers_},
	{0, 0},
};

static AlifTypeSpec _rustDirEntrySpec_ = {
	"نظام_التشغيل.مدخل_مجلد",
	sizeof(RustDirEntry),
	0,
	ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_DISALLOW_INSTANTIATION,
	_rustDirEntrySlots_
};

/* نوع `مدخل_مجلد` (DirEntry). في المرجع يُسجَّل داخل posixModule_exec،
   وPosixModule.cpp مستبعد من ربط وحدات رست، فالسجل هنا بنفس الوصف. */
AlifObject* alifRustC_posixDirEntryType(void* _m) {
	return (AlifObject*)alifType_fromModuleAndSpec((AlifObject*)_m, &_rustDirEntrySpec_, nullptr);
}

AlifObject* alifRustC_posixStatResultType(void) {
	/* النسب كما في المرجع: النوع يُعرض `نظام_التشغيل.نتيجة_الحالة` حتى لو كان
	   اسم الوحدة `واجهة_نظام_يونكس`. المقارنة في objmod14 تقيس هذا النص. */
	/* الاسم المرئي هو اسم الوحدة كما يراه المستخدم، لا اسم الترويسة: المرجع يعرض
	   نظام_التشغيل.نتيجة_الحالة، وهذا ما يقيسه objmod14_os_calls. */
	_alifRustStatResultDesc_.name = "نظام_التشغيل.نتيجة_الحالة";
	_alifRustStatResultDesc_.fields[7].name = _alifStructSequenceUnnamedField_;
	_alifRustStatResultDesc_.fields[8].name = _alifStructSequenceUnnamedField_;
	_alifRustStatResultDesc_.fields[9].name = _alifStructSequenceUnnamedField_;
	return (AlifObject*)alifStructSequence_newType(&_alifRustStatResultDesc_);
}


int alifRustC_moduleAddObjectRef(AlifObject* _module, const char* _name, AlifObject* _obj) {
	return alifModule_addObjectRef(_module, _name, _obj);
}

void alifRustC_posixStateSetStatType(AlifObject* _module, AlifObject* _type) {
	((RustPosixState*)_alifModule_getState(_module))->statResultType = _type;
}

AlifObject* alifRustC_posixStateStatType(AlifObject* _module) {
	return ((RustPosixState*)_alifModule_getState(_module))->statResultType;
}

void alifRustC_posixStateSetBillion(AlifObject* _module, AlifObject* _billion) {
	((RustPosixState*)_alifModule_getState(_module))->billion = _billion;
}

AlifObject* alifRustC_posixStateBillion(AlifObject* _module) {
	return ((RustPosixState*)_alifModule_getState(_module))->billion;
}

/* ---- فك الوسائط المفتاحية ---- */

/* غلاف عام حول _alifArg_unpackKeywords: الكلمات المفتاحية وقيمها الافتراضية في رست */
int alifRustC_unpackKeywords(const char* _fname, const char* const* _keywords,
	AlifObject* const* _args, int64_t _nargs, AlifObject* _kwnames,
	AlifObject** _out, int _nOut, int _minpos, int _maxpos, int _minkw)
{
	AlifArgParser parser{};
	parser.keywords = _keywords;
	parser.fname = _fname;
	parser.kwTuple = nullptr;
	AlifObject* const* res = _alifArg_unpackKeywords(_args, (AlifSizeT)_nargs, nullptr,
		_kwnames, &parser, _minpos, _maxpos, _minkw, 0, _out);
	if (res == nullptr) {
		return 0;
	}
	/* قد يعيد _alifArg_unpackKeywords المصفوفة الأصلية بلا تعبئة المخزن،
	   فننسخ القيم إليه حتى تقرأها رست من مكان واحد */
	if (res != _out) {
		for (int i = 0; i < _nOut; i++) {
			_out[i] = (i < _nargs) ? res[i] : nullptr;
		}
	}
	return 1;
}

/* ---- تحويل المسار ---- */


const char* alifRustC_bytesAsString(AlifObject* _bytes) {
	return ALIFBYTES_AS_STRING(_bytes);
}

AlifObject* alifRustC_bytesFromStringAndSize(const char* _s, int64_t _len) {
	return alifBytes_fromStringAndSize(_s, (AlifSizeT)_len);
}

AlifObject* alifRustC_uStrDecodeFSDefaultSize(const char* _s, int64_t _len) {
	return alifUStr_decodeFSDefaultAndSize(_s, (AlifSizeT)_len);
}

AlifObject* alifRustC_uStrDecodeFSDefault(const char* _s) {
	return alifUStr_decodeFSDefault(_s);
}

int alifRustC_uStrCheck(AlifObject* _o) {
	return ALIFUSTR_CHECK(_o) ? 1 : 0;
}

int alifRustC_bytesCheck(AlifObject* _o) {
	return ALIFBYTES_CHECK(_o) ? 1 : 0;
}

AlifObject* alifRustC_increfRet(AlifObject* _o) {
	return ALIF_NEWREF(_o);
}

/* يكرّر مسار ++C في alifOS_fsPath حرفيًا: غير النص والثمانيات يمرّ على نوع مؤشر فارغ */
AlifObject* alifRustC_fsPathFallback(AlifObject* _o) {
	AlifObject* pathRepr = nullptr;
	return alifErr_format(_alifExcTypeError_,
		"يتوقع %.200s.__fspath__() ان يرجع نص او ثمانيات, وليس %.200s",
		_alifType_name(ALIF_TYPE(_o)), _alifType_name(ALIF_TYPE(pathRepr)));
}

int alifRustC_longAsIntChecked(AlifObject* _o) {
	return (int)alifLong_asLong(_o);
}

/* ---- الحالة ---- */


AlifObject* alifRustC_statResultNew(AlifObject* _module) {
	RustPosixState* state = (RustPosixState*)_alifModule_getState(_module);
	if (state == nullptr or state->statResultType == nullptr) {
		return nullptr;
	}
	return alifStructSequence_new((AlifTypeObject*)state->statResultType);
}

void alifRustC_structSeqSetItem(AlifObject* _seq, int64_t _index, AlifObject* _value) {
	alifStructSequence_setItem(_seq, (AlifSizeT)_index, _value);
}

AlifObject* alifRustC_longFromTimeT(int64_t _t) {
	return _alifLong_fromTimeT((time_t)_t);
}

AlifObject* alifRustC_numberAdd(AlifObject* _a, AlifObject* _b) {
	return alifNumber_add(_a, _b);
}

AlifObject* alifRustC_longFromLongLong(int64_t _v) {
	return alifLong_fromLongLong((long long)_v);
}

AlifObject* alifRustC_longFromUnsignedLongLong(uint64_t _v) {
	return alifLong_fromUnsignedLongLong((unsigned long long)_v);
}

/* ---- محتويات_المجلد ---- */

int alifRustC_objectIsTrue(AlifObject* _o) {
	return (int)alifObject_isTrue(_o);
}


AlifObject* alifRustC_listNew(void) {
	return alifList_new(0);
}

int alifRustC_listAppend(AlifObject* _list, AlifObject* _item) {
	return alifList_append(_list, _item);
}

/* ---- الثوابت ---- */


}

/* alifOS_fsPath بترابط ++C: تصلها بقية النواة (_IOModule.cpp:34 وUStrObject.cpp:2766) */
#ifndef POSIX_DEF_DUMMY
/* على ويندوز يعرّف PosixModule.cpp (وحدة واجهة_نظام_ويندوز) الاسم نفسه،
   والاسم هناك هو الفائز بالتفويض: وحدة NT تبقى ++C. فالتعريف هنا للينكس وحده،
   وإلا رفض MSVC التكرار بـLNK2005 (run 52756949656). */
#ifndef _WINDOWS
AlifObject* alifOS_fsPath(AlifObject* _path) {
	return alifRustPosix_fsPath(_path);
}
#endif
#endif

#ifdef POSIX_DEF_DUMMY
ALIFMODINIT_FUNC alifInit_posix_dummy(void) {
	return alifModuleDef_init(&_alifRustPosixModule_);
}
#else
ALIFMODINIT_FUNC alifInit_posix(void) {
	return alifModuleDef_init(&_alifRustPosixModule_);
}
#endif
