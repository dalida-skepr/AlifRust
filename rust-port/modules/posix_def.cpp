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
#include <fcntl.h>
#include <dirent.h>
#include <sys/stat.h>
#include <unistd.h>

extern "C" {

AlifObject* alifRustPosix_cpuCount(AlifObject*, AlifObject*);
AlifObject* alifRustPosix_getcwd(AlifObject*, AlifObject*);
AlifObject* alifRustPosix_mkdir(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_stat(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_listdir(AlifObject*, AlifObject* const*, int64_t, AlifObject*);
AlifObject* alifRustPosix_fsPath(AlifObject*);
AlifIntT alifRustPosix_exec(AlifObject*);

}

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

/* نفس شرط ++C حرفيًا: بلا HAVE_SYSCONF يبقى العدد صفرًا فترجع الوحدة عدم */
long alifRustC_sysconfCpuCount(void) {
#if defined(HAVE_SYSCONF) && defined(_SC_NPROCESSORS_ONLN)
	return sysconf(_SC_NPROCESSORS_ONLN);
#else
	return 0;
#endif
}

char* alifRustC_getcwd(int64_t _buflen) {
	char* buf = (char*)alifMem_dataAlloc((size_t)_buflen);
	if (buf == nullptr) {
		errno = ENOMEM;
		return nullptr;
	}
	char* cwd{};
	ALIF_BEGIN_ALLOW_THREADS
	cwd = getcwd(buf, (size_t)_buflen);
	ALIF_END_ALLOW_THREADS
	if (cwd == nullptr) {
		int saved = errno;
		alifMem_dataFree(buf);
		errno = saved;
		return nullptr;
	}
	return buf;
}

void alifRustC_freeCwd(char* _buf) {
	alifMem_dataFree(_buf);
}

int64_t alifRustC_strlen(const char* _s) {
	return (int64_t)strlen(_s);
}

int alifRustC_enoent(void) {
	return ENOENT;
}

int alifRustC_defaultDirFd(void) {
	return -100;
}

int alifRustC_mkdir(const char* _narrow, int _mode, int _dirFd) {
	int result{};
	ALIF_BEGIN_ALLOW_THREADS
	if (_dirFd != -100) {
		result = mkdirat(_dirFd, _narrow, (mode_t)_mode);
	}
	else {
		result = mkdir(_narrow, (mode_t)_mode);
	}
	ALIF_END_ALLOW_THREADS
	return result;
}

/* نفس path_objectError في ++C: اسم الملف يمرّر كما هو، والفارغ يعني بلا اسم */
AlifObject* alifRustC_pathObjectError(AlifObject* _path) {
	return alifErr_setFromErrnoWithFilenameObject(_alifExcOSError_, _path);
}

void* alifRustC_posixState(AlifObject* _module) {
	return _alifModule_getState(_module);
}

AlifObject* alifRustC_posixStatResultType(void) {
	_alifRustStatResultDesc_.name = "واجهة_نظام_يونكس.نتيجة_الحالة";
	_alifRustStatResultDesc_.fields[7].name = _alifStructSequenceUnnamedField_;
	_alifRustStatResultDesc_.fields[8].name = _alifStructSequenceUnnamedField_;
	_alifRustStatResultDesc_.fields[9].name = _alifStructSequenceUnnamedField_;
	return (AlifObject*)alifStructSequence_newType(&_alifRustStatResultDesc_);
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

int alifRustC_dirFdConverter(AlifObject* _o, int* _out) {
	if (!alifIndex_check(_o)) {
		alifErr_setString(_alifExcTypeError_, "مجلد_واصف_ملف يجب ان يكون عددًا صحيحًا");
		return 0;
	}
	AlifObject* index = alifNumber_index(_o);
	if (index == nullptr) {
		return 0;
	}
	AlifIntT overflow{};
	long value = alifLong_asLongAndOverflow(index, &overflow);
	ALIF_DECREF(index);
	if (overflow or value < INT32_MIN or value > INT32_MAX) {
		alifErr_setString(_alifExcOverflowError_, "مجلد_واصف_ملف خارج النطاق");
		return 0;
	}
	*_out = (int)value;
	return 1;
}

int alifRustC_pathToNarrow(AlifObject* _o, int _allowFd, AlifObject** _outBytes, int* _outFd) {
	*_outBytes = nullptr;
	*_outFd = -1;
	if (_o == nullptr) {
		return 0;
	}
	if (ALIFUSTR_CHECK(_o)) {
		*_outBytes = alifUStr_encodeFSDefault(_o);
		return *_outBytes == nullptr ? 0 : 1;
	}
	if (ALIFBYTES_CHECK(_o)) {
		*_outBytes = ALIF_NEWREF(_o);
		return 1;
	}
	if (_allowFd and alifIndex_check(_o)) {
		return alifRustC_dirFdConverter(_o, _outFd);
	}
	alifErr_format(_alifExcTypeError_, "المسار يجب أن يكون نص, ثمانيات او نظام_التشغيل.كمسار, وليس %.200s",
		_alifType_name(ALIF_TYPE(_o)));
	return 0;
}

const char* alifRustC_bytesAsString(AlifObject* _bytes) {
	return ALIFBYTES_AS_STRING(_bytes);
}

int64_t alifRustC_bytesSize(AlifObject* _bytes) {
	return (int64_t)ALIFBYTES_GET_SIZE(_bytes);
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

int alifRustC_statCall(int _fd, const char* _narrow, int _dirFd, int _follow, int64_t* _out) {
	struct stat st{};
	AlifIntT result{};
	ALIF_BEGIN_ALLOW_THREADS
	if (_fd != -1) {
		result = fstat(_fd, &st);
	}
	else if (!_follow and _dirFd == -100) {
		result = lstat(_narrow, &st);
	}
	else if (_dirFd != -100 or !_follow) {
		result = fstatat(_dirFd, _narrow, &st, _follow ? 0 : AT_SYMLINK_NOFOLLOW);
	}
	else {
		result = stat(_narrow, &st);
	}
	ALIF_END_ALLOW_THREADS
	if (result != 0) {
		return -1;
	}
	_out[0] = (int64_t)st.st_mode;
	_out[1] = (int64_t)st.st_ino;
	_out[2] = (int64_t)st.st_dev;
	_out[3] = (int64_t)st.st_nlink;
	_out[4] = (int64_t)st.st_uid;
	_out[5] = (int64_t)st.st_gid;
	_out[6] = (int64_t)st.st_size;
	_out[7] = (int64_t)st.st_atime;
	_out[8] = (int64_t)st.st_atim.tv_nsec;
	_out[9] = (int64_t)st.st_mtime;
	_out[10] = (int64_t)st.st_mtim.tv_nsec;
	_out[11] = (int64_t)st.st_ctime;
	_out[12] = (int64_t)st.st_ctim.tv_nsec;
	_out[13] = (int64_t)st.st_blksize;
	_out[14] = (int64_t)st.st_blocks;
	_out[15] = (int64_t)st.st_rdev;
	return 0;
}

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

void* alifRustC_opendir(const char* _name) {
	void* dirp{};
	ALIF_BEGIN_ALLOW_THREADS
	dirp = (void*)opendir(_name);
	ALIF_END_ALLOW_THREADS
	return dirp;
}

const char* alifRustC_readdir(void* _dirp, int64_t* _len) {
	struct dirent* ep{};
	errno = 0;
	ALIF_BEGIN_ALLOW_THREADS
	ep = readdir((DIR*)_dirp);
	ALIF_END_ALLOW_THREADS
	if (ep == nullptr) {
		return nullptr;
	}
	*_len = (int64_t)strlen(ep->d_name);
	return ep->d_name;
}

void alifRustC_closedir(void* _dirp) {
	ALIF_BEGIN_ALLOW_THREADS
	closedir((DIR*)_dirp);
	ALIF_END_ALLOW_THREADS
}

AlifObject* alifRustC_listNew(void) {
	return alifList_new(0);
}

int alifRustC_listAppend(AlifObject* _list, AlifObject* _item) {
	return alifList_append(_list, _item);
}

/* ---- الثوابت ---- */

int alifRustC_posixModuleAddConstants(AlifObject* _module) {
	AlifObject* env = alifDict_new();
	if (env == nullptr) {
		return -1;
	}
	for (char** e = environ; e != nullptr and *e != nullptr; e++) {
		char* eq = strchr(*e, '=');
		if (eq == nullptr) {
			continue;
		}
		/* decodeFSDefaultAndSize يشترط أن يكون البايت عند الطول محرف نهاية،
		   وعندنا هو '='، فننسخ المفتاح إلى مخزن منتهٍ */
		std::string key(*e, (size_t)(eq - *e));
		AlifObject* k = alifUStr_decodeFSDefaultAndSize(key.c_str(), (AlifSizeT)key.size());
		AlifObject* v = alifUStr_decodeFSDefault(eq + 1);
		if (k == nullptr or v == nullptr) {
			ALIF_XDECREF(k);
			ALIF_XDECREF(v);
			ALIF_DECREF(env);
			return -1;
		}
		if (alifDict_setItem(env, k, v) != 0) {
			ALIF_DECREF(k);
			ALIF_DECREF(v);
			ALIF_DECREF(env);
			return -1;
		}
		ALIF_DECREF(k);
		ALIF_DECREF(v);
	}
	if (alifModule_add(_module, "environ", env) != 0) {
		return -1;
	}
	if (alifModule_addObjectRef(_module, "error", _alifExcOSError_) < 0) {
		return -1;
	}
#ifdef F_OK
	if (ALIFMODULE_ADDINTMACRO(_module, F_OK, F_OK)) {
		return -1;
	}
#endif
	return 0;
}

}

/* alifOS_fsPath بترابط ++C: تصلها بقية النواة (_IOModule.cpp:34 وUStrObject.cpp:2766) */
#ifndef POSIX_DEF_DUMMY
AlifObject* alifOS_fsPath(AlifObject* _path) {
	return alifRustPosix_fsPath(_path);
}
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
