// Rust port of AlifCore's compiler. Stage 1: state mirrors, verified against
// sizeof/offsetof before any logic is written.
#![allow(non_snake_case, non_camel_case_types, dead_code)]
mod codegen_slice;
mod codegen_call;
mod codegen_compare;
mod codegen_return;
mod codegen_decorators;
mod codegen_kwdefaults;
mod codegen_compare_chain;
mod codegen_callcheck;
use core::ffi::c_void;

pub type AlifIntT = i32;
pub type AlifSizeT = i64;

pub const MAXBLOCKS: usize = 21;

/// The C code spells `AlifObject*` everywhere; the port keeps objects as void pointers.
pub type AlifObject = c_void;

// Constants that AlifCompile.cpp gets from its headers or its own #defines.
pub const CELL: AlifIntT = 5;
// Code flags (Include/Main/Code.h)
pub const CO_OPTIMIZED: AlifIntT = 0x0001;
// AlifCompilerOpType (AlifCore_Compile.h)
pub type AlifCompilerOpType = AlifIntT;
pub const Compiler_Op_Fast: AlifIntT = 0;
pub const Compiler_Op_Global: AlifIntT = 1;
pub const Compiler_Op_DeRef: AlifIntT = 2;
pub const Compiler_Op_Name: AlifIntT = 3;
pub const CO_NEWLOCALS: AlifIntT = 0x0002;
pub const CO_VARARGS: AlifIntT = 0x0004;
pub const CO_VARKEYWORDS: AlifIntT = 0x0008;
pub const CO_NESTED: AlifIntT = 0x0010;
pub const CO_GENERATOR: AlifIntT = 0x0020;
pub const CO_COROUTINE: AlifIntT = 0x0080;
pub const CO_ITERABLE_COROUTINE: AlifIntT = 0x0100;
pub const CO_ASYNC_GENERATOR: AlifIntT = 0x0200;
pub const FREE: AlifIntT = 4;
pub const DEF_GLOBAL: AlifIntT = 1;
pub const DEF_LOCAL: AlifIntT = 2;
pub const DEF_PARAM: AlifIntT = 2 << 1;
pub const DEF_NONLOCAL: AlifIntT = 2 << 2;
pub const DEF_FREE_CLASS: AlifIntT = 2 << 5;
pub const DEF_COMP_CELL: AlifIntT = 2 << 10;
// BlockType_ (AlifCore_SymTable.h)
pub const Function_Block: AlifIntT = 0;
pub const Class_Block: AlifIntT = 1;
pub const Module_Block: AlifIntT = 2;
pub const Annotation_Block: AlifIntT = 3;
pub const Type_Alias_Block: AlifIntT = 4;
pub const Type_Parameters_Block: AlifIntT = 5;
pub const Type_Variable_Block: AlifIntT = 6;
// ExprContext_ (AlifCore_AST.h)
pub const Load: AlifIntT = 1;
pub const Store: AlifIntT = 2;
pub const Del: AlifIntT = 3;
pub const Compiler_Scope_Module: AlifIntT = 0;
pub const Compiler_Scope_Class: AlifIntT = 1;
pub const Compiler_Scope_Function: AlifIntT = 2;
pub const Compiler_Scope_Async_Function: AlifIntT = 3;
pub const Compiler_Scope_Lambda: AlifIntT = 4;
pub const Compiler_Scope_Comprehension: AlifIntT = 5;
pub const Compiler_Scope_Annotations: AlifIntT = 6;

#[inline] pub fn capsule_name() -> *const u8 {
    b"AlifCompile.cpp AlifCompiler unit\0".as_ptr()
}


/// Mirror of AlifCompilerInlinedComprehensionState; the transpiler needs the
/// real type so that field accesses on a state pointer type-check.
#[repr(C)]
pub struct AlifCompilerInlinedComprehensionState {
    pub pushedLocals: *mut c_void,
    pub tempSymbols: *mut c_void,
    pub fastHidden: *mut c_void,
    pub cleanup: AlifJumpTargetLabel,
}

