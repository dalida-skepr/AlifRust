// تعريف نوع ملف الأوصاف (FileIO): التخطيط، ومواضع الحقول، وجداول الدوال،
// والوصف الذي ينشئ النوع. المنطق كله في modules/src/io/file.rs.
//
// الوصول إلى الحقول من رست يجري عبر دوال هنا لأن التخطيط (ومنها حقول بتّية)
// لا يُكرَّر في رست.

#include "alif.h"

#include "AlifCore_Call.h"
#include "AlifCore_FileUtils.h"
#include "AlifCore_Object.h"
#include "AlifCore_Errors.h"

#include <stddef.h>

#include "_IOModule.h"

class FileIO { // نفس ترتيب FileIO.cpp
public:
	ALIFOBJECT_HEAD{};
	AlifIntT fd{};
	AlifUIntT created : 1;
	AlifUIntT readable : 1;
	AlifUIntT writable : 1;
	AlifUIntT appending : 1;
	signed int seekable : 2;
	AlifUIntT closefd : 1;
	char finalizing{};
	class AlifStatStruct* statAtOpen{};
	AlifObject* weakRefList{};
	AlifObject* dict{};
};

#define ALIFFILEIO_CAST(_op) ALIF_CAST(FileIO*, (_op))

extern "C" {

AlifObject* alifRustIO_fileIO_close(AlifObject*, AlifObject*);
int alifRustIO_fileIO_init(AlifObject*, AlifObject*, const char*, int, AlifObject*);
AlifObject* alifRustIO_fileIO_new(AlifObject*, AlifObject*, AlifObject*);
AlifObject* alifRustIO_fileIO_fileno(AlifObject*);
AlifObject* alifRustIO_fileIO_readable(AlifObject*);
AlifObject* alifRustIO_fileIO_writable(AlifObject*);
AlifObject* alifRustIO_fileIO_seekable(AlifObject*);
AlifObject* alifRustIO_fileIO_readinto(AlifObject*, AlifObject*, void*, int64_t);
AlifObject* alifRustIO_fileIO_readall(AlifObject*);
AlifObject* alifRustIO_fileIO_write(AlifObject*, AlifObject*, const void*, int64_t);
AlifObject* alifRustIO_fileIO_isAtty(AlifObject*);
AlifObject* alifRustIO_fileIO_isAttyOpenOnly(AlifObject*, AlifObject*);
AlifObject* alifRustIO_fileIO_deallocWarn(AlifObject*, AlifObject*);
AlifObject* alifRustIO_fileIO_getClosed(AlifObject*);
AlifObject* alifRustIO_fileIO_getBlkSize(AlifObject*);
int alifRustIO_fileIO_closed(AlifObject*);

/* ---- الوصول إلى الحقول ---- */

int* alifRustC_fileIO_fd(AlifObject* _o) {
	return &ALIFFILEIO_CAST(_o)->fd;
}

int alifRustC_fileIO_flag(AlifObject* _o, int _which) {
	FileIO* self = ALIFFILEIO_CAST(_o);
	switch (_which) {
	case 0: return (int)self->created;
	case 1: return (int)self->readable;
	case 2: return (int)self->writable;
	case 3: return (int)self->appending;
	case 4: return (int)self->seekable;
	case 5: return (int)self->closefd;
	case 6: return (int)self->finalizing;
	}
	return 0;
}

void alifRustC_fileIO_setFlag(AlifObject* _o, int _which, int _value) {
	FileIO* self = ALIFFILEIO_CAST(_o);
	switch (_which) {
	case 0: self->created = _value ? 1 : 0; break;
	case 1: self->readable = _value ? 1 : 0; break;
	case 2: self->writable = _value ? 1 : 0; break;
	case 3: self->appending = _value ? 1 : 0; break;
	case 4: self->seekable = _value; break;
	case 5: self->closefd = _value ? 1 : 0; break;
	case 6: self->finalizing = (char)(_value ? 1 : 0); break;
	}
}

void** alifRustC_fileIO_stat(AlifObject* _o) {
	return (void**)&ALIFFILEIO_CAST(_o)->statAtOpen;
}

}

#include "clinic/FileIO.cpp.h"

static AlifObject* _ioFileIO_closeImpl(FileIO* self, AlifTypeObject* cls) {
	return alifRustIO_fileIO_close((AlifObject*)self, (AlifObject*)cls);
}

static AlifIntT _ioFileIO___init__Impl(FileIO* self, AlifObject* nameobj, const char* mode,
	AlifIntT closefd, AlifObject* opener) {
	return (AlifIntT)alifRustIO_fileIO_init((AlifObject*)self, nameobj, mode,
		(int)closefd, opener);
}

static AlifObject* fileio_new(AlifTypeObject* type, AlifObject* args, AlifObject* kwds) {
	return alifRustIO_fileIO_new((AlifObject*)type, args, kwds);
}

