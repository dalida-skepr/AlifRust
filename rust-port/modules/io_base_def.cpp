// تعريف قاعدة التبادل (IOBase) وخام (RawIOBase): الأنواع وجداول دوالها
// والأوصاف التي تُنادى من بقية الوحدة. المنطق كله في modules/src/io/base.rs.
//
// تحليل الوسائط يبقى في ++C (clinic/IOBase.cpp.h) حتى تبقى دلالة النداء
// مطابقة حرفًا بحرف لما كان في IOBase.cpp؛ الدوال هنا تمرّر النتيجة إلى رست.

#include "alif.h"

#include "AlifCore_Call.h"
#include "AlifCore_Long.h"
#include "AlifCore_Object.h"
#include "AlifCore_Errors.h"

#include <stddef.h>

#include "_IOModule.h"

extern "C" {

AlifObject* alifRustIO_ioBase_flush(AlifObject*);
AlifObject* alifRustIO_ioBase_close(AlifObject*);
AlifObject* alifRustIO_ioBase_seekable(AlifObject*);
AlifObject* alifRustIO_ioBase_readable(AlifObject*);
AlifObject* alifRustIO_ioBase_writable(AlifObject*);
AlifObject* alifRustIO_ioBase_readline(AlifObject*, int64_t);
AlifObject* alifRustIO_ioBase_enter(AlifObject*, AlifObject*);
AlifObject* alifRustIO_ioBase_exit(AlifObject*, AlifObject*);
AlifObject* alifRustIO_ioBase_checkClosed(AlifObject*, AlifObject*);
AlifObject* alifRustIO_ioBase_checkSeekable(void*, AlifObject*, AlifObject*);
AlifObject* alifRustIO_ioBase_checkReadable(void*, AlifObject*, AlifObject*);
AlifObject* alifRustIO_ioBase_checkWritable(void*, AlifObject*, AlifObject*);

}

#include "clinic/IOBase.cpp.h"

/* نفس تخطيط IOBase.cpp: تُحسب منه مواضع الحقول في جدول الأعضاء */
class IOBase {
public:
	ALIFOBJECT_HEAD;
	AlifObject* dict{};
	AlifObject* weakRefList{};
};

static AlifObject* _io_IOBase_flushImpl(AlifObject* self) {
	return alifRustIO_ioBase_flush(self);
}

static AlifObject* _io_IOBase_closeImpl(AlifObject* self) {
	return alifRustIO_ioBase_close(self);
}

static AlifObject* _io_IOBase_seekableImpl(AlifObject* self) {
	return alifRustIO_ioBase_seekable(self);
}

static AlifObject* _io_IOBase_readableImpl(AlifObject* self) {
	return alifRustIO_ioBase_readable(self);
}

static AlifObject* _io_IOBase_writableImpl(AlifObject* self) {
	return alifRustIO_ioBase_writable(self);
}

static AlifObject* _io_IOBase_readlineImpl(AlifObject* self, AlifSizeT limit) {
	return alifRustIO_ioBase_readline(self, (int64_t)limit);
}

static AlifObject* iobase_enter(AlifObject* self, AlifObject* args) {
	return alifRustIO_ioBase_enter(self, args);
}

static AlifObject* iobase_exit(AlifObject* self, AlifObject* args) {
	return alifRustIO_ioBase_exit(self, args);
}

AlifObject* _alifIOBase_checkClosed(AlifObject* self, AlifObject* args) {
	return alifRustIO_ioBase_checkClosed(self, args);
}

AlifObject* _alifIOBase_checkSeekable(AlifIOState* state,
	AlifObject* self, AlifObject* args) {
	return alifRustIO_ioBase_checkSeekable((void*)state, self, args);
}

AlifObject* _alifIOBase_checkReadable(AlifIOState* state,
	AlifObject* self, AlifObject* args) {
	return alifRustIO_ioBase_checkReadable((void*)state, self, args);
}

AlifObject* _alifIOBase_checkWritable(AlifIOState* state,
	AlifObject* self, AlifObject* args) {
	return alifRustIO_ioBase_checkWritable((void*)state, self, args);
}

static AlifIntT ioBase_traverse(IOBase* self, VisitProc visit, void* arg) {
	ALIF_VISIT(ALIF_TYPE(self));
	ALIF_VISIT(self->dict);
	return 0;
}

static AlifMethodDef _ioBaseMethods_[] = {
	_IO__IOBASE_FLUSH_METHODDEF
	_IO__IOBASE_CLOSE_METHODDEF

	_IO__IOBASE_SEEKABLE_METHODDEF
	_IO__IOBASE_READLINE_METHODDEF
	_IO__IOBASE_READABLE_METHODDEF
	_IO__IOBASE_WRITABLE_METHODDEF

	{"__ادخل__", iobase_enter, METHOD_NOARGS},
	{"__اخرج__", iobase_exit, METHOD_VARARGS},

	{nullptr, nullptr}
};

static AlifGetSetDef _ioBaseGetSet_[] = {
	{"__فهرس__", alifObject_genericGetDict, nullptr, nullptr},
	{nullptr},
};

static AlifMemberDef _ioBaseMembers_[] = {
	{"__weakListOffset__", ALIF_T_ALIFSIZET, offsetof(IOBase, weakRefList), ALIF_READONLY},
	{"__dictOffset__", ALIF_T_ALIFSIZET, offsetof(IOBase, dict), ALIF_READONLY},
	{nullptr},
};

static AlifTypeSlot _ioBaseSlots_[] = {
	{ALIF_TP_TRAVERSE, (void*)ioBase_traverse},
	{ALIF_TP_METHODS, _ioBaseMethods_},
	{ALIF_TP_MEMBERS, _ioBaseMembers_},
	{ALIF_TP_GETSET, _ioBaseGetSet_},
	{0, nullptr},
};

AlifTypeSpec _ioBaseSpec_ = {
	.name = "تبادل.قاعدة",
	.basicsize = sizeof(IOBase),
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE | ALIF_TPFLAGS_HAVE_GC |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _ioBaseSlots_,
};

static AlifMethodDef _rawIOBaseMethods_[] = {
	{nullptr, nullptr}
};

static AlifTypeSlot _rawIOBaseSlots_[] = {
	{ALIF_TP_METHODS, _rawIOBaseMethods_},
	{0, nullptr},
};

AlifTypeSpec _rawIOBaseSpec_ = {
	.name = "تبادل.خام",
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _rawIOBaseSlots_,
};