/// Token mirror, only so the generated casts have a type to name. The compiler
/// never inspects a token beyond the location fields it takes from the parser.
#[repr(C)]
pub struct AlifPToken {
    pub type_: AlifIntT,
    pub bytes: *mut c_void,
    pub level: AlifIntT,
    pub lineNo: AlifIntT,
    pub colOffset: AlifIntT,
    pub endLineNo: AlifIntT,
    pub endColOffset: AlifIntT,
    pub memo: *mut c_void,
    pub data: *mut c_void,
}

/// The compiler's own macros in AlifCompile.cpp: `#define ERROR -1` / `#define SUCCESS 0`.
extern "C" {
    /// The KeyError exception type, declared in AlifCore's exception table.
    pub static mut _alifExcKeyError_: *mut c_void;
    /// Parser-side helpers the generated rules call; provided by the parser crate's bridges.
    pub fn alifRustP_errOccurred() -> AlifIntT;
    /// Macro-only helpers, bridged because Rust cannot expand the C macros.
    pub fn alifRustC_str_dotLocals() -> *mut c_void;
    pub fn alifRustC_startLocation(_stmts: *mut c_void, out: *mut c_void);
    pub fn alifRustC_constsDictKeysInorder(_dict: *mut c_void) -> *mut c_void;
    pub fn alifRustC_latin1Chr(c: i8) -> *mut c_void;
    pub fn alifRustC_increfOnly(o: *mut c_void);
    pub fn alifRustC_frozenSetCheckExact(o: *mut c_void) -> AlifIntT;
    pub fn alifRustC_setGetSize(o: *mut c_void) -> i64;
    pub fn alifRustAST_nameOf(e: *mut c_void) -> *mut c_void;
    pub fn alifRustAST_compVal(c: *mut c_void) -> *mut c_void;
    /// Clears one AlifObject* slot the way the C++ ALIF_CLEAR macro does.
    pub fn alifRustC_clearObj(slot: *mut c_void);
    pub fn alifRustC_decref(o: *mut c_void);
    pub fn alifRustC_xdecref(o: *mut c_void);
    pub fn alifRustC_newref(o: *mut c_void) -> *mut c_void;
}

// مرآة الشجرة مولَّدة من AlifCore_AST.h؛ تُضمَّن بالمصدر لا كاعتماد على كريت objects
// حتى لا يدخل كود objects في أرشيف compiler.
pub mod ast_mirror {
    // الملف المولَّد يستعمل c_void بلا استيراد، فنستورده قبل تضمينه بالمصدر.
    use core::ffi::c_void;
    include!("../../objects/src/ast_mirror_gen.rs");
}

pub const ERROR: AlifIntT = -1;
pub const SUCCESS: AlifIntT = 0;

// Enum and flag constants the generated code names directly, taken from the
// Alif headers: ExprK_/ModK_ enums, the symtable scope macros, and the code and
// compiler flag masks.
pub const NameK: i32 = 25;            // AlifCore_AST.h: ExprK_ (BoolOpK = 1 ... SliceK = 27)
pub const ModuleK: i32 = 1;         // AlifCore_AST.h: ModK_
pub const InteractiveK: i32 = 2;    // AlifCore_AST.h: ModK_
pub const ExpressionK: i32 = 3;       // AlifCore_AST.h: ModK_ (ModuleK = 1)
pub const LOCAL: i32 = 1;             // AlifCore_SymTable.h
pub const GLOBAL_EXPLICIT: i32 = 2;   // AlifCore_SymTable.h
pub const GLOBAL_IMPLICIT: i32 = 3;   // AlifCore_SymTable.h
pub const CO_HAS_DOCSTRING: i32 = 0x4000000;   // Code.h
pub const ALIFCF_MASK: i32 = 0x1FE0000;        // AlifCompile.h: the CO_FUTURE_* bits

#[repr(C)]
pub struct AlifSourceLocation {
    pub lineNo: AlifIntT,
    pub endLineNo: AlifIntT,
    pub colOffset: AlifIntT,
    pub endColOffset: AlifIntT,
}

#[repr(C)]
pub struct AlifJumpTargetLabel {
    pub id: AlifIntT,
}

#[repr(C)]
pub struct AlifFutureFeatures {
    pub features: AlifIntT,
    pub location: AlifSourceLocation,
}

#[repr(C)]
pub struct AlifCompilerFlags {
    pub flags: AlifIntT,
    pub featureVersion: AlifIntT,
}

