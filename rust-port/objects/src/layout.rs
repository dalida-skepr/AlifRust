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
