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


// ── normalize_jumps: قلب القفزات الشرطية الراجعة إلى أمامية ──────────────
extern "C" {
    fn alifRustC_cfgLastInstr(b: P) -> P;
    fn alifRustC_cfgIsJumpInstr(i: P) -> i32;
    fn alifRustC_cfgNewBlock(g: P) -> P;
    fn alifRustC_cfgAddJumpLoc(b: P, op: i32, t: P, src: P) -> i32;
    fn alifRustC_cfgVisited(b: P) -> i32;
    fn alifRustC_cfgSetVisited(b: P, v: i32);
    fn alifRustC_cfgCold(b: P) -> i32;
    fn alifRustC_cfgSetCold(b: P, v: i32);
    fn alifRustC_cfgSetNext(b: P, n: P);
    fn alifRustC_cfgSetOpcode(i: P, op: i32);
    fn alifRustC_cfgSetTarget(i: P, t: P);
    fn alifRustC_cfgOpPopJumpIfNotNone() -> i32;
    fn alifRustC_cfgOpPopJumpIfNone() -> i32;
    fn alifRustC_cfgOpPopJumpIfFalse() -> i32;
    fn alifRustC_cfgOpPopJumpIfTrue() -> i32;
    fn alifRustC_cfgOpJump() -> i32;
}

const SUCCESS: c_int = 0;

/// `normalizeJumps_inBlock` — يحوّل القفزة الشرطية الراجعة إلى شرطية أمامية
/// تليها قفزة مطلقة، فيبقى مسار التنفيذ نفسه ويصير الرسم البياني قابلًا للتحليل.
unsafe fn normalize_jumps_in_block(g: P, b: P) -> c_int {
    let last = alifRustC_cfgLastInstr(b);
    if last.is_null()
        || alifRustC_cfgIsJumpInstr(last) == 0
        || alifRustC_cfgIsUncondJump(alifRustC_cfgOpcode(last)) != 0
    {
        return SUCCESS;
    }
    let target = alifRustC_cfgTarget(last);
    if alifRustC_cfgVisited(target) == 0 {
        return SUCCESS;
    }
    let op = alifRustC_cfgOpcode(last);
    let reversed = if op == alifRustC_cfgOpPopJumpIfNotNone() {
        alifRustC_cfgOpPopJumpIfNone()
    } else if op == alifRustC_cfgOpPopJumpIfNone() {
        alifRustC_cfgOpPopJumpIfNotNone()
    } else if op == alifRustC_cfgOpPopJumpIfFalse() {
        alifRustC_cfgOpPopJumpIfTrue()
    } else if op == alifRustC_cfgOpPopJumpIfTrue() {
        alifRustC_cfgOpPopJumpIfFalse()
    } else {
        0
    };
    let backwards = alifRustC_cfgNewBlock(g);
    if backwards.is_null() {
        return ERROR;
    }
    if alifRustC_cfgAddJumpLoc(backwards, alifRustC_cfgOpJump(), target, last) < 0 {
        return ERROR;
    }
    alifRustC_cfgSetOpcode(last, reversed);
    alifRustC_cfgSetTarget(last, alifRustC_cfgNext(b));
    alifRustC_cfgSetCold(backwards, alifRustC_cfgCold(b));
    alifRustC_cfgSetNext(backwards, alifRustC_cfgNext(b));
    alifRustC_cfgSetNext(b, backwards);
    SUCCESS
}

/// `normalize_jumps(cfg)` — يمسح الكتل مرتين: تصفير `visited` ثم التطبيع.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgNormalizeJumps(g: P) -> c_int {
    let entry = alifRustC_cfgEntryBlock(g);
    let mut b = entry;
    while !b.is_null() {
        alifRustC_cfgSetVisited(b, 0);
        b = alifRustC_cfgNext(b);
    }
    let mut b = entry;
    while !b.is_null() {
        alifRustC_cfgSetVisited(b, 1);
        if normalize_jumps_in_block(g, b) < 0 {
            return ERROR;
        }
        b = alifRustC_cfgNext(b);
    }
    SUCCESS
}


// ── label_exceptionTargets: إسناد هدف الاستثناء لكل تعليمة ───────────────
extern "C" {
    fn alifRustC_cfgIsBlockPush(i: P) -> i32;
    fn alifRustC_cfgBbHasFallthrough(b: P) -> i32;
    fn alifRustC_cfgExceptStack(b: P) -> P;
    fn alifRustC_cfgSetExceptStack(b: P, s: P);
    fn alifRustC_cfgMakeExceptStack() -> P;
    fn alifRustC_cfgCopyExceptStack(s: P) -> P;
    fn alifRustC_cfgPushExceptBlock(s: P, i: P) -> P;
    fn alifRustC_cfgPopExceptBlock(s: P) -> P;
    fn alifRustC_cfgExceptTop(s: P) -> P;
    fn alifRustC_cfgExceptDepth(s: P) -> i32;
    fn alifRustC_cfgSetExcept(i: P, h: P);
    fn alifRustC_cfgSetOp0(i: P, op: i32);
    fn alifRustC_cfgSetOparg(i: P, v: i32);
    fn alifRustC_cfgOpPopBlock() -> i32;
    fn alifRustC_cfgOpNop() -> i32;
    fn alifRustC_cfgOpYieldValue() -> i32;
    fn alifRustC_cfgOpResume() -> i32;
    fn alifRustC_cfgResumeAtFuncStart() -> i32;
    fn alifRustC_cfgResumeDepth1Mask() -> i32;
    fn alifRustC_cfgFreeExceptStack(s: P);
}

