#include "alif.h"
#include <cstdio>
#include <cstdlib>
static inline int alifTraceSetObject(void) { return getenv("ALIF_RUST_TRACE") != nullptr; }

#include "AlifCore_Call.h"
#include "AlifCore_InitConfig.h"
#include "AlifCore_Errors.h"
#include "AlifCore_State.h"
#include "AlifCore_StructSeq.h"
#include "AlifCore_SysModule.h"
#include "AlifCore_Traceback.h"





// إلى رست: alifRustErr_setRaisedException (rust-port/objects/src/lib.rs).
extern "C" void alifRustErr_setRaisedException(AlifThread*, AlifObject*);
void _alifErr_setRaisedException(AlifThread* _thread, AlifObject* _exc) { // 24
	alifRustErr_setRaisedException(_thread, _exc);
}


extern "C" AlifObject* alifRustObjects_errCreateException(void*, void*);

// إنشاء الاستثناء انتقل إلى رست. غلاف فقط.
static AlifObject* _alifErr_createException(AlifObject* _exceptionType,
	AlifObject* _value) { // 32
	return alifRustObjects_errCreateException((void*)_exceptionType, (void*)_value);
}


// شيم: `_alifErr_createException` يبقى static هنا، وهذا النداء الوحيد من رست.
extern "C" void* alifRustC_objects_errCreateException(void* _t, void* _v) {
	return (void*)_alifErr_createException((AlifObject*)_t, (AlifObject*)_v);
}

extern "C" void alifRustObjects_errRestore(void*, void*, void*, void*);

// استعادة الخطأ انتقلت إلى رست. غلاف فقط.
void _alifErr_restore(AlifThread* _thread, AlifObject* _type, AlifObject* _value,
	AlifObject* _traceback) { // 58
	alifRustObjects_errRestore((void*)_thread, (void*)_type, (void*)_value, (void*)_traceback);
}






void alifErr_restore(AlifObject* _type,
	AlifObject* _value, AlifObject* _traceback) { // 104
	AlifThread* tstate = _alifThread_get();
	_alifErr_restore(tstate, _type, _value, _traceback);
}


void alifErr_setRaisedException(AlifObject* _exc) { // 111
	AlifThread* thread = _alifThread_get();
	_alifErr_setRaisedException(thread, _exc);
}


AlifErrStackItem* _alifErr_getTopMostException(AlifThread* _thread) { // 118
	AlifErrStackItem* excInfo = _thread->excInfo;

	while (excInfo->excValue == nullptr
		and excInfo->previousItem != nullptr) {
		excInfo = excInfo->previousItem;
	}
	return excInfo;
}



static AlifObject* getNormalization_failureNote(AlifThread* tstate,
	AlifObject* exception, AlifObject* value) { // 132
	AlifObject* args = alifObject_repr(value);
	if (args == nullptr) {
		_alifErr_clear(tstate);
		args = alifUStr_fromFormat("<unknown>");
	}
	AlifObject* note{};
	const char* tpname = ((AlifTypeObject*)exception)->name;
	if (args == nullptr) {
		_alifErr_clear(tstate);
		note = alifUStr_fromFormat("Normalization failed: type=%s", tpname);
	}
	else {
		note = alifUStr_fromFormat("Normalization failed: type=%s args=%S",
			tpname, args);
		ALIF_DECREF(args);
	}
	return note;
}




// شيمات: نص الرسالة العربية، والدالة المتغيرة الوسائط، والاثنان static، ومفتاح التتبع.
extern "C" void alifRustC_objects_errFormatNotClass(void* _thread, void* _exception) {
	_alifErr_format((AlifThread*)_thread, _alifExcSystemError_,
		"_alifErr_setObject: "
		"الخطأ %R ليس صنف فرعي من خطأ_اساس",
		(AlifObject*)_exception);
}

extern "C" void* alifRustC_objects_normalizationFailureNote(void* _thread,
	void* _exception, void* _value) {
	return (void*)getNormalization_failureNote((AlifThread*)_thread,
		(AlifObject*)_exception, (AlifObject*)_value);
}

extern "C" void alifRustC_objects_traceSetObject(void* _value, void* _context) {
	if (alifTraceSetObject()) {
		fprintf(stderr, "[setObject] value=%p context=%p\n", (void*)_value, (void*)_context);
	}
}

extern "C" void alifRustObjects_errSetObject(void*, void*, void*);

