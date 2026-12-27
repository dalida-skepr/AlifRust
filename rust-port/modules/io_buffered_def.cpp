// تعريف أنواع المخزن (BufferedIOBase والقارئ والكاتب والعشوائي): التخطيط،
// ومواضع الحقول، وجداول الدوال. المنطق كله في modules/src/io/buffered.rs.
//
// `_alifIO_trapEintr` انتقل تعريفه إلى رست (alifRustIO_trapEintr) وبقي هنا
// غلاف بالاسم القديم لأن IOBase وTextIO يناديانه.

#include "alif.h"

#include "AlifCore_Call.h"
#include "AlifCore_Object.h"
#include "AlifCore_Errors.h"
#include "AlifCore_LifeCycle.h"

#include <stddef.h>

#include "_IOModule.h"

class Buffered { // نفس ترتيب BufferedIO.cpp
public:
	ALIFOBJECT_HEAD;
	AlifObject* raw{};
	AlifIntT ok{};
	AlifIntT detached{};
	AlifIntT readable{};
	AlifIntT writable{};
	char finalizing{};
	AlifIntT fastClosedChecks{};
	AlifOffT absPos{};
	char* buffer{};
	AlifOffT pos{};
	AlifOffT rawPos{};
	AlifOffT readEnd{};
	AlifOffT writePos{};
	AlifOffT writeEnd{};
	AlifThreadTypeLock lock{};
	volatile unsigned long owner{};
	AlifSizeT bufferSize{};
	AlifSizeT bufferMask{};
	AlifObject* dict{};
	AlifObject* weakRefList{};
};

#define ALIFBUFFERED_CAST(_op) ALIF_CAST(Buffered*, (_op))

