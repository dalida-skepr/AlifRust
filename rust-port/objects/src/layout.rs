//! Every C++ struct this crate reads by offset, in one place.
//!
//! Rules, because four lanes append here and a wrong offset is a wrong answer rather
//! than a crash:
//!
//! 1. **Append only.** New structs go at the end of the file; nothing already here is
//!    reordered, renamed or moved. The field order *is* the contract with the C++ struct.
//! 2. **One struct per C++ struct**, `#[repr(C)]`, same field order, no `Default`, no
//!    `Drop`, no methods. A mirror that runs code is a mirror that can drift.
//! 3. **Every struct here is checked at startup** by `alifRustObjects_memoryLayoutCheck`
//!    against `offsetof` on the real C++ struct. A mirror without a check is refused.
//! 4. The check returns the 1-based index of the first disagreeing entry and the caller
//!    exits 1: a field number in the message, not a silent corruption later.
//!
//! Mirrors that are not part of the startup check (type-specific shapes used by one
//! function) stay in `lib.rs` next to the code that reads them.
//!
//! **Which mechanism, per struct:** one mechanism per struct, chosen by heat. A struct on
//! the hot path (`AlifObject`: the refcount and the type, touched by every operation) gets a
//! `#[repr(C)]` mirror here and direct field reads, because a call per field is the
//! regression we measured. A wide, cold struct (`AlifTypeObject`: ~50 fields, most read
//! once) gets `offsetof` accessors instead - no layout copy in Rust, so there is nothing to
//! drift, and `offsetof` takes the number from the same compiler that lays the struct out.
//! Two mechanisms on one struct are refused; two mechanisms on two structs, each chosen by
//! its own heat, are the design. `AlifTypeObject` also carries a `uint64_t flags` precisely
//! because `unsigned long` is 4 bytes on MSVC and 8 on Linux, so every field after it moves
//! between platforms - the strongest argument for `offsetof` over a hand-written mirror.
//!
//! Four mechanisms share the word "layout" in this port, and they are not competitors:
//! `#[repr(C)]` mirrors (here and in each crate that reads a struct) are checked against
//! `offsetof` **at startup**, and are the only kind this file holds; offset **constants**
//! (`rust-port/types/src/layout.rs`) are checked by `layoutcheck.cpp` **at build time**;
//! the syntax-tree mirror (`scripts/ast_mirror_gen.py`) and the types header generator
//! **generate code** from the C++ headers, so their output cannot drift by hand. One
//! struct may appear in more than one mechanism; none of them may skip the check that
//! belongs to it, and a `repr(C)` mirror missing from the startup check is refused.

use core::ffi::c_void;

use crate::AlifSizeT;

/// The fragment table, read by the allocator at startup and by the segment allocator.
///
/// The C++ `FragsBlock` is two words; the allocator reads `freeSize` before every
/// allocation, so it gets a mirror here - and a mirror is only safe if its offsets are
/// checked against the C++ ones at startup, which is what `memoryLayoutCheck` does.
#[repr(C)]
pub struct AlifFragsBlock {
    pub freeSize: usize,
    pub fSegs: *mut u8,
}

/// `AlifMemory`, the allocator's own state.
#[repr(C)]
pub struct AlifMemoryMirror {
    pub fragIdx: usize,
    pub fragMem: AlifFragsBlock,
    pub curSegIdx: usize,
    pub freedSegms: *mut u8,
    pub freeBlocksNum: usize,
    pub headBlock: *mut u8,
    pub currentBlock: *mut u8,
    pub rawAllocSize: usize,
    pub objNums: usize,
}

/// The object header: `AlifObject.h:33`. The reference increment writes these fields
/// directly, so a wrong offset here is every object in the program.
#[repr(C)]
pub struct AlifObjectMirror {
    pub threadID: usize,
    pub padding: u16,
    pub mutexBits: u8,
    pub gcBits: u8,
    pub refLocal: u32,
    pub refShared: AlifSizeT,
    pub tp: *mut c_void,
}

