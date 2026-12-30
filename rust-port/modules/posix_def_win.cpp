// تعريف وحدة نظام_التشغيل: الجزء الذي يحتاج Win32 وحده.
//
// كل اسم هنا له نظير في posix_def_posix.cpp، والسلوك مأخوذ من فروع _WINDOWS في
// source/Modules/PosixModule.cpp (49 فرعًا) لا من اختراع: ويندوز يفعل ما يفعله
// ثنائي ويندوز اليوم، بعيوبه، حتى تبقى المقارنة ممكنة.
//
// **حالة الملف: لم يُبنَ على ويندوز ولا مرة.** ما تحقّق: أنه يُصرَّف فارغًا خارج
// ويندوز (الحارس أدناه)، وأن أسماءه الاثني عشر هي أسماء posix_def_posix.cpp
// نفسها. أول بناء ويندوز سيكون أول اختبار حقيقي، وفحص الرموز
// (scripts/check-posix-entrypoints.py) هو الذي سيقول أي اسم بقي ناقصًا.
//
// **كان تأجيلًا مُسمّى، وقد انتهى (2026-12-30).** الوظيفتان المؤجَّلتان
// (alifRustC_statCall وalifRustC_pathToNarrow) كُتبتا يوم رُبطت حزمة الموديولات
// على ويندوز وسمّاهما الرابط بالاسم. statCall يعيد استخدام _alifFStat_noraise
// (التي تعرف ويندوز في FileUtils.cpp) عبر مقبض من CreateFileW، بدل إعادة كتابة
// ترجمة st_mode هنا - أي تفويض لا نسخ. pathToNarrow يبقى كما في POSIX: الترميز
// إلى UTF-8، والتحويل إلى UTF-16 داخل الجسور التي تحتاج مسارًا عريضًا.
//
// ما لم يُثبت بعد: لم يُشغَّل أي برنامج على ويندوز يمرّ بـstat أو بمسار عريض.
// البناء سيقول إن كانت تُصرَّف وتُربط؛ والسلوك يحتاج برنامجًا في قائمة النجاح.

#if defined(_WIN32) || defined(_WINDOWS)

#include "alif.h"

#include "AlifCore_ModuleObject.h"
#include "AlifCore_Runtime.h"
#include "AlifCore_Long.h"
#include "AlifCore_Object.h"

#include <cstdint>
#include <cstring>
#include <string>
#include <windows.h>
#include <sddl.h>   /* SDDL_REVISION_1 و ConvertStringSecurityDescriptorToSecurityDescriptorW */
#include <io.h>
#include <fcntl.h>
#include <cstdlib>

extern "C" {

/* ---- عدد المعالجات ---- */
/* المرجع: GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) في PosixModule.cpp:2188 */
long alifRustC_sysconfCpuCount(void) {
	DWORD count = GetActiveProcessorCount(ALL_PROCESSOR_GROUPS);
	return count == 0 ? 0 : (long)count;
}

/* ---- مسار العمل ---- */
/* المرجع: GetCurrentDirectoryW مع إعادة محاولة بحجم أكبر (PosixModule.cpp:1558) */
char* alifRustC_getcwd(int64_t _buflen) {
	if (_buflen <= 0) {
		errno = EINVAL;
		return nullptr;
	}
	wchar_t stackBuf[MAX_PATH]{};
	wchar_t* wide = stackBuf;
	DWORD len{};

	ALIF_BEGIN_ALLOW_THREADS
	len = GetCurrentDirectoryW(MAX_PATH, stackBuf);
	if (len >= MAX_PATH) {
		wide = (wchar_t*)alifMem_dataAlloc((size_t)len * sizeof(wchar_t));
		if (wide != nullptr) {
			len = GetCurrentDirectoryW(len, wide);
		}
	}
	ALIF_END_ALLOW_THREADS

	if (wide == nullptr) {
		errno = ENOMEM;
		return nullptr;
	}
	if (len == 0) {
		DWORD err = GetLastError();
		if (wide != stackBuf) {
			alifMem_dataFree(wide);
		}
		errno = (err == ERROR_ACCESS_DENIED) ? EACCES : ENOENT;
		return nullptr;
	}
	/* UTF-16 ← UTF-8 في مخزن منتهٍ، كما يفعل encodeFSDefault في المرجع */
	int need = WideCharToMultiByte(CP_UTF8, 0, wide, (int)len, nullptr, 0, nullptr, nullptr);
	char* out = (char*)alifMem_dataAlloc((size_t)need + 1);
	if (out == nullptr) {
		if (wide != stackBuf) {
			alifMem_dataFree(wide);
		}
		errno = ENOMEM;
		return nullptr;
	}
	WideCharToMultiByte(CP_UTF8, 0, wide, (int)len, out, need, nullptr, nullptr);
	out[need] = '\0';
	if (wide != stackBuf) {
		alifMem_dataFree(wide);
	}
	return out;
}

void alifRustC_freeCwd(char* _buf) {
	alifMem_dataFree(_buf);
}

/* ---- واصف المجلد ---- */
/* لا AT_FDCWD في ويندوز، والقيمة نفسها تُبقى لأن posix.rs يقارن بها. */
int alifRustC_defaultDirFd(void) {
	return -100;
}

/* ويندوز لا يملك واصف مجلد: كل ما ليس الافتراضي يُرفض، كما يرفضه المرجع. */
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
	if (overflow or value != -100) {
		alifErr_setString(_alifExcNotImplementedError,
			"مجلد_واصف_ملف غير مدعوم على ويندوز");
		return 0;
	}
	*_out = -100;
	return 1;
}

