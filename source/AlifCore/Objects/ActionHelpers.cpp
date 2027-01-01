#include "alif.h"


#include "AlifParserEngine.h"
#include "StringParser.h"
#include "AlifCore_State.h"


// جسور prs-13: عملية واحدة لكل جسر، والقرار في رست.
extern "C" void* alifRustP_internFromString(const char* s) {
	return (void*)alifUStr_internFromString(s);
}
extern "C" void* alifRustP_newIdentifierSeq(long long size, void* astMem) {
	return (void*)alifNew_identifierSeq((AlifSizeT)size, (AlifASTMem*)astMem);
}


// تصريحات مسبقة: الدوال الساكنة معرَّفة أسفل الملف.
static AlifIntT make_posOnlyArgs(AlifParser*, ASDLArgSeq*, SlashWithDefault*, ASDLArgSeq**);
static AlifIntT make_posArgs(AlifParser*, ASDLArgSeq*, ASDLSeq*, ASDLArgSeq**);
static AlifIntT make_posDefaults(AlifParser*, SlashWithDefault*, ASDLSeq*, ASDLExprSeq**);
static AlifIntT make_kwArgs(AlifParser*, StarEtc*, ASDLArgSeq**, ASDLExprSeq**);

// جسور prs-14: كل جسر عملية واحدة؛ القرار (الترتيب، فحص كل خطوة، اختيار
// varArg/kwArg، وبناء العقدة) في رست.
extern "C" void* alifRustP_newArgSeq(long long size, void* astMem) {
	return (void*)alifNew_argSeq((AlifSizeT)size, (AlifASTMem*)astMem);
}
extern "C" void* alifRustAST_arguments(void* a0, void* a1, void* a2, void* a3, void* a4,
	void* a5, void* a6, void* a7) {
	return (void*)alifAST_arguments((ASDLArgSeq*)a0, (ASDLArgSeq*)a1, (ArgTy)a2,
		(ASDLArgSeq*)a3, (ASDLExprSeq*)a4, (Arg*)a5, (ASDLExprSeq*)a6, (AlifASTMem*)a7);
}
extern "C" int alifRustP_makePosOnlyArgs(AlifParser* p, void* a1, void* a2, void** out) {
	return make_posOnlyArgs(p, (ASDLArgSeq*)a1, (SlashWithDefault*)a2, (ASDLArgSeq**)out);
}
extern "C" int alifRustP_makePosArgs(AlifParser* p, void* a1, void* a2, void** out) {
	return make_posArgs(p, (ASDLArgSeq*)a1, (ASDLSeq*)a2, (ASDLArgSeq**)out);
}
extern "C" int alifRustP_makePosDefaults(AlifParser* p, void* a1, void* a2, void** out) {
	return make_posDefaults(p, (SlashWithDefault*)a1, (ASDLSeq*)a2, (ASDLExprSeq**)out);
}
extern "C" int alifRustP_makeKwArgs(AlifParser* p, void* a1, void** out1, void** out2) {
	return make_kwArgs(p, (StarEtc*)a1, (ASDLArgSeq**)out1, (ASDLExprSeq**)out2);
}

void* alifParserEngine_dummyName(AlifParser* p, ...) { // 8
	return &_alifRuntime_.parser.dummyName;
}

// الجسم في رست (`alifRustParser_singletonSeq`). حُذف في prs-12.
extern "C" void* alifRustParser_singletonSeq(AlifParser*, void*);

ASDLSeq* alifParserEngine_singletonSeq(AlifParser* _p, void* _a) { // 15
	return (ASDLSeq*)alifRustParser_singletonSeq(_p, _a);
}

// الجسم في رست (`alifRustParser_seqInsertInFront`). حُذف في prs-12.
extern "C" void* alifRustParser_seqInsertInFront(AlifParser*, void*, void*);

ASDLSeq* alifParserEngine_seqInsertInFront(AlifParser* _p,
	void* _a, ASDLSeq* _seq) { // 28
	return (ASDLSeq*)alifRustParser_seqInsertInFront(_p, _a, (void*)_seq);
}

// الجسمان في رست (`alifRustParser_seqFlatten`، `rust-port/parser/src/actions.rs`). حُذفا في prs-08.
// الباب: `statements_rule` في `AlifParser.cpp:15148` - كل كتلة عبارات.
extern "C" void* alifRustParser_seqFlatten(AlifParser*, void*);

ASDLSeq* alifParserEngine_seqFlatten(AlifParser* _p, ASDLSeq* _seqs) { // 81
	return (ASDLSeq*)alifRustParser_seqFlatten(_p, (void*)_seqs);
}

// جسور `joinNamesWithDot` (prs-11): أربع عمليات منفصلة، القرار في رست.
extern "C" void* alifRustP_ustrFromFormat2(void* a, void* b) {
	return (void*)alifUStr_fromFormat("%U.%U", (AlifObject*)a, (AlifObject*)b);
}
extern "C" void* alifRustP_internImmortal(void* s) {
	AlifObject* o = (AlifObject*)s;
	AlifInterpreter* interp = _alifInterpreter_get();
	_alifUStr_internImmortal(interp, &o);
	return (void*)o;
}
extern "C" int alifRustP_listAddAlifObj(void* astMem, void* o) {
	return (alifASTMem_listAddAlifObj((AlifASTMem*)astMem, (AlifObject*)o) < 0) ? -1 : 0;
}

// Creates a new name like first_name.second_name
// الجسم في رست (`alifRustParser_joinNamesWithDot`، `rust-port/parser/src/actions.rs`). حُذف في prs-11.
// الباب: `من "وحدة" استورد ا.ب` - `AlifParser.cpp:10462`.
extern "C" void* alifRustParser_joinNamesWithDot(AlifParser*, void*, void*);

ExprTy alifParserEngine_joinNamesWithDot(AlifParser* _p,
	ExprTy _firstName, ExprTy _secondName) { // 118
	return (ExprTy)alifRustParser_joinNamesWithDot(_p, (void*)_firstName, (void*)_secondName);
}

// الجسم في رست (`alifRustParser_seqCountDots`، `rust-port/parser/src/actions.rs`). حُذف في prs-09.
// الباب: `من "وحدة" استورد ا.ب` - `AlifParser.cpp:11218`.
extern "C" int alifRustParser_seqCountDots(void*);