/// `label_exceptionTargets(entry)` — يمرّ على الكتل بمكدّس عمل ومكدّس استثناءات،
/// ويسند لكل تعليمة هدف الاستثناء الذي يلتقطها. نفس بنية الأصل: دفعة لكل كتلة،
/// ونسخة من مكدّس الاستثناءات عند التفرّع، وحرّاس على الكتل المزارة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgLabelExceptTargets(entry: P) -> c_int {
    let todo_stack = alifRustC_cfgMakeStack(entry);
    if todo_stack.is_null() {
        return ERROR;
    }
    let mut except_stack = alifRustC_cfgMakeExceptStack();
    if except_stack.is_null() {
        alifRustC_cfgMemFree(todo_stack);
        return ERROR;
    }
    let base = todo_stack as *mut P;
    let mut todo = base;
    *todo = entry;
    todo = todo.add(1);
    alifRustC_cfgSetVisited(entry, 1);
    alifRustC_cfgSetExceptStack(entry, except_stack);
    let mut handler: P = core::ptr::null_mut();
    while todo > base {
        todo = todo.sub(1);
        let b = *todo;
        except_stack = alifRustC_cfgExceptStack(b);
        alifRustC_cfgSetExceptStack(b, core::ptr::null_mut());
        handler = alifRustC_cfgExceptTop(except_stack);
        let mut last_yield_depth: i32 = -1;
        let instr = alifRustC_cfgInstr(b);
        let isize_ = alifRustC_cfgInstrSize() as isize;
        let used = alifRustC_cfgIUsed(b);
        let mut i: i32 = 0;
        while i < used {
            let inst = instr.offset((i as isize) * isize_);
            let op = alifRustC_cfgOpcode(inst);
            if alifRustC_cfgIsBlockPush(inst) != 0 {
                let target = alifRustC_cfgTarget(inst);
                if alifRustC_cfgVisited(target) == 0 {
                    let copy = alifRustC_cfgCopyExceptStack(except_stack);
                    if copy.is_null() {
                        alifRustC_cfgMemFree(todo_stack);
                        alifRustC_cfgFreeExceptStack(except_stack);
                        return ERROR;
                    }
                    alifRustC_cfgSetExceptStack(target, copy);
                    *todo = target;
                    alifRustC_cfgSetVisited(target, 1);
                    todo = todo.add(1);
                }
                handler = alifRustC_cfgPushExceptBlock(except_stack, inst);
            } else if op == alifRustC_cfgOpPopBlock() {
                handler = alifRustC_cfgPopExceptBlock(except_stack);
                alifRustC_cfgSetOp0(inst, alifRustC_cfgOpNop());
            } else if alifRustC_cfgIsJumpInstr(inst) != 0 {
                alifRustC_cfgSetExcept(inst, handler);
                let target = alifRustC_cfgTarget(inst);
                if alifRustC_cfgVisited(target) == 0 {
                    if alifRustC_cfgBbHasFallthrough(b) != 0 {
                        let copy = alifRustC_cfgCopyExceptStack(except_stack);
                        if copy.is_null() {
                            alifRustC_cfgMemFree(todo_stack);
                            alifRustC_cfgFreeExceptStack(except_stack);
                            return ERROR;
                        }
                        alifRustC_cfgSetExceptStack(target, copy);
                    } else {
                        alifRustC_cfgSetExceptStack(target, except_stack);
                        except_stack = core::ptr::null_mut();
                    }
                    *todo = target;
                    alifRustC_cfgSetVisited(target, 1);
                    todo = todo.add(1);
                }
            } else if op == alifRustC_cfgOpYieldValue() {
                alifRustC_cfgSetExcept(inst, handler);
                last_yield_depth = alifRustC_cfgExceptDepth(except_stack);
            } else if op == alifRustC_cfgOpResume() {
                alifRustC_cfgSetExcept(inst, handler);
                let arg = alifRustC_cfgOparg(inst);
                if arg != alifRustC_cfgResumeAtFuncStart() {
                    if last_yield_depth == 1 {
                        alifRustC_cfgSetOparg(inst, arg | alifRustC_cfgResumeDepth1Mask());
                    }
                    last_yield_depth = -1;
                }
            } else {
                alifRustC_cfgSetExcept(inst, handler);
            }
            i += 1;
        }
        let next = alifRustC_cfgNext(b);
        if alifRustC_cfgBbHasFallthrough(b) != 0 && alifRustC_cfgVisited(next) == 0 {
            alifRustC_cfgSetExceptStack(next, except_stack);
            *todo = next;
            alifRustC_cfgSetVisited(next, 1);
            todo = todo.add(1);
        } else if !except_stack.is_null() {
            alifRustC_cfgFreeExceptStack(except_stack);
        }
    }
    alifRustC_cfgMemFree(todo_stack);
    SUCCESS
}


// ── remove_unreachable: حذف الكتل غير الواصلة ────────────────────────────
extern "C" {
    fn alifRustC_cfgPredecessors(b: P) -> i32;
    fn alifRustC_cfgSetPredecessors(b: P, v: i32);
    fn alifRustC_cfgIncPredecessors(b: P);
    fn alifRustC_cfgSetIUsed(b: P, v: i32);
    fn alifRustC_cfgSetExceptHandlerFlag(b: P, v: i32);
}