// ضبط الخطأ انتقل إلى رست. غلاف فقط.
void _alifErr_setObject(AlifThread* _thread,
	AlifObject* _exception, AlifObject* _value) { // 154
	alifRustObjects_errSetObject((void*)_thread, (void*)_exception, (void*)_value);
}







void alifErr_setObject(AlifObject* _exception, AlifObject* _value) { // 246
	AlifThread* thread = _alifThread_get();
	_alifErr_setObject(thread, _exception, _value);
}

extern "C" void alifRustObjects_errSetKeyError(void*);
extern "C" void alifRustObjects_errSetString(void*, void*, const char*);

void _alifErr_setKeyError(AlifObject* _arg) { // 257
	alifRustObjects_errSetKeyError((void*)_arg);
}

void _alifErr_setString(AlifThread* _thread, AlifObject* _exception,
	const char* _string) { // 285
	alifRustObjects_errSetString((void*)_thread, (void*)_exception, _string);
}


void alifErr_setString(AlifObject* _exception, const char* _string) { // 296
	AlifThread* thread = _alifThread_get();
	_alifErr_setString(thread, _exception, _string);
}


/* لا يوجد نوع استثناء للذاكرة في هذه الشجرة، فالرسالة ترفع خطأ_نظام بنص
   الذاكرة نفسه المستخدم في AlifMemory.cpp:41. تسجيل نوع خطأ_ذاكرة إضافة
   للغة، وهي قرار لا نقل. */
void alifErr_noMemory(void) {
	alifErr_setString(_alifExcSystemError_, "لا يوجد ذاكرة كافية");
}


void alifErr_badInternalCall(void) {
	alifErr_setString(_alifExcSystemError_, "نداء داخلي غير صالح");
}


AlifObject* ALIF_HOT_FUNCTION alifErr_occurred(void) { // 304
	AlifThread* thread = _alifThread_get();
	return _alifErr_occurred(thread);
}


extern "C" AlifIntT alifRustObjects_errGivenExceptionMatches(void*, void*);

// مطابقة الخطأ انتقلت إلى رست. غلاف فقط.
AlifIntT alifErr_givenExceptionMatches(AlifObject* _err, AlifObject* _exc) { // 315
	return alifRustObjects_errGivenExceptionMatches((void*)_err, (void*)_exc);
}

AlifIntT _alifErr_exceptionMatches(AlifThread* _thread, AlifObject* _exc) { // 347
	return alifErr_givenExceptionMatches(_alifErr_occurred(_thread), _exc);
}


AlifIntT alifErr_exceptionMatches(AlifObject* _exc) { // 354
	AlifThread* thread = _alifThread_get();
	return _alifErr_exceptionMatches(thread, _exc);
}


// إلى رست: alifRustErr_getRaisedException.
extern "C" AlifObject* alifRustErr_getRaisedException(AlifThread*);
AlifObject* _alifErr_getRaisedException(AlifThread* _thread) { // 483
	return alifRustErr_getRaisedException(_thread);
}

AlifObject* alifErr_getRaisedException(void) { // 490
	AlifThread* tstate = _alifThread_get();
	return _alifErr_getRaisedException(tstate);
}


void _alifErr_fetch(AlifThread* tstate, AlifObject** p_type, AlifObject** p_value,
	AlifObject** p_traceback) { // 497
	AlifObject* exc = _alifErr_getRaisedException(tstate);
	*p_value = exc;
	if (exc == nullptr) {
		*p_type = nullptr;
		*p_traceback = nullptr;
	}
	else {
		*p_type = ALIF_NEWREF(ALIF_TYPE(exc));
		*p_traceback = ALIF_XNEWREF(((AlifBaseExceptionObject*)exc)->traceback);
	}
}

void alifErr_fetch(AlifObject** _pType, AlifObject** _pValue,
	AlifObject** _pTraceback) { // 514
	AlifThread* tstate = _alifThread_get();
	_alifErr_fetch(tstate, _pType, _pValue, _pTraceback);
}


void _alifErr_clear(AlifThread* _thread) { // 522
	_alifErr_restore(_thread, nullptr, nullptr, nullptr);
}


void alifErr_clear(void) { // 529
	AlifThread* tstate = _alifThread_get();
	_alifErr_clear(tstate);
}


extern "C" void alifRustObjects_errSetHandledException(void*, void*);