extern "C" {

AlifObject* alifRustIO_bufferedIOBase_read1(AlifObject*, AlifObject*, int);
AlifObject* alifRustIO_buffered_deallocWarn(AlifObject*, AlifObject*);
AlifObject* alifRustIO_buffered_simpleFlush(AlifObject*);
AlifObject* alifRustIO_buffered_closedGet(AlifObject*);
AlifObject* alifRustIO_buffered_close(AlifObject*);
AlifObject* alifRustIO_buffered_seekable(AlifObject*);
AlifObject* alifRustIO_buffered_readable(AlifObject*);
AlifObject* alifRustIO_buffered_writable(AlifObject*);
AlifObject* alifRustIO_buffered_fileno(AlifObject*);
AlifObject* alifRustIO_buffered_flush(AlifObject*);
AlifObject* alifRustIO_buffered_read(AlifObject*, int64_t);
AlifObject* alifRustIO_buffered_read1(AlifObject*, int64_t);
AlifObject* alifRustIO_bufferedWriter_flushUnlocked(AlifObject*);
AlifObject* alifRustIO_bufferedWriter_write(AlifObject*, const void*, int64_t);
int alifRustIO_bufferedReader_init(AlifObject*, AlifObject*, int64_t);
int alifRustIO_bufferedWriter_init(AlifObject*, AlifObject*, int64_t);
int alifRustIO_bufferedRandom_init(AlifObject*, AlifObject*, int64_t);
int alifRustIO_trapEintr(void);

/* ---- الوصول إلى الحقول ---- */

AlifObject** alifRustC_buffered_raw(AlifObject* _o) {
	return &ALIFBUFFERED_CAST(_o)->raw;
}

int alifRustC_buffered_int(AlifObject* _o, int _which) {
	Buffered* self = ALIFBUFFERED_CAST(_o);
	switch (_which) {
	case 0: return (int)self->ok;
	case 1: return (int)self->detached;
	case 2: return (int)self->readable;
	case 3: return (int)self->writable;
	case 4: return (int)self->finalizing;
	case 5: return (int)self->fastClosedChecks;
	}
	return 0;
}

void alifRustC_buffered_setInt(AlifObject* _o, int _which, int _value) {
	Buffered* self = ALIFBUFFERED_CAST(_o);
	switch (_which) {
	case 0: self->ok = _value; break;
	case 1: self->detached = _value; break;
	case 2: self->readable = _value; break;
	case 3: self->writable = _value; break;
	case 4: self->finalizing = (char)(_value ? 1 : 0); break;
	case 5: self->fastClosedChecks = _value; break;
	}
}

int64_t alifRustC_buffered_off(AlifObject* _o, int _which) {
	Buffered* self = ALIFBUFFERED_CAST(_o);
	switch (_which) {
	case 0: return (int64_t)self->absPos;
	case 1: return (int64_t)self->pos;
	case 2: return (int64_t)self->rawPos;
	case 3: return (int64_t)self->readEnd;
	case 4: return (int64_t)self->writePos;
	case 5: return (int64_t)self->writeEnd;
	case 6: return (int64_t)self->bufferSize;
	case 7: return (int64_t)self->bufferMask;
	}
	return 0;
}

void alifRustC_buffered_setOff(AlifObject* _o, int _which, int64_t _value) {
	Buffered* self = ALIFBUFFERED_CAST(_o);
	switch (_which) {
	case 0: self->absPos = (AlifOffT)_value; break;
	case 1: self->pos = (AlifOffT)_value; break;
	case 2: self->rawPos = (AlifOffT)_value; break;
	case 3: self->readEnd = (AlifOffT)_value; break;
	case 4: self->writePos = (AlifOffT)_value; break;
	case 5: self->writeEnd = (AlifOffT)_value; break;
	case 6: self->bufferSize = (AlifSizeT)_value; break;
	case 7: self->bufferMask = (AlifSizeT)_value; break;
	}
}

char** alifRustC_buffered_buffer(AlifObject* _o) {
	return &ALIFBUFFERED_CAST(_o)->buffer;
}

/* القفل: يُحجز في _buffered_init ويُحرَّر مع الكائن. كل مسارات القفل الأخرى
   معلَّقة في ++C، فلا حاجة إلى acquire/release من رست. */

void* alifRustC_buffered_allocLock(void) {
	return alifThread_allocateLock();
}

void alifRustC_buffered_setLock(AlifObject* _o, void* _lock) {
	Buffered* self = ALIFBUFFERED_CAST(_o);
	if (self->lock) {
		alifThread_freeLock(self->lock);
	}
	self->lock = (AlifThreadTypeLock)_lock;
}

void alifRustC_buffered_setOwner(AlifObject* _o, uint64_t _owner) {
	ALIFBUFFERED_CAST(_o)->owner = (unsigned long)_owner;
}

/* ---- الذاكرة ---- */

void* alifRustC_memAlloc(int64_t _size) {
	return alifMem_dataAlloc((AlifUSizeT)_size);
}

void alifRustC_memFree(void* _p) {
	alifMem_dataFree(_p);
}

}

AlifIntT _alifIO_trapEintr(void) {
	return (AlifIntT)alifRustIO_trapEintr();
}

#include "clinic/BufferedIO.cpp.h"

static AlifObject* _io_BufferedIOBase_read1Impl(AlifObject* self, AlifTypeObject* cls,
	AlifIntT size) {
	return alifRustIO_bufferedIOBase_read1(self, (AlifObject*)cls, (int)size);
}

static AlifObject* _io_Buffered_simpleFlushImpl(Buffered* self) {
	return alifRustIO_buffered_simpleFlush((AlifObject*)self);
}

static AlifObject* _io_Buffered_closedGetImpl(Buffered* self) {
	return alifRustIO_buffered_closedGet((AlifObject*)self);
}

static AlifObject* _io_Buffered_closeImpl(Buffered* self) {
	return alifRustIO_buffered_close((AlifObject*)self);
}

static AlifObject* _io_Buffered_seekableImpl(Buffered* self) {
	return alifRustIO_buffered_seekable((AlifObject*)self);
}

static AlifObject* _io_Buffered_readableImpl(Buffered* self) {
	return alifRustIO_buffered_readable((AlifObject*)self);
}

static AlifObject* _io_Buffered_writableImpl(Buffered* self) {
	return alifRustIO_buffered_writable((AlifObject*)self);
}

static AlifObject* _io_Buffered_filenoImpl(Buffered* self) {
	return alifRustIO_buffered_fileno((AlifObject*)self);
}

static AlifObject* _io_Buffered_flushImpl(Buffered* self) {
	return alifRustIO_buffered_flush((AlifObject*)self);
}

