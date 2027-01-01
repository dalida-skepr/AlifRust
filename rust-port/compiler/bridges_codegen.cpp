// جسور مسار الحاويات لـCodegen.cpp: قراءة عقدة AST من رست بلا مرآة تخطيط.
//
// القاعدة: قبل إضافة أي جسر هنا، دوّر عليه في rust-port/parser/bridges.cpp
// وrust-port/compiler/bridges_extra.cpp. الموجود يُستخدم، والجديد يُكتب هنا فقط.
#include "alif.h"
#include "AlifCore_AST.h"

extern "C" {

	// نوع العقدة وقيم ExprK_ التي تقارن بها — لا تُصدَّر التعدادات إلى رست.
	AlifIntT alifRustC_codegen_exprKind(ExprTy _e) { return (AlifIntT)_e->type; }
	AlifIntT alifRustC_codegen_sliceK() { return (AlifIntT)ExprK_::SliceK; }
	AlifIntT alifRustC_codegen_constantK() { return (AlifIntT)ExprK_::ConstantK; }

	// حقول القطع: nullptr تعني غياب الحد، وهي جزء من القرار لا خطأ.
	ExprTy alifRustC_codegen_sliceLower(ExprTy _e) { return _e->V.slice.lower; }
	ExprTy alifRustC_codegen_sliceUpper(ExprTy _e) { return _e->V.slice.upper; }
	ExprTy alifRustC_codegen_sliceStep(ExprTy _e) { return _e->V.slice.step; }
}