void _alifErr_setHandledException(AlifThread* _thread, AlifObject* _exc) { // 593
	alifRustObjects_errSetHandledException((void*)_thread, (void*)_exc);
}

void alifErr_setHandledException(AlifObject* _exc) { // 599
	AlifThread* thread = _alifThread_get();
	_alifErr_setHandledException(thread, _exc);
}


extern "C" void alifRustObjects_errChainExceptions1(void*);

void _alifErr_chainExceptions1(AlifObject* _exc) { // 686
	alifRustObjects_errChainExceptions1((void*)_exc);
}



extern "C" void alifRustObjects_errChainStackItem(void);

void _alifErr_chainStackItem(void) { // 710
	alifRustObjects_errChainStackItem();
}


extern "C" AlifObject* alifExc_fileNotFoundError(void);
extern "C" AlifObject* alifExc_permissionError(void);
extern "C" AlifObject* alifExc_notADirectoryError(void);
extern "C" AlifObject* alifExc_isADirectoryError(void);
extern "C" AlifObject* alifExc_fileExistsError(void);

// نوع الخطأ المناسب لـerrno. المرجع يرمي OSError العام دائمًا؛ إحنا نرمي النوع
// المخصص حيث يوجد، وإلا يبقى `خلل خطأ_ملف_غير_موجود` لا يمسك شيئًا أبدًا.
// نص عربي للأخطاء التي يراها المستخدم كثيرًا. nullptr يعني «لا ترجمة، استخدم strerror».
static const char* alifErr_arabicErrno(AlifIntT _errno) {
	switch (_errno) {
		case ENOENT: return "الملف أو المجلد غير موجود";
		case EACCES: return "لا توجد صلاحية للوصول";
		case ENOTDIR: return "أحد أجزاء المسار ليس مجلدًا";
		case EISDIR: return "المسار مجلد وليس ملفًا";
		case EEXIST: return "الملف موجود بالفعل";
		case ENOTEMPTY: return "المجلد غير فارغ";
		case EPERM: return "العملية غير مسموحة";
		case ELOOP: return "روابط رمزية في حلقة";
		case ENAMETOOLONG: return "اسم المسار طويل جدًا";
		case EROFS: return "نظام الملفات للقراءة فقط";
		default: return nullptr;
	}
}

extern "C" AlifObject* alifExc_forErrno(int _errno) {
	switch (_errno) {
		case ENOENT: return alifExc_fileNotFoundError();
		case EACCES: return alifExc_permissionError();
		case ENOTDIR: return alifExc_notADirectoryError();
		case EISDIR: return alifExc_isADirectoryError();
		case EEXIST: return alifExc_fileExistsError();
		default: return _alifExcOSError_;
	}
}

AlifObject* alifErr_setFromErrnoWithFilenameObject(AlifObject* _exc,
	AlifObject* _fileNameObject) { // 783
	return alifErr_setFromErrnoWithFilenameObjects(_exc, _fileNameObject, nullptr);
}