static AlifObject* _ioFileIO_filenoImpl(FileIO* self) {
	return alifRustIO_fileIO_fileno((AlifObject*)self);
}

static AlifObject* _ioFileIO_readableImpl(FileIO* self) {
	return alifRustIO_fileIO_readable((AlifObject*)self);
}

static AlifObject* _ioFileIO_writableImpl(FileIO* self) {
	return alifRustIO_fileIO_writable((AlifObject*)self);
}

static AlifObject* _ioFileIO_seekableImpl(FileIO* self) {
	return alifRustIO_fileIO_seekable((AlifObject*)self);
}

static AlifObject* _ioFileIO_readintoImpl(FileIO* self, AlifTypeObject* cls, AlifBuffer* buffer) {
	return alifRustIO_fileIO_readinto((AlifObject*)self, (AlifObject*)cls,
		buffer->buf, (int64_t)buffer->len);
}

static AlifObject* _ioFileIO_readallImpl(FileIO* self) {
	return alifRustIO_fileIO_readall((AlifObject*)self);
}

static AlifObject* _ioFileIO_writeImpl(FileIO* self, AlifTypeObject* cls, AlifBuffer* b) {
	return alifRustIO_fileIO_write((AlifObject*)self, (AlifObject*)cls,
		b->buf, (int64_t)b->len);
}

static AlifObject* _ioFileIO_isAttyImpl(FileIO* self) {
	return alifRustIO_fileIO_isAtty((AlifObject*)self);
}

static AlifObject* _ioFileIO_isAttyOpenOnly(AlifObject* op, AlifObject* ignored) {
	return alifRustIO_fileIO_isAttyOpenOnly(op, ignored);
}

static AlifObject* fileIO_deallocWarn(AlifObject* op, AlifObject* source) {
	return alifRustIO_fileIO_deallocWarn(op, source);
}

AlifIntT _alifFileIO_closed(AlifObject* self) {
	return (AlifIntT)alifRustIO_fileIO_closed(self);
}

static AlifIntT fileIO_traverse(AlifObject* op, VisitProc visit, void* arg) {
	FileIO* self = ALIFFILEIO_CAST(op);
	ALIF_VISIT(ALIF_TYPE(self));
	ALIF_VISIT(self->dict);
	return 0;
}

static AlifMethodDef _fileIOMethods_[] = {
	_IO_FILEIO_READALL_METHODDEF
	_IO_FILEIO_READINTO_METHODDEF
	_IO_FILEIO_WRITE_METHODDEF
	_IO_FILEIO_CLOSE_METHODDEF
	_IO_FILEIO_SEEKABLE_METHODDEF
	_IO_FILEIO_READABLE_METHODDEF
	_IO_FILEIO_WRITABLE_METHODDEF
	_IO_FILEIO_FILENO_METHODDEF
	_IO_FILEIO_ISATTY_METHODDEF
	{"_isAttyOpenOnly", _ioFileIO_isAttyOpenOnly, METHOD_NOARGS},
	{"_deallocWarn", fileIO_deallocWarn, METHOD_O},
	{nullptr, nullptr}
};

static AlifObject* fileIO_getClosed(AlifObject* op, void* closure) {
	return alifRustIO_fileIO_getClosed(op);
}

static AlifObject* fileIO_getBlkSize(AlifObject* op, void* closure) {
	return alifRustIO_fileIO_getBlkSize(op);
}

static AlifGetSetDef _fileIOGetSetList_[] = {
	{"Closed", fileIO_getClosed, nullptr, "True if the file is closed"},
	{"_blksize", fileIO_getBlkSize, nullptr, "Stat blksize if available"},
	{nullptr},
};

static AlifMemberDef _fileIOMembers_[] = {
	{"_finalizing", ALIF_T_BOOL, offsetof(FileIO, finalizing), 0},
	{"__weakListOffset__", ALIF_T_ALIFSIZET, offsetof(FileIO, weakRefList), ALIF_READONLY},
	{"__dictOffset__", ALIF_T_ALIFSIZET, offsetof(FileIO, dict), ALIF_READONLY},
	{nullptr}
};

static AlifTypeSlot _fileIOSlots_[] = {
	{ALIF_TP_TRAVERSE, (void*)fileIO_traverse},
	{ALIF_TP_METHODS, _fileIOMethods_},
	{ALIF_TP_MEMBERS, _fileIOMembers_},
	{ALIF_TP_GETSET, _fileIOGetSetList_},
	{ALIF_TP_INIT, (void*)_ioFileIO___init__},
	{ALIF_TP_NEW, (void*)fileio_new},
	{0, nullptr},
};

AlifTypeSpec _fileIOSpec_ = {
	.name = "تبادل.ملف",
	.basicsize = sizeof(FileIO),
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE | ALIF_TPFLAGS_HAVE_GC |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _fileIOSlots_,
};
