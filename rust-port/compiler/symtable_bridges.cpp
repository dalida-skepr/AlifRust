// جسور مساعدي SymTable: الدوال الداخلية في source/AlifCore/Objects/SymTable.cpp صارت
// بأسماء `_alifSymtable_*` لتصل إليها رست. هذا الملف وصف ABI فقط، والمنطق ينتقل إلى
// rust-port/compiler/src/symtable.rs. كل معامل وكل عائد ٦٤ بت صريح (int64_t/uint64_t)
// لأن `long` عرضه ٣٢ بت على MSVC - وحارس العرض يفحص هذا الملف مثل غيره.
//
// جسور سقالة: `symtable_exitBlock` و`symtable_analyze` و`symtable_enterExistingBlock`
// و`symtable_lookup` لسه بيتنادوا من ++C، فكل جسر هنا بيحذف صفر سطر لحد ما
// `symtable_visitStmt`/`visitExpr` تنتقل وتستدعيها من رست. تُحسب في النسبة عند النقل.
#include "alif.h"
#include "AlifCore_SymTable.h"
// أنواع الشجرة (StmtTy/ExprTy/ArgumentsTy/BlockType_/StmtK_) تعيش هنا، ولهذا
// إعلانات الدفعة الثانية في هذا الملف لا في الهيدر العام.
#include "AlifCore_AST.h"
#include "AlifCore_ASDL.h"

extern "C" {

int64_t alifRustC_symtableExitBlock(void* _st) {
	return (int64_t)_alifSymtable_exitBlock((AlifSymTable*)_st);
}

int64_t alifRustC_symtableEnterExistingBlock(void* _st, void* _ste) {
	return (int64_t)_alifSymtable_enterExistingBlock((AlifSymTable*)_st, (AlifSTEntryObject*)_ste);
}

// العائد في ++C `long` (٣٢ بت على MSVC) والمدى المستخدم -1 أو 0..3، فالتوسيع آمن.
int64_t alifRustC_symtableLookupScope(void* _st, void* _name) {
	return _alifSymtable_lookupScope((AlifSymTable*)_st, (AlifObject*)_name);
}

// `AlifSourceLocation` بالقيm في ++C: الجسر يمرّر مؤشرًا ويفكّه هنا - نفس نمط
// `alifRustC_pushFBlock` في bridges.cpp. البنية مشتركة في ملف لا في رمز، فهي آمنة.
int64_t alifRustC_symtableAddDef(void* _st, void* _name, int64_t _flag, const void* _loc) {
	return (int64_t)_alifSymtable_addDef((AlifSymTable*)_st, (AlifObject*)_name,
		(AlifIntT)_flag, *(const AlifSourceLocation*)_loc);
}

int64_t alifRustC_symtableCheckKeywords(void* _st, void* _keywords) {
	return (int64_t)_alifSymtable_checkKeywords((AlifSymTable*)_st, (ASDLKeywordSeq*)_keywords);
}

} // end extern "C" - الدفعة الثانية تفتح كتلة جديدة بعد الإعلانات

// الدفعة الثانية: إعلانات هنا لا في `AlifCore_SymTable.h`، لأن أنواع الشجرة
// (StmtTy/ExprTy/ArgumentsTy/BlockType_) ليست في ذلك الهيدر، وإضافتها هناك تجرّ
// الشجرة كلها إلى بناء كامل (الهيدر داخل ختم الإعداد). المرجع هو التعريف في
// SymTable.cpp؛ وأي اختلاف في النوع يظهر عند أول نداء من رست لا في الرابط.
AlifSTEntryObject* _alifSymtable_steNew(AlifSymTable*, AlifObject*, BlockType_, void*, AlifSourceLocation);
AlifIntT _alifSymtable_enterBlock(AlifSymTable*, AlifObject*, BlockType_, void*, AlifSourceLocation);
AlifIntT _alifSymtable_enterTypeParamBlock(AlifSymTable*, Identifier, void*, AlifIntT, AlifIntT, StmtK_, AlifSourceLocation);
AlifIntT _alifSymtable_visitAnnotations(AlifSymTable*, StmtTy, ArgumentsTy, ExprTy, AlifSTEntryObject*);
AlifIntT _alifSymtable_checkName(AlifSymTable*, AlifObject*, AlifSourceLocation, ExprContext_);
AlifIntT _alifSymtable_checkImportFrom(AlifSymTable*, StmtTy);
AlifIntT _alifSymtable_recordDirective(AlifSymTable*, Identifier, AlifSourceLocation);
AlifIntT _alifSymtable_hasKwOnlyDefaults(ASDLArgSeq*, ASDLExprSeq*);
AlifIntT _alifSymtable_raiseIfComprehensionBlock(AlifSymTable*, ExprTy);
AlifIntT _alifSymtable_visitGenExpr(AlifSymTable*, ExprTy);
AlifIntT _alifSymtable_visitListComp(AlifSymTable*, ExprTy);
AlifIntT _alifSymtable_visitSetComp(AlifSymTable*, ExprTy);
AlifIntT _alifSymtable_visitDictComp(AlifSymTable*, ExprTy);