AlifIntT alifParserEngine_seqCountDots(ASDLSeq* _seq) { // 138
	return alifRustParser_seqCountDots((void*)_seq);
}

// الجسم في رست (`alifRustParser_aliasForStar`). حُذف في prs-13.
extern "C" void* alifRustParser_aliasForStar(AlifParser*, int, int, int, int, void*);

AliasTy alifParserEngine_aliasForStar(AlifParser* _p,
	AlifIntT _lineNo, AlifIntT _colOffset, AlifIntT _endLineNo,
	AlifIntT _endColOffset, AlifASTMem* _astMem) { // 160

	return (AliasTy)alifRustParser_aliasForStar(_p, _lineNo, _colOffset, _endLineNo, _endColOffset, (void*)_astMem);
}

// الجسم في رست (`alifRustParser_mapNamesToIds`). حُذف في prs-13.
extern "C" void* alifRustParser_mapNamesToIds(AlifParser*, void*);

ASDLIdentifierSeq* alifParserEngine_mapNamesToIds(AlifParser* _p,
	ASDLExprSeq* _seq) { // 175

	return (ASDLIdentifierSeq*)alifRustParser_mapNamesToIds(_p, (void*)_seq);
}

// الجسم في رست (`alifRustParser_compExprPair`). حُذف في prs-12.
extern "C" void* alifRustParser_compExprPair(AlifParser*, int, void*);

CompExprPair* alifParserEngine_compExprPair(AlifParser* _p, CmpOp_ _cmpOp, ExprTy _expr) { // 193

	return (CompExprPair*)alifRustParser_compExprPair(_p, (int)_cmpOp, (void*)_expr);
}

// الجسم في رست (`alifRustParser_getCmpOps`، `rust-port/parser/src/lib.rs`).
// حُذف جسم ++C في prs-01: القاعدة تجمع الأزواج، واستخراج العوامل صار رستيًا.
extern "C" void* alifRustParser_getCmpOps(AlifParser*, void*);

ASDLIntSeq* alifParserEngine_getCmpOps(AlifParser* _p, ASDLSeq* _seq) { // 206
	return (ASDLIntSeq*)alifRustParser_getCmpOps(_p, (void*)_seq);
}

// الجسم في رست (`alifRustParser_getExprs`، `rust-port/parser/src/actions.rs`). حُذف في prs-04.
// الباب مُثبت قبل النقل بعدّاد مؤقت: `GETEXPRS-REACHED len=1` عند تشغيل `23_function.alif`.
extern "C" void* alifRustParser_getExprs(AlifParser*, void*);

ASDLExprSeq* alifParserEngine_getExprs(AlifParser* _p, ASDLSeq* _seq) { // 223
	return (ASDLExprSeq*)alifRustParser_getExprs(_p, (void*)_seq);
}

static ASDLExprSeq* setContext_seq(AlifParser* _p, ASDLExprSeq* _seq, ExprContext_ _ctx) { // 241
	AlifSizeT len = ASDL_SEQ_LEN(_seq);
	if (len == 0) return nullptr;

	ASDLExprSeq* newSeq = alifNew_exprSeq(len, _p->astMem);
	if (!newSeq) return nullptr;

	for (AlifSizeT i = 0; i < len; i++) {
		ExprTy e = ASDL_SEQ_GET(_seq, i);
		ASDL_SEQ_SET(newSeq, i, alifParserEngine_setExprContext(_p, e, _ctx));
	}
	return newSeq;
}

static ExprTy setContext_name(AlifParser* _p, ExprTy _expr, ExprContext_ _ctx) { // 260
	return alifAST_name(_expr->V.name.name, _ctx, EXTRA_EXPR(_expr, _expr));
}

static ExprTy setContext_tuple(AlifParser* _p, ExprTy _expr, ExprContext_ _ctx) { // 266
	return alifAST_tuple(setContext_seq(_p, _expr->V.tuple.elts, _ctx), _ctx, EXTRA_EXPR(_expr, _expr));
}

static ExprTy setContext_list(AlifParser* _p, ExprTy _expr, ExprContext_ _ctx) {
	return alifAST_list(setContext_seq(_p, _expr->V.list.elts, _ctx), _ctx, EXTRA_EXPR(_expr, _expr));
}

static ExprTy setContext_subScript(AlifParser* _p, ExprTy _expr, ExprContext_ _ctx) { // 284
	return alifAST_subScript(_expr->V.subScript.val, _expr->V.subScript.slice, _ctx, EXTRA_EXPR(_expr, _expr));
}

static ExprTy setContext_attribute(AlifParser* _p, ExprTy _expr, ExprContext_ _ctx) {
	return alifAST_attribute(_expr->V.attribute.val, _expr->V.attribute.attr, _ctx, EXTRA_EXPR(_expr, _expr));
}

static ExprTy setContext_star(AlifParser* _p, ExprTy _expr, ExprContext_ _ctx) { // 298
	return alifAST_star(alifParserEngine_setExprContext(_p, _expr->V.star.val, _ctx), _ctx, EXTRA_EXPR(_expr, _expr));
}

ExprTy alifParserEngine_setExprContext(AlifParser* _p, ExprTy _expr, ExprContext_ _ctx) { // 306
	ExprTy new_{};
	switch (_expr->type) {
		case NameK:
			new_ = setContext_name(_p, _expr, _ctx);
			break;
		case TupleK:
			new_ = setContext_tuple(_p, _expr, _ctx);
			break;
		case ListK:
			new_ = setContext_list(_p, _expr, _ctx);
			break;
		case SubScriptK:
			new_ = setContext_subScript(_p, _expr, _ctx);
			break;
		case AttributeK:
			new_ = setContext_attribute(_p, _expr, _ctx);
			break;
		case StarK:
			new_ = setContext_star(_p, _expr, _ctx);
			break;
		default:
			new_ = _expr;
	}

	return new_;
}

// الجسم في رست (`alifRustParser_keyValuePair`). حُذف في prs-12.
extern "C" void* alifRustParser_keyValuePair(AlifParser*, void*, void*);

KeyValuePair* alifParserEngine_keyValuePair(AlifParser* _p, ExprTy _key, ExprTy _val) { // 338

	return (KeyValuePair*)alifRustParser_keyValuePair(_p, (void*)_key, (void*)_val);
}

