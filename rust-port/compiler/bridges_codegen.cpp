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

// جسور `check_caller`: مجموعة الأنواع المرفوضة بتتسأل من ++C كجدول، فالـenum ما بيتنسخش
// في رست. الترتيب هنا لازم يقابل `REJECTED` في codegen_callcheck.rs.
extern "C" {
	void alifRustC_codegen_callcheckTable(AlifIntT* _out) {
		_out[0] = (AlifIntT)ExprK_::ConstantK;
		_out[1] = (AlifIntT)ExprK_::TupleK;
		_out[2] = (AlifIntT)ExprK_::ListK;
		_out[3] = (AlifIntT)ExprK_::ListCompK;
		_out[4] = (AlifIntT)ExprK_::DictK;
		_out[5] = (AlifIntT)ExprK_::DictCompK;
		_out[6] = (AlifIntT)ExprK_::SetK;
		_out[7] = (AlifIntT)ExprK_::SetCompK;
		_out[8] = (AlifIntT)ExprK_::GeneratorExprK;
		_out[9] = (AlifIntT)ExprK_::JoinStrK;
		_out[10] = (AlifIntT)ExprK_::FormattedValK;
	}

	AlifIntT alifRustC_codegen_callcheckType(ExprTy _e) {
		return (AlifIntT)_e->type;
	}
}