/// `remove_unreachable(entry)` — يعدّ السابقين لكل كتلة بمرور من المدخل، ثم
/// يفرّغ كل كتلة بلا سابق. الكتلة المُفرَّغة تبقى في السلسلة لكن بلا تعليمات.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgRemoveUnreachable(entry: P) -> c_int {
    let mut b = entry;
    while !b.is_null() {
        alifRustC_cfgSetPredecessors(b, 0);
        b = alifRustC_cfgNext(b);
    }
    let stack = alifRustC_cfgMakeStack(entry);
    if stack.is_null() {
        return ERROR;
    }
    let base = stack as *mut P;
    let mut sp = base;
    alifRustC_cfgSetPredecessors(entry, 1);
    *sp = entry;
    sp = sp.add(1);
    alifRustC_cfgSetVisited(entry, 1);
    while sp > base {
        sp = sp.sub(1);
        let bb = *sp;
        let next = alifRustC_cfgNext(bb);
        if !next.is_null() && alifRustC_cfgBbHasFallthrough(bb) != 0 {
            if alifRustC_cfgVisited(next) == 0 {
                *sp = next;
                sp = sp.add(1);
                alifRustC_cfgSetVisited(next, 1);
            }
            alifRustC_cfgIncPredecessors(next);
        }
        let instr = alifRustC_cfgInstr(bb);
        let isize_ = alifRustC_cfgInstrSize() as isize;
        let used = alifRustC_cfgIUsed(bb);
        let mut i: i32 = 0;
        while i < used {
            let inst = instr.offset((i as isize) * isize_);
            if alifRustC_cfgIsJumpInstr(inst) != 0 || alifRustC_cfgIsBlockPush(inst) != 0 {
                let target = alifRustC_cfgTarget(inst);
                if alifRustC_cfgVisited(target) == 0 {
                    *sp = target;
                    sp = sp.add(1);
                    alifRustC_cfgSetVisited(target, 1);
                }
                alifRustC_cfgIncPredecessors(target);
            }
            i += 1;
        }
    }
    alifRustC_cfgMemFree(stack);
    let mut b = entry;
    while !b.is_null() {
        if alifRustC_cfgPredecessors(b) == 0 {
            alifRustC_cfgSetIUsed(b, 0);
            alifRustC_cfgSetExceptHandlerFlag(b, 0);
        }
        b = alifRustC_cfgNext(b);
    }
    SUCCESS
}


// ── remove_redundantNops: حذف NOP المكرّرة مع الحفاظ على أرقام الأسطر ────
extern "C" {
    fn alifRustC_cfgInstrLine(i: P) -> i32;
    fn alifRustC_cfgCopyLoc(dst: P, src: P);
    fn alifRustC_cfgCopyInstr(dst: P, src: P);
    fn alifRustC_cfgNextNonEmpty(b: P) -> P;
    fn alifRustC_cfgNoLocationLine() -> i32;
}

/// `basicBlock_removeRedundantNops(bb)` — يضغط تعليمات الكتلة، ويحذف الـNOP
/// المكرّرة. حين تكون الـNOP الأخيرة ولها سطر، ينقل سطرها إلى أول تعليمة
/// حقيقية في الكتلة التالية غير الفارغة، ليبقى التتبّع يشير إلى السطر الصحيح.
unsafe fn basic_block_remove_redundant_nops(bb: P) -> c_int {
    let instr = alifRustC_cfgInstr(bb);
    let isz = alifRustC_cfgInstrSize() as isize;
    let used = alifRustC_cfgIUsed(bb);
    let nop = alifRustC_cfgOpNop();
    let mut dest: i32 = 0;
    let mut prev_line: i32 = -1;
    let mut src: i32 = 0;
    while src < used {
        let ins = instr.offset((src as isize) * isz);
        let lineno = alifRustC_cfgInstrLine(ins);
        if alifRustC_cfgOpcode(ins) == nop {
            if lineno < 0 {
                src += 1;
                continue;
            }
            if prev_line == lineno {
                src += 1;
                continue;
            }
            if src < used - 1 {
                let next_ins = instr.offset(((src + 1) as isize) * isz);
                let next_lineno = alifRustC_cfgInstrLine(next_ins);
                if next_lineno == lineno {
                    src += 1;
                    continue;
                }
                if next_lineno < 0 {
                    alifRustC_cfgCopyLoc(next_ins, ins);
                    src += 1;
                    continue;
                }
            } else {
                let nextb = alifRustC_cfgNextNonEmpty(alifRustC_cfgNext(bb));
                if !nextb.is_null() {
                    let no_loc = alifRustC_cfgNoLocationLine();
                    let mut next_loc_line = no_loc;
                    let ninstr = alifRustC_cfgInstr(nextb);
                    let nused = alifRustC_cfgIUsed(nextb);
                    let mut k: i32 = 0;
                    while k < nused {
                        let ni = ninstr.offset((k as isize) * isz);
                        if alifRustC_cfgOpcode(ni) == nop && alifRustC_cfgInstrLine(ni) == no_loc {
                            k += 1;
                            continue;
                        }
                        next_loc_line = alifRustC_cfgInstrLine(ni);
                        break;
                    }
                    if lineno == next_loc_line {
                        src += 1;
                        continue;
                    }
                }
            }
        }
        if dest != src {
            alifRustC_cfgCopyInstr(instr.offset((dest as isize) * isz), ins);
        }
        dest += 1;
        prev_line = lineno;
        src += 1;
    }
    let removed = used - dest;
    alifRustC_cfgSetIUsed(bb, dest);
    removed
}

/// `remove_redundantNops(cfg)` — يمرّ على كل الكتل ويجمع عدد المحذوف.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgRemoveRedundantNops(g: P) -> c_int {
    let mut changes: c_int = 0;
    let mut b = alifRustC_cfgEntryBlock(g);
    while !b.is_null() {
        let change = basic_block_remove_redundant_nops(b);
        if change == ERROR {
            return ERROR;
        }
        changes += change;
        b = alifRustC_cfgNext(b);
    }
    changes
}