// الجسم في رست (`alifRustParser_getKeys`، `rust-port/parser/src/lib.rs`). حُذف في prs-02.
extern "C" void* alifRustParser_getKeys(AlifParser*, void*);

ASDLExprSeq* alifParserEngine_getKeys(AlifParser* _p, ASDLSeq* _seq) { // 351
	return (ASDLExprSeq*)alifRustParser_getKeys(_p, (void*)_seq);
}

// الجسم في رست (`alifRustParser_getValues`، `rust-port/parser/src/lib.rs`). حُذف في prs-02.
extern "C" void* alifRustParser_getValues(AlifParser*, void*);

ASDLExprSeq* alifParserEngine_getValues(AlifParser* _p, ASDLSeq* _seq) { // 367
	return (ASDLExprSeq*)alifRustParser_getValues(_p, (void*)_seq);
}

// الجسم في رست (`alifRustParser_nameDefaultPair`، `rust-port/parser/src/actions.rs`). حُذف في prs-10.
// الباب: `دالة f(س=1)` - `AlifParser.cpp:9626` وما بعدها (وسائط التوقيع).
extern "C" void* alifRustParser_nameDefaultPair(AlifParser*, void*, void*, void*);

NameDefaultPair* alifParserEngine_nameDefaultPair(AlifParser* _p,
	ArgTy _arg, ExprTy _value, AlifPToken* _tc) { // 428
	return (NameDefaultPair*)alifRustParser_nameDefaultPair(_p, (void*)_arg, (void*)_value, (void*)_tc);
}

// الجسم في رست (`alifRustParser_slashWithDefault`، `rust-port/parser/src/actions.rs`). حُذف في prs-03.
extern "C" void* alifRustParser_slashWithDefault(AlifParser*, void*, void*);

SlashWithDefault* alifParserEngine_slashWithDefault(AlifParser* _p,
	ASDLArgSeq* _plainNames, ASDLSeq* _namesWithDefaults) { // 441
	return (SlashWithDefault*)alifRustParser_slashWithDefault(_p, (void*)_plainNames, (void*)_namesWithDefaults);
}

// الجسم في رست (`alifRustParser_starEtc`، `rust-port/parser/src/actions.rs`). حُذف في prs-03.
extern "C" void* alifRustParser_starEtc(AlifParser*, void*, void*, void*);

StarEtc* alifParserEngine_starEtc(AlifParser* _p, ArgTy _varArg,
	ASDLSeq* _kwOnlyArgs, ArgTy _kwArg) { // 454
	return (StarEtc*)alifRustParser_starEtc(_p, (void*)_varArg, (void*)_kwOnlyArgs, (void*)_kwArg);
}

// الجسم في رست (`alifRustParser_joinSequences`، `rust-port/parser/src/actions.rs`). حُذف في prs-06.
// الباب: `AlifParser.cpp:2129` - قاعدة `وسيط_مفتاحي_او_نجمة+ "," وسيط_مفتاحي_او_نجمة_مضاعفة+`
// أي نداء بمجموعتي وسائط مفتاحية (`f(*أ، ب=2)`).
extern "C" void* alifRustParser_joinSequences(AlifParser*, void*, void*);

ASDLSeq* alifParserEngine_joinSequences(AlifParser* _p, ASDLSeq* _a, ASDLSeq* _b) { // 467
	return (ASDLSeq*)alifRustParser_joinSequences(_p, (void*)_a, (void*)_b);
}

static ASDLArgSeq* get_names(AlifParser* _p, ASDLSeq* _namesWithDefaults) { // 488
	AlifSizeT len_ = ASDL_SEQ_LEN(_namesWithDefaults);
	ASDLArgSeq* seq_ = alifNew_argSeq(len_, _p->astMem);
	if (!seq_) return nullptr;

	for (AlifSizeT i = 0; i < len_; i++) {
		NameDefaultPair* pair = (NameDefaultPair*)ASDL_SEQ_GETUNTYPED(_namesWithDefaults, i);
		ASDL_SEQ_SET(seq_, i, pair->arg);
	}
	return seq_;
}

static ASDLExprSeq* get_defaults(AlifParser* _p, ASDLSeq* _namesWithDefaults) { // 503

	AlifSizeT len_ = ASDL_SEQ_LEN(_namesWithDefaults);
	ASDLExprSeq* seq_ = alifNew_exprSeq(len_, _p->astMem);
	if (!seq_) return nullptr;

	for (AlifSizeT i = 0; i < len_; i++) {
		NameDefaultPair* pair_ = (NameDefaultPair*)ASDL_SEQ_GETUNTYPED(_namesWithDefaults, i);
		ASDL_SEQ_SET(seq_, i, pair_->value);
	}

	return seq_;
}

static AlifIntT make_posOnlyArgs(AlifParser* _p, ASDLArgSeq* _slashWithoutDefault,
	SlashWithDefault* _slashWithDefault, ASDLArgSeq** _posOnlyArgs) { // 518

	if (_slashWithoutDefault != nullptr) {
		*_posOnlyArgs = _slashWithoutDefault;
	}
	else if (_slashWithDefault != nullptr) {
		ASDLArgSeq* slashWithDefaultNames =
			get_names(_p, _slashWithDefault->namesWithDefaults);
		if (!slashWithDefaultNames) {
			return -1;
		}
		*_posOnlyArgs = (ASDLArgSeq*)alifParserEngine_joinSequences(_p,
			(ASDLSeq*)_slashWithDefault->plainNames,
			(ASDLSeq*)slashWithDefaultNames);
	}
	else
	{
		*_posOnlyArgs = alifNew_argSeq(0, _p->astMem);
	}

	return *_posOnlyArgs == nullptr ? -1 : 0;
}

static AlifIntT make_posArgs(AlifParser* _p, ASDLArgSeq* _plainNames,
	ASDLSeq* _namesWithDefault, ASDLArgSeq** _posArgs) { // 543

	if (_namesWithDefault != nullptr) {
		if (_plainNames != nullptr) {
			ASDLArgSeq* namesWithDefaultNames = get_names(_p, _namesWithDefault);
			if (!namesWithDefaultNames) return -1;
			*_posArgs = (ASDLArgSeq*)alifParserEngine_joinSequences(_p, (ASDLSeq*)_plainNames, (ASDLSeq*)namesWithDefaultNames);

		}
		else {
			*_posArgs = get_names(_p, _namesWithDefault);
		}
	}
	else {
		if (_plainNames != nullptr) {
			*_posArgs = _plainNames;
		}
		else {
			*_posArgs = alifNew_argSeq(0, _p->astMem);
		}
	}
	return *_posArgs == nullptr ? -1 : 0;
}