static AlifObject* _io_Buffered_readImpl(Buffered* self, AlifSizeT n) {
	return alifRustIO_buffered_read((AlifObject*)self, (int64_t)n);
}

static AlifObject* _io_Buffered_read1Impl(Buffered* self, AlifSizeT n) {
	return alifRustIO_buffered_read1((AlifObject*)self, (int64_t)n);
}

static AlifIntT _ioBufferedReader___init__Impl(Buffered* self, AlifObject* raw,
	AlifSizeT buffer_size) {
	return (AlifIntT)alifRustIO_bufferedReader_init((AlifObject*)self, raw, (int64_t)buffer_size);
}

static AlifIntT _ioBufferedWriter___init__Impl(Buffered* self, AlifObject* raw,
	AlifSizeT buffer_size) {
	return (AlifIntT)alifRustIO_bufferedWriter_init((AlifObject*)self, raw, (int64_t)buffer_size);
}

static AlifIntT _ioBufferedRandom___init__Impl(Buffered* self, AlifObject* raw,
	AlifSizeT buffer_size) {
	return (AlifIntT)alifRustIO_bufferedRandom_init((AlifObject*)self, raw, (int64_t)buffer_size);
}

static AlifObject* _ioBufferedWriter_writeImpl(Buffered* self, AlifBuffer* buffer) {
	return alifRustIO_bufferedWriter_write((AlifObject*)self, buffer->buf, (int64_t)buffer->len);
}

static AlifIntT buffered_traverse(Buffered* self, VisitProc visit, void* arg) {
	ALIF_VISIT(ALIF_TYPE(self));
	ALIF_VISIT(self->raw);
	ALIF_VISIT(self->dict);
	return 0;
}

static AlifMethodDef _bufferedIOBaseMethods_[] = {
	_IO__BUFFEREDIOBASE_READ1_METHODDEF
	{nullptr, nullptr}
};

static AlifTypeSlot _bufferedIOBaseSlots_[] = {
	{ALIF_TP_METHODS, _bufferedIOBaseMethods_},
	{0, nullptr},
};

AlifTypeSpec _bufferedIOBaseSpec_ = {
	.name = "تبادل.قاعدة_مخزن",
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _bufferedIOBaseSlots_,
};

static AlifMethodDef _bufferedReaderMethods_[] = {
	_IO__BUFFERED_SIMPLE_FLUSH_METHODDEF
	_IO__BUFFERED_CLOSE_METHODDEF
	_IO__BUFFERED_SEEKABLE_METHODDEF
	_IO__BUFFERED_READABLE_METHODDEF
	_IO__BUFFERED_FILENO_METHODDEF

	_IO__BUFFERED_READ_METHODDEF
	_IO__BUFFERED_READ1_METHODDEF
	{nullptr, nullptr}
};

static AlifMemberDef _bufferedReaderMembers_[] = {
	{"raw", ALIF_T_OBJECT, offsetof(Buffered, raw), ALIF_READONLY},
	{"_finalizing", ALIF_T_BOOL, offsetof(Buffered, finalizing), 0},
	{"__weakListOffset__", ALIF_T_ALIFSIZET, offsetof(Buffered, weakRefList), ALIF_READONLY},
	{"__dictOffset__", ALIF_T_ALIFSIZET, offsetof(Buffered, dict), ALIF_READONLY},
	{nullptr}
};

static AlifGetSetDef _bufferedReaderGetSet_[] = {
	_IO__BUFFERED_CLOSED_GETSETDEF
	{nullptr}
};

static AlifTypeSlot _bufferedReaderSlots_[] = {
	{ALIF_TP_TRAVERSE, (void*)buffered_traverse},
	{ALIF_TP_METHODS, _bufferedReaderMethods_},
	{ALIF_TP_MEMBERS, _bufferedReaderMembers_},
	{ALIF_TP_GETSET, _bufferedReaderGetSet_},
	{ALIF_TP_INIT, (void*)_ioBufferedReader___init__},
	{0, nullptr},
};

AlifTypeSpec _bufferedReaderSpec_ = {
	.name = "تبادل.قارئ_مخزن",
	.basicsize = sizeof(Buffered),
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE | ALIF_TPFLAGS_HAVE_GC |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _bufferedReaderSlots_,
};