// ── remove_redundantNopsAndPairs: أزواج «حمّل ثم اطرح» تصير NOP ──────────
extern "C" {
    fn alifRustC_cfgIsLabel(b: P) -> i32;
    fn alifRustC_cfgOpPopTop() -> i32;
    fn alifRustC_cfgOpLoadConst() -> i32;
    fn alifRustC_cfgOpLoadSmallInt() -> i32;
    fn alifRustC_cfgOpCopy() -> i32;
}

/// `remove_redundantNopsAndPairs(entry)` — يكرّر حتى لا يبقى تغيير: يضغط كل
/// كتلة، ثم يحوّل كل زوج «تحميل قيمة ثم طرحها» إلى NOP. الزوج لا يُعبر حدّ
/// كتلة هي هدف قفزة، ولا يُعبر قفزة أو كتلة بلا سقوط.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgRemoveNopsAndPairs(entry: P) -> c_int {
    let nop = alifRustC_cfgOpNop();
    let pop_top = alifRustC_cfgOpPopTop();
    let load_const = alifRustC_cfgOpLoadConst();
    let load_small_int = alifRustC_cfgOpLoadSmallInt();
    let copy = alifRustC_cfgOpCopy();
    let isz = alifRustC_cfgInstrSize() as isize;
    let mut done = false;
    while !done {
        done = true;
        let mut prev_instr: P = core::ptr::null_mut();
        let mut instr: P = core::ptr::null_mut();
        let mut b = entry;
        while !b.is_null() {
            if basic_block_remove_redundant_nops(b) == ERROR {
                return ERROR;
            }
            if alifRustC_cfgIsLabel(b) != 0 {
                instr = core::ptr::null_mut();
            }
            let base = alifRustC_cfgInstr(b);
            let used = alifRustC_cfgIUsed(b);
            let mut i: i32 = 0;
            while i < used {
                prev_instr = instr;
                instr = base.offset((i as isize) * isz);
                let prev_op = if prev_instr.is_null() { 0 } else { alifRustC_cfgOpcode(prev_instr) };
                let prev_arg = if prev_instr.is_null() { 0 } else { alifRustC_cfgOparg(prev_instr) };
                let op = alifRustC_cfgOpcode(instr);
                let mut redundant = false;
                if op == pop_top {
                    if prev_op == load_const || prev_op == load_small_int {
                        redundant = true;
                    } else if prev_op == copy && prev_arg == 1 {
                        redundant = true;
                    }
                }
                if redundant {
                    alifRustC_cfgSetOp0(prev_instr, nop);
                    alifRustC_cfgSetOp0(instr, nop);
                    done = false;
                }
                i += 1;
            }
            if (!instr.is_null() && alifRustC_cfgIsJumpInstr(instr) != 0)
                || alifRustC_cfgBbHasFallthrough(b) == 0
            {
                instr = core::ptr::null_mut();
            }
            b = alifRustC_cfgNext(b);
        }
    }
    SUCCESS
}


// ── remove_redundantJumps: قفزة إلى الكتلة التالية تصير NOP ──────────────
extern "C" {
    fn alifRustC_cfgErrNullJumpTarget();
}

/// `remove_redundantJumps(cfg)` — كل قفزة مطلقة هدفها (بعد تخطي الكتل الفارغة)
/// هو الكتلة التالية نفسها لا تفعل شيئًا، فتصير NOP. يعيد عدد المحذوف.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgRemoveRedundantJumps(g: P) -> c_int {
    let mut changes: c_int = 0;
    let mut b = alifRustC_cfgEntryBlock(g);
    while !b.is_null() {
        let last = alifRustC_cfgLastInstr(b);
        if !last.is_null() && alifRustC_cfgIsUncondJump(alifRustC_cfgOpcode(last)) != 0 {
            let jump_target = alifRustC_cfgNextNonEmpty(alifRustC_cfgTarget(last));
            if jump_target.is_null() {
                alifRustC_cfgErrNullJumpTarget();
                return ERROR;
            }
            let next = alifRustC_cfgNextNonEmpty(alifRustC_cfgNext(b));
            if jump_target == next {
                changes += 1;
                alifRustC_cfgSetOp0(last, alifRustC_cfgOpNop());
            }
        }
        b = alifRustC_cfgNext(b);
    }
    changes
}


// ── inline_smallOrNoLinenoBlocks: ضمّ الكتل الصغيرة في سابقتها ───────────
const MAX_COPY_SIZE: i32 = 4;

extern "C" {
    fn alifRustC_cfgExitsScope(b: P) -> i32;
    fn alifRustC_cfgAppendInstructions(to: P, from: P) -> i32;
    fn alifRustC_cfgDecPredecessors(b: P);
}

/// `basicBlock_hasNoLineno(b)` — هل كل تعليمات الكتلة بلا سطر؟
unsafe fn basic_block_has_no_lineno(b: P) -> bool {
    let instr = alifRustC_cfgInstr(b);
    let isz = alifRustC_cfgInstrSize() as isize;
    let used = alifRustC_cfgIUsed(b);
    let mut i: i32 = 0;
    while i < used {
        if alifRustC_cfgInstrLine(instr.offset((i as isize) * isz)) >= 0 {
            return false;
        }
        i += 1;
    }
    true
}