static AlifIntT make_posDefaults(AlifParser* _p, SlashWithDefault* _slashWithDefault,
	ASDLSeq* _namesWithDefault, ASDLExprSeq** _posDefaults) {

	if (_slashWithDefault != nullptr and _namesWithDefault != nullptr) {
		ASDLExprSeq* slashWithDefaultValues = get_defaults(_p, _slashWithDefault->namesWithDefaults);
		if (!slashWithDefaultValues) return -1;

		ASDLExprSeq* namesWithDefaultValues = get_defaults(_p, _namesWithDefault);
		if (!namesWithDefaultValues) return -1;

		*_posDefaults = (ASDLExprSeq*)alifParserEngine_joinSequences(_p,
			(ASDLSeq*)slashWithDefaultValues, (ASDLSeq*)namesWithDefaultValues);
	}
	else if (_slashWithDefault == nullptr and _namesWithDefault != nullptr) {
		*_posDefaults = get_defaults(_p, _namesWithDefault);
	}
	else if (_slashWithDefault != nullptr and _namesWithDefault == nullptr) {
		*_posDefaults = get_defaults(_p, _slashWithDefault->namesWithDefaults);
	}
	else {
		*_posDefaults = alifNew_exprSeq(0, _p->astMem);
	}
	return *_posDefaults == nullptr ? -1 : 0;
}

static AlifIntT make_kwArgs(AlifParser* _p, StarEtc* _starEtc,
	ASDLArgSeq** _kwOnlyArgs, ASDLExprSeq** _kwDefaults) { // 608
	if (_starEtc != nullptr and _starEtc->kwOnlyArgs != nullptr) {
		*_kwOnlyArgs = get_names(_p, _starEtc->kwOnlyArgs);
	}
	else {
		*_kwOnlyArgs = alifNew_argSeq(0, _p->astMem);
	}

	if (*_kwOnlyArgs == nullptr) return -1;

	if (_starEtc != nullptr and _starEtc->kwOnlyArgs != nullptr) {
		*_kwDefaults = get_defaults(_p, _starEtc->kwOnlyArgs);
	}
	else {
		*_kwDefaults = alifNew_exprSeq(0, _p->astMem);
	}

	if (*_kwDefaults == nullptr) return -1;

	return 0;
}

// Constructs an arguments_ty object out of all the parsed constructs in the parameters rule
// الجسم في رست (`alifRustParser_makeArguments`). حُذف في prs-14.
extern "C" void* alifRustParser_makeArguments(AlifParser*, void*, void*, void*, void*, void*);

ArgumentsTy alifParserEngine_makeArguments(AlifParser* _p,
	ASDLArgSeq* _slashWithoutDefault, SlashWithDefault* _slashWithDefault,
	ASDLArgSeq* _plainNames, ASDLSeq* _namesWithDefault, StarEtc* _starEtc) { // 638

	return (ArgumentsTy)alifRustParser_makeArguments(_p, (void*)_slashWithoutDefault,
		(void*)_slashWithDefault, (void*)_plainNames, (void*)_namesWithDefault, (void*)_starEtc);
}

// الجسم في رست (`alifRustParser_emptyArguments`). حُذف في prs-14.
extern "C" void* alifRustParser_emptyArguments(AlifParser*);

ArgumentsTy alifParserEngine_emptyArguments(AlifParser* _p) { // 681

	return (ArgumentsTy)alifRustParser_emptyArguments(_p);
}

// الجسم في رست (`alifRustParser_augOperator`). حُذف في prs-12.
extern "C" void* alifRustParser_augOperator(AlifParser*, int);

AugOperator* alifParserEngine_augOperator(AlifParser* _p, Operator_ _type) { // 710

	return (AugOperator*)alifRustParser_augOperator(_p, (int)_type);
}

// `seqNumber_ofStarExprs` انتقلت إلى رست مع `seqExtractStarExprs` (prs-10):
// `seqNumber_ofStarExprs` في `rust-port/parser/src/actions.rs`.


StmtTy alifParserEngine_functionDefDecorators(AlifParser* _p,
	ASDLExprSeq* _decorators, StmtTy _functionDef) { // 722
	if (_functionDef->type == AsyncFunctionDefK) {
		return alifAST_asyncFunctionDef(
			_functionDef->V.asyncFunctionDef.name,
			_functionDef->V.asyncFunctionDef.args,
			_functionDef->V.asyncFunctionDef.body, _decorators,
			_functionDef->V.asyncFunctionDef.returns,
			//_functionDef->V.asyncFunctionDef.typeComment,
			//_functionDef->V.asyncFunctionDef.typeParams,
			_functionDef->lineNo, _functionDef->colOffset,
			_functionDef->endLineNo, _functionDef->endColOffset, _p->astMem);
	}
	
	return alifAST_functionDef(
		_functionDef->V.functionDef.name,
		_functionDef->V.functionDef.args,
		_functionDef->V.functionDef.body, _decorators,
		_functionDef->V.functionDef.returns,
		//_functionDef->V.functionDef.typeComment,
		//_functionDef->V.functionDef.typeParams,
		_functionDef->lineNo, _functionDef->colOffset,
		_functionDef->endLineNo, _functionDef->endColOffset, _p->astMem);
}

StmtTy alifParserEngine_classDefDecorators(AlifParser* _p,
	ASDLExprSeq* _decorators, StmtTy _classDef) { // 750
	return alifAST_classDef(
		_classDef->V.classDef.name,
		_classDef->V.classDef.bases, _classDef->V.classDef.keywords,
		_classDef->V.classDef.body, _decorators,
		//_classDef->V.classDef.typeParams,
		_classDef->lineNo, _classDef->colOffset, _classDef->endLineNo,
		_classDef->endColOffset, _p->astMem);
}