AlifObject* alifErr_setFromErrnoWithFilenameObjects(AlifObject* exc,
	AlifObject* filenameObject, AlifObject* filenameObject2) { // 789
	AlifThread* tstate = _alifThread_get();
	AlifObject* message{};
	AlifObject* v{}, * args{};
	AlifIntT i = errno;
	if (exc == _alifExcOSError_) {
		exc = alifExc_forErrno(i);
	}
#ifdef _WINDOWS
	WCHAR* s_buf = nullptr;
#endif /* Unix/Windows */

#ifdef EINTR
	//if (i == EINTR and alifErr_checkSignals())
	//	return nullptr;
#endif

#ifndef _WINDOWS
	if (i != 0) {
		// رسالة عربية للأخطاء الشائعة: لغة عربية لا يصح أن يلقى أول خطأ
		// يقابله المستخدم بالإنجليزية الخام. غير المعروف يرجع لـstrerror.
		const char* s = alifErr_arabicErrno(i);
		if (s != nullptr) {
			message = alifUStr_fromString(s);
		}
		else {
			s = strerror(i);
			message = alifUStr_decodeLocale(s, "surrogateescape");
		}
	}
	else {
		/* Sometimes errno didn't get set */
		message = alifUStr_fromString("Error");
	}
#else
	if (i == 0)
		message = alifUStr_fromString("Error"); /* Sometimes errno didn't get set */
	else {
		if (i > 0 and i < _sys_nerr) {
			message = alifUStr_fromString(_sys_errlist[i]);
		}
		else {
			int len = FormatMessageW(
				FORMAT_MESSAGE_ALLOCATE_BUFFER |
				FORMAT_MESSAGE_FROM_SYSTEM |
				FORMAT_MESSAGE_IGNORE_INSERTS,
				nullptr,                   /* no message source */
				i,
				MAKELANGID(LANG_NEUTRAL,
					SUBLANG_DEFAULT),
				/* Default language */
				(LPWSTR)&s_buf,
				0,                      /* size not used */
				nullptr);                  /* no args */
			if (len == 0) {
				/* Only ever seen this in out-of-mem
				   situations */
				s_buf = nullptr;
				message = alifUStr_fromFormat("Windows Error 0x%x", i);
			}
			else {
				/* remove trailing cr/lf and dots */
				while (len > 0 and (s_buf[len - 1] <= L' ' or s_buf[len - 1] == L'.'))
					s_buf[--len] = L'\0';
				message = alifUStr_fromWideChar(s_buf, len);
			}
		}
	}
#endif /* Unix/Windows */

	if (message == nullptr) {
	#ifdef _WINDOWS
		LocalFree(s_buf);
	#endif
		return nullptr;
	}

	if (message != nullptr and filenameObject != nullptr) {
		// المسار داخل نص الرسالة: بدونه الرسالة تقول «غير موجود» ولا تقول أيّ شيء.
		AlifObject* withPath = alifUStr_fromFormat("%U: %R", message, filenameObject);
		if (withPath != nullptr) {
			ALIF_DECREF(message);
			message = withPath;
		}
		else {
			alifErr_clear();
		}
	}

	if (filenameObject != nullptr) {
		if (filenameObject2 != nullptr)
			args = alif_buildValue("(iOOiO)", i, message, filenameObject, 0, filenameObject2);
		else
			args = alif_buildValue("(iOO)", i, message, filenameObject);
	}
	else {
		args = alif_buildValue("(iO)", i, message);
	}
	ALIF_DECREF(message);

	if (args != nullptr) {
		v = alifObject_call(exc, args, nullptr);
		ALIF_DECREF(args);
		if (v != nullptr) {
			_alifErr_setObject(tstate, (AlifObject*)ALIF_TYPE(v), v);
			ALIF_DECREF(v);
		}
	}
#ifdef _WINDOWS
	LocalFree(s_buf);
#endif
	return nullptr;
}


#ifdef _WINDOWS // 911

AlifObject* alifErr_setExcFromWindowsErrWithFilenameObject(
	AlifObject* exc, AlifIntT ierr, AlifObject* filenameObject) { // 913
	return alifErr_setExcFromWindowsErrWithFilenameObjects(exc, ierr,
		filenameObject, nullptr);
}

AlifObject* alifErr_setExcFromWindowsErrWithFilenameObjects(
	AlifObject* exc, AlifIntT ierr, AlifObject* filenameObject, AlifObject* filenameObject2) { // 922
	AlifThread* tstate = _alifThread_get();
	AlifIntT len{};
	WCHAR* s_buf = nullptr; /* Free via LocalFree */
	AlifObject* message{};
	AlifObject* args{}, * v{};

	DWORD err = (DWORD)ierr;
	if (err == 0) {
		err = GetLastError();
	}

	len = FormatMessageW(
		/* Error API error */
		FORMAT_MESSAGE_ALLOCATE_BUFFER |
		FORMAT_MESSAGE_FROM_SYSTEM |
		FORMAT_MESSAGE_IGNORE_INSERTS,
		nullptr,           /* no message source */
		err,
		MAKELANGID(LANG_NEUTRAL,
			SUBLANG_DEFAULT), /* Default language */
		(LPWSTR)&s_buf,
		0,              /* size not used */
		nullptr);          /* no args */
	if (len == 0) {
		/* Only seen this in out of mem situations */
		message = alifUStr_fromFormat("Windows Error 0x%x", err);
		s_buf = nullptr;
	}
	else {
		/* remove trailing cr/lf and dots */
		while (len > 0 and (s_buf[len - 1] <= L' ' || s_buf[len - 1] == L'.'))
			s_buf[--len] = L'\0';
		message = alifUStr_fromWideChar(s_buf, len);
	}

	if (message == nullptr) {
		LocalFree(s_buf);
		return nullptr;
	}

	if (filenameObject == nullptr) {
		filenameObject = filenameObject2 = ALIF_NONE;
	}
	else if (filenameObject2 == nullptr)
		filenameObject2 = ALIF_NONE;
	args = alif_buildValue("(iOOiO)", 0, message, filenameObject, err, filenameObject2);
	ALIF_DECREF(message);

	if (args != nullptr) {
		v = alifObject_call(exc, args, nullptr);
		ALIF_DECREF(args);
		if (v != nullptr) {
			_alifErr_setObject(tstate, (AlifObject*)ALIF_TYPE(v), v);
			ALIF_DECREF(v);
		}
	}
	LocalFree(s_buf);
	return nullptr;
}