/// `AlifCellObject` (`CellObject.h:10`): the object header plus the single reference a
/// closure's free variable lives in. One field, so the check is size and that one offset.
#[repr(C)]
pub struct AlifCellMirror {
    pub objBase: AlifObjectMirror,
    pub refValue: *mut c_void,
}

/// `Opaque` (`Code.h:175`) inside `AlifCodeAddressRange`: the cursor over the line table.
/// The field order is `computedLine` first, then the two pointers, and the padding after
/// `computedLine` is part of the layout.
#[repr(C)]
pub struct AlifOpaqueMirror {
    pub computedLine: i32,
    pub loNext: *const u8,
    pub limit: *const u8,
}

/// `AlifCodeAddressRange` (`Code.h:182`): three counters then the cursor. The reader writes
/// every field of it, so a wrong offset here is a wrong line number in every traceback.
#[repr(C)]
pub struct AlifCodeAddressRangeMirror {
    pub start: i32,
    pub end: i32,
    pub line: i32,
    pub opaque: AlifOpaqueMirror,
}

/// `AlifCodeObject` (`Code.h:73`, expanded from `ALIFCODE_DEF(1)`): the var-object header,
/// then the fields in the order the macro declares them, then `coTlbc` (the thread-local
/// bytecode array) and the one code unit of adaptive bytecode. The order here is the order
/// after expansion, which is what `offsetof` sees - not the order the macro's text suggests.
#[repr(C)]
pub struct AlifCodeObjectMirror {
    pub objBase: AlifObjectMirror,
    pub objSize: isize,
    pub consts: *mut c_void,
    pub names: *mut c_void,
    pub exceptiontable: *mut c_void,
    pub flags: i32,
    pub argCount: i32,
    pub posOnlyArgCount: i32,
    pub kwOnlyArgCount: i32,
    pub stackSize: i32,
    pub firstLineno: i32,
    pub nLocalsPlus: i32,
    pub frameSize: i32,
    pub nLocals: i32,
    pub nCellVars: i32,
    pub nFreeVars: i32,
    pub version: u32,
    pub localsPlusNames: *mut c_void,
    pub localsPlusKinds: *mut c_void,
    pub filename: *mut c_void,
    pub name: *mut c_void,
    pub qualname: *mut c_void,
    pub lineTable: *mut c_void,
    pub weakRefList: *mut c_void,
    pub executors: *mut c_void,
    pub cached: *mut c_void,
    pub instrumentationVersion: usize,
    pub monitoring: *mut c_void,
    pub uniqueID: i64,
    pub firstTraceable: i32,
    pub extra: *mut c_void,
    pub coTlbc: *mut c_void,
    pub codeAdaptive: [u8; 1],
}

/// `AlifCodeConstructor` (`AlifCore_Code.h:101`): the plain struct a code object is built
/// from. Seventeen fields, no methods, so it is mirrored and read directly - reading it
/// through an accessor bridge would add three crossings to a function that already needs
/// eight, and would leave `_con->stackSize = 1` (the C++ fix-up) unwritable.
#[repr(C)]
pub struct AlifCodeConstructorMirror {
    pub filename: *mut c_void,
    pub name: *mut c_void,
    pub qualname: *mut c_void,
    pub flags: i32,
    pub code: *mut c_void,
    pub firstLineno: i32,
    pub lineTable: *mut c_void,
    pub consts: *mut c_void,
    pub names: *mut c_void,
    pub localsPlusNames: *mut c_void,
    pub localsPlusKinds: *mut c_void,
    pub argCount: i32,
    pub posOnlyArgCount: i32,
    pub kwOnlyArgCount: i32,
    pub stackSize: i32,
    pub exceptionTable: *mut c_void,
}