#[repr(C)]
pub struct AlifCompileCodeUnitMetadata {
    pub name: *mut c_void,
    pub qualname: *mut c_void,
    pub consts: *mut c_void,
    pub names: *mut c_void,
    pub varnames: *mut c_void,
    pub cellvars: *mut c_void,
    pub freevars: *mut c_void,
    pub fasthidden: *mut c_void,
    pub argCount: AlifSizeT,
    pub posOnlyArgCount: AlifSizeT,
    pub kwOnlyArgCount: AlifSizeT,
    pub firstLineno: AlifIntT,
}

#[repr(C)]
pub struct AlifCompileFBlockInfo {
    pub type_: AlifIntT,
    pub block: AlifJumpTargetLabel,
    pub loc: AlifSourceLocation,
    pub exit: AlifJumpTargetLabel,
    pub datum: *mut c_void,
}

#[repr(C)]
pub struct CompilerUnit {
    pub ste: *mut c_void,
    pub scopeType: AlifIntT,
    pub private_: *mut c_void,
    pub staticAttributes: *mut c_void,
    pub deferredAnnotations: *mut c_void,
    pub instrSequence: *mut c_void,
    pub nfBlocks: AlifIntT,
    pub inInlinedComp: AlifIntT,
    pub fBlock: [AlifCompileFBlockInfo; MAXBLOCKS],
    pub metadata: AlifCompileCodeUnitMetadata,
}

#[repr(C)]
pub struct AlifCompiler {
    pub filename: *mut c_void,
    pub st: *mut c_void,
    pub future: AlifFutureFeatures,
    pub flags: AlifCompilerFlags,
    pub optimize: AlifIntT,
    pub interactive: AlifIntT,
    pub constCache: *mut c_void,
    pub u_: *mut CompilerUnit,
    pub stack: *mut c_void,
    pub saveNestedSeqs: bool,
}

/// Exports the C++ sizes and offsets so a checker can compare them with ours.
#[no_mangle]
pub extern "C" fn alifRustCompiler_layout(out: *mut usize) {
    unsafe {
        let v = out;
        let mut i = 0usize;
        macro_rules! put { ($e:expr) => { { *v.add(i) = $e; i += 1; } } }
        put!(core::mem::size_of::<AlifSourceLocation>());
        put!(core::mem::size_of::<AlifJumpTargetLabel>());
        put!(core::mem::size_of::<AlifFutureFeatures>());
        put!(core::mem::size_of::<AlifCompilerFlags>());
        put!(core::mem::size_of::<AlifCompileCodeUnitMetadata>());
        put!(core::mem::size_of::<AlifCompileFBlockInfo>());
        put!(core::mem::size_of::<CompilerUnit>());
        put!(core::mem::size_of::<AlifCompiler>());
        put!(core::mem::align_of::<AlifCompiler>());
        put!(core::mem::offset_of!(AlifCompiler, filename));
        put!(core::mem::offset_of!(AlifCompiler, st));
        put!(core::mem::offset_of!(AlifCompiler, future));
        put!(core::mem::offset_of!(AlifCompiler, flags));
        put!(core::mem::offset_of!(AlifCompiler, optimize));
        put!(core::mem::offset_of!(AlifCompiler, interactive));
        put!(core::mem::offset_of!(AlifCompiler, constCache));
        put!(core::mem::offset_of!(AlifCompiler, u_));
        put!(core::mem::offset_of!(AlifCompiler, stack));
        put!(core::mem::offset_of!(AlifCompiler, saveNestedSeqs));
        put!(core::mem::offset_of!(CompilerUnit, ste));
        put!(core::mem::offset_of!(CompilerUnit, scopeType));
        put!(core::mem::offset_of!(CompilerUnit, private_));
        put!(core::mem::offset_of!(CompilerUnit, staticAttributes));
        put!(core::mem::offset_of!(CompilerUnit, deferredAnnotations));
        put!(core::mem::offset_of!(CompilerUnit, instrSequence));
        put!(core::mem::offset_of!(CompilerUnit, nfBlocks));
        put!(core::mem::offset_of!(CompilerUnit, inInlinedComp));
        put!(core::mem::offset_of!(CompilerUnit, fBlock));
        put!(core::mem::offset_of!(CompilerUnit, metadata));
        put!(core::mem::offset_of!(AlifCompileCodeUnitMetadata, consts));
        put!(core::mem::offset_of!(AlifCompileCodeUnitMetadata, argCount));
        put!(core::mem::offset_of!(AlifCompileCodeUnitMetadata, firstLineno));
        put!(core::mem::offset_of!(AlifCompileFBlockInfo, datum));
    }
}