// الجسم في رست (`alifRustParser_keywordOrStarred`). حُذف في prs-12.
extern "C" void* alifRustParser_keywordOrStarred(AlifParser*, void*, int);

KeywordOrStar* alifParserEngine_keywordOrStarred(AlifParser* _p,
	void* _element, AlifIntT _isKeyword) { // 764

	return (KeywordOrStar*)alifRustParser_keywordOrStarred(_p, _element, (int)_isKeyword);
}

// الجسم في رست (`alifRustParser_seqExtractStarExprs`، `rust-port/parser/src/actions.rs`). حُذف في prs-10.
// الباب: `f(*أ، ب=2)` - قاعدة الوسائط المفتاحية (`AlifParser.cpp:2462`).
extern "C" void* alifRustParser_seqExtractStarExprs(AlifParser*, void*);

ASDLExprSeq* alifParserEngine_seqExtractStarExprs(AlifParser* _p, ASDLSeq* _kwArgs) { // 791
	return (ASDLExprSeq*)alifRustParser_seqExtractStarExprs(_p, (void*)_kwArgs);
}

// الجسم في رست (`alifRustParser_seqDeleteStarExprs`، `rust-port/parser/src/actions.rs`). حُذف في prs-10.
// الباب: `f(*أ، ب=2)` - قاعدة الوسائط المفتاحية (`AlifParser.cpp:2463`).
extern "C" void* alifRustParser_seqDeleteStarExprs(AlifParser*, void*);

ASDLKeywordSeq* alifParserEngine_seqDeleteStarExprs(AlifParser* _p, ASDLSeq* _kwArgs) { // 814
	return (ASDLKeywordSeq*)alifRustParser_seqDeleteStarExprs(_p, (void*)_kwArgs);
}


ModuleTy alifParserEngine_makeModule(AlifParser* _p, ASDLStmtSeq* _a) { // 857
	//ASDLTypeIgnoreSeq* typeIgnores = nullptr;
	//AlifSizeT num = _p->typeIgnoreComments.numItems;
	//if (num > 0) {
	//	typeIgnores = alifASDL_typeIgnoreSeqNew(num, _p->astMem);
	//	if (typeIgnores == nullptr) {
	//		return nullptr;
	//	}
	//	for (AlifSizeT i = 0; i < num; i++) {
	//		AlifObject* tag = alifParserEngine_newTypeComment(_p, _p->typeIgnoreComments.items[i].comment);
	//		if (tag == nullptr) {
	//			return nullptr;
	//		}
	//		TypeIgnoreTy ti = alifAST_typeIgnore(_p->typeIgnoreComments.items[i].lineno,
	//			tag, _p->astMem);
	//		if (ti == nullptr) {
	//			return nullptr;
	//		}
	//		ASDL_SEQ_SET(typeIgnores, i, ti);
	//	}
	//}
	return alifAST_module(_a, /*typeIgnores,*/ _p->astMem);
}


AlifObject* alifParserEngine_newTypeComment(AlifParser* _p, const char* _s) { // 883
	AlifObject* res = alifUStr_decodeUTF8(_s, strlen(_s), nullptr);
	if (res == nullptr) {
		return nullptr;
	}
	if (alifASTMem_listAddAlifObj(_p->astMem, res) < 0) {
		ALIF_DECREF(res);
		return nullptr;
	}
	return res;
}

ArgTy alifParserEngine_addTypeCommentToArg(AlifParser* _p, ArgTy _a,
	AlifPToken* _tc) { // 897
	if (_tc == nullptr) {
		return _a;
	}
	const char *bytes = alifBytes_asString(_tc->bytes);
	if (bytes == nullptr) {
		return nullptr;
	}
	AlifObject* tco = alifParserEngine_newTypeComment(_p, bytes);
	if (tco == nullptr) {
		return nullptr;
	}
	return alifAST_arg(_a->arg, _a->annotation, tco,
		_a->lineNo, _a->colOffset, _a->endLineNo, _a->endColOffset,
		_p->astMem);
}


static ResultTokenWithMetadata* resultToken_withMetadata(AlifParser* _p,
	void* _result, AlifObject* _metadata) { // 948

	ResultTokenWithMetadata* res = (ResultTokenWithMetadata*)alifASTMem_malloc(_p->astMem, sizeof(ResultTokenWithMetadata));
	if (res == nullptr) return nullptr;

	res->metadata = _metadata;
	res->result = _result;
	return res;
}

ResultTokenWithMetadata* alifParserEngine_checkFStringConversion(AlifParser* _p,
	AlifPToken* _convTok, ExprTy _conv) { // 960

	if (_convTok->lineNo != _conv->lineNo or _convTok->endColOffset != _conv->colOffset) {
		//return RAISE_SYNTAX_ERROR_KNOWN_RANGE(
		//	_convTok, _conv,
		//	"f-string: conversion type must come right after the exclamanation mark"
		//);
		return nullptr; // temp
	}

	return resultToken_withMetadata(_p, _conv, _convTok->data);
}

ResultTokenWithMetadata* alifParserEngine_setupFullFormatSpec(AlifParser* _p,
	AlifPToken* _lit, ASDLExprSeq* _spec, AlifIntT _lineNo, AlifIntT _colOffset,
	AlifIntT _endLineNo, AlifIntT _endColOffset, AlifASTMem* _astMem) { // 974

	if (!_spec) return nullptr;

	AlifSizeT nItems = ASDL_SEQ_LEN(_spec);
	AlifSizeT nonEmptyCount = 0;
	for (AlifSizeT i = 0; i < nItems; i++) {
		ExprTy item = ASDL_SEQ_GET(_spec, i);
		nonEmptyCount += !(item->type == ExprK_::ConstantK and
			ALIFUSTR_CHECKEXACT(item->V.constant.val) and
			ALIFUSTR_GET_LENGTH(item->V.constant.val) == 0);
	}
	if (nonEmptyCount != nItems) {
		ASDLExprSeq* resizedSpec =
			alifNew_exprSeq(nonEmptyCount, _p->astMem);
		if (resizedSpec == nullptr) {
			return nullptr;
		}
		AlifSizeT j = 0;
		for (AlifSizeT i = 0; i < nItems; i++) {
			ExprTy item = ASDL_SEQ_GET(_spec, i);
			if (item->type == ExprK_::ConstantK and
				ALIFUSTR_CHECKEXACT(item->V.constant.val) and
				ALIFUSTR_GET_LENGTH(item->V.constant.val) == 0) {
				continue;
			}
			ASDL_SEQ_SET(resizedSpec, j++, item);
		}
		_spec = resizedSpec;
	}
	ExprTy res{};
	AlifSizeT n = ASDL_SEQ_LEN(_spec);
	if (n == 0 or (n == 1 and ASDL_SEQ_GET(_spec, 0)->type == ExprK_::ConstantK)) {
		res = alifAST_joinedStr(_spec, _lineNo, _colOffset, _endLineNo, _endColOffset, _p->astMem);
	}
	else {
		res = alifParserEngine_concatenateStrings(_p, _spec,
			_lineNo, _colOffset, _endLineNo,
			_endColOffset, _astMem);
	}
	if (!res) return nullptr;

	return resultToken_withMetadata(_p, res, _lit->data);
}

