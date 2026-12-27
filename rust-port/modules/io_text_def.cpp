// تعريف أنواع النص: مفكك نهاية السطر المتزايد، وقاعدة النص، وغلاف النص.
// التخطيط ومواضع الحقول وجداول الدوال هنا؛ المنطق كله في modules/src/io/text.rs.

#include "alif.h"

#include "AlifCore_Call.h"
#include "AlifCore_Object.h"
#include "AlifCore_Errors.h"

#include <stddef.h>

#include "_IOModule.h"

typedef class NLDecoderObject NLDecoderObject;
typedef class TextIO TextIO;

class NLDecoderObject { // نفس ترتيب TextIO.cpp
public:
	ALIFOBJECT_HEAD;
	AlifObject* decoder{};
	AlifObject* errors{};
	AlifUIntT pendingcr : 1;
	AlifUIntT translate : 1;
	AlifUIntT seennl : 3;
};

typedef AlifObject* (*EncodeFuncT)(AlifObject*, AlifObject*);

class TextIO { // نفس ترتيب TextIO.cpp
public:
	ALIFOBJECT_HEAD{};
	AlifIntT ok{};
	AlifIntT detached{};
	AlifSizeT chunkSize{};
	AlifObject* buffer{};
	AlifObject* encoding{};
	AlifObject* encoder{};
	AlifObject* decoder{};
	AlifObject* readnl{};
	AlifObject* errors{};
	const char* writenl;
	char lineBuffering;
	char writeThrough;
	char readuniversal;
	char readtranslate;
	char writetranslate;
	char seekable;
	char hasRead1;
	char telling;
	char finalizing;
	EncodeFuncT encodeFunc{};
	char encodingStartOfStream{};
	AlifObject* decodedChars{};
	AlifSizeT decodedCharsUsed{};
	AlifObject* pendingBytes{};
	AlifSizeT pendingBytesCount{};
	AlifObject* snapshot{};
	double b2cratIO{};

	AlifObject* raw{};

	AlifObject* weakRefList{};
	AlifObject* dict{};

	AlifIOState* state{};
};

