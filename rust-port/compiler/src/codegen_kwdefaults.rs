//! `codegen_kwOnlyDefaults`: the mapping of keyword-only parameters to their defaults.
//!
//! For every keyword-only argument that has a default: mangle its name, push the name and the
//! default value, and count it. If anything was counted, emit `BUILD_MAP` with that count and
//! return 1; otherwise return 0. The count and the decision to build the map are the logic and
//! live here. The bridges read one element, mangle one name, or emit one instruction.
//!
//! `Location` comes in as a handle from the C++ caller and is forwarded untouched, so no C++
//! class layout is mirrored in Rust.

use core::ffi::c_void;

use crate::AlifIntT;
use crate::AlifSizeT;

pub type AlifCompiler = c_void;
pub type AlifObject = c_void;
pub type ArgSeq = c_void;
pub type ExprSeq = c_void;
pub type ExprTy = *mut c_void;
pub type Loc = c_void;

extern "C" {
    fn alifRustC_codegen_kwArgsLen(_seq: *mut ArgSeq) -> AlifSizeT;
    fn alifRustC_codegen_kwArgName(_seq: *mut ArgSeq, _i: AlifSizeT) -> *mut AlifObject;
    fn alifRustC_codegen_kwDefaultAt(_seq: *mut ExprSeq, _i: AlifSizeT) -> ExprTy;
    fn alifRustC_codegen_kwMangle(
        _c: *mut AlifCompiler,
        _name: *mut AlifObject,
    ) -> *mut AlifObject;
    fn alifRustC_codegen_kwLoadConstNew(
        _c: *mut AlifCompiler,
        _loc: *mut Loc,
        _o: *mut AlifObject,
    ) -> AlifIntT;
    fn alifRustC_codegen_kwVisit(_c: *mut AlifCompiler, _e: ExprTy) -> AlifIntT;
    fn alifRustC_codegen_kwBuildMap(
        _c: *mut AlifCompiler,
        _loc: *mut Loc,
        _count: AlifIntT,
    ) -> AlifIntT;
}

/// `codegen_kwOnlyDefaults`. ترجع 1 لو اتبنى قاموس، 0 لو مفيش افتراضيات، -1 عند الخطأ.
#[no_mangle]
pub unsafe extern "C" fn alifRustCodegen_kwOnlyDefaults(
    _c: *mut AlifCompiler,
    _loc: *mut Loc,
    _kwOnlyArgs: *mut ArgSeq,
    _kwDefaults: *mut ExprSeq,
) -> AlifIntT {
    let n = alifRustC_codegen_kwArgsLen(_kwOnlyArgs);
    let mut defaultCount: AlifIntT = 0;
    let mut i: AlifSizeT = 0;
    while i < n {
        let argName = alifRustC_codegen_kwArgName(_kwOnlyArgs, i);
        let default_ = alifRustC_codegen_kwDefaultAt(_kwDefaults, i);
        if !default_.is_null() {
            defaultCount += 1;
            let mangled = alifRustC_codegen_kwMangle(_c, argName);
            if mangled.is_null() {
                return -1;
            }
            if alifRustC_codegen_kwLoadConstNew(_c, _loc, mangled) < 0 {
                return -1;
            }
            if alifRustC_codegen_kwVisit(_c, default_) < 0 {
                return -1;
            }
        }
        i += 1;
    }
    if defaultCount != 0 {
        if alifRustC_codegen_kwBuildMap(_c, _loc, defaultCount) < 0 {
            return -1;
        }
        return 1;
    }
    0
}