/// `basicBlock_inlineSmallOrNoLinenoBlocks(bb)` — إن كانت آخر تعليمة قفزة
/// مطلقة إلى كتلة صغيرة خارجة من النطاق، أو كتلة بلا أسطر ولا سقوط، تُضمّ
/// تعليماتها إلى هذه الكتلة وتُحذف القفزة.
unsafe fn basic_block_inline_small_blocks(bb: P) -> c_int {
    let mut last = alifRustC_cfgLastInstr(bb);
    if last.is_null() {
        return 0;
    }
    if alifRustC_cfgIsUncondJump(alifRustC_cfgOpcode(last)) == 0 {
        return 0;
    }
    let target = alifRustC_cfgTarget(last);
    let small_exit = alifRustC_cfgExitsScope(target) != 0 && alifRustC_cfgIUsed(target) <= MAX_COPY_SIZE;
    let no_lineno_no_fallthrough =
        basic_block_has_no_lineno(target) && alifRustC_cfgBbHasFallthrough(target) == 0;
    if small_exit || no_lineno_no_fallthrough {
        let removed_opcode = alifRustC_cfgOpcode(last);
        alifRustC_cfgSetOp0(last, alifRustC_cfgOpNop());
        if alifRustC_cfgAppendInstructions(bb, target) < 0 {
            return ERROR;
        }
        if no_lineno_no_fallthrough {
            last = alifRustC_cfgLastInstr(bb);
            if alifRustC_cfgIsUncondJump(alifRustC_cfgOpcode(last)) != 0
                && removed_opcode == alifRustC_cfgOpJump()
            {
                alifRustC_cfgSetOpcode(last, alifRustC_cfgOpJump());
            }
        }
        alifRustC_cfgDecPredecessors(target);
        return 1;
    }
    0
}

/// `inline_smallOrNoLinenoBlocks(entry)` — يكرّر حتى لا يتغيّر شيء.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgInlineSmallBlocks(entry: P) -> c_int {
    let mut changes = false;
    loop {
        changes = false;
        let mut b = entry;
        while !b.is_null() {
            let res_ = basic_block_inline_small_blocks(b);
            if res_ == ERROR {
                return ERROR;
            }
            if res_ != 0 {
                changes = true;
            }
            b = alifRustC_cfgNext(b);
        }
        if !changes {
            break;
        }
    }
    if changes { 1 } else { 0 }
}


// ── jump_thread وloads_const وget_constValue وadd_const ──────────────────
extern "C" {
    fn alifRustC_cfgOpcodeHasConst(op: i32) -> i32;
    fn alifRustC_cfgOpcodeLoadSmallInt() -> i32;
    fn alifRustC_cfgLongFromLong(v: i32) -> P;
    fn alifRustC_cfgListGetItem(l: P, i: i64) -> P;
    fn alifRustC_cfgListSize(l: P) -> i64;
    fn alifRustC_cfgConstCacheMergeOne(cache: P, obj: *mut P) -> i32;
    fn alifRustC_cfgListAppend(l: P, o: P) -> i32;
    fn alifRustC_cfgIncref(o: P);
    fn alifRustC_cfgDecref(o: P);
    fn alifRustC_cfgErrConstValue();
    fn alifRustC_cfgErrTooManyConstants();
}

/// `jump_thread(bb, inst, target, opcode)` — إن كانت القفزة لا تشير إلى هدف
/// هدفِها، تُستبدل بقفزة مباشرة إلى الهدف النهائي. يعيد true إن غيّر شيئًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgJumpThread(bb: P, inst: P, target: P, opcode: i32) -> i32 {
    if alifRustC_cfgTarget(inst) != alifRustC_cfgTarget(target) {
        alifRustC_cfgSetOp0(inst, alifRustC_cfgOpNop());
        if alifRustC_cfgAddJumpLoc(bb, opcode, alifRustC_cfgTarget(target), target) < 0 {
            return 1;
        }
        return 1;
    }
    0
}

/// `loads_const(opcode)` — هل التعليمة تحمّل ثابتًا؟
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgLoadsConst(opcode: i32) -> i32 {
    if alifRustC_cfgOpcodeHasConst(opcode) != 0 || opcode == alifRustC_cfgOpcodeLoadSmallInt() {
        1
    } else {
        0
    }
}

/// `get_constValue(opcode, oparg, coConsts)` — قيمة الثابت بمرجع جديد.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgGetConstValue(opcode: i32, oparg: i32, co_consts: P) -> P {
    let mut constant: P = core::ptr::null_mut();
    if opcode == alifRustC_cfgOpLoadConst() {
        constant = alifRustC_cfgListGetItem(co_consts, oparg as i64);
    }
    if opcode == alifRustC_cfgOpcodeLoadSmallInt() {
        return alifRustC_cfgLongFromLong(oparg);
    }
    if constant.is_null() {
        alifRustC_cfgErrConstValue();
        return core::ptr::null_mut();
    }
    alifRustC_cfgIncref(constant);
    constant
}

/// `add_const(newConst, consts, constCache)` — يدخل الثابت في الكاش وفي قائمة
/// الثوابت ويعيد فهرسه. يستهلك المرجع الذي جاء به.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgAddConst(new_const: P, consts: P, const_cache: P) -> c_int {
    let mut obj = new_const;
    if alifRustC_cfgConstCacheMergeOne(const_cache, &mut obj) < 0 {
        alifRustC_cfgDecref(obj);
        return -1;
    }
    let size = alifRustC_cfgListSize(consts);
    let mut index: i64 = 0;
    while index < size {
        if alifRustC_cfgListGetItem(consts, index) == obj {
            break;
        }
        index += 1;
    }
    if index == size {
        if index >= (i32::MAX as i64) - 1 {
            alifRustC_cfgErrTooManyConstants();
            alifRustC_cfgDecref(obj);
            return -1;
        }
        if alifRustC_cfgListAppend(consts, obj) != 0 {
            alifRustC_cfgDecref(obj);
            return -1;
        }
    }
    alifRustC_cfgDecref(obj);
    index as c_int
}


