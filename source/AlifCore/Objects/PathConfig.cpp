#include "alif.h"

#include "AlifCore_InitConfig.h"
#include "AlifCore_FileUtils.h"
#include "AlifCore_Memory.h"
#include "AlifCore_PathConfig.h"


#include "OSDefs.h"



class AlifPathConfig { // 23
public:
	wchar_t* programFullPath{};
	wchar_t* prefix{};
	wchar_t* execPrefix{};
	wchar_t* stdLibDir{};
	wchar_t* moduleSearchPath{};
	wchar_t* calculatedModuleSearchPath{};
	wchar_t* programName{};
	wchar_t* home{};
	AlifIntT isAlifBuild{};
};

#  define ALIFPATHCONFIG_INIT \
      {.moduleSearchPath = nullptr, .isAlifBuild = 0}


AlifPathConfig _alifPathConfig_ = ALIFPATHCONFIG_INIT;

#ifdef ALIF_RUST_RUNTIME
// الحالة انتقلت إلى رست؛ هذه جسورها، والنصوص تبقى على مخصِّص ++C.
extern "C" void* alifRustPathConfig_field(int32_t);
extern "C" int32_t alifRustPathConfig_isAlifBuild(void);

static wchar_t* pcField(int32_t _which) { return (wchar_t*)alifRustPathConfig_field(_which); }

extern "C" void* alifRustC_pcDup(void* _text) { return (void*)alifMem_wcsDup((const wchar_t*)_text); }
extern "C" void alifRustC_pcFree(void* _text) { alifMem_dataFree(_text); }
extern "C" void* alifRustC_pcAlloc(size_t _count) { return alifMem_dataAlloc(_count); }
extern "C" uint32_t alifRustC_pcDelim(void) { return (uint32_t)DELIM; }
extern "C" size_t alifRustC_pcWcsLen(void* _text) { return wcslen((const wchar_t*)_text); }

extern "C" void* alifRustC_cfgStr(void* _config, int32_t _which) {
	AlifConfig* c = (AlifConfig*)_config;
	switch (_which) {
		case 0: return (void*)c->prefix;
		case 1: return (void*)c->execPrefix;
		case 2: return (void*)c->stdLibDir;
		case 3: return (void*)c->programName;
		case 4: return (void*)c->home;
		case 5: return (void*)c->executable;
		default: return nullptr;
	}
}

extern "C" int32_t alifRustC_cfgInt(void* _config, int32_t _which) {
	AlifConfig* c = (AlifConfig*)_config;
	return _which == 6 ? (int32_t)c->isAlifBuild : 0;
}

extern "C" int32_t alifRustC_cfgSetStr(void* _config, int32_t _which, void* _value) {
	AlifConfig* c = (AlifConfig*)_config;
	wchar_t** slot = nullptr;
	switch (_which) {
		case 0: slot = &c->prefix; break;
		case 1: slot = &c->execPrefix; break;
		case 2: slot = &c->stdLibDir; break;
		case 3: slot = &c->programName; break;
		case 4: slot = &c->home; break;
		case 5: slot = &c->executable; break;
		default: return -1;
	}
	AlifStatus st = alifConfig_setString(c, slot, (const wchar_t*)_value);
	return ALIFSTATUS_EXCEPTION(st) ? -1 : 0;
}

extern "C" void alifRustC_cfgIntSet(void* _config, int32_t _which, int32_t _value) {
	AlifConfig* c = (AlifConfig*)_config;
	if (_which == 6) {
		c->isAlifBuild = _value;
	}
}

extern "C" ptrdiff_t alifRustC_cfgListLen(void* _config) {
	return (ptrdiff_t)((AlifConfig*)_config)->moduleSearchPaths.length;
}

extern "C" void* alifRustC_cfgListItem(void* _config, ptrdiff_t _index) {
	return (void*)((AlifConfig*)_config)->moduleSearchPaths.items[_index];
}
#endif

// وصول للاختبار فقط: المسار المحسوب، من أي من التنفيذين.
extern "C" const wchar_t* _alifPathConfig_getCalculatedPath(void) {
#ifdef ALIF_RUST_RUNTIME
	return (const wchar_t*)alifRustPathConfig_field(5);
#else
	return _alifPathConfig_.calculatedModuleSearchPath;
#endif
}

#ifndef ALIF_RUST_RUNTIME
const wchar_t* _alifPathConfig_getGlobalModuleSearchPath(void) { // 47
	return _alifPathConfig_.moduleSearchPath;
}
#else
extern "C" void* alifRustPathConfig_getGlobalModuleSearchPath(void);
const wchar_t* _alifPathConfig_getGlobalModuleSearchPath(void) {
	return (const wchar_t*)alifRustPathConfig_getGlobalModuleSearchPath();
}
#endif