static AlifMethodDef _bufferedWriterMethods_[] = {
	_IO__BUFFERED_SEEKABLE_METHODDEF
	_IO__BUFFERED_WRITABLE_METHODDEF
	_IO__BUFFERED_FILENO_METHODDEF

	_IO_BUFFEREDWRITER_WRITE_METHODDEF
	_IO__BUFFERED_FLUSH_METHODDEF

	{nullptr, nullptr}
};

static AlifMemberDef _bufferedWriterMembers_[] = {
	{"raw", ALIF_T_OBJECT, offsetof(Buffered, raw), ALIF_READONLY},
	{"_finalizing", ALIF_T_BOOL, offsetof(Buffered, finalizing), 0},
	{"__weakListOffset__", ALIF_T_ALIFSIZET, offsetof(Buffered, weakRefList), ALIF_READONLY},
	{"__dictOffset__", ALIF_T_ALIFSIZET, offsetof(Buffered, dict), ALIF_READONLY},
	{nullptr}
};

static AlifGetSetDef _bufferedWriterGetSet_[] = {
	_IO__BUFFERED_CLOSED_GETSETDEF
	{nullptr}
};

static AlifTypeSlot _bufferedWriterSlots_[] = {
	{ALIF_TP_TRAVERSE, (void*)buffered_traverse},
	{ALIF_TP_METHODS, _bufferedWriterMethods_},
	{ALIF_TP_MEMBERS, _bufferedWriterMembers_},
	{ALIF_TP_GETSET, _bufferedWriterGetSet_},
	{ALIF_TP_INIT, (void*)_ioBufferedWriter___init__},
	{0, nullptr},
};

AlifTypeSpec _bufferedWriterSpec_ = {
	.name = "تبادل.كاتب_مخزن",
	.basicsize = sizeof(Buffered),
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE | ALIF_TPFLAGS_HAVE_GC |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _bufferedWriterSlots_,
};

static AlifMethodDef _bufferedRandomMethods_[] = {
	_IO__BUFFERED_CLOSE_METHODDEF
	_IO__BUFFERED_SEEKABLE_METHODDEF
	_IO__BUFFERED_READABLE_METHODDEF
	_IO__BUFFERED_WRITABLE_METHODDEF
	_IO__BUFFERED_FILENO_METHODDEF

	_IO__BUFFERED_FLUSH_METHODDEF

	_IO__BUFFERED_READ_METHODDEF
	_IO__BUFFERED_READ1_METHODDEF
	_IO_BUFFEREDWRITER_WRITE_METHODDEF

	{nullptr, nullptr}
};

static AlifMemberDef _bufferedRandomMembers_[] = {
	{"raw", ALIF_T_OBJECT, offsetof(Buffered, raw), ALIF_READONLY},
	{"_finalizing", ALIF_T_BOOL, offsetof(Buffered, finalizing), 0},
	{"__weakListOffset__", ALIF_T_ALIFSIZET, offsetof(Buffered, weakRefList), ALIF_READONLY},
	{"__dictOffset__", ALIF_T_ALIFSIZET, offsetof(Buffered, dict), ALIF_READONLY},
	{nullptr}
};

static AlifGetSetDef _bufferedRandomGetSet_[] = {
	_IO__BUFFERED_CLOSED_GETSETDEF
	{nullptr}
};

static AlifTypeSlot _bufferedRandomSlots_[] = {
	{ALIF_TP_TRAVERSE, (void*)buffered_traverse},
	{ALIF_TP_METHODS, _bufferedRandomMethods_},
	{ALIF_TP_MEMBERS, _bufferedRandomMembers_},
	{ALIF_TP_GETSET, _bufferedRandomGetSet_},
	{ALIF_TP_INIT, (void*)_ioBufferedRandom___init__},
	{0, nullptr},
};

AlifTypeSpec _bufferedRandomSpec_ = {
	.name = "تبادل.عشوائي_مخزن",
	.basicsize = sizeof(Buffered),
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE | ALIF_TPFLAGS_HAVE_GC |
		ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _bufferedRandomSlots_,
};