/* ---- إنشاء مجلد ---- */
/* المرجع: CreateDirectoryW مع واصف أمان SDDL (PosixModule.cpp:2024) */
int alifRustC_mkdir(const char* _narrow, int _mode, int _dirFd) {
	(void)_mode;
	if (_dirFd != -100) {
		alifErr_setString(_alifExcNotImplementedError,
			"مجلد_واصف_ملف غير مدعوم على ويندوز");
		return -1;
	}
	if (_narrow == nullptr) {
		alifErr_setString(_alifExcValueError_, "مسار فارغ");
		return -1;
	}
	int need = MultiByteToWideChar(CP_UTF8, 0, _narrow, -1, nullptr, 0);
	if (need <= 0) {
		errno = EINVAL;
		return -1;
	}
	wchar_t* wide = (wchar_t*)alifMem_dataAlloc((size_t)need * sizeof(wchar_t));
	if (wide == nullptr) {
		errno = ENOMEM;
		return -1;
	}
	MultiByteToWideChar(CP_UTF8, 0, _narrow, -1, wide, need);

	SECURITY_ATTRIBUTES secAttr{};
	secAttr.nLength = sizeof(secAttr);
	PSECURITY_DESCRIPTOR sd = nullptr;
	ULONG sdSize{};
	int result = -1;
	if (ConvertStringSecurityDescriptorToSecurityDescriptorW(
		L"D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FA;;;OW)",
		SDDL_REVISION_1, &sd, &sdSize)) {
		secAttr.lpSecurityDescriptor = sd;
	}
	/* الإعلان قبل الماكرو: ALIF_BEGIN_ALLOW_THREADS يفتح كتلة على ويندوز،
	   فمتغير يُعلن داخلها لا يُرى بعدها (خطأ C2065 ok/err). */
	BOOL ok{};
	DWORD err{};
	ALIF_BEGIN_ALLOW_THREADS
	ok = CreateDirectoryW(wide, secAttr.lpSecurityDescriptor ? &secAttr : nullptr);
	err = ok ? 0 : GetLastError();
	ALIF_END_ALLOW_THREADS
	if (sd != nullptr) {
		LocalFree(sd);
	}
	alifMem_dataFree(wide);
	if (!ok) {
		errno = (err == ERROR_ALREADY_EXISTS) ? EEXIST
			: (err == ERROR_ACCESS_DENIED) ? EACCES : ENOENT;
		return -1;
	}
	result = 0;
	return result;
}

/* ---- محتويات_المجلد ---- */
/* المرجع: FindFirstFileW/FindNextFileW/FindClose (PosixModule.cpp:1710) */
struct AlifRustFind {
	HANDLE handle;
	WIN32_FIND_DATAW data;
	int started;
	char name[260 * 4];
};

void* alifRustC_opendir(const char* _name) {
	if (_name == nullptr) {
		errno = EINVAL;
		return nullptr;
	}
	int need = MultiByteToWideChar(CP_UTF8, 0, _name, -1, nullptr, 0);
	if (need <= 0) {
		errno = EINVAL;
		return nullptr;
	}
	std::wstring wide((size_t)need, L'\0');
	MultiByteToWideChar(CP_UTF8, 0, _name, -1, &wide[0], need);
	/* نفس لصق "*.*" في المرجع: المسار قد يكون مجلدًا بلا بدل */
	if (!wide.empty() and wide.back() == L'\0') {
		wide.pop_back();
	}
	if (!wide.empty()) {
		wchar_t last = wide.back();
		if (last != L'\\' and last != L'/' and last != L':') {
			wide += L'\\';
		}
	}
	wide += L"*.*";

	AlifRustFind* find = (AlifRustFind*)alifMem_dataAlloc(sizeof(AlifRustFind));
	if (find == nullptr) {
		errno = ENOMEM;
		return nullptr;
	}
	find->handle = INVALID_HANDLE_VALUE;
	find->started = 0;
	ALIF_BEGIN_ALLOW_THREADS
	find->handle = FindFirstFileW(wide.c_str(), &find->data);
	ALIF_END_ALLOW_THREADS
	if (find->handle == INVALID_HANDLE_VALUE) {
		DWORD err = GetLastError();
		alifMem_dataFree(find);
		errno = (err == ERROR_FILE_NOT_FOUND or err == ERROR_NO_MORE_FILES) ? ENOENT
			: (err == ERROR_ACCESS_DENIED) ? EACCES : ENOENT;
		return nullptr;
	}
	find->started = 1;
	return find;
}

