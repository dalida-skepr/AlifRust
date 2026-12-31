// Hand-written bridge for the ALIF_CLEAR macro, which cannot be expressed as a
// function call from the Rust side otherwise.
#include "alif.h"
#include "AlifCore_SymTable.h"
#include "AlifCore_Dict.h"

extern "C" void alifRustC_clearObj(void* slot) {
    AlifObject** p = (AlifObject**)slot;
    ALIF_CLEAR(*p);
}

extern "C" void* alifRustC_newref(void* o) { ALIF_INCREF((AlifObject*)o); return o; }

// alifRustC_dictNew lives in rust-port/modules/time_def.cpp as `AlifObject*
// alifRustC_dictNew(void)` - the shape the Rust declaration in
// rust-port/modules/src/rt.rs takes. The copy here took an int64_t size that it
// never read and that no caller passed, and being earlier in link order it was
// the one actually running: same behaviour, wrong contract.

// List/dict accessors the C macros expand to; the Rust side calls these.
extern "C" long long alifRustC_listGetSize(void* l) { return (long long)ALIFLIST_GET_SIZE((AlifObject*)l); }
extern "C" void* alifRustC_listGetItem(void* l, int64_t i) { return (void*)ALIFLIST_GET_ITEM((AlifObject*)l, (AlifSizeT)i); }
extern "C" long long alifRustC_dictGetSize(void* d) { return (long long)ALIFDICT_GET_SIZE((AlifObject*)d); }

// SYMBOL_TO_SCOPE from AlifCore_SymTable.h; the mask bits are not exported.
extern "C" int alifRustC_symbolToScope(int64_t s) { return (int)SYMBOL_TO_SCOPE(s); }

// AlifSTEntryObject field accessors: the Rust mirror cannot reproduce the
// bitfields, so the fields the port reads are fetched through C.
extern "C" void* alifRustC_steSymbols(void* s) { return (void*)((AlifSTEntryObject*)s)->symbols; }
extern "C" void* alifRustC_steVarNames(void* s) { return (void*)((AlifSTEntryObject*)s)->varNames; }
extern "C" void* alifRustC_steName(void* s) { return (void*)((AlifSTEntryObject*)s)->name; }
extern "C" void* alifRustC_steId(void* s) { return (void*)((AlifSTEntryObject*)s)->id; }
extern "C" void* alifRustC_steChildren(void* s) { return (void*)((AlifSTEntryObject*)s)->children; }
extern "C" void* alifRustC_steDirectives(void* s) { return (void*)((AlifSTEntryObject*)s)->directives; }
extern "C" void* alifRustC_steMangledNames(void* s) { return (void*)((AlifSTEntryObject*)s)->mangledNames; }
extern "C" int alifRustC_steType(void* s) { return (int)((AlifSTEntryObject*)s)->type; }
extern "C" int alifRustC_steNeedsClassDict(void* s) { return (int)((AlifSTEntryObject*)s)->needsClassDict; }
extern "C" int alifRustC_steNeedsClassClosure(void* s) { return (int)((AlifSTEntryObject*)s)->needsClassClosure; }
extern "C" int alifRustC_steGenerator(void* s) { return (int)((AlifSTEntryObject*)s)->generator; }
extern "C" int alifRustC_steCoroutine(void* s) { return (int)((AlifSTEntryObject*)s)->coroutine; }
extern "C" int alifRustC_steNested(void* s) { return (int)((AlifSTEntryObject*)s)->nested; }

// ASDL union field accessors (ExprTy / ModuleTy). The generated structs have a
// union member V that Rust cannot mirror safely, so the few fields the port
// reads are fetched here.
extern "C" int alifRustC_astAttrCtx(void* e) { return (int)((Expr*)e)->V.attribute.ctx; }
extern "C" void* alifRustC_astAttrAttr(void* e) { return (void*)((Expr*)e)->V.attribute.attr; }
extern "C" void* alifRustC_astModuleBody(void* m) { return (void*)((Module*)m)->V.module.body; }

// ALIF_ID singletons the compiler uses (AlifCore_GlobalString.h macro).
extern "C" void* alifRustC_idClass() { return (void*)&ALIF_ID(__class__); }
extern "C" void* alifRustC_idClassDict() { return (void*)&ALIF_ID(__classDict__); }

// Singletons the compiler code names directly.
extern "C" void* alifRustC_ellipsis() { return (void*)ALIF_ELLIPSIS; }
extern "C" void* alifRustC_excKeyError() { return (void*)_alifExcKeyError_; }
extern "C" void* alifRustC_excSystemError() { return (void*)_alifExcSystemError_; }