#endif /* _WINDOWS */ // 1046

static AlifObject* _alifErr_setImportErrorSubclassWithNameFrom(
	AlifObject* exception, AlifObject* msg,
	AlifObject* name, AlifObject* path, AlifObject* from_name) { // 1049
	AlifThread* tstate = _alifThread_get();
	AlifIntT issubclass{};
	AlifObject* kwargs{}, * error{};

	issubclass = alifObject_isSubclass(exception, _alifExcImportError_);
	if (issubclass < 0) {
		return nullptr;
	}
	else if (!issubclass) {
		_alifErr_setString(tstate, _alifExcTypeError_,
			"تجاوز الاصناف الفرعية ل خطأ_استيراد");
		return nullptr;
	}

	if (msg == nullptr) {
		_alifErr_setString(tstate, _alifExcTypeError_,
			"يتوقع وجود رسالة خطأ");
		return nullptr;
	}

	if (name == nullptr) {
		name = ALIF_NONE;
	}
	if (path == nullptr) {
		path = ALIF_NONE;
	}
	if (from_name == nullptr) {
		from_name = ALIF_NONE;
	}


	kwargs = alifDict_new();
	if (kwargs == nullptr) {
		return nullptr;
	}
	if (alifDict_setItemString(kwargs, "اسم", name) < 0) {
		goto done;
	}
	if (alifDict_setItemString(kwargs, "مسار", path) < 0) {
		goto done;
	}
	if (alifDict_setItemString(kwargs, "اسم_من", from_name) < 0) {
		goto done;
	}

	error = alifObject_vectorCallDict(exception, &msg, 1, kwargs);
	if (error != nullptr) {
		_alifErr_setObject(tstate, (AlifObject*)ALIF_TYPE(error), error);
		ALIF_DECREF(error);
	}

done:
	ALIF_DECREF(kwargs);
	return nullptr;
}

AlifObject* alifErr_setImportErrorSubclass(AlifObject* _exception, AlifObject* _msg,
	AlifObject* _name, AlifObject* _path) { // 1111
	return _alifErr_setImportErrorSubclassWithNameFrom(_exception, _msg, _name, _path, nullptr);
}


AlifObject* alifErr_setImportError(AlifObject* _msg,
	AlifObject* _name, AlifObject* _path) { // 1124
	return alifErr_setImportErrorSubclass(_alifExcImportError_, _msg, _name, _path);
}


static AlifObject* _alifErr_formatV(AlifThread* _thread, AlifObject* _exception,
	const char* _format, va_list _vargs) { // 1152
	AlifObject* string{};

	_alifErr_clear(_thread);

	string = alifUStr_fromFormatV(_format, _vargs);
	if (string != nullptr) {
		_alifErr_setObject(_thread, _exception, string);
		ALIF_DECREF(string);
	}
	return nullptr;
}



AlifObject* _alifErr_format(AlifThread* _thread, AlifObject* _exception,
	const char* _format, ...) { // 1179
	va_list vargs{};
	va_start(vargs, _format);
	_alifErr_formatV(_thread, _exception, _format, vargs);
	va_end(vargs);
	return nullptr;
}


AlifObject* alifErr_format(AlifObject* _exception,
	const char* _format, ...) { // 1191
	AlifThread* thread = _alifThread_get();
	va_list vargs{};
	va_start(vargs, _format);
	_alifErr_formatV(thread, _exception, _format, vargs);
	va_end(vargs);
	return nullptr;
}



