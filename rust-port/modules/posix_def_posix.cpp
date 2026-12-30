// تعريف وحدة نظام_التشغيل: الجزء الذي يحتاج POSIX وحده.
//
// التقسيم ثلاثة ملفات: هذا الملف لما يستعمل dirent/unistd/fcntl/sys-stat،
// وposix_def.cpp لما هو مشترك (جدول الوحدة، نتيجة الحالة، غلاف الوسائط،
// ثمانيات/نصوص/أعداد)، وposix_def_win.cpp لنفس الأسماء فوق Win32.
// وscripts/check-posix-entrypoints.py يمنع ضياع اسم في التقسيم: القائمة مشتقّة
// من posix.rs، فرمزمز ناقص يفشل البناء باسمه.

#include "alif.h"

// ويندوز لا يرى هذا الملف: البديل posix_def_win.cpp يحمل الأسماء نفسها فوق
// Win32، و_ WINDOWS معرَّف في alif.h. الحارس هنا لا في قائمة المشروع، لأن
// الملف نفسه لا معنى له على ويندوز.
#ifndef _WINDOWS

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
#ifndef _WINDOWS
#include <dirent.h>
#include <sys/stat.h>
#include <unistd.h>
#endif

extern "C" {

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

} // end extern "C" - anything below declares its own linkage

#endif /* !_WINDOWS */