extern "C" {

/* ---- المنطق، من text.rs ---- */
AlifObject* alifRustIO_textIOBase_errorsGet(AlifObject*);
int alifRustIO_nlDecoder_init(AlifObject*, AlifObject*, int, AlifObject*);
AlifObject* alifRustIO_nlDecoder_reset(AlifObject*);
AlifObject* alifRustIO_nlDecoder_decode(AlifObject*, AlifObject*, int);
int alifRustIO_textIO_init(AlifObject*, AlifObject*, const char*, AlifObject*,
	const char*, int, int);
AlifObject* alifRustIO_textIO_write(AlifObject*, AlifObject*);
AlifObject* alifRustIO_textIO_read(AlifObject*, int64_t);
AlifObject* alifRustIO_textIO_readline(AlifObject*, int64_t);
AlifObject* alifRustIO_textIO_fileno(AlifObject*);
AlifObject* alifRustIO_textIO_flush(AlifObject*);
AlifObject* alifRustIO_textIO_close(AlifObject*);
AlifObject* alifRustIO_textIO_closedGet(AlifObject*);
AlifObject* alifRustIO_textIO_errorsGet(AlifObject*);

/* ---- حقول مفكك نهاية السطر ---- */
AlifObject** alifRustC_nlDecoder_decoder(AlifObject* _o) {
	return &((NLDecoderObject*)_o)->decoder;
}

AlifObject** alifRustC_nlDecoder_errors(AlifObject* _o) {
	return &((NLDecoderObject*)_o)->errors;
}

int alifRustC_nlDecoder_int(AlifObject* _o, int _which) {
	NLDecoderObject* self = (NLDecoderObject*)_o;
	switch (_which) {
	case 0: return (int)self->pendingcr;
	case 1: return (int)self->translate;
	case 2: return (int)self->seennl;
	}
	return 0;
}

void alifRustC_nlDecoder_setInt(AlifObject* _o, int _which, int _value) {
	NLDecoderObject* self = (NLDecoderObject*)_o;
	switch (_which) {
	case 0: self->pendingcr = _value ? 1 : 0; break;
	case 1: self->translate = _value ? 1 : 0; break;
	case 2: self->seennl = (AlifUIntT)(_value & 7); break;
	}
}

/* ---- حقول غلاف النص ---- */
static TextIO* text_cast(AlifObject* _o) {
	return (TextIO*)_o;
}

AlifObject** alifRustC_text_buffer(AlifObject* _o) { return &text_cast(_o)->buffer; }
AlifObject** alifRustC_text_encoding(AlifObject* _o) { return &text_cast(_o)->encoding; }
AlifObject** alifRustC_text_encoder(AlifObject* _o) { return &text_cast(_o)->encoder; }
AlifObject** alifRustC_text_decoder(AlifObject* _o) { return &text_cast(_o)->decoder; }
AlifObject** alifRustC_text_readnl(AlifObject* _o) { return &text_cast(_o)->readnl; }
AlifObject** alifRustC_text_errors(AlifObject* _o) { return &text_cast(_o)->errors; }
AlifObject** alifRustC_text_decodedChars(AlifObject* _o) { return &text_cast(_o)->decodedChars; }
AlifObject** alifRustC_text_pendingBytes(AlifObject* _o) { return &text_cast(_o)->pendingBytes; }
AlifObject** alifRustC_text_snapshot(AlifObject* _o) { return &text_cast(_o)->snapshot; }
AlifObject** alifRustC_text_raw(AlifObject* _o) { return &text_cast(_o)->raw; }

int alifRustC_text_int(AlifObject* _o, int _which) {
	TextIO* self = text_cast(_o);
	switch (_which) {
	case 0: return (int)self->ok;
	case 1: return (int)self->detached;
	case 2: return (int)self->lineBuffering;
	case 3: return (int)self->writeThrough;
	case 4: return (int)self->readuniversal;
	case 5: return (int)self->readtranslate;
	case 6: return (int)self->writetranslate;
	case 7: return (int)self->seekable;
	case 8: return (int)self->hasRead1;
	case 9: return (int)self->telling;
	case 10: return (int)self->finalizing;
	case 11: return (int)self->encodingStartOfStream;
	case 12: return self->encodeFunc != nullptr ? 1 : 0;
	}
	return 0;
}

void alifRustC_text_setInt(AlifObject* _o, int _which, int _value) {
	TextIO* self = text_cast(_o);
	switch (_which) {
	case 0: self->ok = _value; break;
	case 1: self->detached = _value; break;
	case 2: self->lineBuffering = (char)(_value ? 1 : 0); break;
	case 3: self->writeThrough = (char)(_value ? 1 : 0); break;
	case 4: self->readuniversal = (char)(_value ? 1 : 0); break;
	case 5: self->readtranslate = (char)(_value ? 1 : 0); break;
	case 6: self->writetranslate = (char)(_value ? 1 : 0); break;
	case 7: self->seekable = (char)(_value ? 1 : 0); break;
	case 8: self->hasRead1 = (char)(_value ? 1 : 0); break;
	case 9: self->telling = (char)(_value ? 1 : 0); break;
	case 10: self->finalizing = (char)(_value ? 1 : 0); break;
	case 11: self->encodingStartOfStream = (char)(_value ? 1 : 0); break;
	}
}

int64_t alifRustC_text_off(AlifObject* _o, int _which) {
	TextIO* self = text_cast(_o);
	switch (_which) {
	case 0: return (int64_t)self->chunkSize;
	case 1: return (int64_t)self->decodedCharsUsed;
	case 2: return (int64_t)self->pendingBytesCount;
	}
	return 0;
}

void alifRustC_text_setOff(AlifObject* _o, int _which, int64_t _value) {
	TextIO* self = text_cast(_o);
	switch (_which) {
	case 0: self->chunkSize = (AlifSizeT)_value; break;
	case 1: self->decodedCharsUsed = (AlifSizeT)_value; break;
	case 2: self->pendingBytesCount = (AlifSizeT)_value; break;
	}
}

double alifRustC_text_ratio(AlifObject* _o) {
	return text_cast(_o)->b2cratIO;
}

void alifRustC_text_setRatio(AlifObject* _o, double _v) {
	text_cast(_o)->b2cratIO = _v;
}

const char* alifRustC_text_writenl(AlifObject* _o) {
	return text_cast(_o)->writenl;
}

void alifRustC_text_setWritenl(AlifObject* _o, const char* _v) {
	text_cast(_o)->writenl = _v;
}

void* alifRustC_text_state(AlifObject* _o) {
	return (void*)text_cast(_o)->state;
}

void alifRustC_text_setState(AlifObject* _o, void* _state) {
	text_cast(_o)->state = (AlifIOState*)_state;
}

/* المرمِّز الوحيد المسجَّل هو utf-8، فالعلم يكفي لمعرفة أنه مضبوط */
void alifRustC_text_setEncodeFunc(AlifObject* _o, int _on) {
	text_cast(_o)->encodeFunc = _on ? (EncodeFuncT)1 : nullptr;
}

}