// الجسم في رست (`alifRustParser_getExprName`، `rust-port/parser/src/actions.rs`). حُذف في prs-07.
// الباب: `RAISE_SYNTAX_ERROR_INVALID_TARGET` في `AlifParser.cpp:8832` - `لكل 1 في [1,2]:`.
extern "C" const char* alifRustParser_getExprName(void*);


const char* _alifParserEngine_getExprName(ExprTy _e) { // 1028
	return alifRustParser_getExprName((void*)_e);
}

// الجسم في رست (`alifRustParser_collectCallSeqs`، `rust-port/parser/src/actions.rs`). حُذف في prs-05.
// الباب: قاعدة `وسيطات` في `AlifParser.cpp:2433` - أي نداء دالة بمعاملات.
extern "C" void* alifRustParser_collectCallSeqs(AlifParser*, void*, void*,
	int, int, int, int, void*);

ExprTy alifParserEngine_collectCallSeqs(AlifParser* _p, ASDLExprSeq* _a, ASDLSeq* _b,
	AlifIntT _lineNo, AlifIntT _colOffset, AlifIntT _endLineNo,
	AlifIntT _endColOffset, AlifASTMem* _astMem) { // 1111
	return (ExprTy)alifRustParser_collectCallSeqs(_p, (void*)_a, (void*)_b,
		_lineNo, _colOffset, _endLineNo, _endColOffset, (void*)_astMem);
}

ExprTy _alifParserEngine_getInvalidTarget(ExprTy e, TargetsType_ targets_type) { // 1146
	if (e == nullptr) {
		return nullptr;
	}

#define VISIT_CONTAINER(CONTAINER, TYPE) do { \
        AlifSizeT len = ASDL_SEQ_LEN((CONTAINER)->V.TYPE.elts);\
        for (AlifSizeT i = 0; i < len; i++) {\
            ExprTy other = ASDL_SEQ_GET((CONTAINER)->V.TYPE.elts, i);\
            ExprTy child = _alifParserEngine_getInvalidTarget(other, targets_type);\
            if (child != nullptr) {\
                return child;\
            }\
        }\
    } while (0)

	switch (e->type) {
	case ListK:
		VISIT_CONTAINER(e, list);
		return nullptr;
	case TupleK:
		VISIT_CONTAINER(e, tuple);
		return nullptr;
	case StarK:
		if (targets_type == TargetsType_::Del_Targets) {
			return e;
		}
		return _alifParserEngine_getInvalidTarget(e->V.star.val, targets_type);
	case CompareK:
		if (targets_type == TargetsType_::For_Targets) {
			CmpOp_ cmpop = (CmpOp_)ASDL_SEQ_GET(e->V.compare.ops, 0);
			if (cmpop == In) {
				return _alifParserEngine_getInvalidTarget(e->V.compare.left, targets_type);
			}
			return nullptr;
		}
		return e;
	case NameK:
	case SubScriptK:
	case AttributeK:
		return nullptr;
	default:
		return e;
	}
}

static ExprTy alifParserEngine_decodeFStringPart(AlifParser* _p, AlifIntT _isRaw,
	ExprTy _const, AlifPToken* _token) { // 1248

	const char* bStr = alifUStr_asUTF8(_const->V.constant.val);
	if (bStr == nullptr) return nullptr;

	AlifUSizeT len{};
	if (strcmp(bStr, "{{") == 0 or strcmp(bStr, "}}") == 0) {
		len = 1;
	}
	else {
		len = strlen(bStr);
	}

	_isRaw = _isRaw or strchr(bStr, L'\\') == nullptr;
	AlifObject* str = alifParserEngine_decodeString(_p, _isRaw, bStr, len, _token);
	if (str == nullptr) {
		//alifParserEngine_raiseDecodeError(_p);
		return nullptr;
	}
	if (alifASTMem_listAddAlifObj(_p->astMem, str) < 0) {
		ALIF_DECREF(str);
		return nullptr;
	}
	return alifAST_constant(str, nullptr, _const->lineNo, _const->colOffset,
		_const->endLineNo, _const->endColOffset, _p->astMem);
}

static ASDLExprSeq* unpackTopLevel_joinedStrs(AlifParser* _p, ASDLExprSeq* _rawExpr) { // 1279
	/* The parser might put multiple f-string values into an individual
	 * JoinedStr node at the top level due to stuff like f-string debugging
	 * expressions. This function flattens those and promotes them to the
	 * upper level. Only simplifies AST, but the compiler already takes care
	 * of the regular output, so this is not necessary if you are not going
	 * to expose the output AST to Alif level. */

	AlifSizeT i_{}, reqSize{}, rawSize{};

	reqSize = rawSize = ASDL_SEQ_LEN(_rawExpr);
	ExprTy expr{};
	for (i_ = 0; i_ < rawSize; i_++) {
		expr = ASDL_SEQ_GET(_rawExpr, i_);
		if (expr->type == JoinStrK) {
			reqSize += ASDL_SEQ_LEN(expr->V.joinStr.vals) - 1;
		}
	}

	ASDLExprSeq* expressions = alifNew_exprSeq(reqSize, _p->astMem);
	if (expressions == nullptr) {
		return nullptr;
	}

	AlifSizeT rawIndex{}, reqIndex = 0;
	for (rawIndex = 0; rawIndex < rawSize; rawIndex++) {
		expr = ASDL_SEQ_GET(_rawExpr, rawIndex);
		if (expr->type == JoinStrK) {
			ASDLExprSeq* values = expr->V.joinStr.vals;
			for (AlifSizeT n = 0; n < ASDL_SEQ_LEN(values); n++) {
				ASDL_SEQ_SET(expressions, reqIndex, ASDL_SEQ_GET(values, n));
				reqIndex++;
			}
		}
		else {
			ASDL_SEQ_SET(expressions, reqIndex, expr);
			reqIndex++;
		}
	}
	return expressions;
}