/* يُرجع الاسم التالي، أو nullptr عند النهاية. يتخطى "." و".." كما في المرجع. */
const char* alifRustC_readdir(void* _dirp, int64_t* _len) {
	AlifRustFind* find = (AlifRustFind*)_dirp;
	if (find == nullptr) {
		return nullptr;
	}
	while (1) {
		if (find->started) {
			if (!FindNextFileW(find->handle, &find->data)) {
				return nullptr;
			}
		}
		else {
			find->started = 1;
		}
		if (wcscmp(find->data.cFileName, L".") == 0 or
			wcscmp(find->data.cFileName, L"..") == 0) {
			continue;
		}
		int need = WideCharToMultiByte(CP_UTF8, 0, find->data.cFileName, -1,
			find->name, (int)sizeof(find->name), nullptr, nullptr);
		if (need <= 0) {
			continue;
		}
		*_len = (int64_t)strlen(find->name);
		return find->name;
	}
}

void alifRustC_closedir(void* _dirp) {
	AlifRustFind* find = (AlifRustFind*)_dirp;
	if (find == nullptr) {
		return;
	}
	if (find->handle != INVALID_HANDLE_VALUE) {
		ALIF_BEGIN_ALLOW_THREADS
		FindClose(find->handle);
		ALIF_END_ALLOW_THREADS
	}
	alifMem_dataFree(find);
}

/* ---- الثوابت ---- */
/* المرجع: environ على POSIX، وGetEnvironmentStringsW على ويندوز. */
int alifRustC_posixModuleAddConstants(AlifObject* _module) {
	AlifObject* env = alifDict_new();
	if (env == nullptr) {
		return -1;
	}
	wchar_t* block = GetEnvironmentStringsW();
	if (block != nullptr) {
		for (wchar_t* e = block; *e != L'\0'; e += wcslen(e) + 1) {
			if (*e == L'=') {
				continue;
			}
			wchar_t* eq = wcschr(e, L'=');
			if (eq == nullptr) {
				continue;
			}
			std::wstring key(e, (size_t)(eq - e));
			AlifObject* k = alifUStr_fromWideChar(key.c_str(), (AlifSizeT)key.size());
			AlifObject* v = alifUStr_fromWideChar(eq + 1, (AlifSizeT)wcslen(eq + 1));
			if (k == nullptr or v == nullptr) {
				ALIF_XDECREF(k);
				ALIF_XDECREF(v);
				ALIF_DECREF(env);
				FreeEnvironmentStringsW(block);
				return -1;
			}
			if (alifDict_setItem(env, k, v) != 0) {
				ALIF_DECREF(k);
				ALIF_DECREF(v);
				ALIF_DECREF(env);
				FreeEnvironmentStringsW(block);
				return -1;
			}
			ALIF_DECREF(k);
			ALIF_DECREF(v);
		}
		FreeEnvironmentStringsW(block);
	}
	if (alifModule_add(_module, "environ", env) != 0) {
		return -1;
	}
	if (alifModule_addObjectRef(_module, "error", _alifExcOSError_) < 0) {
		return -1;
	}
	return 0;
}

/* ---- الجسران المؤجَّلان، مكتوبان أخيرًا (2026-12-30) ----
   كلاهما كان مؤجَّلًا لسبب مكتوب: لا سطح حيّ لهما قبل ربط حزمة الموديولات.
   يوم رُبطت، سمّاهما الرابط بالاسم، فكُتبا من المرجع لا من الاختراع:
   statCall يعيد استخدام _alifFStat_noraise (التي تعرف ويندوز في FileUtils.cpp)
   عبر مقبض مفتوح بـCreateFileW، بدل إعادة كتابة ترجمة st_mode هنا. */