AlifObject* alifErr_newException(const char* _name, AlifObject* _base,
	AlifObject* _dict) { // 1231
	AlifThread* thread = _alifThread_get();
	AlifObject* moduleName = nullptr;
	AlifObject* myDict = nullptr;
	AlifObject* bases = nullptr;
	AlifObject* result = nullptr;

	const char *dot = strrchr(_name, '.');
	if (dot == nullptr) {
		_alifErr_setString(thread, _alifExcSystemError_,
			"alifErr_newException: متغير الاسم يجب أن يكون وحدة.صنف");
		return nullptr;
	}
	if (_base == nullptr) {
		_base = _alifExcException_;
	}
	if (_dict == nullptr) {
		_dict = myDict = alifDict_new();
		if (_dict == nullptr)
			goto failure;
	}

	AlifIntT r; r = alifDict_contains(_dict, &ALIF_STR(__module__));
	if (r < 0) {
		goto failure;
	}
	if (r == 0) {
		moduleName = alifUStr_fromStringAndSize(_name,
			(AlifSizeT)(dot-_name));
		if (moduleName == nullptr)
			goto failure;
		if (alifDict_setItem(_dict, &ALIF_STR(__module__), moduleName) != 0)
			goto failure;
	}
	if (ALIFTUPLE_CHECK(_base)) {
		bases = ALIF_NEWREF(_base);
	} else {
		bases = alifTuple_pack(1, _base);
		if (bases == nullptr)
			goto failure;
	}
	/* Create a real class. */
	result = alifObject_callFunction((AlifObject*)&_alifTypeType_, "sOO",
		dot+1, bases, _dict);
failure:
	ALIF_XDECREF(bases);
	ALIF_XDECREF(myDict);
	ALIF_XDECREF(moduleName);
	return result;
}









static void alifErr_syntaxLocationObjectEx(AlifObject* _filename,
	AlifIntT _lineno, AlifIntT _colOffset, AlifIntT _endLineno, AlifIntT _endColOffset) { // 1721
	AlifThread* thread = _alifThread_get();

	/* add attributes for the line number and filename for the error */
	AlifObject *exc = _alifErr_getRaisedException(thread);
	/* XXX check that it is, indeed, a syntax error. It might not
	* be, though. */
	AlifObject *tmp = alifLong_fromLong(_lineno);
	if (tmp == nullptr) {
		_alifErr_clear(thread);
	}
	else {
		if (alifObject_setAttr(exc, &ALIF_ID(Lineno), tmp)) {
			_alifErr_clear(thread);
		}
		ALIF_DECREF(tmp);
	}
	tmp = nullptr;
	if (_colOffset >= 0) {
		tmp = alifLong_fromLong(_colOffset);
		if (tmp == nullptr) {
			_alifErr_clear(thread);
		}
	}
	if (alifObject_setAttr(exc, &ALIF_ID(Offset), tmp ? tmp : ALIF_NONE)) {
		_alifErr_clear(thread);
	}
	ALIF_XDECREF(tmp);

	tmp = nullptr;
	if (_endLineno >= 0) {
		tmp = alifLong_fromLong(_endLineno);
		if (tmp == nullptr) {
			_alifErr_clear(thread);
		}
	}
	if (alifObject_setAttr(exc, &ALIF_ID(EndLineno), tmp ? tmp : ALIF_NONE)) {
		_alifErr_clear(thread);
	}
	ALIF_XDECREF(tmp);

	tmp = nullptr;
	if (_endColOffset >= 0) {
		tmp = alifLong_fromLong(_endColOffset);
		if (tmp == nullptr) {
			_alifErr_clear(thread);
		}
	}
	if (alifObject_setAttr(exc, &ALIF_ID(EndOffset), tmp ? tmp : ALIF_NONE)) {
		_alifErr_clear(thread);
	}
	ALIF_XDECREF(tmp);

	tmp = nullptr;
	if (_filename != nullptr) {
		if (alifObject_setAttr(exc, &ALIF_ID(Filename), _filename)) {
			_alifErr_clear(thread);
		}

		tmp = alifErr_programTextObject(_filename, _lineno);
		if (tmp) {
			if (alifObject_setAttr(exc, &ALIF_ID(Text), tmp)) {
				_alifErr_clear(thread);
			}
			ALIF_DECREF(tmp);
		}
		else {
			_alifErr_clear(thread);
		}
	}
	if ((AlifObject *)ALIF_TYPE(exc) != _alifExcSyntaxError_) {
		AlifIntT rc = alifObject_hasAttrWithError(exc, &ALIF_ID(Msg));
		if (rc < 0) {
			_alifErr_clear(thread);
		}
		else if (!rc) {
			tmp = alifObject_str(exc);
			if (tmp) {
				if (alifObject_setAttr(exc, &ALIF_ID(Msg), tmp)) {
					_alifErr_clear(thread);
				}
				ALIF_DECREF(tmp);
			}
			else {
				_alifErr_clear(thread);
			}
		}

		rc = alifObject_hasAttrWithError(exc, &ALIF_ID(PrintFileAndLine));
		if (rc < 0) {
			_alifErr_clear(thread);
		}
		else if (!rc) {
			if (alifObject_setAttr(exc, &ALIF_ID(PrintFileAndLine), ALIF_NONE)) {
				_alifErr_clear(thread);
			}
		}
	}
	_alifErr_setRaisedException(thread, exc);
}