#ifdef ALIF_RUST_RUNTIME
extern "C" int32_t alifRustPathConfig_readGlobal(void*);
AlifStatus _alifPathConfig_readGlobal(AlifConfig* _config) {
	if (alifRustPathConfig_readGlobal((void*)_config) != 0) {
		return ALIFSTATUS_NO_MEMORY();
	}
	return ALIFSTATUS_OK();
}
#else
AlifStatus _alifPathConfig_readGlobal(AlifConfig* _config) { // 81
	AlifStatus status = ALIFSTATUS_OK();

#ifdef ALIF_RUST_RUNTIME
#define PC_STATE(ATTR, WHICH) pcField(WHICH)
#else
#define PC_STATE(ATTR, WHICH) _alifPathConfig_.ATTR
#endif

#ifdef ALIF_RUST_RUNTIME
#define PC_STATE_INT(ATTR, WHICH) alifRustPathConfig_isAlifBuild()
#else
#define PC_STATE_INT(ATTR, WHICH) _alifPathConfig_.ATTR
#endif

#define COPY(ATTR, WHICH) \
    do { \
        wchar_t* _v = PC_STATE(ATTR, WHICH); \
        if (_v and !_config->ATTR) { \
            status = alifConfig_setString(_config, &_config->ATTR, _v); \
            if (ALIFSTATUS_EXCEPTION(status)) goto done; \
        } \
    } while (0)

#define COPY2(ATTR, SRCATTR, WHICH) \
    do { \
        wchar_t* _v = PC_STATE(SRCATTR, WHICH); \
        if (_v and !_config->ATTR) { \
            status = alifConfig_setString(_config, &_config->ATTR, _v); \
            if (ALIFSTATUS_EXCEPTION(status)) goto done; \
        } \
    } while (0)

#define COPY_INT(ATTR, WHICH) \
    do { \
        AlifIntT _v = PC_STATE_INT(ATTR, WHICH); \
        if ((_v >= 0) and (_config->ATTR <= 0)) { \
            _config->ATTR = _v; \
        } \
    } while (0)

	COPY(prefix, 1);
	COPY(execPrefix, 2);
	COPY(stdLibDir, 3);
	COPY(programName, 6);
	COPY(home, 7);
	COPY2(executable, programFullPath, 0);
	COPY_INT(isAlifBuild, 0);
	// module_search_path must be initialised - not read
#undef COPY
#undef COPY2
#undef COPY_INT

	done :
	return status;
}



#endif

#ifdef ALIF_RUST_RUNTIME
extern "C" int32_t alifRustPathConfig_updateGlobal(void*);
AlifStatus _alifPathConfig_updateGlobal(const AlifConfig* _config) {
	// ALIFSTATUS_OK() تهيئة أقواس لا تعبير، فلا تصلح داخل ثلاثي.
	if (alifRustPathConfig_updateGlobal((void*)_config) != 0) {
		return ALIFSTATUS_NO_MEMORY();
	}
	return ALIFSTATUS_OK();
}
#else
AlifStatus _alifPathConfig_updateGlobal(const AlifConfig* _config) { // 126

#define COPY(_attr) \
    do { \
        if (_config->_attr) { \
            alifMem_dataFree(_alifPathConfig_._attr); \
            _alifPathConfig_._attr = alifMem_wcsDup(_config->_attr); \
            if (!_alifPathConfig_._attr) goto error; \
        } \
    } while (0)

#define COPY2(_attr, _srcAttr) \
    do { \
        if (_config->_srcAttr) { \
            alifMem_dataFree(_alifPathConfig_._attr); \
            _alifPathConfig_._attr = alifMem_wcsDup(_config->_srcAttr); \
            if (!_alifPathConfig_._attr) goto error; \
        } \
    } while (0)

#define COPY_INT(_attr) \
    do { \
        if (_config->_attr > 0) { \
            _alifPathConfig_._attr = _config->_attr; \
        } \
    } while (0)

	COPY(prefix);
	COPY(execPrefix);
	COPY(stdLibDir);
	COPY(programName);
	COPY(home);
	COPY2(programFullPath, executable);
	COPY_INT(isAlifBuild);
#undef COPY
#undef COPY2
#undef COPY_INT

	alifMem_dataFree(_alifPathConfig_.moduleSearchPath);
	_alifPathConfig_.moduleSearchPath = nullptr;
	alifMem_dataFree(_alifPathConfig_.calculatedModuleSearchPath);
	_alifPathConfig_.calculatedModuleSearchPath = nullptr;

	do {
		AlifUSizeT cch = 1;
		for (AlifSizeT i = 0; i < _config->moduleSearchPaths.length; ++i) {
			cch += 1 + wcslen(_config->moduleSearchPaths.items[i]);
		}

		wchar_t* path = (wchar_t*)alifMem_dataAlloc(sizeof(wchar_t) * cch);
		if (!path) {
			goto error;
		}
		wchar_t* p = path;
		for (AlifSizeT i = 0; i < _config->moduleSearchPaths.length; ++i) {
			wcscpy(p, _config->moduleSearchPaths.items[i]);
			p = wcschr(p, L'\0');
			*p++ = DELIM;
			*p = L'\0';
		}

		do {
			*p = L'\0';
		}
		while (p != path && *--p == DELIM);
		_alifPathConfig_.calculatedModuleSearchPath = path;
	}
	while (0);

	return ALIFSTATUS_OK();

error:
	return ALIFSTATUS_NO_MEMORY();
}