static wchar_t* _utf8ToWide(const char* _s) {
	if (_s == nullptr) {
		return nullptr;
	}
	int n = MultiByteToWideChar(CP_UTF8, 0, _s, -1, nullptr, 0);
	if (n <= 0) {
		return nullptr;
	}
	wchar_t* w = (wchar_t*)alifMem_dataAlloc(sizeof(wchar_t) * (size_t)n);
	if (w == nullptr) {
		return nullptr;
	}
	if (MultiByteToWideChar(CP_UTF8, 0, _s, -1, w, n) <= 0) {
		alifMem_dataFree(w);
		return nullptr;
	}
	return w;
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
	AlifStatStruct st{};
	if (_fd != -1) {
		if (_alifFStat_noraise(_fd, &st) != 0) {
			return -1;
		}
	}
	else {
		/* مجلد_واصف_ملف غير مدعوم على ويندوز؛ posix.rs يرفض الجمع بينه وبين
		   واصف ملف قبل أن يصل إلى هنا، ويبقى -100 هو الافتراضي. */
		(void)_dirFd;
		wchar_t* wide = _utf8ToWide(_narrow);
		if (wide == nullptr) {
			errno = EINVAL;
			return -1;
		}
		DWORD flags = FILE_FLAG_BACKUP_SEMANTICS;
		if (!_follow) {
			flags |= FILE_FLAG_OPEN_REPARSE_POINT;
		}
		HANDLE handle = CreateFileW(wide, FILE_READ_ATTRIBUTES,
			FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
			nullptr, OPEN_EXISTING, flags, nullptr);
		alifMem_dataFree(wide);
		if (handle == INVALID_HANDLE_VALUE) {
			/* خرائط صريحة بدل _dosmaperr (غير معلنة في هذه الترويسات)، وهي
			   مطابقة لجدول _dosmaperr نفسه لا مخترعة - لأن المسار الآخر
			   (_alifFStat_noraise في FileUtils.cpp) يستعمل الدالة الحقيقية،
			   ورسالتان مختلفتان لنفس الخطأ على ويندوز انحراف لا يظهر إلا عند
			   مستخدم. الجدول:
			     FILE_NOT_FOUND / PATH_NOT_FOUND -> ENOENT
			     ACCESS_DENIED / SHARING_VIOLATION -> EACCES
			     TOO_MANY_OPEN_FILES -> EMFILE
			     INVALID_HANDLE -> EBADF
			     NOT_ENOUGH_MEMORY -> ENOMEM
			     INVALID_PARAMETER -> EINVAL
			     DIRECTORY -> ENOTDIR
			     NOT_SUPPORTED / INVALID_FUNCTION -> EOPNOTSUPP
			     الباقي -> EINVAL */
			DWORD error = GetLastError();
			switch (error) {
			case ERROR_FILE_NOT_FOUND:
			case ERROR_PATH_NOT_FOUND: errno = ENOENT; break;
			case ERROR_ACCESS_DENIED:
			case ERROR_SHARING_VIOLATION: errno = EACCES; break;
			case ERROR_TOO_MANY_OPEN_FILES: errno = EMFILE; break;
			case ERROR_INVALID_HANDLE: errno = EBADF; break;
			case ERROR_NOT_ENOUGH_MEMORY: errno = ENOMEM; break;
			case ERROR_DIRECTORY: errno = ENOTDIR; break;
			case ERROR_NOT_SUPPORTED:
			case ERROR_INVALID_FUNCTION: errno = EOPNOTSUPP; break;
			default: errno = EINVAL; break;
			}
			return -1;
		}
		int fd = _open_osfhandle((intptr_t)handle, 0);
		if (fd < 0) {
			CloseHandle(handle);
			errno = EMFILE;
			return -1;
		}
		int result = _alifFStat_noraise(fd, &st);
		_close(fd); /* يغلق المقبض أيضًا */
		if (result != 0) {
			return -1;
		}
	}
	_out[0] = (int64_t)st.st_mode;
	_out[1] = (int64_t)st.st_ino;
	_out[2] = (int64_t)st.st_dev;
	_out[3] = (int64_t)st.st_nlink;
	_out[4] = (int64_t)st.st_uid;
	_out[5] = (int64_t)st.st_gid;
	_out[6] = (int64_t)st.st_size;
	_out[7] = (int64_t)st.st_atime;
	_out[8] = (int64_t)st.st_atime_nsec;
	_out[9] = (int64_t)st.st_mtime;
	_out[10] = (int64_t)st.st_mtime_nsec;
	_out[11] = (int64_t)st.st_ctime;
	_out[12] = (int64_t)st.st_ctime_nsec;
	_out[13] = 0; /* st_blksize: لا مقابل في AlifStatStruct على ويندوز */
	_out[14] = 0; /* st_blocks */
	_out[15] = (int64_t)st.st_rdev;
	return 0;
}

} // end extern "C" - anything below declares its own linkage

#endif /* _WINDOWS */