ExprTy alifParserEngine_joinedStr(AlifParser* _p, AlifPToken* _a,
	ASDLExprSeq* _rawExprs, AlifPToken* _b) { // 1319
	ASDLExprSeq* expr_ = unpackTopLevel_joinedStrs(_p, _rawExprs);
	AlifSizeT nItems = ASDL_SEQ_LEN(expr_);

	const char* quoteStr = alifBytes_asString(_a->bytes);
	if (quoteStr == nullptr) return nullptr;

	AlifIntT isRaw = strpbrk(quoteStr, "خ") != nullptr;

	ASDLExprSeq* seq = alifNew_exprSeq(nItems, _p->astMem);
	if (seq == nullptr) return nullptr;


	AlifSizeT index = 0;
	for (AlifSizeT i = 0; i < nItems; i++) {
		ExprTy item_ = ASDL_SEQ_GET(expr_, i);
		if (item_->type == ExprK_::ConstantK) {
			item_ = alifParserEngine_decodeFStringPart(_p, isRaw, item_, _b);
			if (item_ == nullptr) return nullptr;

			/* Tokenizer emits string parts even when the underlying string
			might become an empty value (e.g. FSTRING_MIDDLE with the value \\n)
			so we need to check for them and simplify it here. */
			if (ALIFUSTR_CHECKEXACT(item_->V.constant.val) and
				ALIFUSTR_GET_LENGTH(item_->V.constant.val) == 0)
				continue;
		}
		ASDL_SEQ_SET(seq, index++, item_);
	}

	ASDLExprSeq* resizedExprs{};
	if (index != nItems) {
		resizedExprs = alifNew_exprSeq(index, _p->astMem);
		if (resizedExprs == nullptr) return nullptr;

		for (AlifSizeT i = 0; i < index; i++) {
			ASDL_SEQ_SET(resizedExprs, i, ASDL_SEQ_GET(seq, i));
		}
	}
	else {
		resizedExprs = seq;
	}

	return alifAST_joinedStr(resizedExprs, _a->lineNo, _a->colOffset, _b->endLineNo, _b->endColOffset, _p->astMem);
}

ExprTy alifParserEngine_decodeConstantFromToken(AlifParser* _p, AlifPToken* _t) { // 1375

	AlifSizeT bSize{};
	char* bStr{};

	if (alifBytes_asStringAndSize(_t->bytes, &bStr, &bSize) == -1) return nullptr;

	AlifObject* str = alifParserEngine_decodeString(_p, 0, bStr, bSize, _t);
	if (str == nullptr) return nullptr;

	if (alifASTMem_listAddAlifObj(_p->astMem, str) < 0) {
		ALIF_DECREF(str);
		return nullptr;
	}

	return alifAST_constant(str, nullptr, _t->lineNo, _t->colOffset, _t->endLineNo, _t->endColOffset, _p->astMem);
}

ExprTy alifParserEngine_constantFromToken(AlifParser* _p, AlifPToken* _t) {
	char* bStr = alifBytes_asString(_t->bytes);
	if (bStr == nullptr) return nullptr;

	AlifObject* str = alifUStr_fromString(bStr);
	if (str == nullptr) return nullptr;

	if (alifASTMem_listAddAlifObj(_p->astMem, str) < 0) {
		ALIF_DECREF(str);
		return nullptr;
	}

	return alifAST_constant(str, nullptr, _t->lineNo, _t->colOffset, _t->endLineNo, _t->endColOffset, _p->astMem);
}

ExprTy alifParserEngine_constantFromString(AlifParser* _p, AlifPToken* _tok) { // 1412
	char* str = alifBytes_asString(_tok->bytes);
	if (str == nullptr) return nullptr;

	AlifObject* s = alifParserEngine_parseString(_p, _tok);
	if (s == nullptr) return nullptr;

	if (alifASTMem_listAddAlifObj(_p->astMem, s) < 0) {
		ALIF_DECREF(s);
		return nullptr;
	}
	AlifObject* type{};
	if (str and str[1] == (unsigned char)"ت"[1]) {
		type = alifParserEngine_newIdentifier(_p, "ت");
		if (type == nullptr) return nullptr;
	}
	return alifAST_constant(s, type, _tok->lineNo, _tok->colOffset, _tok->endLineNo, _tok->endColOffset, _p->astMem);
}

ExprTy alifParserEngine_formattedValue(AlifParser* _p, ExprTy _expr, AlifPToken* _d,
	ResultTokenWithMetadata* _c, ResultTokenWithMetadata* _f, AlifPToken* _closingBrace,
	AlifIntT _lineNo, AlifIntT _colOffset, AlifIntT _endLineNo,
	AlifIntT _endColOffset, AlifASTMem* _astMem) { // 1436

	AlifIntT conversionVal = -1;
	if (_c != nullptr) {
		ExprTy conversionExpr = (ExprTy)_c->result;
		AlifUCS4 first = ALIFUSTR_READ_CHAR(conversionExpr->V.name.name, 0);

		if (ALIFUSTR_GET_LENGTH(conversionExpr->V.name.name) > 1 or
			!(first == L's' or first == L'r' or first == L'a')) {
			//RAISE_SYNTAX_ERROR_KNOWN_LOCATION(conversionExpr,
			//	"f-string: invalid conversion character %R: expected 's', 'r', or 'a'",
			//	conversionExpr->V.name.name);
			return nullptr;
		}

		conversionVal = ALIF_SAFE_DOWNCAST(first, AlifUCS4, AlifIntT);
	}
	else if (_d and _f) {
		conversionVal = (AlifIntT)L'ر';
	}

	ExprTy formattedValue = alifAST_formattedValue(_expr, conversionVal,
		_f ? (ExprTy)_f->result : nullptr,
		_lineNo, _colOffset, _endLineNo, _endColOffset, _astMem);

	if (_d) {
		/*
		.
		.
		*/
	}
	else {
		return formattedValue;
	}

	return nullptr;
}