#[path = "rules.rs"]
pub mod rules;
// زائر جدول الرموز: إعلانات الجسور وأدوات قراءة الشجرة. لا يُستدعى من ++C بعد.
pub mod symtable;

// extramap generated: bridges for the remaining C helpers.
include!("extramap.rs");

extern "C" {
    pub fn alifRustC_listGetSize(l: *mut c_void) -> i64;
    pub fn alifRustC_listGetItem(l: *mut c_void, i: i64) -> *mut c_void;
    pub fn alifRustC_dictGetSize(d: *mut c_void) -> i64;
    pub fn alifRustC_symbolToScope(s: i64) -> i32;
    pub fn alifRustC_steSymbols(s: *mut c_void) -> *mut c_void;
    pub fn alifRustC_steVarNames(s: *mut c_void) -> *mut c_void;
    pub fn alifRustC_getConfigOptimizationLevel() -> i32;
    pub fn alifRustC_errFormat1(_exc: *mut c_void, _fmt: *const u8, _a1: i32) -> i32;
    pub fn alifRustC_errFormat6(_exc: *mut c_void, _fmt: *const u8,
                                _a1: *mut c_void, _a2: *mut c_void, _a3: *mut c_void,
                                _a4: *mut c_void, _a5: *mut c_void, _a6: *mut c_void) -> i32;
    pub fn alifRustC_steVarArgs(_ste: *mut c_void) -> i32;
    pub fn alifRustC_steVarKeywords(_ste: *mut c_void) -> i32;
    pub fn alifRustC_steHasDocstring(_ste: *mut c_void) -> i32;
    pub fn alifRustC_steName(s: *mut c_void) -> *mut c_void;
    pub fn alifRustC_steId(s: *mut c_void) -> *mut c_void;
    pub fn alifRustC_steChildren(s: *mut c_void) -> *mut c_void;
    pub fn alifRustC_steDirectives(s: *mut c_void) -> *mut c_void;
    pub fn alifRustC_steMangledNames(s: *mut c_void) -> *mut c_void;
    pub fn alifRustC_steType(s: *mut c_void) -> i32;
    pub fn alifRustC_steNeedsClassDict(s: *mut c_void) -> i32;
    pub fn alifRustC_steNeedsClassClosure(s: *mut c_void) -> i32;
    pub fn alifRustC_steGenerator(s: *mut c_void) -> i32;
    pub fn alifRustC_steCoroutine(s: *mut c_void) -> i32;
    pub fn alifRustC_steNested(s: *mut c_void) -> i32;
    pub fn alifRustC_astAttrCtx(e: *mut c_void) -> i32;
    pub fn alifRustC_astAttrAttr(e: *mut c_void) -> *mut c_void;
    pub fn alifRustC_astModuleBody(m: *mut c_void) -> *mut c_void;
    pub fn alifRustC_astInteractiveBody(m: *mut c_void) -> *mut c_void;
    pub fn alifRustC_astExpressionBody(m: *mut c_void) -> *mut c_void;
    pub fn alifRustC_astModuleType(m: *mut c_void) -> i32;
    pub fn alifRustC_idClass() -> *mut c_void;
    pub fn alifRustC_idClassDict() -> *mut c_void;
    pub fn alifRustC_ellipsis() -> *mut c_void;
    pub fn alifRustC_excKeyError() -> *mut c_void;
    pub fn alifRustC_excSystemError() -> *mut c_void;
    pub fn alifRustC_tupleGetItem(t: *mut c_void, i: i64) -> *mut c_void;
    pub fn alifRustC_tupleGetSize(t: *mut c_void) -> i64;
    pub fn alifRustC_tupleSetItem(t: *mut c_void, i: i64, v: *mut c_void);
    pub fn alifRustC_tupleCheckExact(t: *mut c_void) -> i32;
    pub fn alifRustC_alifTrue() -> *mut c_void;
    pub fn alifRustC_alifFalse() -> *mut c_void;
    pub fn alifRustC_alifNone() -> *mut c_void;
}
