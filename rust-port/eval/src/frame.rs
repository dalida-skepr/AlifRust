//! Layout mirrors for the three structs the loop touches every instruction.
//!
//! Verified against the C++ side by `layoutcheck.cpp` (16 numbers, all must
//! match). Nothing else about these structs is mirrored: fields the loop does
//! not read stay unmodelled, and anything that is not in the hot path is
//! reached through a bridge instead.

use core::ffi::c_void;

/// `union AlifStackRef { uintptr_t bits; }` - a tagged pointer, low bit set
/// means the object is immortal and the reference is deferred.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlifStackRef {
    pub bits: usize,
}

impl AlifStackRef {
    #[inline(always)]
    pub fn asObjectBorrow(self) -> *mut c_void {
        (self.bits & !1) as *mut c_void
    }
}

/// `union AlifCodeUnit { uint16_t cache; struct { uint8_t code; uint8_t arg; } op; }`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlifCodeUnit {
    pub word: u16,
}

impl AlifCodeUnit {
    #[inline(always)]
    pub fn code(self) -> u8 {
        (self.word & 0xFF) as u8
    }
    #[inline(always)]
    pub fn arg(self) -> u8 {
        (self.word >> 8) as u8
    }
}

/// `class AlifInterpreterFrame` from AlifCore_Frame.h. `localsPlus` is a
/// one-element array in C and runs into the rest of the frame, so in Rust it
/// is addressed through `localsPlus()` and never indexed directly.
#[repr(C)]
pub struct AlifInterpreterFrame {
    pub executable: AlifStackRef,
    pub previous: *mut AlifInterpreterFrame,
    pub funcObj: AlifStackRef,
    pub globals: *mut c_void,
    pub builtins: *mut c_void,
    pub locals: *mut c_void,
    pub frameObj: *mut c_void,
    pub instrPtr: *mut AlifCodeUnit,
    pub tlbcIndex: i32,
    pub stackPointer: *mut AlifStackRef,
    pub returnOffset: u16,
    pub owner: u8,
    pub localsPlus: [AlifStackRef; 1],
}

impl AlifInterpreterFrame {
    #[inline(always)]
    pub fn localsPlus(&self) -> *mut AlifStackRef {
        self.localsPlus.as_ptr() as *mut AlifStackRef
    }
}