// ── swaptimize: ضغط سلاسل SWAP إلى الحد الأدنى من التبديلات ─────────────
extern "C" {
    fn alifRustC_cfgOpSwap() -> i32;
    fn alifRustC_cfgVisitedMark() -> i32;
    fn alifRustC_cfgAlloc(n: i64) -> P;
}

/// `swaptimize(block, &ix)` — يقرأ سلسلة `SWAP` في الكتلة بدءًا من `ix`، يحاكي
/// أثرها على ترتيب أعلى `depth` عناصر، ثم يكتب التبديلات اللازمة فقط ويحوّل
/// الباقي إلى `NOP`. يتقدّم `ix` إلى آخر تعليمة في السلسلة.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgSwaptimize(block: P, ix: *mut i32) -> c_int {
    let instr = alifRustC_cfgInstr(block);
    let isz = alifRustC_cfgInstrSize() as isize;
    let base = instr.offset((*ix as isize) * isz);
    let nop = alifRustC_cfgOpNop();
    let swap = alifRustC_cfgOpSwap();
    let visited = alifRustC_cfgVisitedMark();
    let mut depth = alifRustC_cfgOparg(base);
    let mut len: i32 = 0;
    let mut more = false;
    let limit = alifRustC_cfgIUsed(block) - *ix;
    loop {
        len += 1;
        if len >= limit {
            break;
        }
        let op = alifRustC_cfgOpcode(base.offset((len as isize) * isz));
        if op == swap {
            let arg = alifRustC_cfgOparg(base.offset((len as isize) * isz));
            if arg > depth {
                depth = arg;
            }
            more = true;
        } else if op != nop {
            break;
        }
    }
    if !more {
        return SUCCESS;
    }
    let stack = alifRustC_cfgAlloc((depth as i64) * 4) as *mut i32;
    if stack.is_null() {
        return ERROR;
    }
    let mut i: i32 = 0;
    while i < depth {
        *stack.offset(i as isize) = i;
        i += 1;
    }
    i = 0;
    while i < len {
        let ins = base.offset((i as isize) * isz);
        if alifRustC_cfgOpcode(ins) == swap {
            let oparg = alifRustC_cfgOparg(ins);
            let top = *stack;
            *stack = *stack.offset((oparg - 1) as isize);
            *stack.offset((oparg - 1) as isize) = top;
        }
        i += 1;
    }
    let mut current = len - 1;
    i = 0;
    while i < depth {
        if *stack.offset(i as isize) == visited || *stack.offset(i as isize) == i {
            i += 1;
            continue;
        }
        let mut j = i;
        loop {
            if j != 0 {
                /* الأصل: instructions[current].opcode = SWAP ثم instructions[current--].oparg = j+1
                   أي أن الخانتين تُكتبان في الموضع نفسه ثم يتقدّم المؤشر. */
                let ins = base.offset((current as isize) * isz);
                alifRustC_cfgSetOpcode(ins, swap);
                alifRustC_cfgSetOparg(ins, j + 1);
                current -= 1;
            }
            if *stack.offset(j as isize) == visited {
                break;
            }
            let next_j = *stack.offset(j as isize);
            *stack.offset(j as isize) = visited;
            j = next_j;
        }
        i += 1;
    }
    while current >= 0 {
        alifRustC_cfgSetOp0(base.offset((current as isize) * isz), nop);
        current -= 1;
    }
    alifRustC_cfgMemFree(stack as P);
    *ix += len - 1;
    SUCCESS
}


// ── foldTuple_onConstants: سلسلة تحميل ثوابت تصير مترابطة واحدة ─────────
extern "C" {
    fn alifRustC_cfgTupleNew(n: i32) -> P;
    fn alifRustC_cfgTupleSetItem(t: P, i: i32, v: P);
    fn alifRustC_cfgSetOp1(i: P, op: i32, arg: i32);
}

/// `foldTuple_onConstants(constCache, inst, n, consts)` — إن كانت `n` تعليمة
/// متتالية كلها تحمّل ثوابت، تُبنى منها مترابطة واحدة تُضاف إلى قائمة الثوابت،
/// وتصير التعليمات `NOP` وتُستبدل بتحميل واحد لفهرسها.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgFoldTupleOnConstants(
    const_cache: P,
    inst: P,
    n: i32,
    consts: P,
) -> c_int {
    let isz = alifRustC_cfgInstrSize() as isize;
    let mut i: i32 = 0;
    while i < n {
        if alifRustRun_cfgLoadsConst(alifRustC_cfgOpcode(inst.offset((i as isize) * isz))) == 0 {
            return SUCCESS;
        }
        i += 1;
    }
    let newconst = alifRustC_cfgTupleNew(n);
    if newconst.is_null() {
        return ERROR;
    }
    i = 0;
    while i < n {
        let ins = inst.offset((i as isize) * isz);
        let op = alifRustC_cfgOpcode(ins);
        let arg = alifRustC_cfgOparg(ins);
        let constant = alifRustRun_cfgGetConstValue(op, arg, consts);
        if constant.is_null() {
            return ERROR;
        }
        alifRustC_cfgTupleSetItem(newconst, i, constant);
        i += 1;
    }
    let index = alifRustRun_cfgAddConst(newconst, consts, const_cache);
    if index < 0 {
        return ERROR;
    }
    let nop = alifRustC_cfgOpNop();
    i = 0;
    while i < n {
        alifRustC_cfgSetOp0(inst.offset((i as isize) * isz), nop);
        i += 1;
    }
    alifRustC_cfgSetOp1(
        inst.offset((n as isize) * isz),
        alifRustC_cfgOpLoadConst(),
        index,
    );
    SUCCESS
}