/// `AlifMethodDef` (`MethodObject.h:21`): a builtin method's name, entry point and flags.
#[repr(C)]
pub struct AlifMethodDefMirror {
    pub name: *const u8,
    pub method: *mut c_void,
    pub flags: i32,
}

/// `AlifCPPFunctionObject` (`MethodObject.h:61`): a builtin function, or the head of a
/// builtin method. The vector-call slot sits at the end, where the type object points.
#[repr(C)]
pub struct AlifCPPFunctionMirror {
    pub objBase: AlifObjectMirror,
    pub ml_: *mut c_void,
    pub self_: *mut c_void,
    pub module_: *mut c_void,
    pub weakRefList: *mut c_void,
    pub vectorCall: *mut c_void,
}

/// `AlifCPPMethodObject` (`MethodObject.h:75`): the same head plus the class it is bound to.
#[repr(C)]
pub struct AlifCPPMethodMirror {
    pub func: AlifCPPFunctionMirror,
    pub class_: *mut c_void,
}

/// `AlifDescrObject` (`DescrObject.h:102`): the head every descriptor shares - the type it
/// applies to, its name, and its qualified name.
#[repr(C)]
pub struct AlifDescrMirror {
    pub objBase: AlifObjectMirror,
    pub type_: *mut c_void,
    pub name: *mut c_void,
    pub qualname: *mut c_void,
}

/// `AlifMethodDescrObject` (`DescrObject.h:116`): a builtin method of a type, plus the
/// vector-call entry point its flags chose.
#[repr(C)]
pub struct AlifMethodDescrMirror {
    pub common: AlifDescrMirror,
    pub method: *mut c_void,
    pub vectorCall: *mut c_void,
}

/// `AlifBaseExceptionObject` (`AlifErrors.h:141`, the `ALIFEXCEPTION_HEAD` macro): the object
/// header, then dict, args, notes, traceback, context, cause, and one `char` flag. The three
/// getters in `exceptions.rs` read three of those fields directly, so every offset here is
/// checked at startup.
#[repr(C)]
pub struct AlifBaseExceptionMirror {
    pub objBase: AlifObjectMirror,
    pub dict: *mut c_void,
    pub args: *mut c_void,
    pub notes: *mut c_void,
    pub traceback: *mut c_void,
    pub context: *mut c_void,
    pub cause: *mut c_void,
    pub suppressContext: i8,
}

/// `AlifTypeObject` (AlifObject.h:479) - البادئة حتى `setAttro` فقط، وهي كل ما تحتاجه
/// دالة الخواص. الحقول بعدها (flags وما بعده) لا تُقرأ من رست بعد، فلا تُنسخ.
#[repr(C)]
pub struct AlifTypeMirror {
    pub objBase: AlifObjectMirror,
    pub objSize: AlifSizeT,
    pub name: *const u8,
    pub basicSize: AlifSizeT,
    pub itemSize: AlifSizeT,
    pub dealloc: *mut c_void,
    pub vectorCallOffset: AlifSizeT,
    pub getAttr: *mut c_void,
    pub setAttr: *mut c_void,
    pub repr: *mut c_void,
    pub asNumber: *mut c_void,
    pub asSequence: *mut c_void,
    pub asMapping: *mut c_void,
    pub hash: *mut c_void,
    pub call: *mut c_void,
    pub str: *mut c_void,
    pub getAttro: *mut c_void,
    pub setAttro: *mut c_void,
    pub asBuffer: *mut c_void,
    pub flags: u64,
    pub doc: u8,
    pub traverse: *mut c_void,
    pub clear: *mut c_void,
    pub richCompare: *mut c_void,
    pub weakListOffset: AlifSizeT,
    pub iter: *mut c_void,
    pub iterNext: *mut c_void,
    pub methods: *mut c_void,
    pub members: *mut c_void,
    pub getSet: *mut c_void,
    pub base: *mut c_void,
    pub dict: *mut c_void,
    pub descrGet: *mut c_void,
    pub descrSet: *mut c_void,
}
