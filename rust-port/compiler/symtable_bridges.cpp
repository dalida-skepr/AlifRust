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

extern "C" {

int64_t alifRustC_symtableExitBlock(void* _st) {
	return (int64_t)_alifSymtable_exitBlock((AlifSymTable*)_st);
}

int64_t alifRustC_symtableAnalyze(void* _st) {
	return (int64_t)_alifSymtable_analyze((AlifSymTable*)_st);
}

int64_t alifRustC_symtableEnterExistingBlock(void* _st, void* _ste) {
	return (int64_t)_alifSymtable_enterExistingBlock((AlifSymTable*)_st, (AlifSTEntryObject*)_ste);
}

// العائد في ++C `long` (٣٢ بت على MSVC) والمدى المستخدم -1 أو 0..3، فالتوسيع آمن.
int64_t alifRustC_symtableLookupScope(void* _st, void* _name) {
	return _alifSymtable_lookupScope((AlifSymTable*)_st, (AlifObject*)_name);
}

} // end extern "C"