// ── next_swappableInstruction وapply_staticSwaps ────────────────────────
extern "C" {
    fn alifRustC_cfgIsSwappable(op: i32) -> i32;
    fn alifRustC_cfgStoresTo(i: P) -> i32;
    fn alifRustC_cfgSwapInstr(a: P, b: P);
}

/// `next_swappableInstruction(block, i, lineNo)` — أول تعليمة بعد `i` قابلة
/// للتبديل، مع تخطي `NOP`؛ يعيد `-1` إن اعترضها شيء أو تغيّر السطر.
unsafe fn next_swappable_instruction(block: P, mut i: i32, line_no: i32) -> i32 {
    let instr = alifRustC_cfgInstr(block);
    let isz = alifRustC_cfgInstrSize() as isize;
    let used = alifRustC_cfgIUsed(block);
    let nop = alifRustC_cfgOpNop();
    loop {
        i += 1;
        if i >= used {
            return -1;
        }
        let ins = instr.offset((i as isize) * isz);
        if line_no >= 0 && alifRustC_cfgInstrLine(ins) != line_no {
            return -1;
        }
        let op = alifRustC_cfgOpcode(ins);
        if op == nop {
            continue;
        }
        if alifRustC_cfgIsSwappable(op) != 0 {
            return i;
        }
        return -1;
    }
}

/// الجسر الذي يناديه `FlowGraph.cpp` باسم `alifRustRun_cfgNextSwappable`
/// (إعلان في السطر 25 ونداء في 1503). النظير Rust كان دالة داخلية فقط،
/// والغلاف في ++C ينادي اسمًا غير معرَّف: الربط ينجح في `alif` لأن الدالة
/// `static` ولا نداء حيًّا لها، ويسقط في `freezemodule` بـundefined reference.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgNextSwappable(block: P, i: i32, line_no: i32) -> i32 {
    next_swappable_instruction(block, i, line_no)
}

/// `apply_staticSwaps(block, i)` — يحذف `SWAP` إن كان الطرفان قابلين للتبديل
/// بلا أثر: لا يخزنان في الاسم نفسه، ولا شيء بينهما يخزّن فيهما.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgApplyStaticSwaps(block: P, mut i: i32) {
    let instr = alifRustC_cfgInstr(block);
    let isz = alifRustC_cfgInstrSize() as isize;
    let nop = alifRustC_cfgOpNop();
    let swap = alifRustC_cfgOpSwap();
    while i >= 0 {
        let sw = instr.offset((i as isize) * isz);
        let op = alifRustC_cfgOpcode(sw);
        if op != swap {
            if op == nop || alifRustC_cfgIsSwappable(op) != 0 {
                i -= 1;
                continue;
            }
            return;
        }
        let mut j = next_swappable_instruction(block, i, -1);
        if j < 0 {
            return;
        }
        let mut k = j;
        let lineno = alifRustC_cfgInstrLine(instr.offset((j as isize) * isz));
        let mut count = alifRustC_cfgOparg(sw) - 1;
        while count > 0 {
            k = next_swappable_instruction(block, k, lineno);
            if k < 0 {
                return;
            }
            count -= 1;
        }
        let store_j = alifRustC_cfgStoresTo(instr.offset((j as isize) * isz));
        let store_k = alifRustC_cfgStoresTo(instr.offset((k as isize) * isz));
        if store_j >= 0 || store_k >= 0 {
            if store_j == store_k {
                return;
            }
            let mut idx = j + 1;
            while idx < k {
                let store_idx = alifRustC_cfgStoresTo(instr.offset((idx as isize) * isz));
                if store_idx >= 0 && (store_idx == store_j || store_idx == store_k) {
                    return;
                }
                idx += 1;
            }
        }
        alifRustC_cfgSetOp0(sw, nop);
        alifRustC_cfgSwapInstr(instr.offset((j as isize) * isz), instr.offset((k as isize) * isz));
        i -= 1;
    }
}


// ── basicBlock_optimizeLoadConst: تحميل ثابت يليه شرط يصير قفزة/لا شيء ──
extern "C" {
    fn alifRustC_cfgIsTrue(v: P) -> i32;
    fn alifRustC_cfgBoolFromLong(v: i32) -> P;
    fn alifRustC_cfgStackEffectOp(op: i32, arg: i32) -> i32;
    fn alifRustC_cfgIsNone(v: P) -> i32;
    fn alifRustC_cfgOpJumpIfFalse() -> i32;
    fn alifRustC_cfgOpJumpIfTrue() -> i32;
    fn alifRustC_cfgOpIsOp() -> i32;
    fn alifRustC_cfgOpToBool() -> i32;
}