ExprTy alifParserEngine_concatenateStrings(AlifParser* _p, ASDLExprSeq* _strings,
	AlifIntT _lineNo, AlifIntT _colOffset, AlifIntT _endLineNo,
	AlifIntT _endColOffset, AlifASTMem* _astMem) { // 1502

	AlifSizeT len = ASDL_SEQ_LEN(_strings);

	AlifIntT fStringFound{};
	AlifIntT unicodeStringFound{};
	AlifIntT bytesFound{};

	AlifSizeT i = 0;
	AlifSizeT nFlattenedElems = 0;
	for (i = 0; i < len; i++) {
		ExprTy elem = ASDL_SEQ_GET(_strings, i);
		if (elem->type == ExprK_::ConstantK) {
			if (ALIFBYTES_CHECK(elem->V.constant.val)) {
				bytesFound = 1;
			}
			else {
				unicodeStringFound = 1;
			}
			nFlattenedElems++;
		}
		else if (elem->type == ExprK_::JoinStrK) {
			nFlattenedElems += ASDL_SEQ_LEN(elem->V.joinStr.vals);
			fStringFound = 1;
		}
		else {
			nFlattenedElems++;
			fStringFound = 1;
		}
	}

	if ((unicodeStringFound or fStringFound) and bytesFound) {
		// error
		return nullptr;
	}

	if (bytesFound) {
		AlifObject* res = alifBytes_fromString("");

		AlifObject* type = ASDL_SEQ_GET(_strings, 0)->V.constant.type;
		for (i = 0; i < len; i++) {
			ExprTy element_ = ASDL_SEQ_GET(_strings, i);
			alifBytes_concat(&res, element_->V.constant.val);
		}
		if (!res or alifASTMem_listAddAlifObj(_astMem, res) < 0) {
			ALIF_XDECREF(res);
			return nullptr;
		}
		return alifAST_constant(res, type, _lineNo, _colOffset, _endLineNo, _endColOffset, _p->astMem);
	}

	if (!fStringFound and len == 1) {
		return ASDL_SEQ_GET(_strings, 0);
	}

	ASDLExprSeq* flattened = alifNew_exprSeq(nFlattenedElems, _p->astMem);
	if (flattened == nullptr) return nullptr;

	/* build flattened list */
	AlifSizeT currentPos = 0;
	AlifSizeT j = 0;
	for (i = 0; i < len; i++) {
		ExprTy element = ASDL_SEQ_GET(_strings, i);
		if (element->type == ExprK_::JoinStrK) {
			for (j = 0; j < ASDL_SEQ_LEN(element->V.joinStr.vals); j++) {
				ExprTy subVal = ASDL_SEQ_GET(element->V.joinStr.vals, j);
				if (subVal == nullptr) return nullptr;

				ASDL_SEQ_SET(flattened, currentPos++, subVal);
			}
		}
		else {
			ASDL_SEQ_SET(flattened, currentPos++, element);
		}
	}

	/* calculate folded element count */
	AlifSizeT nElements = 0;
	AlifIntT prevIsConstant = 0;
	for (i = 0; i < nFlattenedElems; i++) {
		ExprTy element_ = ASDL_SEQ_GET(flattened, i);

		if (fStringFound and element_->type == ConstantK and
			ALIFUSTR_CHECKEXACT(element_->V.constant.val) and
			ALIFUSTR_GET_LENGTH(element_->V.constant.val) == 0)
			continue;

		if (!prevIsConstant or element_->type != ConstantK) nElements++;

		prevIsConstant = element_->type == ConstantK;
	}

	ASDLExprSeq* values = alifNew_exprSeq(nElements, _p->astMem);
	if (values == nullptr) return nullptr;

	/* build folded list */
	currentPos = 0;
	for (i = 0; i < nFlattenedElems; i++) {
		ExprTy elem = ASDL_SEQ_GET(flattened, i);

		if (elem->type == ExprK_::ConstantK) {
			if (i + 1 < nFlattenedElems and
				ASDL_SEQ_GET(flattened, i + 1)->type == ExprK_::ConstantK) {
				ExprTy firstElem = elem;

				/* When a string is getting concatenated, the kind of the string
				   is determined by the first string in the concatenation
				   sequence.

				   u"abc" "def" -> u"abcdef"
				   "abc" u"abc" ->  "abcabc" */
				AlifObject* kind = elem->V.constant.type;

				AlifUStrWriter* writer = alifUStrWriter_create(0);
				if (writer == nullptr) {
					return nullptr;
				}
				ExprTy lastElem = elem;
				for (j = i; j < nFlattenedElems; j++) {
					ExprTy currentElem = ASDL_SEQ_GET(flattened, j);
					if (currentElem->type == ExprK_::ConstantK) {
						if (alifUStrWriter_writeStr(writer,
							currentElem->V.constant.val)) {
							alifUStrWriter_discard(writer);
							return nullptr;
						}
						lastElem = currentElem;
					}
					else {
						break;
					}
				}
				i = j - 1;

				AlifObject* concatStr = alifUStrWriter_finish(writer);
				if (concatStr == nullptr) {
					return nullptr;
				}
				if (alifASTMem_listAddAlifObj(_p->astMem, concatStr) < 0) {
					ALIF_DECREF(concatStr);
					return nullptr;
				}
				elem = alifAST_constant(concatStr, kind, firstElem->lineNo,
					firstElem->colOffset,
					lastElem->endLineNo,
					lastElem->endColOffset, _p->astMem);
				if (elem == nullptr) {
					return nullptr;
				}
			}

			/* Drop all empty contanst strings */
			if (fStringFound and
				ALIFUSTR_CHECKEXACT(elem->V.constant.val) and
				ALIFUSTR_GET_LENGTH(elem->V.constant.val) == 0) {
				continue;
			}
		}

		ASDL_SEQ_SET(values, currentPos++, elem);
	}

	if (!fStringFound) {
		ExprTy element = ASDL_SEQ_GET(values, 0);
		return element;
	}

	return alifAST_joinedStr(values, _lineNo, _colOffset, _endLineNo, _endColOffset, _p->astMem);
}