#include "clinic/TextIO.cpp.h"

static AlifObject* _io_TextIOBase_errorsGetImpl(AlifObject* self) {
	return alifRustIO_textIOBase_errorsGet(self);
}

static AlifIntT _ioIncrementalNewlineDecoder___init__Impl(NLDecoderObject* self,
	AlifObject* decoder, AlifIntT translate, AlifObject* errors) {
	return (AlifIntT)alifRustIO_nlDecoder_init((AlifObject*)self, decoder,
		(int)translate, errors);
}

static AlifObject* _ioIncrementalNewlineDecoder_resetImpl(NLDecoderObject* self) {
	return alifRustIO_nlDecoder_reset((AlifObject*)self);
}

static AlifIntT _ioTextIOWrapper___init__Impl(TextIO* self, AlifObject* buffer,
	const char* encoding, AlifObject* errors, const char* newline,
	AlifIntT line_buffering, AlifIntT write_through) {
	return (AlifIntT)alifRustIO_textIO_init((AlifObject*)self, buffer, encoding,
		errors, newline, (int)line_buffering, (int)write_through);
}

static AlifObject* _ioTextIOWrapper_writeImpl(TextIO* self, AlifObject* text) {
	return alifRustIO_textIO_write((AlifObject*)self, text);
}

static AlifObject* _ioTextIOWrapper_readImpl(TextIO* self, AlifSizeT n) {
	return alifRustIO_textIO_read((AlifObject*)self, (int64_t)n);
}

static AlifObject* _ioTextIOWrapper_readlineImpl(TextIO* self, AlifSizeT size) {
	return alifRustIO_textIO_readline((AlifObject*)self, (int64_t)size);
}

static AlifObject* _ioTextIOWrapper_filenoImpl(TextIO* self) {
	return alifRustIO_textIO_fileno((AlifObject*)self);
}

static AlifObject* _ioTextIOWrapper_flushImpl(TextIO* self) {
	return alifRustIO_textIO_flush((AlifObject*)self);
}

static AlifObject* _ioTextIOWrapper_closeImpl(TextIO* self) {
	return alifRustIO_textIO_close((AlifObject*)self);
}

static AlifObject* _ioTextIOWrapper_closedGetImpl(TextIO* self) {
	return alifRustIO_textIO_closedGet((AlifObject*)self);
}

static AlifObject* _ioTextIOWrapper_errorsGetImpl(TextIO* self) {
	return alifRustIO_textIO_errorsGet((AlifObject*)self);
}

static AlifIntT textIOWrapper_traverse(TextIO* self, VisitProc visit, void* arg) {
	ALIF_VISIT(ALIF_TYPE(self));
	ALIF_VISIT(self->buffer);
	ALIF_VISIT(self->encoding);
	ALIF_VISIT(self->encoder);
	ALIF_VISIT(self->decoder);
	ALIF_VISIT(self->readnl);
	ALIF_VISIT(self->decodedChars);
	ALIF_VISIT(self->pendingBytes);
	ALIF_VISIT(self->snapshot);
	ALIF_VISIT(self->errors);
	ALIF_VISIT(self->raw);
	ALIF_VISIT(self->dict);
	return 0;
}