/// `basicBlock_optimizeLoadConst(constCache, bb, consts)` — إن كان تحميل ثابت
/// يتبعه شرط، يُحسم الشرط وقت التصريف: القفزة تصير `JUMP` أو `NOP`، و`IS_OP`
/// على `عدم` يصير `POP_JUMP_IF_(NOT_)NONE`، و`TO_BOOL` على ثابت يصير تحميلًا.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgOptimizeLoadConst(
    const_cache: P,
    bb: P,
    consts: P,
) -> c_int {
    let instr = alifRustC_cfgInstr(bb);
    let isz = alifRustC_cfgInstrSize() as isize;
    let used = alifRustC_cfgIUsed(bb);
    let nop = alifRustC_cfgOpNop();
    let load_const = alifRustC_cfgOpLoadConst();
    let load_small_int = alifRustC_cfgOpcodeLoadSmallInt();
    let copy_op = alifRustC_cfgOpCopy();
    let mut opcode: i32 = 0;
    let mut oparg: i32 = 0;
    let mut i: i32 = 0;
    while i < used {
        let inst = instr.offset((i as isize) * isz);
        let is_copy_of_load_const = opcode == load_const
            && alifRustC_cfgOpcode(inst) == copy_op
            && alifRustC_cfgOparg(inst) == 1;
        if !is_copy_of_load_const {
            opcode = alifRustC_cfgOpcode(inst);
            oparg = alifRustC_cfgOparg(inst);
        }
        if opcode != load_const && opcode != load_small_int {
            i += 1;
            continue;
        }
        let nextop = if i + 1 < used {
            alifRustC_cfgOpcode(instr.offset(((i + 1) as isize) * isz))
        } else {
            0
        };
        if nextop == alifRustC_cfgOpPopJumpIfFalse()
            || nextop == alifRustC_cfgOpPopJumpIfTrue()
            || nextop == alifRustC_cfgOpJumpIfFalse()
            || nextop == alifRustC_cfgOpJumpIfTrue()
        {
            let cnt = alifRustRun_cfgGetConstValue(opcode, oparg, consts);
            if cnt.is_null() {
                return ERROR;
            }
            let is_true = alifRustC_cfgIsTrue(cnt);
            alifRustC_cfgDecref(cnt);
            if is_true == -1 {
                return ERROR;
            }
            if alifRustC_cfgStackEffectOp(nextop, 0) == -1 {
                alifRustC_cfgSetOp0(inst, nop);
            }
            let jump_if_true = nextop == alifRustC_cfgOpPopJumpIfTrue()
                || nextop == alifRustC_cfgOpJumpIfTrue();
            let next_ins = instr.offset(((i + 1) as isize) * isz);
            if (is_true != 0) == jump_if_true {
                alifRustC_cfgSetOpcode(next_ins, alifRustC_cfgOpJump());
            } else {
                alifRustC_cfgSetOp0(next_ins, nop);
            }
        } else if nextop == alifRustC_cfgOpIsOp() {
            let cnt = alifRustRun_cfgGetConstValue(opcode, oparg, consts);
            if cnt.is_null() {
                return ERROR;
            }
            if alifRustC_cfgIsNone(cnt) == 0 {
                alifRustC_cfgDecref(cnt);
                i += 1;
                continue;
            }
            if used <= i + 2 {
                i += 1;
                continue;
            }
            let is_instr = instr.offset(((i + 1) as isize) * isz);
            let mut jump_instr = instr.offset(((i + 2) as isize) * isz);
            if alifRustC_cfgOpcode(jump_instr) == alifRustC_cfgOpToBool() {
                alifRustC_cfgSetOp0(jump_instr, nop);
                if used <= i + 3 {
                    i += 1;
                    continue;
                }
                jump_instr = instr.offset(((i + 3) as isize) * isz);
            }
            let mut invert = alifRustC_cfgOparg(is_instr) != 0;
            if alifRustC_cfgOpcode(jump_instr) == alifRustC_cfgOpPopJumpIfFalse() {
                invert = !invert;
            } else if alifRustC_cfgOpcode(jump_instr) != alifRustC_cfgOpPopJumpIfTrue() {
                i += 1;
                continue;
            }
            alifRustC_cfgSetOp0(inst, nop);
            alifRustC_cfgSetOp0(is_instr, nop);
            alifRustC_cfgSetOpcode(
                jump_instr,
                if invert {
                    alifRustC_cfgOpPopJumpIfNotNone()
                } else {
                    alifRustC_cfgOpPopJumpIfNone()
                },
            );
        } else if nextop == alifRustC_cfgOpToBool() {
            let cnt = alifRustRun_cfgGetConstValue(opcode, oparg, consts);
            if cnt.is_null() {
                return ERROR;
            }
            let is_true = alifRustC_cfgIsTrue(cnt);
            alifRustC_cfgDecref(cnt);
            if is_true == -1 {
                return ERROR;
            }
            let b = alifRustC_cfgBoolFromLong(is_true);
            let index = alifRustRun_cfgAddConst(b, consts, const_cache);
            if index < 0 {
                return ERROR;
            }
            alifRustC_cfgSetOp0(inst, nop);
            alifRustC_cfgSetOp1(
                instr.offset(((i + 1) as isize) * isz),
                alifRustC_cfgOpLoadConst(),
                index,
            );
        }
        i += 1;
    }
    SUCCESS
}

/// `optimize_loadConst(constCache, cfg, consts)` — على كل كتل الرسم.
#[no_mangle]
pub unsafe extern "C" fn alifRustRun_cfgOptimizeLoadConstBlocks(
    const_cache: P,
    g: P,
    consts: P,
) -> c_int {
    let mut b = alifRustC_cfgEntryBlock(g);
    while !b.is_null() {
        if alifRustRun_cfgOptimizeLoadConst(const_cache, b, consts) == ERROR {
            return ERROR;
        }
        b = alifRustC_cfgNext(b);
    }
    SUCCESS
}
