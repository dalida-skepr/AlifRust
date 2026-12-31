// جسور مساعدي SymTable: الدوال الداخلية في source/AlifCore/Objects/SymTable.cpp صارت
// بأسماء `_alifSymtable_*` لتصل إليها رست. هذا الملف وصف ABI فقط، والمنطق ينتقل إلى
// rust-port/compiler/src/symtable.rs. كل معامل ٦٤ بت صريح (int64_t/uint64_t) لأن
// `long` عرضه ٣٢ بت على MSVC - وحارس العرض يفحص هذا الملف مثل غيره.
//
// الجسر الأول: `_alifSymtable_exitBlock`. جسر بلا مستدعٍ منقول لا يحذف سطر ++C، فهو
// سقالة لا نقل: يُحسب في النقل عند ما تنتقل `symtable_visitStmt` وتستدعيه من رست.
#include "alif.h"
#include "AlifCore_SymTable.h"

extern "C" {

int64_t alifRustC_symtableExitBlock(void* _st) {
	return (int64_t)_alifSymtable_exitBlock((AlifSymTable*)_st);
}

} // end extern "C"