void alifErr_rangedSyntaxLocationObject(AlifObject* _filename, AlifIntT _lineno,
	AlifIntT _colOffset, AlifIntT _endLineno, AlifIntT _endColOffset) { // 1830
	alifErr_syntaxLocationObjectEx(_filename, _lineno, _colOffset, _endLineno, _endColOffset);
}


void _alifErr_raiseSyntaxError(AlifObject* _msg, AlifObject* _filename, AlifIntT _lineno, AlifIntT _colOffset,
	AlifIntT _endLineno, AlifIntT _endColOffset) { // 1856
	AlifObject* text = alifErr_programTextObject(_filename, _lineno);
	if (text == nullptr) {
		text = ALIF_NEWREF(ALIF_NONE);
	}
	AlifObject* args = alif_buildValue("O(OiiOii)", _msg, _filename,
		_lineno, _colOffset, text,
		_endLineno, _endColOffset);
	if (args == nullptr) {
		goto exit;
	}
	alifErr_setObject(_alifExcSyntaxError_, args);
exit:
	ALIF_DECREF(text);
	ALIF_XDECREF(args);
}


static AlifObject* err_programText(FILE* _fp, AlifIntT _lineno, const char* _encoding) { // 1905
	char linebuf[1000]{};
	AlifUSizeT line_size = 0;

	for (AlifIntT i = 0; i < _lineno; ) {
		line_size = 0;
		if (_alifUniversal_newLineFGetsWithSize(linebuf, sizeof(linebuf),
			_fp, nullptr, &line_size) == nullptr) {
			/* Error or EOF. */
			return nullptr;
		}
		if (i + 1 < _lineno
			and line_size == sizeof(linebuf) - 1
			and linebuf[sizeof(linebuf) - 2] != '\n') {
			continue;
		}
		i++;
	}

	const char* line = linebuf;
	/* Skip BOM. */
	if (_lineno == 1 and line_size >= 3 and memcmp(line, "\xef\xbb\xbf", 3) == 0) {
		line += 3;
		line_size -= 3;
	}
	AlifObject* res = alifUStr_decode(line, line_size, _encoding, "replace");
	if (res == nullptr) {
		alifErr_clear();
	}
	return res;
}

extern char* _alifTokenizer_findEncodingFilename(AlifIntT, AlifObject*); // 1964

AlifObject* _alifErr_programDecodedTextObject(AlifObject* filename, AlifIntT lineno,
	const char* encoding) { // 1966
	char* found_encoding = nullptr;
	if (filename == nullptr or lineno <= 0) {
		return nullptr;
	}

	FILE* fp = _alif_fOpenObj(filename, "r");
	if (fp == nullptr) {
		alifErr_clear();
		return nullptr;
	}
	if (encoding == nullptr) {
		AlifIntT fd = fileno(fp);
		found_encoding = _alifTokenizer_findEncodingFilename(fd, filename);
		encoding = found_encoding;
		if (encoding == nullptr) {
			alifErr_clear();
			encoding = "utf-8";
		}
		/* Reset position */
		if (lseek(fd, 0, SEEK_SET) == (off_t)-1) {
			fclose(fp);
			alifMem_dataFree(found_encoding);
			return nullptr;
		}
	}
	AlifObject* res = err_programText(fp, lineno, encoding);
	fclose(fp);
	alifMem_dataFree(found_encoding);
	return res;
}




AlifObject* alifErr_programTextObject(AlifObject* _filename, AlifIntT _lineno) { // 2000
	return _alifErr_programDecodedTextObject(_filename, _lineno, nullptr);
}
