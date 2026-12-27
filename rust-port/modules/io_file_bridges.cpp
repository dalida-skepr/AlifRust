// جسور وحدة التبادل لملف الأوصاف (FileIO): نداءات النظام ودوال AlifCore
// التي لا يصل إليها رست بلا مكتبة نظام. المنطق في modules/src/io/file.rs.

#include "alif.h"

#include "AlifCore_Eval.h"
#include "AlifCore_FileUtils.h"
#include "AlifCore_Object.h"
#include "AlifCore_State.h"
#include "BoolObject.h"
#include "BytesObject.h"
#include "LongObject.h"
#include "UStrObject.h"

#include "_IOModule.h"

#include <cerrno>
#include <cstring>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

extern "C" {

/* ---- نداءات النظام ---- */

int alifRustC_openPath(const char* _path, int _flags, int* _err) {
	int fd{};
	errno = 0;
	ALIF_BEGIN_ALLOW_THREADS
		ALIF_BEGIN_SUPPRESS_IPH
		fd = open(_path, _flags, 0666);
	ALIF_END_SUPPRESS_IPH
	ALIF_END_ALLOW_THREADS
	*_err = errno;
	return fd;
}

int alifRustC_closeFd(int _fd, int* _err) {
	int err{};
	int save_errno = 0;
	ALIF_BEGIN_ALLOW_THREADS
		ALIF_BEGIN_SUPPRESS_IPH
		err = close(_fd);
		if (err < 0) {
			save_errno = errno;
		}
	ALIF_END_SUPPRESS_IPH
	ALIF_END_ALLOW_THREADS
	*_err = save_errno;
	return err;
}

/* `_alif_read` في AlifCore يعيد المحاولة عند EINTR ويكتب errno، فنستدعيه كما هو */
int64_t alifRustC_readFd(int _fd, void* _buf, int64_t _len, int* _err) {
	errno = 0;
	AlifSizeT n = _alif_read(_fd, _buf, (AlifUSizeT)_len);
	*_err = errno;
	return (int64_t)n;
}

int64_t alifRustC_writeFd(int _fd, const void* _buf, int64_t _len, int* _err) {
	errno = 0;
	AlifSizeT n = _alif_write(_fd, _buf, (AlifUSizeT)_len);
	*_err = errno;
	return (int64_t)n;
}

int64_t alifRustC_lseekFd(int _fd, int64_t _pos, int _whence) {
	int64_t res{};
	int whence = _whence;
	switch (whence) {
	case 0: whence = SEEK_SET; break;
	case 1: whence = SEEK_CUR; break;
	case 2: whence = SEEK_END; break;
	}
	ALIF_BEGIN_ALLOW_THREADS
		ALIF_BEGIN_SUPPRESS_IPH
		res = (int64_t)lseek(_fd, (off_t)_pos, whence);
	ALIF_END_SUPPRESS_IPH
	ALIF_END_ALLOW_THREADS
	return res;
}

int alifRustC_isattyFd(int _fd) {
	int res{};
	ALIF_BEGIN_ALLOW_THREADS
		ALIF_BEGIN_SUPPRESS_IPH
		res = isatty(_fd);
	ALIF_END_SUPPRESS_IPH
	ALIF_END_ALLOW_THREADS
	return res;
}

/* ---- أعلام الفتح وقيم errno ---- */

int alifRustC_oflag(int _which) {
	switch (_which) {
	case 0: return O_RDONLY;
	case 1: return O_WRONLY;
	case 2: return O_RDWR;
	case 3: return O_CREAT;
	case 4: return O_EXCL;
	case 5: return O_TRUNC;
	case 6: return O_APPEND;
	case 7:
#ifdef O_CLOEXEC
		return O_CLOEXEC;
#else
		return 0;
#endif
	case 8:
#ifdef O_BINARY
		return O_BINARY;
#else
		return 0;
#endif
	}
	return 0;
}

int alifRustC_errnoCode(int _which) {
	switch (_which) {
	case 0: return EINTR;
	case 1: return EAGAIN;
	case 2: return ESPIPE;
	case 3: return EBADF;
	case 4: return EISDIR;
	}
	return 0;
}

int64_t alifRustC_readMax(void) {
	return (int64_t)ALIF_READ_MAX;
}

int64_t alifRustC_sizeTMax(void) {
	return (int64_t)ALIF_SIZET_MAX;
}

int64_t alifRustC_smallChunk(void) {
#if BUFSIZ < (8 * 1024)
	return 8 * 1024;
#else
	return BUFSIZ;
#endif
}

int64_t alifRustC_defaultBufferSize(void) {
	return DEFAULT_BUFFER_SIZE;
}

/* ---- stat ---- */

void* alifRustC_statAlloc(void) {
	return alifMem_dataAlloc(sizeof(class AlifStatStruct));
}

void alifRustC_statFree(void* _stat) {
	alifMem_dataFree(_stat);
}

int alifRustC_fstatNoraise(int _fd, void* _stat) {
	return _alifFStat_noraise(_fd, (class AlifStatStruct*)_stat);
}

int64_t alifRustC_statSize(void* _stat) {
	return (int64_t)((class AlifStatStruct*)_stat)->st_size;
}

int alifRustC_statIsDir(void* _stat) {
#if defined(S_ISDIR)
	return S_ISDIR(((class AlifStatStruct*)_stat)->st_mode) ? 1 : 0;
#else
	return 0;
#endif
}

int alifRustC_statIsChr(void* _stat) {
#if defined(S_ISCHR)
	return S_ISCHR(((class AlifStatStruct*)_stat)->st_mode) ? 1 : 0;
#else
	return 0;
#endif
}

int64_t alifRustC_statBlkSize(void* _stat) {
#if defined(HAVE_STRUCT_STAT_ST_BLKSIZE)
	return (int64_t)((class AlifStatStruct*)_stat)->blkSize;
#else
	return -1;
#endif
}

/* ---- دوال AlifCore ---- */


int64_t alifRustC_longAsLongLong(AlifObject* _o) {
	return (int64_t)alifLong_asLongLong(_o);
}

AlifObject* alifRustC_longFromLongLong(int64_t _v) {
	return alifLong_fromLongLong((long long)_v);
}



AlifObject* alifRustC_boolFromLong(int64_t _v) {
	return alifBool_fromLong((long)_v);
}

int alifRustC_longCheckObj(AlifObject* _o) {
	return ALIFLONG_CHECK(_o) ? 1 : 0;
}

int alifRustC_uStrFsConverter(AlifObject* _o, AlifObject** _result) {
	return alifUStr_fsConverter(_o, _result);
}

int alifRustC_setFromErrnoWithFilenameObject(AlifObject* _exc, AlifObject* _filename) {
	AlifObject* res = alifErr_setFromErrnoWithFilenameObject(_exc, _filename);
	return res == nullptr ? -1 : 0;
}

int alifRustC_bytesResize(AlifObject** _p, int64_t _n) {
	return _alifBytes_resize(_p, (AlifSizeT)_n);
}


void alifRustC_setRaisedException(AlifObject* _exc) {
	alifErr_setRaisedException(_exc);
}

/* تخصيص كائن من نوع: type->alloc(type, 0) */
AlifObject* alifRustC_typeAlloc(AlifObject* _type, int64_t _nitems) {
	AlifTypeObject* type = (AlifTypeObject*)_type;
	return type->alloc(type, (AlifSizeT)_nitems);
}

/* `alifObject_callMethodOneArg(rawIOBaseType, "اغلق", self)` كما في _ioFileIO_closeImpl */
AlifObject* alifRustC_rawIOBaseClose(AlifObject* _cls, AlifObject* _self) {
	AlifObject* module = alifType_getModuleByDef((AlifTypeObject*)_cls, &_alifIOModule_);
	AlifIOState* state = get_ioState(module);
	return alifObject_callMethodOneArg((AlifObject*)state->alifRawIOBaseType,
		(AlifObject*)&ALIF_STR(Close), _self);
}

/* نداء المُفتِح: alifObject_callFunction(opener, "Oi", nameobj, flags) */
AlifObject* alifRustC_callFunctionOi(AlifObject* _callable, AlifObject* _name, int _flags) {
	return alifObject_callFunction(_callable, "Oi", _name, _flags);
}

}