static AlifMethodDef _textIOBaseMethods_[] = {
	{nullptr, nullptr}
};

static AlifGetSetDef _textIOBaseGetSet_[] = {
	_IO__TEXTIOBASE_ERRORS_GETSETDEF
	{nullptr}
};

static AlifTypeSlot _textIOBaseSlots_[] = {
	{ALIF_TP_METHODS, _textIOBaseMethods_},
	{ALIF_TP_GETSET, _textIOBaseGetSet_},
	{0, nullptr},
};

AlifTypeSpec _textIOBaseSpec_ = {
	.name = "تبادل.قاعدة_نص",
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _textIOBaseSlots_,
};

static AlifMethodDef _incrementalNewlineDecoderMethods_[] = {
	_IO_INCREMENTALNEWLINEDECODER_RESET_METHODDEF,
	{nullptr}
};

static AlifTypeSlot _nlDecoderSlots_[] = {
	{ALIF_TP_METHODS, _incrementalNewlineDecoderMethods_},
	{ALIF_TP_INIT, (void*)_ioIncrementalNewlineDecoder___init__},
	{0, nullptr},
};

AlifTypeSpec _nlDecoderSpec_ = {
	.name = "تبادل.فك_ترميز_السطر_المتزايد",
	.basicsize = sizeof(NLDecoderObject),
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE | ALIF_TPFLAGS_HAVE_GC |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _nlDecoderSlots_,
};

static AlifMethodDef _textIOWrapperMethods_[] = {
	_IO_TEXTIOWRAPPER_WRITE_METHODDEF
	_IO_TEXTIOWRAPPER_READ_METHODDEF
	_IO_TEXTIOWRAPPER_READLINE_METHODDEF
	_IO_TEXTIOWRAPPER_FLUSH_METHODDEF
	_IO_TEXTIOWRAPPER_CLOSE_METHODDEF

	_IO_TEXTIOWRAPPER_FILENO_METHODDEF

	{nullptr, nullptr}
};

static AlifMemberDef _textIOWrapperMembers_[] = {
	{"Encoding", ALIF_T_OBJECT, offsetof(TextIO, encoding), ALIF_READONLY},
	{"Buffer", ALIF_T_OBJECT, offsetof(TextIO, buffer), ALIF_READONLY},
	{"LineBuffering", ALIF_T_BOOL, offsetof(TextIO, lineBuffering), ALIF_READONLY},
	{"__weakListOffset__", ALIF_T_ALIFSIZET, offsetof(TextIO, weakRefList), ALIF_READONLY},
	{"__dictOffset__", ALIF_T_ALIFSIZET, offsetof(TextIO, dict), ALIF_READONLY},
	{nullptr}
};

static AlifGetSetDef _textIOWrapperGetSet_[] = {
	_IO_TEXTIOWRAPPER_ERRORS_GETSETDEF
	{nullptr}
};

AlifTypeSlot _textIOWrapperSlots_[] = {
	{ALIF_TP_TRAVERSE, (void*)textIOWrapper_traverse},
	{ALIF_TP_METHODS, _textIOWrapperMethods_},
	{ALIF_TP_MEMBERS, _textIOWrapperMembers_},
	{ALIF_TP_GETSET, _textIOWrapperGetSet_},
	{ALIF_TP_INIT, (void*)_ioTextIOWrapper___init__},
	{0, nullptr},
};

AlifTypeSpec _textIOWrapperSpec_ = {
	.name = "تبادل.غلاف_النص",
	.basicsize = sizeof(TextIO),
	.flags = (ALIF_TPFLAGS_DEFAULT | ALIF_TPFLAGS_BASETYPE | ALIF_TPFLAGS_HAVE_GC |
			  ALIF_TPFLAGS_IMMUTABLETYPE),
	.slots = _textIOWrapperSlots_,
};
