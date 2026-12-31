//! `FlowGraph.cpp` — نقل `calculate_stackDepth` (عمق مكدّس التشغيل لكل كتلة).
//!
//! الحقول تُقرأ عبر جسور في `FlowGraph.cpp` نفسها لا عبر مرآة بنية، لأن
//! `AlifCFGBasicBlock` فيه حقول بتات و`AlifSourceLocation` داخلي، فأي مرآة
//! ستكون تخمينًا لتخطيط لم يُختبر. الجسور تقرأ الحقل في مكانه الأصلي.

use core::ffi::{c_char, c_int};

type P = *mut core::ffi::c_void;

extern "C" {
    fn alifRustC_cfgEntryBlock(g: P) -> P;
    fn alifRustC_cfgNext(b: P) -> P;
    fn alifRustC_cfgIUsed(b: P) -> i32;
    fn alifRustC_cfgInstr(b: P) -> P;
    fn alifRustC_cfgStartDepth(b: P) -> i32;
    fn alifRustC_cfgSetStartDepth(b: P, d: i32);
    fn alifRustC_cfgOpcode(i: P) -> i32;
    fn alifRustC_cfgOparg(i: P) -> i32;
    fn alifRustC_cfgTarget(i: P) -> P;
    fn alifRustC_cfgInstrSize() -> i32;
    fn alifRustC_cfgStackEffect(op: i32, arg: i32, jump: i32) -> i32;
    fn alifRustC_cfgInvalidEffect() -> i32;
    fn alifRustC_cfgHasTarget(op: i32) -> i32;
    fn alifRustC_cfgIsUncondJump(op: i32) -> i32;
    fn alifRustC_cfgIsScopeExit(op: i32) -> i32;
    fn alifRustC_cfgMakeStack(entry: P) -> P;
    fn alifRustC_cfgStackPush(sp: *mut P, b: P, d: i32) -> i32;
    fn alifRustC_cfgMemFree(p: P);
    fn alifRustC_cfgErrEffect(op: i32, arg: i32);
    fn alifRustC_cfgErrDepth();
}

const INT_MIN: i32 = i32::MIN;
const ERROR: c_int = -1;

/// `calculate_stackDepth(cfg)` — يحسب أقصى عمق مكدّس بمرور على الكتل.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgStackDepth(g: P) -> c_int {
    let entry = alifRustC_cfgEntryBlock(g);
    let mut b = entry;
    while !b.is_null() {
        alifRustC_cfgSetStartDepth(b, INT_MIN);
        b = alifRustC_cfgNext(b);
    }
    let stack = alifRustC_cfgMakeStack(entry);
    if stack.is_null() {
        return ERROR;
    }
    let mut stack_depth: c_int = -1;
    let mut max_depth: i32 = 0;
    let mut sp: *mut P = stack as *mut P;
    let base: *mut P = stack as *mut P;
    if alifRustC_cfgStackPush(&mut sp as *mut *mut P as *mut P, entry, 0) < 0 {
        alifRustC_cfgMemFree(stack);
        return stack_depth;
    }
    while sp != base {
        sp = sp.sub(1);
        let bb = *sp;
        let mut depth = alifRustC_cfgStartDepth(bb);
        let mut next = alifRustC_cfgNext(bb);
        let instr = alifRustC_cfgInstr(bb);
        let isize_ = alifRustC_cfgInstrSize() as isize;
        let used = alifRustC_cfgIUsed(bb);
        let mut i: i32 = 0;
        while i < used {
            let inst = instr.offset((i as isize) * isize_);
            let op = alifRustC_cfgOpcode(inst);
            let arg = alifRustC_cfgOparg(inst);
            let mut effect = alifRustC_cfgStackEffect(op, arg, 0);
            if effect == alifRustC_cfgInvalidEffect() {
                alifRustC_cfgErrEffect(op, arg);
                alifRustC_cfgMemFree(stack);
                return stack_depth;
            }
            let new_depth = depth + effect;
            if new_depth < 0 {
                alifRustC_cfgErrDepth();
                alifRustC_cfgMemFree(stack);
                return stack_depth;
            }
            if new_depth > max_depth {
                max_depth = new_depth;
            }
            if alifRustC_cfgHasTarget(op) != 0 {
                effect = alifRustC_cfgStackEffect(op, arg, 1);
                if effect == alifRustC_cfgInvalidEffect() {
                    alifRustC_cfgErrEffect(op, arg);
                    alifRustC_cfgMemFree(stack);
                    return stack_depth;
                }
                let target_depth = depth + effect;
                if target_depth > max_depth {
                    max_depth = target_depth;
                }
                if alifRustC_cfgStackPush(&mut sp as *mut *mut P as *mut P, alifRustC_cfgTarget(inst), target_depth) < 0 {
                    alifRustC_cfgMemFree(stack);
                    return stack_depth;
                }
            }
            depth = new_depth;
            if alifRustC_cfgIsUncondJump(op) != 0 || alifRustC_cfgIsScopeExit(op) != 0 {
                next = core::ptr::null_mut();
                break;
            }
            i += 1;
        }
        if !next.is_null() && alifRustC_cfgStackPush(&mut sp as *mut *mut P as *mut P, next, depth) < 0 {
            alifRustC_cfgMemFree(stack);
            return stack_depth;
        }
    }
    stack_depth = max_depth;
    alifRustC_cfgMemFree(stack);
    stack_depth
}

#[allow(dead_code)]
fn _unused(_: *const c_char) {}