// Tuple macros the generated code names directly.
extern "C" void* alifRustC_tupleGetItem(void* t, int64_t i) { return (void*)ALIFTUPLE_GET_ITEM((AlifObject*)t, (AlifSizeT)i); }
extern "C" long long alifRustC_tupleGetSize(void* t) { return (long long)ALIFTUPLE_GET_SIZE((AlifObject*)t); }
extern "C" void alifRustC_tupleSetItem(void* t, int64_t i, void* v) { ALIFTUPLE_SET_ITEM((AlifObject*)t, (AlifSizeT)i, (AlifObject*)v); }
extern "C" int alifRustC_tupleCheckExact(void* t) { return (int)ALIFTUPLE_CHECKEXACT((AlifObject*)t); }

// Object singletons the compiler code names via the parser's helpers.
extern "C" void* alifRustC_alifTrue() { return (void*)ALIF_TRUE; }
extern "C" void* alifRustC_alifFalse() { return (void*)ALIF_FALSE; }
extern "C" void* alifRustC_alifNone() { return (void*)ALIF_NONE; }

extern "C" void* alifRustC_astInteractiveBody(void* m) { return (void*)((Module*)m)->V.interactive.body; }
extern "C" void* alifRustC_astExpressionBody(void* m) { return (void*)((Module*)m)->V.expression.body; }

extern "C" int alifRustC_astModuleType(void* m) { return (int)((Module*)m)->type; }

// Macro-only helpers the generated code names directly.
extern "C" void* alifRustC_str_dotLocals(void) { return &ALIF_STR(DotLocals); }
extern "C" void* alifRustC_latin1Chr(char c) { return (void*)ALIF_LATIN1_CHR(c); }
extern "C" int alifRustC_frozenSetCheckExact(void* o) { return ALIFFROZENSET_CHECKEXACT((AlifObject*)o); }
extern "C" int64_t alifRustC_setGetSize(void* o) { return ALIFSET_GET_SIZE((AlifObject*)o); }

// `start_location` is a static inside AlifCompile.cpp, so its four lines are
// repeated here with the same macros rather than called.
extern "C" void alifRustC_startLocation(void* _stmts, void* out) {
    if (ASDL_SEQ_LEN((ASDLStmtSeq*)_stmts) > 0) {
        StmtTy st = (StmtTy)ASDL_SEQ_GET((ASDLStmtSeq*)_stmts, 0);
        *(AlifSourceLocation*)out = SRC_LOCATION_FROM_AST(st);
    } else {
        *(AlifSourceLocation*)out = AlifSourceLocation{1, 1, 0, 0};
    }
}

// `constsDict_keysInorder` is a static inside AlifCompile.cpp; its body is
// repeated here with the same macros so the Rust side can call it.
extern "C" void* alifRustC_constsDictKeysInorder(void* _dict) {
    AlifObject* consts{}, * k{}, * v{};
    AlifSizeT i{}, pos = 0, size = ALIFDICT_GET_SIZE((AlifObject*)_dict);
    consts = alifList_new(size);
    if (consts == nullptr) return nullptr;
    while (alifDict_next((AlifObject*)_dict, &pos, &k, &v)) {
        i = alifLong_asLong(v);
        if (ALIFTUPLE_CHECKEXACT(k)) {
            k = ALIFTUPLE_GET_ITEM(k, 1);
        }
        ALIFLIST_SET_ITEM(consts, i, ALIF_NEWREF(k));
    }
    return consts;
}

// AlifSTEntryObject bitfields a Rust mirror cannot reproduce.
extern "C" int alifRustC_steVarArgs(void* _ste) { return ((AlifSTEntryObject*)_ste)->varArgs; }
extern "C" int alifRustC_steVarKeywords(void* _ste) { return ((AlifSTEntryObject*)_ste)->varKeywords; }
extern "C" int alifRustC_steHasDocstring(void* _ste) { return ((AlifSTEntryObject*)_ste)->hasDocstring; }

// The optimization level from the global config, without exposing the config struct.
extern "C" int alifRustC_getConfigOptimizationLevel(void) { return _alif_getConfig()->optimizationLevel; }

// alifErr_format is variadic, so it cannot be declared in Rust. Each call site
// gets a fixed-arity bridge; the arguments after the format are objects for %R.
extern "C" int alifRustC_errFormat1(void* _exc, const char* _fmt, int _a1) {
    return alifErr_format(reinterpret_cast<AlifObject*>(_exc), _fmt, _a1) == nullptr ? -1 : 0;
}
extern "C" int alifRustC_errFormat6(void* _exc, const char* _fmt,
        void* _a1, void* _a2, void* _a3, void* _a4, void* _a5, void* _a6) {
    return alifErr_format(reinterpret_cast<AlifObject*>(_exc), _fmt,
                          reinterpret_cast<AlifObject*>(_a1), reinterpret_cast<AlifObject*>(_a2),
                          reinterpret_cast<AlifObject*>(_a3), reinterpret_cast<AlifObject*>(_a4),
                          reinterpret_cast<AlifObject*>(_a5), reinterpret_cast<AlifObject*>(_a6)) == nullptr ? -1 : 0;
}