extern "C" {

// ste_new يعيد كائنًا (AlifSTEntryObject*) لا int، والموقع يمرّ بالمؤشر كالعادة.
void* alifRustC_symtableSteNew(void* _st, void* _name, int64_t _block, void* _key, const void* _loc) {
	return (void*)_alifSymtable_steNew((AlifSymTable*)_st, (AlifObject*)_name,
		(BlockType_)_block, _key, *(const AlifSourceLocation*)_loc);
}

int64_t alifRustC_symtableEnterBlock(void* _st, void* _name, int64_t _block, void* _key, const void* _loc) {
	return (int64_t)_alifSymtable_enterBlock((AlifSymTable*)_st, (AlifObject*)_name,
		(BlockType_)_block, _key, *(const AlifSourceLocation*)_loc);
}

int64_t alifRustC_symtableEnterTypeParamBlock(void* _st, void* _name, void* _ast,
	int64_t _hasDefaults, int64_t _hasKwDefaults, int64_t _kind, const void* _loc) {
	return (int64_t)_alifSymtable_enterTypeParamBlock((AlifSymTable*)_st, (Identifier)_name, _ast,
		(AlifIntT)_hasDefaults, (AlifIntT)_hasKwDefaults, (StmtK_)_kind,
		*(const AlifSourceLocation*)_loc);
}

int64_t alifRustC_symtableVisitAnnotations(void* _st, void* _s, void* _args, void* _returns, void* _ste) {
	return (int64_t)_alifSymtable_visitAnnotations((AlifSymTable*)_st, (StmtTy)_s,
		(ArgumentsTy)_args, (ExprTy)_returns, (AlifSTEntryObject*)_ste);
}

int64_t alifRustC_symtableCheckName(void* _st, void* _name, const void* _loc, int64_t _ctx) {
	return (int64_t)_alifSymtable_checkName((AlifSymTable*)_st, (AlifObject*)_name,
		*(const AlifSourceLocation*)_loc, (ExprContext_)_ctx);
}

int64_t alifRustC_symtableCheckImportFrom(void* _st, void* _s) {
	return (int64_t)_alifSymtable_checkImportFrom((AlifSymTable*)_st, (StmtTy)_s);
}

int64_t alifRustC_symtableRecordDirective(void* _st, void* _name, const void* _loc) {
	return (int64_t)_alifSymtable_recordDirective((AlifSymTable*)_st, (Identifier)_name,
		*(const AlifSourceLocation*)_loc);
}

int64_t alifRustC_symtableHasKwOnlyDefaults(void* _kwonlyargs, void* _kwdefaults) {
	return (int64_t)_alifSymtable_hasKwOnlyDefaults((ASDLArgSeq*)_kwonlyargs, (ASDLExprSeq*)_kwdefaults);
}

int64_t alifRustC_symtableRaiseIfComprehensionBlock(void* _st, void* _e) {
	return (int64_t)_alifSymtable_raiseIfComprehensionBlock((AlifSymTable*)_st, (ExprTy)_e);
}

int64_t alifRustC_symtableVisitGenExpr(void* _st, void* _e) {
	return (int64_t)_alifSymtable_visitGenExpr((AlifSymTable*)_st, (ExprTy)_e);
}

int64_t alifRustC_symtableVisitListComp(void* _st, void* _e) {
	return (int64_t)_alifSymtable_visitListComp((AlifSymTable*)_st, (ExprTy)_e);
}

int64_t alifRustC_symtableVisitSetComp(void* _st, void* _e) {
	return (int64_t)_alifSymtable_visitSetComp((AlifSymTable*)_st, (ExprTy)_e);
}

int64_t alifRustC_symtableVisitDictComp(void* _st, void* _e) {
	return (int64_t)_alifSymtable_visitDictComp((AlifSymTable*)_st, (ExprTy)_e);
}

// تسلسلات ASDL: قراءتها من رست تحتاج `size` و`typedElements[i]`، والماكروان في
// AlifCore_ASDL.h. الجسران هنا يُبقيان معرفة الشكل في ++C حيث الماكرو، بدل حساب
// إزاحات في رست تنحرف مع أول تغيير في الترويسة.
// أغلفة ماكروات الملف (تُعرَّف في نهاية SymTable.cpp): التكرار والموقع. الجسم
// المنقول يستدعي هذه، فتبقى معرفة الماكرو في ++C.
AlifIntT _alifSymtable_enterRecursive(AlifSymTable*);
void _alifSymtable_leaveRecursive(AlifSymTable*);
AlifIntT _alifSymtable_addDefAt(AlifSymTable*, AlifObject*, AlifIntT, void*);
AlifIntT _alifSymtable_checkNameAt(AlifSymTable*, AlifObject*, void*, ExprContext_);
AlifIntT _alifSymtable_enterBlockAt(AlifSymTable*, AlifObject*, BlockType_, void*);
AlifSTEntryObject* _alifSymtable_steNewAt(AlifSymTable*, AlifObject*, BlockType_, void*);
AlifIntT _alifSymtable_recordDirectiveAt(AlifSymTable*, AlifObject*, void*);

// طبقة وصول زائر البيانات (تُعرَّف في SymTable.cpp).
AlifIntT _alifSymtable_visitTypeParam(AlifSymTable*, TypeParamTy);
AlifIntT _alifSymtable_visitAlias(AlifSymTable*, AliasTy);
AlifIntT _alifSymtable_getDocString(void*);
void* _alifSymtable_getPrivate(AlifSymTable*);
void _alifSymtable_setPrivate(AlifSymTable*, void*);
AlifIntT _alifSymtable_newMangledNames(AlifSymTable*);
void _alifSymtable_setHasDocstring(AlifSymTable*, AlifIntT);
void _alifSymtable_setReturnsValue(AlifSymTable*, AlifIntT);
void _alifSymtable_setCanSeeClassScope(AlifSymTable*, AlifIntT);
AlifIntT _alifSymtable_curType(AlifSymTable*);
void* _alifSymtable_idTypeParams(void);
void* _alifSymtable_strTypeParams(void);
void* _alifSymtable_idClassDict(void);
void _alifSymtable_decref(void*);
AlifIntT _alifSymtable_scopeError(AlifSymTable*, int64_t, AlifObject*, AlifSourceLocation, AlifIntT);

int64_t alifRustC_symtableVisitTypeParam(void* _st, void* _tp) { return (int64_t)_alifSymtable_visitTypeParam((AlifSymTable*)_st, (TypeParamTy)_tp); }
int64_t alifRustC_symtableGetDocString(void* _seq) { return (int64_t)_alifSymtable_getDocString(_seq); }
void* alifRustC_symtableGetPrivate(void* _st) { return _alifSymtable_getPrivate((AlifSymTable*)_st); }
void alifRustC_symtableSetPrivate(void* _st, void* _v) { _alifSymtable_setPrivate((AlifSymTable*)_st, _v); }
int64_t alifRustC_symtableNewMangledNames(void* _st) { return (int64_t)_alifSymtable_newMangledNames((AlifSymTable*)_st); }
void alifRustC_steSetHasDocstring(void* _st, int64_t _v) { _alifSymtable_setHasDocstring((AlifSymTable*)_st, (AlifIntT)_v); }
void alifRustC_steSetReturnsValue(void* _st, int64_t _v) { _alifSymtable_setReturnsValue((AlifSymTable*)_st, (AlifIntT)_v); }
void alifRustC_steSetCanSeeClassScope(void* _st, int64_t _v) { _alifSymtable_setCanSeeClassScope((AlifSymTable*)_st, (AlifIntT)_v); }
int64_t alifRustC_steCurType(void* _st) { return (int64_t)_alifSymtable_curType((AlifSymTable*)_st); }
void* alifRustC_idTypeParams(void) { return _alifSymtable_idTypeParams(); }
void* alifRustC_strTypeParams(void) { return _alifSymtable_strTypeParams(); }
void* alifRustC_idClassDict(void) { return _alifSymtable_idClassDict(); }
void alifRustC_decref(void* _o) { _alifSymtable_decref(_o); }
int64_t alifRustC_symtableScopeError(void* _st, int64_t _cur, void* _name, const void* _loc, int64_t _isGlobal) {
	return (int64_t)_alifSymtable_scopeError((AlifSymTable*)_st, _cur, (AlifObject*)_name, *(const AlifSourceLocation*)_loc, (AlifIntT)_isGlobal);
}

// طبقة وصول visitAlias.
void _alifSymtable_aliasLocation(AliasTy, AlifSourceLocation*);
int64_t _alifSymtable_aliasStoreName(AliasTy, void**);
AlifIntT _alifSymtable_importStarError(AlifSymTable*, AlifSourceLocation);

void alifRustC_aliasLocation(void* _a, void* _out) { _alifSymtable_aliasLocation((AliasTy)_a, (AlifSourceLocation*)_out); }
int64_t alifRustC_aliasStoreName(void* _a, void** _out) { return _alifSymtable_aliasStoreName((AliasTy)_a, _out); }
int64_t alifRustC_symtableImportStarError(void* _st, const void* _loc) {
	return (int64_t)_alifSymtable_importStarError((AlifSymTable*)_st, *(const AlifSourceLocation*)_loc);
}

// طبقة وصول visitWithItem.
void* _alifSymtable_withItemContext(WithItemTy);
void* _alifSymtable_withItemVars(WithItemTy);

int64_t alifRustC_withItemContext(void* _it) { return (int64_t)(intptr_t)_alifSymtable_withItemContext((WithItemTy)_it); }
int64_t alifRustC_withItemVars(void* _it) { return (int64_t)(intptr_t)_alifSymtable_withItemVars((WithItemTy)_it); }

// طبقة وصول visitArguments.
void _alifSymtable_setVarArgs(AlifSymTable*, AlifIntT);
void _alifSymtable_setVarKeywords(AlifSymTable*, AlifIntT);
void* _alifSymtable_argsPosOnly(ArgumentsTy);
void* _alifSymtable_argsArgs(ArgumentsTy);
void* _alifSymtable_argsKwOnly(ArgumentsTy);
void* _alifSymtable_argsVarArg(ArgumentsTy);
void* _alifSymtable_argsKwArg(ArgumentsTy);

void alifRustC_steSetVarArgs(void* _st, int64_t _v) { _alifSymtable_setVarArgs((AlifSymTable*)_st, (AlifIntT)_v); }
void alifRustC_steSetVarKeywords(void* _st, int64_t _v) { _alifSymtable_setVarKeywords((AlifSymTable*)_st, (AlifIntT)_v); }
int64_t alifRustC_argsPosOnly(void* _a) { return (int64_t)(intptr_t)_alifSymtable_argsPosOnly((ArgumentsTy)_a); }
int64_t alifRustC_argsArgs(void* _a) { return (int64_t)(intptr_t)_alifSymtable_argsArgs((ArgumentsTy)_a); }
int64_t alifRustC_argsKwOnly(void* _a) { return (int64_t)(intptr_t)_alifSymtable_argsKwOnly((ArgumentsTy)_a); }
int64_t alifRustC_argsVarArg(void* _a) { return (int64_t)(intptr_t)_alifSymtable_argsVarArg((ArgumentsTy)_a); }
int64_t alifRustC_argsKwArg(void* _a) { return (int64_t)(intptr_t)_alifSymtable_argsKwArg((ArgumentsTy)_a); }

// ما ينادي عليه `symtable_visitExpr` ولا جسر له بعد.
AlifIntT _alifSymtable_addDefCtx(AlifSymTable*, AlifObject*, AlifIntT, AlifSourceLocation, ExprContext_);
AlifIntT _alifSymtable_visitKeyword(AlifSymTable*, KeywordTy);
// الكائنات المدموجة ومقارنة UStr تبقى في SymTable.cpp: ALIF_ID/ALIF_STR يحتاجان
// `strings` و`ALIF_SINGLETON` من ترويسة الإقلاع، و`alifUStr_equalToUTF8` بربط C++.
void* _alifSymtable_idClass(void);
void* _alifSymtable_strLambda(void);
AlifIntT _alifSymtable_ustrEqualToUTF8(AlifObject*, const char*);

int64_t alifRustC_symtableAddDefCtx(void* _st, void* _name, int64_t _flag,
		const void* _loc, int64_t _ctx) {
	return (int64_t)_alifSymtable_addDefCtx((AlifSymTable*)_st, (AlifObject*)_name,
		(AlifIntT)_flag, *(const AlifSourceLocation*)_loc, (ExprContext_)_ctx);
}


int64_t alifRustC_symtableVisitKeyword(void* _st, void* _k) {
	return (int64_t)_alifSymtable_visitKeyword((AlifSymTable*)_st, (KeywordTy)_k);
}

// حقلا الوسائط اللذان يزورهما زائر اللامبدا (Arguments غير ممثَّل في مرآة الشجرة).
void* alifRustC_argumentsDefaults(void* _a) { return (void*)((ArgumentsTy)_a)->defaults; }
void* alifRustC_argumentsKwDefaults(void* _a) { return (void*)((ArgumentsTy)_a)->kwDefaults; }
void* alifRustC_argumentsKwOnlyArgs(void* _a) { return (void*)((ArgumentsTy)_a)->kwOnlyArgs; }

// حقول الكتلة الحالية: الزائر يضبط generator ويقرأ comprehension.
void alifRustC_steSetGenerator(void* _st, int64_t _v) {
	((AlifSymTable*)_st)->cur->generator = _v ? 1u : 0u;
}

int64_t alifRustC_steGetComprehension(void* _st) {
	return (int64_t)((AlifSymTable*)_st)->cur->comprehension;
}

int64_t alifRustC_steIsFunctionLike(void* _st) {
	return (int64_t)alifST_isFunctionLike(((AlifSymTable*)_st)->cur);
}

// الكائنان المدموجان: يُعاد عنوان المتغيّر كما تفعل ++C في `&ALIF_ID(__class__)`.
void* alifRustC_idClass(void) { return _alifSymtable_idClass(); }
void* alifRustC_strLambda(void) { return _alifSymtable_strLambda(); }

int64_t alifRustC_ustrEqualToUTF8(void* _uStr, const char* _s) {
	return (int64_t)_alifSymtable_ustrEqualToUTF8((AlifObject*)_uStr, _s);
}

int64_t alifRustC_asdlSeqLen(const void* _s) {
	return (int64_t)ASDL_SEQ_LEN((const ASDLGenericSeq*)_s);
}

void* alifRustC_asdlSeqGet(const void* _s, int64_t _i) {
	return (void*)ASDL_SEQ_GETUNTYPED((const ASDLGenericSeq*)_s, _i);
}

int64_t alifRustC_symtableEnterRecursive(void* _st) {
	return (int64_t)_alifSymtable_enterRecursive((AlifSymTable*)_st);
}

void alifRustC_symtableLeaveRecursive(void* _st) {
	_alifSymtable_leaveRecursive((AlifSymTable*)_st);
}

int64_t alifRustC_symtableAddDefAt(void* _st, void* _name, int64_t _flag, void* _node) {
	return (int64_t)_alifSymtable_addDefAt((AlifSymTable*)_st, (AlifObject*)_name, (AlifIntT)_flag, _node);
}

int64_t alifRustC_symtableCheckNameAt(void* _st, void* _name, void* _node, int64_t _ctx) {
	return (int64_t)_alifSymtable_checkNameAt((AlifSymTable*)_st, (AlifObject*)_name, _node, (ExprContext_)_ctx);
}

int64_t alifRustC_symtableEnterBlockAt(void* _st, void* _name, int64_t _block, void* _node) {
	return (int64_t)_alifSymtable_enterBlockAt((AlifSymTable*)_st, (AlifObject*)_name, (BlockType_)_block, _node);
}

void* alifRustC_symtableSteNewAt(void* _st, void* _name, int64_t _block, void* _node) {
	return (void*)_alifSymtable_steNewAt((AlifSymTable*)_st, (AlifObject*)_name, (BlockType_)_block, _node);
}

int64_t alifRustC_symtableRecordDirectiveAt(void* _st, void* _name, void* _node) {
	return (int64_t)_alifSymtable_recordDirectiveAt((AlifSymTable*)_st, (AlifObject*)_name, _node);
}

} // end extern "C"