#endif

AlifIntT _alifPathConfig_computeSysPath0(const AlifWStringList* _argv,
	AlifObject** _path0P) { // 370
	if (_argv->length == 0) {
		return 0;
	}

	wchar_t* argv0 = _argv->items[0];
	AlifIntT haveModuleArg = (wcscmp(argv0, L"-m") == 0); //* todo
	AlifIntT haveScriptArg = (!haveModuleArg and (wcscmp(argv0, L"-c") != 0)); //* todo

	wchar_t* path0 = argv0;
	AlifSizeT n = 0;

#ifdef HAVE_REALPATH
	wchar_t fullpath[MAXPATHLEN];
#elif defined(_WINDOWS)
	wchar_t fullpath[MAX_PATH];
#endif

	if (haveModuleArg) {
	#if defined(HAVE_REALPATH) or defined(_WINDOWS)
		if (!_alif_wGetCWD(fullpath, ALIF_ARRAY_LENGTH(fullpath))) {
			return 0;
		}
		path0 = fullpath;
	#else
		path0 = (wchar_t*)L".";
	#endif
		n = wcslen(path0);
	}

#ifdef HAVE_READLINK
	wchar_t link[MAXPATHLEN + 1];
	int nr = 0;
	wchar_t path0copy[2 * MAXPATHLEN + 1];

	if (haveScriptArg) {
		nr = alif_wReadLink(path0, link, ALIF_ARRAY_LENGTH(link));
	}
	if (nr > 0) {
		/* It's a symlink */
		link[nr] = '\0';
		if (link[0] == SEP) {
			path0 = link; /* Link to absolute path */
		}
		else if (wcschr(link, SEP) == nullptr) {
			/* Link without path */
		}
		else {
			/* Must join(dirname(path0), link) */
			wchar_t* q = wcsrchr(path0, SEP);
			if (q == nullptr) {
				/* path0 without path */
				path0 = link;
			}
			else {
				/* Must make a copy, path0copy has room for 2 * MAXPATHLEN */
				wcsncpy(path0copy, path0, MAXPATHLEN);
				q = wcsrchr(path0copy, SEP);
				wcsncpy(q + 1, link, MAXPATHLEN);
				q[MAXPATHLEN + 1] = L'\0';
				path0 = path0copy;
			}
		}
	}
#endif /* HAVE_READLINK */

	wchar_t* p = nullptr;

#if SEP == '\\'
	/* Special case for Microsoft filename syntax */
	if (haveScriptArg) {
		wchar_t* q{};
	#if defined(_WINDOWS)
		/* Replace the first element in argv with the full path. */
		wchar_t* ptemp;
		if (GetFullPathNameW(path0,
			ALIF_ARRAY_LENGTH(fullpath),
			fullpath,
			&ptemp)) {
			path0 = fullpath;
		}
	#endif
		p = wcsrchr(path0, SEP);
		/* Test for alternate separator */
		q = wcsrchr(p ? p : path0, '/');
		if (q != nullptr)
			p = q;
		if (p != nullptr) {
			n = p + 1 - path0;
			if (n > 1 and p[-1] != ':')
				n--; /* Drop trailing separator */
		}
	}
#else
	/* All other filename syntaxes */
	if (haveScriptArg) {
	#if defined(HAVE_REALPATH)
		if (alif_wRealPath(path0, fullpath, ALIF_ARRAY_LENGTH(fullpath))) {
			path0 = fullpath;
		}
	#endif
		p = wcsrchr(path0, SEP);
	}
	if (p != nullptr) {
		n = p + 1 - path0;
	#if SEP == '/' /* Special case for Unix filename syntax */
		if (n > 1) {
			/* Drop trailing separator */
			n--;
		}
	#endif /* Unix */
	}
#endif /* All others */

	AlifObject* path0_obj = alifUStr_fromWideChar(path0, n);
	if (path0_obj == nullptr) {
		return -1;
	}

	*_path0P = path0_obj;
	return 1;
}
