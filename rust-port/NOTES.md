## STATUS (top of file)
- Eval loop stage: **RUNNING.** The ported loop executes real programs: with `ALIF_RUST_LOOP=1` the
  binary runs the Rust dispatch for every instruction, and `benchmarks/eval/check.sh` reports
  `rust loop identical: 25  differ: 0` on the six benchmarks, six tests, eight examples and five repros.
  Speed is at parity with the C++ interpreter on all six benchmarks (b1 759 vs 752 ms, b2 1463 vs 1455,
  b3 782 vs 798, b4 773 vs 778, b5 891 vs 895, b6 993 vs 986 - best of three, same session, idle box),
  i.e. still about 190M opcodes/s. 76 of 101 handlers are ported (UNARY_NEGATIVE, UNARY_INVERT, UNARY_NOT, BINARY_SLICE, DELETE_SUBSCR, DELETE_FAST, DELETE_NAME added, each with a runnable test: tests/t7_unary.alif, tests/t8_slice.alif, tests/t9_delete.alif); an unported one
  aborts loudly instead of guessing, which is what made this milestone safe to reach.
  The loop-entry crash that blocked this for several runs was a bridge bug, not an ABI or layout
  problem: `LOAD_IP` is `_frame->instrPtr + offset`, and the bridges computed `bytecode(frame) + offset`
  instead. On the trampoline (entry) frame instrPtr points into the static trampoline array while the
  frame has no real code object, so the wrong base came back null and the next dispatch dereferenced it.
  RESUME_CHECK (212) also had to be wired to the RESUME body: the compiler emits the quickened form, so
  the "specialization-only" opcodes are not all unreachable.
- **CORRECTION to the "unreachable opcodes" claim.** The note further down that says the remaining
  unported opcodes "are not emitted by the current compiler" is WRONG, and it was inferred from
  program runs that were not executing the Rust loop. Checked in the compiler itself:
  `source/AlifCore/Objects/Codegen.cpp` emits RAISE_VARARGS (679), PUSH_EXC_INFO (2201, 2252, 2326),
  POP_EXCEPT (505, 563, 593, 2380), RERAISE (506, 1091, 2208), CHECK_EXC_MATCH (2345) and
  CLEANUP_THROW (487). The exception family is reachable and worth porting. Reachability must be
  established from Codegen.cpp, never from a program run, until the open question below is answered.
- **ROOT CAUSE FOUND (26 Dec, later the same evening).** `switch_prep.sh` renames the symbol with
  objcopy, and objcopy renames every reference, not just the definition: `AlifEval_rustc.o` carries
  1,687 internal calls to `alifEval_evalFrameDefault_cpp`. Those are the interpreter's own call paths
  (`alifEval_evalFrame` is a static inline, so AlifEval.cpp has its own copy), and they were calling
  the C++ loop directly. That is why only ~181 instructions per program reached the Rust loop.
  Fix: install the Rust entry as `interpreter->evalFrame` (`alifRustC_eval_installEvalFrame`), which
  `alifEval_evalFrame` checks before falling back - it is the one hook that catches every translation
  unit including AlifEval.cpp. It sits behind `ALIF_RUST_HOOK=1` for now because with the hook the
  loop finally runs real program frames and **crashes**: SIGSEGV with the stack pointer walked into
  unmapped memory (`si_addr=0x...ffffffc0`). That crash is the next thing to fix, and it is the first
  real test the loop has had. Everything measured before this point was C++.
  First fix attempt: the loop nulled `frame->stackPointer` on entry, and the C++ side reads that
  field whenever the loop calls out (null means "stack base"), so the stack pointer could silently
  drop to the bottom of the frame. Keeping the field in step with the local pointer moved the crash:
  it is now inside `alifRustC_eval_frameCopy` (`_alifFrame_copy`), which only RETURN_GENERATOR calls,
  with a wild stack address as the argument. So the next step is to instrument RETURN_GENERATOR: is
  the frame it is handed really a generator frame, and what are `genFrame`, `frame` and the stack
  pointer at that moment.
  Second round: the loop was also nulling `frame->stackPointer` in 38 handlers, which is our invention -
  the C++ keeps the field live. All 38 now keep it in step with the local pointer, and the crash moved
  again: it is now in `_alifEval_vector` with `si_addr = 0xc`, i.e. a null function object being called.
  So the next bug is upstream of the call: some handler hands a null object to the call bridge instead
  of raising. Debug that with the hook on, one handler at a time, starting from the instruction trace
  that already shows the sequence (opcode trace under ALIF_RUST_TRACE prints the first 40 per entry).

  What the call trace shows so far (hook on, one-line program): our `call()` receives sane values -
  `oparg=2 callable=0x...cdb8 self=1 total=2`, i.e. `self_or_null` is the bits=1 sentinel that
  `asObjectBorrow()` turns into null, and `total_args` is computed the same way the C++ does. So the
  null reaching `_alifEval_vector` is not the stack layout. The next suspect is the block the C++ runs
  before the call and our Rust does not: `_MAYBE_EXPAND_METHOD` - when the callable is a method object
  and `self_or_null` is null, the C++ rewrites the stack into (self, func). Port that block before
  chasing anything else. Note also that the C++ inlining branch is gated on
  `_thread->interpreter->evalFrame == nullptr`, which is false once the hook is installed: with the
  hook on, the C++ would never inline a call, and our `call()` inlines unconditionally.
- **OPEN QUESTION, and it invalidates part of the STATUS above.** On 26 Dec, tracing BINARY_SUBSCR
  (the opcode the C++ dispatch histogram counts 111M times in b1_nested) showed the Rust arm is never
  entered, even with an unconditional print in the handler; and an execution counter that prints every
  million dispatched opcodes printed nothing for b1_nested, while `[rustentry]` still fired 38 times.
  So `ALIF_RUST_LOOP=1` does not mean the Rust loop executed the benchmark: the identical output and
  the identical timings come from the C++ path doing the work. What the gate's phases 2 and 3 prove is
  only that turning the flag on does not change the output. The one hard piece of evidence that the
  loop does run bytecode is the earlier abort on opcode 212 (RESUME_CHECK) for a one-line program.
  Before any more object-model work: find which entry point runs the frame body - most likely a C++
  path that reaches `alifEval_evalFrameDefault_cpp` directly instead of coming back through the switch.

  Update, same day: the entry is reached 38 times for b2_sort, always with the SAME frame pointer and
  the same code object, with `instrPtr` advancing between entries (0x...fbc then 0x...fee). So the
  loop runs a slice of one frame, returns, and the caller re-enters at a later instruction. A counter
  that prints every 5M dispatched opcodes still prints nothing for b2_sort, b3_queens or b6_matmul,
  while those programs execute hundreds of millions of opcodes. Next thing to instrument: what
  `run()` returns and which opcode makes it leave the dispatch loop early - start by printing the
  opcode at every `break 'dispatch` and the frame's completion state on return.
- **Eval baseline frozen at 6068083f** (`benchmarks/eval/reference-6068083f.md`): all six
  `benchmarks/eval/check.sh` phases green, 266 programs each, 0 differ in every phase; suite 250/250;
  formatcases 85/85; b1..b11 output checksums identical. After the C++ loop is deleted, the gate compares
  against that record, not against a binary that already contains the Rust loop.
- **FIXED (b7afd6e6): double close on the error path, 25 sites.** Each site set
  `(*frame).stackPointer = stackPointer.sub(N)` and then jumped to the error path without moving the
  local pointer, so the unwind's pop loop walked from N slots higher and closed those slots a second
  time. The C++ at `pop_2_error` does `STACK_SHRINK` twice with no close, because the handler already
  closed them. The container was freed while a local still pointed at it, and the next allocation
  reused that memory: `[[...]]`, the previous print's arguments as bytes, or a null callable that
  killed `cfunction_vectorCallFastCallKeywords`. **Why it shipped:** the extra decref frees the object
  only when it crosses zero, which depends on how many references the surrounding configuration
  holds - the release configuration survived one spurious decref and the all-rust one did not. The
  bug was invisible until the count happened to sit at one, not untested. Regression test:
  `tests/t15_subscr_error_slot.alif`, expectations from the C++ binary.
- **S1 half A coverage, measured (28 Dec).** `rust-port/eval/tools/opcodes-reached.sh` runs the C++
  and Rust binaries on one program, fails unless their output matches byte for byte, then prints what
  the Rust loop itself counted. `tests/t16_dispatch_jumps.alif` reaches 11 of the 17 opcodes in the
  dispatch/cache/jump half. The six it does not reach, and what is established about each:
  - `CACHE` (0): padding written by `write_instr` for every opcode whose `_alifOpcodeCaches_` entry is
    nonzero (`BINARY_SUBSCR`, `STORE_SUBSCR`), and never dispatched - both interpreters advance
    `nextInstr` past it. Unreachable by design, not a coverage gap.
  - `JUMP_FORWARD` (74), `JUMP_BACKWARD_NO_INTERRUPT` (73): corrected 28 Dec. This bullet first said
    they had no emitter and that the compiler could not produce them; that was a search of one file.
    `AlifAssemble.cpp:645` and `:649` rewrite the generic jump opcodes into these two, and
    `JUMP_FORWARD` alone runs 8,000 times in the corpus. See `benchmarks/eval/opcode-reachability.md`.
  - `END_FOR` (9): emitted at `Codegen.cpp:1986` in the for-loop; a plain loop, a generator loop, and a
    generator loop with `توقف` all jump past it.
  - `EXTENDED_ARG` (66): emitted by `write_instr` when `instr_size` sees an operand above 255. Three
    attempts did not cross it: 300 integer constants, 300 distinct string constants, a 300-statement
    if-body. That rules out constant count and if-body length as the way in.
  - `POP_JUMP_IF_NONE` (96): emitted at `Codegen.cpp:2529` beside `CHECK_EG_MATCH` in the
    exception-group handler path; no surface syntax for an exception group appears in `examples/`.
  Reachability is settled from the generator, never from a run - the same rule as the exception family.
- **The general rule from four misses in one night (reference build, format switch, dead formatter path,
  Codegen.cpp): the file that looks like it owns a thing is often not the file that does the thing.**
  Reachability, emission, and any claim of the form "X cannot happen" must be established from every
  place that could produce X, not from the first file that seems responsible. Each of the four was a
  true observation from an incomplete search.
- **Opcode reachability table, measured:** `benchmarks/eval/opcode-reachability.md`. 45 handlers are
  emitted and executed by the corpus, 55 are emittable but reached by nothing here (the gate proves
  existence for those, not equivalence), and 1 (`INTERPRETER_EXIT`) executes from frozen-module
  bytecode with no emitter in this tree. A green gate now says which of the three it is proving.
  Correction worth keeping: my first pass called five opcodes unemittable after searching only
  `Codegen.cpp`. `AlifAssemble.cpp` and the quickening table in `AlifCore_OpcodeMetaData.h` emit too,
  and `JUMP_FORWARD` alone runs 8,000 times in the corpus. Reachability comes from every emitter, not
  from the first file that seems to own it.
- **Pinned defect `codecs01_stubs`, mechanism found (29 Dec).** `ت.الترميز` raises خطأ_صفة in both
  builds because the name is a **builtin module**, not the library file: `_CodecsModule.cpp:58`
  registers `AlifModuleDef` with `.name = "برمجيات_ترميز"` and one function (`_CODECS_REGISTER_METHODDEF`),
  so `استورد برمجيات_ترميز` resolves to the builtin and never loads
  `library/برمجيات_الترميز.aliflib`. The .aliflib defines six classes that nothing can reach - it is
  dead code for that name, and its own first line imports the name that shadows it. Proven by
  construction: the same file under any other name exports its classes from both builds
  (`اختبار2.الترميز`, `اختبار3.الترميز`), and the builtin has no class attributes to find. Not an eval
  port bug and not an interpreter bug: a namespace collision, and the fix is a naming decision.
- **`_MAYBE_EXPAND_METHOD` is ported (29 Dec).** The note above that named it as the unported suspect
  behind the call crash is now closed: `call_handlers.rs` rewrites a bound method with a null
  `self_or_null` into `(self, func)` before the call, stealing both and closing the method object,
  the same shape as `AlifEval.cpp:1231`. Evidence: `benchmarks/eval/refcount-audit-subscr.md`, S5.
- **Sweep for the same shape, done:** no site outside those 25 remains in `evalLoop.rs`. The
  `call_handlers.rs` sites that set the field to null bracket a C++ call that may move the stack and
  restore `caller_sp` afterwards; they are deliberate, but "null means stack base" on the C++ side
  makes them the next place to look if a stack-pointer symptom appears in a call path.
- **Tool limit worth remembering:** `ALIF_RUST_TRACE` prints at most 4,000 `[op]` lines per entry, so
  it cannot reach a crash late in a program. What located this bug was the fault handler's backtrace
  plus `addr2line` on its offsets.
- **Shipped bug, exception path (28 Dec, from the conformance lane), OPEN.** A caught slice-assign
  TypeError, a print inside the handler, then a print of a list in the same frame: C++ prints the list,
  the Rust tree build prints the previous print's arguments as bytes, exit 0 on both. Hypothesis, written
  before testing: the handler's completion path restores `stackPointer` from the frame field and leaves it
  at the depth the inner print used, so the next `LOAD_FAST` reads the print's argument slot. Prediction
  that makes it testable: with `ALIF_RUST_TRACE=1` against `ALIF_CPP_EVAL=1` the opcode sequences diverge
  at the first `LOAD_FAST` after the handler, not inside it. If it diverges inside, the hypothesis is wrong.
- **Deletion rule for this function, as agreed with main:** a 2,998-line function the whole binary needs
  cannot be half-deleted, so each slice deletes that slice's loop-side fallback bridges in
  `eval/bridges.cpp`, and the `alifEval_evalFrameDefault` body goes in one final change, after the gate
  compares against the frozen record. `ALIF_CPP_EVAL` goes with it: it is a developer fallback, not a
  language feature, and README, AGENTS.md and skills/alif say so in the same change.
- Object model stage: STARTED. First slice done - `alifObject_isTrue` now runs in Rust behind
  `ALIF_RUST_OBJ=1` (object.rs mirrors the type pointer and the number/mapping/sequence slots as
  byte offsets, proven 7/7 by layoutcheck.sh before use). Gate has a third phase: `rust object
  identical: 31  differ: 0`. Measured on the six benchmarks: no change (C++ 5679 ms, Rust loop 5674,
  Rust loop + object 5683, best of three) - the truth test is not on the hot path, so this slice is
  about moving the code, not about speed.
- Integers, first piece: the port can now read an Alif integer. `object::compactValue` decodes the
  compact tag (`tag < 16`, sign in `tag & 3`, value in `digit[0]`) and UNARY_NEGATIVE uses it in Rust
  behind `ALIF_RUST_OBJ=1`, taking the result from the cached small-int table when it fits (-5..256)
  and from `alifLong_fromLong` otherwise. Test `tests/t13_integers.alif` covers 7, -7, 0, 256, 257,
  1000000 and 2^40 and matches the C++ exactly. Numbers above the compact range fall back to C++.
- Integers, second piece: BINARY_OP add/subtract/multiply on two compact integers now computes in Rust
  (`checked_*`, so overflow falls back to C++), builds the result from the cached small-int table or
  `alifLong_fromLong`, and keeps the C++ type-slot path for everything else - big integers, strings,
  sequences. Test `tests/t14_arithmetic.alif` covers negatives, 10^12, 2^32 and 2^48. Gate: 33 programs,
  all three phases at "differ: 0". Measured totals over the six benchmarks: C++ 5655 ms, Rust loop +
  Rust object 5642 ms, best of three - inside the noise, so no speed claim.
- C++ defects found today while porting, both in `عيوب-الـ-C++-الأصلية.md` (now 5 entries):
  starred assignment `ا, *ب = س` crashes the compiler (`unpack_helper` emits UNPACK_EX, the build dies in
  `alifDict_setItem` on a null argument, and AlifEval.cpp has no `TARGET(UNPACK_EX)` at all); a dict
  comprehension `{ن: ن*ن لكل ن في [...]}` crashes the compiler with a null function-pointer call
  (`rip = 0`), and `TARGET(MAP_ADD)` is missing too. Both are compile-time crashes in a pure C++ build.
- 19 opcodes the compiler can emit have no C++ interpreter case at all (DELETE_ATTR, DELETE_GLOBAL,
  DICT_UPDATE, MAP_ADD, SEND, GET_AWAITABLE, GET_AITER, GET_ANEXT, GET_YIELD_FROM_ITER, MATCH_CLASS,
  UNPACK_EX, STORE_SLICE, BUILD_SLICE, CONVERT_VALUE, LOAD_COMMON_CONSTANT, LOAD_FROM_DICT_OR_*,
  CALL_INTRINSIC_2, DELETE_DEREF). Those are language gaps, not port gaps.
- Lexer stage: CLOSED and gated (token dumps identical, 14/14 programs, 28x faster on lexbench).
- Parser stage: CLOSED and gated (trees identical on 19 files + the 3 MB lexbench file; 14/14 programs).
- Codegen stage: IN PROGRESS. Every function in AlifCompile.cpp is translated; the crate reports 0 rustc
  errors (the crate BUILDS) (see the count history further down - read it as "errors visible now", not "work left").
  121 -> 61 this stretch, all from name resolution and macro bridges, no semantics changed:
  * gen_extra.py now collapses multi-line C declarations before matching, so statics declared across
    lines (alifCFG_*, alifAssemble_*, alif_mangle, ...) finally get bridged. tools/missing.txt is the
    input list; append newly-unresolved names there and rerun it.
  * Macro-only helpers bridged in bridges_extra.cpp: ALIF_STR(DotLocals) (needs `&`, ALIF_STR is an
    lvalue), ALIF_LATIN1_CHR (already a pointer, no `&`), ALIF_INCREF/ALIF_XNEWREF (newref exists),
    ALIFFROZENSET_CHECKEXACT, ALIFSET_GET_SIZE, start_location (static; four lines repeated with the
    same macros), constsDict_keysInorder (static; body repeated the same way).
  * Constants added to lib.rs from the headers: NameK=25, ExpressionK=3, GLOBAL_EXPLICIT=2,
    CO_HAS_DOCSTRING=0x4000000, ALIFCF_MASK=0x1FE0000; `_alifExcKeyError_` as an extern static.
  * Translator fixes (all in compiler/tools/gen_all.py post, one at a time): `!alifErr_occurred()`
    was emitted as `.is_null()` on an i32; `(*_state).tempSymbols` needed `.is_null()`; `_e->V.attribute.val`
    lost its receiver; `InstrSequence x{}; memset(...)` becomes an over-sized `[u64; 16]` buffer because
    the struct is only ever passed on; `let mut consts = 0;` was an integer where a pointer belongs.
  * Type fixes: `.is_null()` on an i32/bool/struct value (three sites), `fBlock[nfBlocks++]`
    (index with the old value, then bump), a struct literal cast to a pointer, and `!steX(...)`
    on int-returning accessors.
  * Two bridge-signature facts worth remembering: the generated bridge for `_alifCodegen_body` takes
    Location by POINTER (it dereferences internally), so a Location must be filled first and its address
    passed - never a value; and `alifRustC_str_dotLocals`/`latin1Chr` differ on `&` for the reason above.
  No stage gate has run for codegen yet; the gate tooling itself is ready and verified (codedump is
  deterministic and address-free, baselines committed, benchmarks/codegen/check.sh compares against them).
- Port tree is a local git repo: `git -C /workspace/alif-port log`. Commit after every green ./check.sh.
- `/workspace/alif-port/check.sh` rebuilds both crates and prints the two numbers that matter.

# Alif -> Rust port: working notes (survive compaction)

## قيد تخطيط: الجسر من الخارج لا يرى static inline

**الجسور لا تصل إلا إلى الدوال غير الساكنة.** هذا المرجع يضع مساراته الساخنة
في دوال `static inline` داخل ملف `.cpp` نفسه، فلا اسم لها في جدول الرموز ولا
سبيل لجسر أن يأخذها. النتيجة: كل ما نُقل حتى الآن هو ما كان له **حدّ قابل
للعنونة** - دالة عامة أو رمز مُصدَّر - والبقية أصعب لا لأنها أكبر بل لأن
نقلها يستلزم نقل مناديها.

ثلاث حالات موثَّقة، وكلها من عائلة النص وحدها:

- `readFast`: لم يكن له مسار أصلاً، فالجسر كان ميتاً بالبناء لا بالخطأ.
- `alifUStrWriter_writeChar`: غلاف سطر واحد حول `alifUStrWriter_writeCharInline`،
  وكل منادٍ داخلي ينادي **الدالة المضمَّنة** مباشرة - أحد عشر موضعاً في
  `UStrObject.cpp` - فلا يصل إليها الجسر. إبطال النسخة المنقولة لم يحرّك
  المشحَن ولا المسح العشري.
- `alifUStrWriter_writeASCIIString`: منقولة، ولا منادٍ لها في المسار الحقيقي؛
  المنسّق ينادي `alifUStrWriter_writeString` (`//* alif`)، والنداء إلى ASCII
  معلَّق في السطر 2083.

**الأثر على التقدير:** العشرون في المئة الأولى نُقلت لأن حدودها معنونة. أما
العائلات الباقية فتحتاج، لكل دالة ساخنة، إما تحويل الـ`static inline` إلى دالة
حقيقية (وهو تغيير في المرجع يكلّف نداءً في مسار يمرّ به كل شيء، ويقاس قبل
القرار) أو نقل المنادين معها. من يقدّر الباقي بعدد الدوال سيخطئ في الاتجاه
نفسه كل مرة.

## نمط منقول: دالة ++C تحرّك الكاتب

`insertThousandsGrouping` تكتب عند `writer->pos` وتقدّمه بنفسها، لا عند موضع
يمرّره المنادي. أول نقل لـ`fill_number` إلى رست تتبّع موضعًا محليًا، فكتبت
الأرقام حيث يجب أن يكون الحشو: 25 اختبارًا فشلت، والناتج `1   .50` لـ
`{1.5:>8.2ف}` بدل `    1.50`. الحساب كان صحيحًا والعنونة خاطئة.

القاعدة: كل دالة ++C تحرّك الكاتب أثناء عملها يجب أن يُزامَن موضع الكاتب حولها
في رست - قبل النداء وبعده - لا بعده فقط.

## سالب مسجَّل: إبطال لا يحرّك المشحَن

إبطال حلقة الرفع إلى كبير في `fill_number` (تعطيلها كليًا) لم يحرّك المشحَن:
574 ناجح / 0 فاشل. ليس لأن النقل غير مستعمل - إبطال حشو اليسار أسقط ستة برامج -
بل لأن مسار 'X' غير قابل للوصول من اللغة. يُسجَّل السالب كما تُسجَّل النتائج:
إبطال لا يحرّك المشحَن يعني إما نقلًا غير مستعمل وإما مسارًا ميتًا، والتمييز
بينهما هو العمل.

## Repo integration (CI)
- The canonical location of this tree is now inside the repo: `rust-port/` (this file moved with it).
  /workspace/alif-port is the old standalone copy and is no longer what the build reads.
- `rust-port/build.sh` compiles abiport/shim.cpp and parser/bridges.cpp and runs cargo for both
  crates, with every path derived from the script's own location. `linuxBuild/Makefile` points at
  `../rust-port`, so nothing depends on /workspace any more.
- Tests: `scripts/run-tests.sh <binary> [label]` runs every `tests/*.alif` that has a `.expected`,
  normalising the checkout root to `<repo>` on both sides (the error messages embed absolute paths).
  `scripts/commit-if-green.sh` calls it, so local and CI compare the same way.

- Rule when recording an `.expected`: write `<repo>` wherever the checkout path appeared, never a real
  path, then re-run the suite from a copy of the tree at a different location before calling the
  branch green. A green run in the tree that wrote the file says nothing about the path. conf180 and
  conf183 carried `/workspace/AlifRust` until 28 Dec 2026; fixed and re-checked from `/tmp/altcheck`.
- CI: `.github/workflows/makebuild.yml` builds C++, tests, builds the Rust libs, then tests the
  USE_RUST_LEXER and USE_RUST_PARSER builds in turn. Rust is pinned to 1.83.0.
- Trap confirmed again: switching USE_RUST_PARSER needs
  `rm -f build/obj/AlifCore/Objects/AlifParser.o`, or the link fails with
  `undefined reference to alifRustParser_parseFile` (the stale object was compiled with the flag).

## OPEN BUG: the make-level lexer switch does not switch
`USE_RUST_LEXER=1` links the Rust lexer archive but the C++ lexer still runs. Verified 25 Dec:
- binary grows 2.7 MB -> 8.3 MB, but `nm build/alif | grep alifRustTokenizer_get` is empty while
  `_Z17alifTokenizer_getP10TokenStateP9AlifToken` is present.
- Cause: the Makefile copies AlifLexer.o and runs
  `objcopy --redefine-sym alifTokenizer_get=alifTokenizer_get_cpp`, but the symbol in that object is
  mangled C++, so the rename matches nothing and every call site still binds to the C++ lexer.
- Consequence: tests on that path prove nothing. The parser switch is real
  (`alifRustParser_parseFile` is in the binary, size 4.7 MB), the lexer switch is not.

Planned fix: stop filtering/renaming objects. Compile a tiny C++ wrapper that defines
`alifTokenizer_get` (C++ ABI name) and forwards to an `extern "C" alifTokenizer_get_rust` provided by
the crate, exclude the original AlifLexer.o from the link, and add a CI assertion that
`alifRustTokenizer_get` is in the binary and the C++ one is not, so a silent fallback fails the job.

## Generator failure lesson (25 Dec)
`check.sh` used to send gen_all.py's output to /dev/null, so when the generator crashed on a bad
format string it kept rebuilding a STALE rules.rs and printing a stale error count. Fixed both ways:
gen_all.py's bug is repaired, and check.sh now exits non-zero with the generator's own traceback if
gen_extra.py or gen_all.py fails. Never quote a count without a fresh generation.

Remaining 37 (from 61) are the last handful of type fixes: the ternary at compiler_setup, the
`optimizedInstrs` buffer in optimizeAndAssemble_codeUnit, one mutability site, and the variadic
`alifErr_format` (two call shapes: one int vararg, six object varargs). An attempt to bridge it with
alifRustC_errFormat1/5/6 was REVERTED: in the bridge TU the compiler insists the second parameter is
`int`, so passing an AlifObject* is rejected, even though the preprocessed header shows
`_alifErr_format(AlifThread*, AlifObject*, const char*, ...)` and `alifErr_format(AlifObject*, const char*, ...)`.
The next attempt should find out what that TU actually sees before writing more bridges.

## Down to 4 (25 Dec, later)
Fixes that landed after the 37 mark: mutable parameters in generated signatures, `AlifSizeT*` as
`*mut i64`, `core::ptr::read` instead of moving out of a raw pointer, default return values chosen by
return type (not always null_mut), ste bitfield accessors (varArgs/varKeywords/hasDocstring), hoisting
`optimizedInstrs` out of the goto-wrap loop to function scope, and several bool-context fixes.

What is left, and what it is really about:
1. The ternary at compiler_setup. Rewriting it as an if-expression makes the function compile far
   enough to reveal FOUR more unresolved names behind it: _alif_getConfig, alifRustAST_optimize,
   alifSymtable_build, alifErr_setString. So this is not one error, it is a gateway to four.
2. alifErr_format x2 - the variadic bridge that would not compile (see above).

Lesson repeated: a count that rises after a fix is usually newly visible work, not a regression.
## Codegen wiring: DONE, gate NOT passed (crashes)

Wiring is in place behind `USE_RUST_COMPILER=1`:

* `compiler/tools/gen_switch.py` generates `compiler/compiler_switch.cpp` from the
  headers, but only for the symbols the crate actually exports (`extern "C" fn
  alifRustCompiler_*` in `src/`). 24 of the 29 symbols AlifCompile.o defines are
  forwarded. Five stay C++: `_alifAST_compile`, `_alifCompiler_error` (variadic),
  `_alifCompile_astOptimize`, `_alifCompiler_dictAddObj`,
  `_alifCompiler_constCacheMergeOne`.
* `compiler/switch_prep.sh OBJ OUT CXX [flags]` copies AlifCompile.o and
  `objcopy --redefine-sym`s each forwarded symbol to `<name>_cpp`, then compiles
  the switch. Same trick as the lexer switch: the C++ copy stays in the binary.
  Trap: `c++filt` prints the signature, so strip at `(` before matching.
* `linuxBuild/Makefile.in` has the `USE_RUST_COMPILER` block: filters
  `AlifCompile.o` out of the link, adds `build/AlifCompile_rustc.o` (the renamed
  copy), the three bridge objects and `libalif_compiler.a`.
* Linking two Rust staticlibs duplicates `std` symbols, so the link line carries
  `-Wl,--allow-multiple-definition`. Both copies are the same rustc std.
* Trace switch: `ALIF_RUST_TRACE=1 ./alif prog.alif` prints `[rust] <name>` for
  every forwarder as it is entered (built into the generated switch). On
  `اطبع(1)` the last line is `[rust] _alifCompiler_enterScope`, so the crash is
  inside the Rust `enterScope` or in the first C++ helper it calls
  (`alifRustC_alifMem_dataAlloc`, `alifRustC__alifSymtable_lookup`). An empty
  .alif file never reaches it.
* Two real port bugs found by tracing (both fixed in the crate):
  1. `_alifCompiler_resolveNameOp` wrote an i64 through an `AlifIntT*` (int32_t*).
  2. `enterScope` used `alifRustC_newref(_private)` where C++ has `ALIF_XNEWREF`;
     at module scope `_private` is null and INCREF(NULL) segfaults. Now guarded.
     This was the crash on every statement.
  After both, a whole module compiles: ~1800 forwarder calls on `اطبع(1)` and the
  crash has moved past enterScope into codegen (last trace lines are repeated
  `_alifCompiler_instrSequence`). Layout is fine: `layoutcheck.cpp` prints 33/33.
  To build layoutcheck: compile it, then link with every object in
  `linuxBuild/build/obj` except `alif.o` and `AlifCompile.o`, plus
  `build/AlifCompile_rustc.o`, the three bridge objects, `compiler_switch.o` and
  `libalif_compiler.a`, with `-Wl,--allow-multiple-definition`.

* Where the crash is now: NOT in the compiler. A `SIGSEGV` backtrace (built with
  `LD_PRELOAD` of a small `backtrace()` handler, since there is no gdb) lands in
  `alifException_getTraceback` <- `alifTraceBack_here` <- `alifEval_evalFrameDefault`:
  compilation finishes, the interpreter runs the code object, something raises,
  and building the traceback crashes. `س = 1`, `اطبع("مرحبا")` and a one-line
  `اذا` all crash the same way; an empty module runs. So the next thing to check
  is the code object the Rust compiler produced (consts/names dicts, instruction
  stream) against the C++ one, not the compiler's own state.

* **The codegen crash, root cause:** `rules.rs`'s `resolveNameOp` match used `LOCAL`
  and `GLOBAL_IMPLICIT` as patterns, but neither was defined as a constant in the
  crate. In Rust an undefined identifier in a pattern is a *binding*, not a
  comparison, so `LOCAL => ...` became a catch-all and every global name was
  compiled as LOAD_FAST instead of LOAD_GLOBAL. Adding `LOCAL = 1` and
  `GLOBAL_IMPLICIT = 3` (AlifCore_SymTable.h) fixed it. Watch the "unreachable
  pattern" warnings: they are how this class of bug announces itself.
  After the fix: `codedump_rust` runs, the instruction trace matches the C++
  compiler line for line on the init module, 15/20 baseline files dump
  identically (was 0/20), and `scripts/run-tests.sh` is 6/6 with lexer+parser+
  compiler all Rust.

* **Second root cause of the name-table diffs:** the generated bridge for
  `alifDict_next` had four parameters, but the function the C++ compiler calls
  (`_alifDict_next`) takes five - the last is the `AlifHashT*` scratch. Without
  it, `tweakInlinedComprehensionScopes`'s iteration produced nothing, so
  `fasthidden` stayed empty and comprehension locals were compiled as names
  instead of fast locals. The bridge now calls `_alifDict_next` with five
  arguments and `bridges_extra_gen.cpp` includes `AlifCore_Dict.h`.
  With that, `benchmarks/codegen/check.sh` reports **0 of 20 files differ**.

* CI was red for a reason that is not our code: the `macos-build` job never got a
  runner (both matrix entries sat ~43 min and came back `cancelled`), which fails
  the whole workflow while linux-build, android-build and publish are green. The
  job is gone from makebuild.yml; `macos-probe.yml` stays as the standing probe
  and the release notes already say there is no macOS asset.

* Bridge audit after the `alifDict_next` bug: every generated bridge compiles, so
  argument counts are right; the remaining risk is calling a *public* `alifX_` where
  the C++ compiler calls the private `_alifX_`. Checked all 81 bridge targets for a
  `_`-prefixed sibling: four hits (`alifDict_getItemWithError`, `alifErr_format`,
  `alifErr_getRaisedException`, `alifErr_occurred`) and AlifCompile.cpp uses the
  public form of all four, so they are correct as written.

* `benchmarks/codegen/codebench.cpp` times parse+compile in one process (start-up
  excluded), `codebench <reps> <file>...`. Best-of-10 over the six benchmarks:
  C++ 0.744 ms, Rust 0.771 ms (+3.6%). Per file the two are inside noise, and the
  workloads are tiny (0.04-0.27 ms), so this is a sanity number, not a benchmark
  of a real program.

* `layoutcheck.cpp` compares the C++ compiler structs with the Rust mirrors and
  `alifRustCompiler_layout` exports the Rust sizes; it has NOT been run in this
  session and is the first thing to try on the enterScope crash.

* `bridges_extra_gen.cpp` needed `AlifCore_FlowGraph.h`, `AlifCore_SetObject.h`
  and `AlifCore_State.h` added to its includes to compile at all.

State: builds and links cleanly (35 `alifRustCompiler_*` symbols in `build/alif`,
25 `*_cpp`). An empty .alif file compiles and runs. **Any file with a statement
segfaults**, so the codegen gate has NOT run and the stage is not closed.

Fixed on the way: `alifRustCompiler__alifCompiler_resolveNameOp` took
`_arg: *mut i64` while the C++ signature is `AlifIntT*` (int32_t*) and wrote 8
bytes into a 4-byte slot. Now `*mut i32`. Not the only crash.

Next: find the remaining crash. No gdb on the box; bisect by calling the crate's
entry points from a small C++ driver against the real binary, or add a temporary
`fprintf(stderr, ...)` trace at each switch forwarder (they are generated, so
regenerate with tracing on). Suspects, in order: pointer-typed enum arguments,
`AlifCompileCodeUnitMetadata` layout, `_alifCompiler_pushFBlock` taking two
`AlifJumpTargetLabel`s by value.

## Codegen wiring: next step (crate builds as of 25 Dec evening)
The compiler crate compiles and produces libalif_compiler.a. To run the codegen stage gate it has to
be linked in place of AlifCompile.o, the same way the lexer is switched:

1. AlifCompile.o exports exactly 29 C++ symbols (nm ... | grep ' T '). The crate exports 35
   alifRustCompiler_<name> functions.
2. Write tools/gen_switch.py that parses the declarations of those 29 from the headers and emits
   compiler_switch.cpp: for each, a C++ definition with the ORIGINAL signature (so the mangled name
   matches every caller) forwarding to extern "C" alifRustCompiler_<name>. Struct-by-value params
   (Location, AlifJumpTargetLabel, AlifCompileFBlockType) need the same treatment pushFBlock already
   needed.
3. Makefile.in: USE_RUST_COMPILER=1 -> filter out $(OBJ_DIR)/AlifCore/Objects/AlifCompile.o, add
   compiler_switch.o + the crate archive. Same trap as the parser: rm the stale AlifCompile.o.
4. Gate: benchmarks/codegen/check.sh against the committed baselines (20 files), identical program
   output on the 14 programs, then codebench for the delta. Also assert the Rust side is really in the
   binary (nm for alifRustCompiler_ symbols) so a silent fallback cannot pass.

## Layout
- C++ source (git clone, dev 392f987): /workspace/alif  (repo: https://github.com/Shad7ows/Alif, alif 5.4.0)
- Release binary: /workspace/alif/linuxBuild/build/alif  (also /workspace/alif/alif-release-baseline)
- -pg profiling binary: /workspace/alif/alif-profile-pg
- Benchmarks: /workspace/alif/benchmarks/ (b1..b6 + README.md with parameters and baselines)
- Token oracle: /workspace/tokdump/tokdump (source /workspace/tokdump/dump.cpp)
- Rust toolchain: /workspace/toolchain/cargo/bin (RUSTUP_HOME=/workspace/toolchain/rustup CARGO_HOME=/workspace/toolchain/cargo)
- FFI probe crate: /workspace/ffi-probe (measured: 1.58 ns/call trivial i64 add, 4.42 ns/call 14-byte hash)

## Build commands
- Configure: cd /workspace/alif/linuxBuild && ./configure
- Build:      cd /workspace/alif/linuxBuild && make -j4   (output: build/alif)
- Profiling:  make -j4 release RELEASE_FLAGS="-O2 -w -pg" LDFLAGS="-pg"
- Oracle build (link against objects, exclude alif.o, FreezeModule*, GetPathFreeze.o):
  INC="-I source/Alif -I source/AlifCore/Include/Core -I source/AlifCore/Include/Main -I source/AlifCore/Include/Main/Atomics -I source/AlifCore/Include/Main/mimalloc -I source/AlifCore/Include/Main/StringLib -I source/AlifCore/Include/Main/FrozenModules -I source/AlifCore/Objects/clinic -I source/Modules/_io -I source/Modules/_io/clinic"
  g++ -std=c++20 -O1 $INC /workspace/tokdump/dump.cpp $(find linuxBuild/build/obj -name '*.o' ! -name 'alif.o' ! -path '*FreezeModule*' ! -name 'GetPathFreeze.o') -o /workspace/tokdump/tokdump

## Oracle output format
`<type> <startLine> <startCol> <endLine> <endCol> |<source slice>|` one per token, stops at ENDMARKER or ERRORTOKEN.
Requires full runtime init first: _alifRuntime_initialize(), alif_mainMemoryInit(), alifConfig_initAlifConfig, alifConfig_setBytesArgv, alif_initFromConfig.

## Lexer files (C++), sizes
AlifLexer.cpp 1326 | AlifToken.cpp 171 | AlifTokenState.cpp 110 | UTF8Tokenizer.cpp 56 | StringTokenizer.cpp 117 | FileTokenizer.cpp 235
Function map in AlifLexer.cpp: tok_nextChar 41, tok_backup 72, set_fStringExpr 84, alifLexer_updateFStringExpr 141, verify_endOfNumber 193, tok_decimalTail 242, tok_continuationLine 262, tokGet_normalMode 281 (822 lines, the bulk), tokGet_fStringMode 1103, token_get 1309, alifTokenizer_get 1319.

## ABI to reproduce (headers)
- source/AlifCore/Include/Main/AlifTokenState.h : class AlifToken {level, lineNo, colOffset, endLineNo, endColOffset, const char* start, const char* end, AlifObject* data};
  class TokenizerMode {type, curlyBracDepth, curlyBracExprStartDepth, fStringQuote, fStringQuoteSize, fStringRaw, fStringStart, fStringMultiLineStart, fStringLineStart, fStringStartOffset, fStringMultiLineStartOffset, lastExprSize, lastExprEnd, lastExprBuf, fStringDebug, inFormatSpec};
  class TokenState {buf, cur, inp, interactive, interactiveSrcStart/End, start, end, done, fp, tabSize, indent, indStack[MAXINDENT=100], atBeginOfLine, pendInd, prompt, nextPrompt, lineNo, firstLineNo, startingColOffset, colOffset, level, parenStack[MAXLEVEL=200], parenLineNoStack, parenColStack, fn, alterIndStack, decodingState, decodingErred, encoding, contLine, lineStart, multiLineStart, decodingReadline, decodingBuffer, readline, enc, string, input, comment, interactiveUnderflow, underflow(fn ptr), tokModeStack[MAXFSTRING_LEVEL=150], tokModeStackIndex, tokExtraTokens, commentNewline, implicitNewline}
- source/AlifCore/Include/Main/AlifLexer.h : alifTokenizer_get(TokenState*, AlifToken*); alifLexer_updateFStringExpr
- source/AlifCore/Include/Main/Tokenizer.h : _alifTokenizer_fromString(const char*, AlifIntT, AlifIntT), _alifTokenizer_fromUTF8(...), alifTokenizerInfo_fromFile(FILE*, ...)
- The parser reads TokenState fields directly => repr(C) mirror must match field order/offsets exactly.

## Token constants (AlifCore_Token.h)
ENDMARKER 0, NAME 1, NUMBER 2, STRING 3, NEWLINE 4, INDENT 5, DEDENT 6, LPAR 7, RPAR 8, LSQR 9, RSQR 10, COLON 11, COMMA 12, SEMI 13, PLUS 14, MINUS 15, STAR 16, DOT 17, EQUAL 18, AMPER 19, LSHIFTEQUAL 20, RSHIFTEQUAL 21, STARVBAREQUAL 22, VBAREQUAL 23, AMPEREQUAL 24, DOUBLESLASHEQUAL 25, SLASHSTAREQUAL 26, CIRCUMFLEXEQUAL 27, SLASHEQUAL 29, STAREQUAL 30, MINUSEQUAL 31, PLUSEQUAL 32, DOUBLESTAR 33, EQUALEQUAL 34, NOTEQUAL 35, LESSEQUAL 36, LESSTHAN 37, GREATEREQUAL 38, GREATERTHAN 39, VBAR 40, STARVBAR 41, RSHIFT 42, LSHIFT 43, TILDE 44, DOUBLESLASH 45, SLASH 46, SLASHSTAR 47, CIRCUMFLEX 48, SLASHCIRCUMFLEX 49, LBRACE 50, RBRACE 51, AT 52, EXCLAMATION 53, OP 54, ELLIPSIS 55, TYPE_COMMENT 56, COMMENT 57, FSTRINGSTART 58, FSTRINGMIDDLE 59, FSTRINGEND 60, NL 61, ERRORTOKEN 62, NTOFFSET 256.

## Operator mapping quirks (AlifToken.cpp) - MUST be preserved
- oneChar: ( ) [ ] * + - . : , ; -> their tokens; 140 -> COMMA (Arabic ، second byte 0x8C); 155 -> SEMI (Arabic ؛ second byte 0x9B); & -> AMPER; '>' -> LESSTHAN; '=' -> EQUAL; '<' -> GREATERTHAN; '!' -> EXCLAMATION; '\\' -> SLASH; '^' -> CIRCUMFLEX; { } | ~ @ ; default OP.
  So comparison operators are SWAPPED (RTL convention) and backslash is the division operator.
- twoChars: != &= ** *= *| += -= \\\\ ->DOUBLESLASH \\= ->SLASHEQUAL \\* ->SLASHSTAR << ->LSHIFT <= ->LESSEQUAL == >= >> ^= |=
- threeChars: \\\\= <<= >>= *|=

## Identifier rules (byte based, AlifLexer.cpp macros)
IS_IDENTIFIER_START(c): (c>=161 && c<=191) || (c>=128 && c<=138) || c=='_'
IS_IDENTIFIER_CHAR(c): same plus '0'-'9', 'A'-'Z', 'a'-'z'
IS_2BYTE_IDENTIFIER(c): c==216 || c==217  (UTF-8 lead bytes 0xD8/0xD9 = Arabic letters)
=> the tokenizer consumes the 2-byte Arabic letter as lead + second byte (variable `secondByte` in tokGet_normalMode).

## Behaviour/defect notes found while benchmarking
- Recursion depth ~2000 -> SIGSEGV, no message.
- Negative list indices wrap silently.
- ادخل() at EOF returns without setting an exception -> "خطأ_نظام: ... قام بالإرجاع بدون ضبط خطأ".
- Error codes referenced: E_OK, E_COLUMNOVERFLOW, E_TOODEEP, E_DEDENT, E_... in ErrorCode.h.

## Baseline (C++ release, 3 runs, /dev/null)
b1_nested 1116 ms | b2_sort 1933 ms | b3_queens 1015 ms | b4_graph 1018 ms | b5_hash 1168 ms | b6_matmul 1266 ms (RSS 10.5-14.1 MB)

## gprof (share of time)
b1: eval 23.2%, alloc/free/refcount 55%+ (FreeSegments::dealloc_ 22.0%/39.7M, _alifLong_fromMedium 9.8%/34.2M, long_dealloc 6.1%, alifMem_alloc 4.9%, mergeZeroLocalRefcount 4.9%, _alif_newReference 3.7%), binary_op1 4.9%, long_mod 4.9%.
b5: uStrKeys_lookupUStrThreadSafe 13.7%, critical sections 15.8%, dict get 8.4%, alloc/free ~15%, long_toDecimalStringInternal 5.3%/4.3M.
b6: eval 27.6%, list subscript path ~26% (~46.9M calls), rangeIter_next 5.1%, boxing 5.1%.

## Owner's instruction for the lexer stage (via main, Telegram 02:32)
Port lexer fully to Rust as cdylib + C ABI, wired into the C++ build, identical behaviour (Arabic identifiers, UTF-8/RTL, token stream, error messages+positions). Prove equivalence on 14 programs (6 benchmarks + 8 bundled examples) with identical output/checksums, keep the original lexer behind a build flag. Then measure the 6 benchmarks x3 and report delta. Then the 3 defects as separate commits with before/after repro. Attach Rust source + patches, one file per item.

## Next steps (in order)
1. Rust crate: repr(C) mirrors + exported entry points + object-creation callbacks (names/numbers/strings via alifUStr_*/alifLong_*).
2. Port tokGet_normalMode rules; validate token-by-token against the oracle on all 14 programs.
3. Port f-string mode (needed: benchmarks and examples use م"..." f-strings).
4. Wire into build behind a flag (e.g. make USE_RUST_LEXER=1), both lexers reachable.
5. Equivalence run + benchmark delta report with attachments.

## F-string rules (AlifLexer.cpp ~795-870, tokGet_fStringMode 1103-1308)
- Prefix: "م" (D9 85) optionally followed by "خ" (D8 AE), then a quote -> FSTRINGSTART. Also "خ" alone before a quote -> FSTRINGSTART (raw). Quote size 1 or 3 (''' / """).
- Pushes a TokenizerMode onto tokModeStack (max MAXFSTRING_LEVEL=150); error text if exceeded: "لقد تجاوزت الحد الاقصى للنص المنسق المتداخل".
- Fields set: fStringQuote, fStringQuoteSize, fStringStart, fStringMultiLineStart, fStringLineStart, fStringRaw, curlyBracDepth=0, curlyBracExprStartDepth=-1, lastExprEnd=-1, inFormatSpec=0, fStringDebug=0.
- Inside f-string: FSTRINGMIDDLE tokens for literal text, FSTRINGEND for the closing quote; '{' opens an expression (normal-mode tokenizing with curlyBracDepth), '}' closes it; ':' switches to format spec (inFormatSpec=1); '=' sets fStringDebug=1 (self-documenting expressions, set_fStringExpr rewrites the expression text); '#' inside an f-string expression is stripped by set_fStringExpr.
- tokGet_fStringMode: reads quote chars, compares with fStringQuote/fStringQuoteSize; single-quote f-strings cannot span a newline (error at '\n').

## Rust crate started
/workspace/alif-port/lexer : Cargo.toml (bin alif-lex), src/token.rs (all token constants + one/two/three char tables + identifier byte rules). Next: src/main.rs scanner emitting the same line format as the oracle, then diff on the 14 programs.

## Progress snapshot (Rust lexer, /workspace/alif-port/lexer)
- src/token.rs: all token constants + one/two/three-char operator tables + identifier byte rules (done).
- src/main.rs: scanner with indentation, NEWLINE/NL, comment skipping, NAME (Arabic two-byte), NUMBER, STRING, operators, ENDMARKER.
- Verified IDENTICAL token stream vs the C++ oracle on benchmarks/b1_nested.alif (61 tokens, diff empty).
  Compare with: /workspace/tokdump/tokdump <file> > /tmp/cc.txt ; ./target/release/alif-lex <file> > /tmp/rs.txt ; diff /tmp/rs.txt /tmp/cc.txt
- Behaviours learned while matching the oracle (all now implemented):
  * comment-only lines emit NO token at all (no NL); trailing comments after code still produce NEWLINE.
  * blank lines emit no NL.
  * NEWLINE token has an empty slice and end position (start_line, start_col+1).
  * INDENT/DEDENT have empty slices and col -1.
  * ENDMARKER sits at the last content line with col -1.
  * ':' after a name is COLON; comparison ops are swapped (> is LESSTHAN, < is GREATERTHAN); '\\' is SLASH.
- REMAINING: f-string mode (FSTRINGSTART 58 / FSTRINGMIDDLE 59 / FSTRINGEND 60, LBRACE/RBRACE nesting, ':' format spec, '=' debug). b5_hash differs only there: C++ gives `م"` FSTRINGSTART, `{` LBRACE, NAME, `}` RBRACE, `"` FSTRINGEND.
- After f-strings: run the 14-file equivalence, then time the Rust lexer on /workspace/lexbench/lexbench.alif (596,201 tokens) against the C++ 1195 ms mean.

## Lexer benchmark (done, reported)
- File: /workspace/lexbench/lexbench.alif (3,048,803 bytes, 79,200 lines, 596,201 tokens), generator /workspace/lexbench/gen.py (SEED=20251225, 2,200 blocks), harness /workspace/lexbench/tokbench.cpp -> binary /workspace/tokdump/tokbench.
- C++ numbers (5 runs): 1188.2, 1171.8, 1179.9, 1209.8, 1215.8 ms; mean 1195 ms; best 1171.8 ms; ~509k tokens/s.
- Run the harness from /workspace/alif (the runtime looks for its platform library relative to the build tree); the stderr "لم يتم العثور على مكتبة المنصة المنفصلة" is harmless.

## Where the f-string port stands (next session starts here)
- FSTRINGSTART now matches the oracle exactly: slice `م"`, cols (5,11)-(5,14). Fixed the column arithmetic: `self.col += (qpos - self.pos); self.pos = qpos;` before consuming the quote.
- LBRACE, the NAME inside the expression, and RBRACE also match.
- REMAINING BUG: the closing quote is emitted as STRING (`3 5 18 ... |"...`) instead of FSTRINGEND (`60 5 18 5 19 |"|`). Diagnosis to run first: print `self.fstr.len()` and `curly_depth` at each get() while tokenizing b5_hash.alif around line 5; the mode stack is empty or curly_depth is not 0 when the quote is reached. Likely cause: the `{` was tokenized by the normal operator path (incrementing `level` but not `curly_depth`) because `in_fstring_text()` was false, so the RBRACE branch decremented nothing and `fstr` got popped earlier in scan_fstring_text's quote branch.
- After that: format spec (':' inside expression) and '=' debug, then the 14-file diff, then lexbench timing.

## Status: 8 of 14 token-identical (benchmarks 6/6 + PrimeNumbers + QuadraticEquationRoots)
Re-run the check with:
  cd /workspace/alif && for f in benchmarks/b*.alif examples/*.alif; do /workspace/tokdump/tokdump "$f" > /tmp/cc.txt 2>/dev/null; /workspace/alif-port/lexer/target/release/alif-lex "$f" > /tmp/rs.txt 2>/dev/null; diff -q /tmp/rs.txt /tmp/cc.txt >/dev/null && echo "OK $f" || echo "DIFF $f"; done

Fixes that landed since the last note:
- f-string mode works: in_fstring_text()/scan_fstring_text() are now actually inserted at the TOP of `pub fn get` (the earlier patch silently missed because the method is `pub fn get`, not `fn get` - that was the whole bug). /tmp/f1.alif (س = م"{س}") is now token-identical, and b5_hash is identical (85 tokens).
- Implicit NEWLINE at EOF when the last line has tokens and level==0, ENDMARKER line = last content line (-1 col).

Still different (6):
- BallFallSim.alif: rust 218 vs cc 217 - one extra token, probably the implicit NEWLINE firing where C++ does not (check the last line of the file).
- Statements.alif (4885 vs 4875), XOGame.alif (709 vs 704), زمن_شحن_المكثف.alif (186 vs 180), لعبة_اكس-او (2327 vs 2306): extra tokens in rust; start by diffing the first mismatch of each.
- شريط_التقدم.alif: same count (119) but a content difference - find the first differing line.

Next: fix those six, then wire the C ABI, then time lexbench.alif (596,201 tokens) against C++ 1195 ms mean.

## Two remaining difference classes (found 02:59)
1) F-string format spec: after ':' inside an f-string expression, everything up to '}' is FSTRINGMIDDLE text, not normal tokens.
   Repro: examples/BallFallSim.alif line 27 - C++ gives ONE token `59 27 48 27 53 |5.2ف|` (FSTRINGMIDDLE "5.2ف"), my lexer gives NUMBER "5.2" + NAME "ف".
   Fix: in the f-string expression, on ':' at depth>0 set in_format_spec=true and emit FSTRINGMIDDLE for the spec text until '}'.
2) 3-byte UTF-8 symbols (e.g. block characters ░ █ U+2591/U+2588 = E2 96 91 / E2 96 88): C++ produces a different token sequence than my byte-by-byte OP tokens.
   Repro: examples/شريط_التقدم.alif line 7 (the progress bar drawing line). Check the C++ output there and mirror it.
After these two, re-run the 14-file check; expect the remaining big examples (Statements, XOGame, زمن_شحن, لعبة_اكس-او) to resolve with the same two fixes, then verify individually.

## Status update 03:04: 10 of 14 token-identical
OK: b1..b6 (benchmarks), BallFallSim, PrimeNumbers, QuadraticEquationRoots, زمن_شحن_المكثف.
DIFF: Statements.alif (rs 4865 vs cc 4875), XOGame.alif (709 vs 704), شريط_التقدم.alif (113 vs 119), لعبة_اكس-او (2312 vs 2306).
Format-spec fix landed: in_format_spec()/scan_format_spec() + ':' at curly_depth>0 sets in_format_spec, text until '}' becomes FSTRINGMIDDLE.
Remaining classes to investigate: 3-byte UTF-8 symbols (░ █ etc. in شريط_التقدم - mine merges/splits differently) and whatever XOGame/Statements/لعبة use (diff the first mismatch of each; likely: Arabic-Indic digits, '؛' handling, or '=' debug inside f-strings).

## Status 04:23 (25 Dec): 14/14 token-identical + lexbench timing
- Rust lexer /workspace/alif-port/lexer (src/main.rs, src/token.rs) now produces a byte-identical token dump vs the C++ oracle on ALL 14 programs
  (6 benchmarks + 8 examples) AND on /workspace/lexbench/lexbench.alif (596,201 tokens, 3,048,803 bytes).
  Check loop: cd /workspace/alif && for f in benchmarks/b*.alif examples/*.alif; do /workspace/tokdump/tokdump "$f" > /tmp/cc.txt 2>/dev/null; /workspace/alif-port/lexer/target/release/alif-lex "$f" > /tmp/rs.txt 2>/dev/null; diff -q /tmp/rs.txt /tmp/cc.txt >/dev/null && echo "OK $f" || echo "DIFF $f"; done
- Build: export RUSTUP_HOME=/workspace/toolchain/rustup CARGO_HOME=/workspace/toolchain/cargo PATH=/workspace/toolchain/cargo/bin:$PATH && cd /workspace/alif-port/lexer && cargo build --release
- Lexbench timing (ALIF_LEX_BENCH=1 <binary> <file>, 5 reps, tokenize-only loop, no output): 17.6/17.1/16.2/16.5/16.3 ms -> mean 16.7, best 16.2 ms.
  C++ same file: 1195 ms mean (best 1171.8). ~71x faster. Caveat: C++ harness reads through the file tokenizer (buffered readline), Rust reads file into memory first.
- Fixes that closed the last 6 files:
  1. NL tokens: C++ never emits NL (0 in all 14 files) -> removed NL emission entirely (level>0 newline = no token).
  2. Trailing comment on a code line: NEWLINE token spans the comment text (start = comment start, end = '\n' index, endCol = col of '\n' + 1).
     Comment-only lines still emit nothing. Handled inside the comment branch (backing up over '\n' corrupts col because next_char resets col on '\n').
  3. Arabic comma ، (D8 8C) / semicolon ؛ (D8 9B): 2-byte tokens. Lead byte 216/217 not followed by an identifier-start byte -> consume second byte, one_char(second).
  4. Numbers with Arabic base letters: 0س hex (179), 0م octal (133), 0ث binary (171); hex also skips Arabic letter pairs inside the digits.
  5. f-string state machine rewritten as a faithful transcription of tokGet_fStringMode (per-frame mode flag, curlyBracDepth, curlyBracExprStartDepth):
     '{' in text (not '{{') -> expr_start++, mode=Regular, then LBRACE depth++; ':' when depth-1 == expr_start -> inFormatSpec, mode=FString;
     '{' inside a format spec re-opens an expression; '}' decrements and when depth == expr_start -> expr_start--, mode=FString;
     '[' and '(' also increment curlyBracDepth, ']' ')' decrement it (that was the b2_sort/BallFallSim/XOGame/لعبة bug); RBRACE with empty f-string stack must still decrement level (b5 bug).
  6. Prefixed strings: ث"..." = STRING with prefix (bytes), خ"..." = STRING with prefix (raw) - NOT f-strings; only م"..." / مخ"..." are FSTRINGSTART.
  7. Whitespace-only final line at EOF -> blank (no INDENT/DEDENT).

## Corrected lexbench numbers (04:24, re-measured on idle machine)
- tokbench already reads the file into memory BEFORE the timer and uses _alifTokenizer_fromUTF8 (in-memory path), so there is no read-path unfairness.
- C++ 5 fresh reps: 437.7, 430.3, 433.3, 444.0, 452.0 ms -> mean 439, best 430.3, 1.39M tokens/s.
  The earlier 1195 ms mean (reported to main at ~02:52) does NOT reproduce; it was almost certainly taken while builds were running. Main has been told to correct 71x -> ~26x.
- Rust 5 reps: 17.1, 16.9, 16.3, 16.5, 16.7 -> mean 16.7, best 16.3, 35.7M tokens/s. Rust clones the 3 MB buffer inside its timed loop (~1 ms).
- Re-run the C++ baseline at the end with nothing else building before writing the final report.

## ABI stage plan (next session starts here)
Facts needed for the repr(C) mirror (from source/AlifCore/Include/Main/AlifTokenState.h):
- MAXINDENT 100, MAXLEVEL 200, MAXFSTRING_LEVEL 150, MAX_EXPR_NESTING 3.
- class AlifToken { AlifIntT level, lineNo, colOffset, endLineNo, endColOffset; const char* start, end; AlifObject* data; }
- class TokenizerMode { TokenizerModeType_ type; AlifIntT curlyBracDepth, curlyBracExprStartDepth; char fStringQuote; AlifIntT fStringQuoteSize, fStringRaw;
    const char* fStringStart, fStringMultiLineStart; AlifIntT fStringLineStart; AlifSizeT fStringStartOffset, fStringMultiLineStartOffset;
    AlifSizeT lastExprSize, lastExprEnd; char* lastExprBuff; AlifIntT fStringDebug, inFormatSpec; }
- class TokenState field order (exact): buf, cur, inp (char*); interactive; interactiveSrcStart, interactiveSrcEnd (char*); start, end (const char*);
  done; fp (FILE*); tabSize; indent; indStack[100]; atBeginOfLine(=1); pendInd; prompt, nextPrompt (const char*); lineNo; firstLineNo;
  startingColOffset; colOffset; level; parenStack[200] (char); parenLineNoStack[200]; parenColStack[200]; fn (AlifObject*); alterIndStack[100];
  decodingState (enum); decodingErred; encoding (char*); contLine; lineStart (const char*); multiLineStart (const char*);
  decodingReadline, decodingBuffer, readline (AlifObject*); enc (const char*); string, input (char*); comment; interactiveUnderflow (enum);
  underflow (AlifIntT(*)(TokenState*)); tokModeStack[150]; tokModeStackIndex; tokExtraTokens; commentNewline; implicitNewline.
- alifLexer_setupToken (AlifTokenState.cpp:89): token->level = level; lineNo = (ISSTRINGLIT(type) ? firstLineNo : lineNo); endLineNo = lineNo;
  colOffset = endColOffset = -1; start/end = pStart/pEnd; if both non-null: colOffset = startingColOffset, endColOffset = tokState->colOffset.
- Entry points to export from the cdylib: alifTokenizer_get(TokenState*, AlifToken*), _alifTokenizer_fromString, _alifTokenizer_fromUTF8,
  alifTokenizerInfo_fromFile (the last can stay in C++ and call into the Rust get).
- Approach chosen: keep the C++ constructors/setupToken/underflow, implement only the tokenizer core (tok_nextChar/tok_backup/tokGet_normalMode/tokGet_fStringMode)
  in Rust over the real TokenState pointers, writing fields through the mirror. Build flag: make USE_RUST_LEXER=1 (Rust .a linked, C++ AlifLexer.cpp excluded or its entry points renamed).
- Verify the mirror first with a C++ program printing sizeof/offsetof for both structs.

## ABI stage progress 04:31 (crate /workspace/alif-port/abiport)
- Layout VERIFIED: repr(C) mirrors match the C++ classes on all 74 fields (AlifToken 48 B, TokenizerMode 96 B, TokenState 17264 B).
  Checker: /tmp/cmp.cpp (prints C++ offsets and Rust offsets via alifRustLexer_layout) -> "LAYOUT MATCH". Keep that file, it is the gate for any struct change.
- src/lib.rs now contains: mirrors, layout() export, and a full transcription of tok_nextChar / tok_backup / setupToken / normal_get / fstring_get /
  letter_quote / number_token / number_fraction / fstring_quote, exported as `alifRustTokenizer_get(TokenState*, AlifToken*)`. It compiles clean (cargo build --release).
- BLOCKER at link time: the Rust code calls alifTokenizer_syntaxError, _alifTokenizer_indentError, alifLexer_updateFStringExpr as extern "C", but those
  C++ symbols are mangled (Helpers.h declares them as C++ functions). Fix: add a tiny shim.cpp with extern "C" wrappers, e.g.
    extern "C" int alifRust_syntaxError(TokenState* s, const char* m) { return alifTokenizer_syntaxError(s, "%s", m); }
    extern "C" int alifRust_indentError(TokenState* s) { return _alifTokenizer_indentError(s); }
    extern "C" int alifRust_updateFStringExpr(TokenState* s, int c) { return alifLexer_updateFStringExpr(s, c); }
  and declare those names in lib.rs instead. (The variadic message formatting is lost this way; for error paths that matters only for exact error text - revisit if a test needs it.)
- Harness ready: /tmp/rdump.cpp = dump.cpp with alifTokenizer_get -> alifRustTokenizer_get plus its own extern "C" declaration.
  Link line that works structurally (use --start-group so the .a and objects resolve each other):
    g++ -std=c++20 -O1 $INC /tmp/rdump.cpp -Wl,--start-group /workspace/alif-port/abiport/target/release/libalif_lexer_abi.a $OBJS -Wl,--end-group -lpthread -ldl -lm -o /tmp/rdump
- After the shim links, run the 14-file dump comparison with /tmp/rdump; then the build flag (make USE_RUST_LEXER=1) wiring into linuxBuild, then
  the 14 programs through the real binary, 6 benchmarks x3, then the 3 defects.
- Not yet ported (gaps to close before the real-binary run): token->data for f-string debug (`{x=}`) via set_fStringExpr (static in C++; needs a shim or a Rust port),
  exact variadic error text, and the STRING escape/quote bookkeeping that letterQuote does with hasEscapedQuote (only affects error messages).

## ABI stage DONE 04:41 (25 Dec)
- /workspace/alif-port/abiport: crate (staticlib+cdylib) with repr(C) mirrors (verified 74/74 fields) + full Rust tokenizer, exporting alifTokenizer_get (and alifRustTokenizer_get).
  shim.cpp wraps the three C++ helpers with extern "C" (alifRust_syntaxError, alifRust_indentError, alifRust_updateFStringExpr). Error codes: E_OK=10, E_EOF=11, E_DEDENT=21, E_TOODEEP=20, E_LINTCONT=25, E_COLUMNOVERFLOW=29 (from Include/Main/ErrorCode.h - I had them wrong at first).
- Build flag: cd /workspace/alif/linuxBuild && make USE_RUST_LEXER=1 -j4
  It copies AlifLexer.o to build/AlifLexer_rustlex.o, renames alifTokenizer_get->alifTokenizer_get_cpp there, filters the original object out of the link and adds shim.o + the Rust .a. The C++ entry point stays reachable as alifTokenizer_get_cpp; the original .o is never modified, so a plain `make` still builds the C++ version.
- Validation: /tmp/rdump (dump.cpp calling alifRustTokenizer_get on a C++-created TokenState) = identical token dumps on all 14 programs.
  Real binary: 6 benchmarks + 8 examples produce byte-identical output to the C++-lexer binary (examples differ only in the heap address inside the runtime error text; normalise 0x[0-9a-f]* to compare).
- Benchmarks x3, same machine, same objects (mean ms): b1 719 vs 697 | b2 1495 vs 1439 | b3 808 vs 768 | b4 783 vs 764 | b5 913 vs 915 | b6 949 vs 922 (rust vs cpp).
- Binaries kept: /workspace/alif/alif-rust-lexer, /workspace/alif/alif-cpp-lexer-clean, /workspace/alif/alif-cpp-lexer (older).
- WARNING: the build tree had -pg objects from the profiling run until 04:41; a relink against them gives ~4.3 s instead of ~0.7 s on b1. The tree is now a clean `make -B release` build. If numbers look 5-6x slow, check `nm build/obj/Alif/alif.o | grep mcount`.
- Still open before the final lexer report: f-string debug ({x=}) needs set_fStringExpr (static C++) via a shim or a Rust port; exact variadic error text through the shim.
- NEXT: the three defects (recursion SIGSEGV ~2000 deep, negative list index wrapping silently, ادخل() at EOF returning without setting an exception), each as a separate commit with a before/after repro program.

## Defects stage 04:45
Repro programs: /workspace/alif/defects/d1_recursion.alif, d2_negative_index.alif, d3_edkhol_eof.alif
- D1 (recursion SIGSEGV): FIXED in source/AlifCore/Objects/AlifEval.cpp - _alif_checkRecursiveCall and _alif_checkRecursiveCallAlif both had their
  error-raising commented out and returned -1 with no exception. Now both call _alifErr_setString(_thread, _alifExcRuntimeError_, "تجاوز الحد الأقصى لعمق التكرار")
  (note: alifErr_setString(thread,...) does NOT exist; the thread form is _alifErr_setString. There is no RecursionError class in the language.)
  Before: `./alif defects/d1_recursion.alif` -> SIGSEGV, exit 139, no output (even "البدء" lost to buffering).
  After: prints البدء, then a normal traceback ending "خطأ_اثناء_التشغيل: تجاوز الحد الأقصى لعمق التكرار", exit 1. Repeat line 996 times.
- D2 (negative index wraps): NOT REPRODUCED with: list read ق[-1]/ق[-4] (correct last element / correct error), list write ق[-1]=99 (correct),
  string س[-1] (correct), tuple ص[-1] (correct), slice ق[-2:] (correct). Huge indices 4294967296 / 2147483648 correctly raise خطأ_مؤشر.
  Need the owner's exact case. Note slice assignment ق[-1:] = [9] fails with a different error ("مؤشر التكرار يجب أن يكون عدد صحيح, وليس 'قطع'") - separate issue.
- D3 (ادخل() at EOF): reproduced. `printf '' | alif defects/d3_edkhol_eof.alif` -> prints "قبل", the prompt, then
  "خطأ_نظام: <كائن ...> قام بالإرجاع بدون ضبط خطأ". Cause: the ادخل builtin returns NULL at EOF without setting an exception.

## D3 fixed + commits 04:46
- D3 fix in source/AlifCore/Objects/BltinModule.cpp: tty path (len==0) now sets خطأ_اثناء_التشغيل "ادخل(): نهاية الملف بدون بيانات (EOF)";
  non-tty fallback wraps alifFile_getLine and sets the same error when it returns NULL with no exception. Normal input still works (printf 'مرحبا\n' | alif ...).
- Commits in /workspace/alif (local clone, not pushed):
  5d42465 D1 recursion error; 4d15385 D3 ادخل EOF; + Makefile USE_RUST_LEXER commit.
  Only those paths were staged; the clone has many unrelated pre-existing modifications, do NOT `git add -A`.
- Regression after the fixes: 6 benchmarks unchanged (1347257741, 31950-2147465837, 2680, 1520000, 40000, 0).
- D2 still open: cannot reproduce; waiting for the owner's exact snippet via main.

## D2 closed 04:47 (main's call)
- Main confirmed the negative-index "defect" came from my own earlier note, not from the owner; he never saw a wrap. Closed as not-a-defect, nothing to ask the owner.
  Evidence I gathered anyway: ق[-1] / ق[-4] / ق[-6] write / empty list [-1] / tuple / string / slicing / huge indices all behave correctly (error where expected).
- Slice assignment ق[-1:] = [9] raises "مؤشر التكرار يجب أن يكون عدد صحيح, وليس 'قطع'" - separate small issue, worth listing, NOT part of the three defects.
- Main is asking the owner whether the next step is the value representation + eval loop (big) or the two small lexer gaps. DO NOT start the big one until main relays the answer.

## Lexer stage CLOSED 09:01 (25 Dec)
Both open gaps closed, verified end to end:
1. f-string debug form ({س=}): the C++ lexer itself does NOT support it - it returns ERRORTOKEN and the program dies with "خطأ_في_المحلل غير معروف".
   The port now reproduces that exactly (is_punctuation must include '}' - C++ has (c==':' or c=='}' or c=='!' or c=='}'); set_fStringExpr is reached
   through the extern "C" bridge alifRust_setFStringExpr added at the end of AlifLexer.cpp.
2. Error messages keep their arguments: Rust formats the same texts ("عدم تطابق ']'", "الاقواس الغالقة ']' لم تطابق الاقواس البادئة '[' في السطر 2",
   "رقم ثماني غير صحيح '57'", indent error, etc.) and token-returning errors go through setup_token with null start/end like MAKE_TOKEN.
   Number base errors (hex/octal/binary) now raise exactly like C++; hex keeps consuming Arabic letter pairs inside the digits (that is what
   Statements.alif needs: 0س0000001ت is ONE token).
Tests: /workspace/alif/tests/t1_fstring_debug.alif, t2_syntax_error.alif, t3_indent_error.alif, t4_octal_error.alif.
- Token dumps: 18/18 files identical (/tmp/rdump vs /workspace/tokdump/tokdump).
- Real binaries: 14/14 programs identical output (addresses normalised) between alif-rust-lexer and alif-cpp-current (both built from the current tree).
- lexbench.alif 596,201 tokens, 5 reps: C++ (tokbench, in-memory UTF8) 494.2/503.1/496.2/499.3/520.6 -> mean 502.7, best 494.2 (1.21M tok/s);
  Rust 17.1/17.4/17.3/18.2/18.7 -> mean 17.7, best 17.1 (34.8M tok/s). ~28x on means.
- Benchmarks x3 (rust-lexer binary vs cpp-lexer binary, same tree): b1 742/773, b2 1481/1502, b3 782/805, b4 797/770, b5 902/883, b6 942/941 - unchanged within noise, same output.
Binaries: alif-rust-lexer (USE_RUST_LEXER=1), alif-cpp-current (plain release), alif-cpp-lexer-clean (older, pre-D3-fix - do not use for comparisons).
Rebuild recipe: cd linuxBuild && make release -j4 (C++ path) ; rm -f build/alif && make USE_RUST_LEXER=1 -j4 (Rust path).

## NEXT (standing instruction from the owner, 25 Dec 08:59): continue without stopping
Order: parser -> compiler/codegen -> eval loop -> object model -> runtime services -> modules -> CLI, each ported to Rust, each gated on equivalence
(token stream, program output on all 14 programs including error messages) and measured (6 benchmarks + lexbench), delta reported per stage.
Never break the C++ build: keep the Rust path behind USE_RUST_LEXER-style flags.
Report a milestone to main per stage; warn main in advance if the task agent's lifetime is about to expire so the tree can be handed over.

## Handover checklist for a fresh worker (if this task agent is replaced)
1. Read this whole file first. It has the layout, build commands, ABI facts and every trap found so far.
2. Binaries: alif-rust-lexer (Rust lexer), alif-cpp-current (C++ lexer, current tree), alif-cpp-lexer-clean (stale, pre-D3).
3. Gates: token-dump diff (/tmp/rdump vs /workspace/tokdump/tokdump) on benchmarks/*.alif examples/*.alif tests/*.alif; real-binary output diff
   (normalise 0x[0-9a-f]*); benchmarks x3; lexbench 5 reps.
4. /tmp/rdump and /tmp/shim.o are rebuilt by: g++ shim.cpp (INC from NOTES) then link rdump.cpp + shim.o + --start-group lib.a $OBJS --end-group.
5. Commits so far: 5d42465 (D1 recursion), 4d15385 (D3 ادخل EOF), 884c98a (USE_RUST_LEXER flag), 39df95f (error-path tests + set_fStringExpr bridge).
   Stage only your own paths - the clone has unrelated modified files.

## Parser stage started 09:04
- /workspace/alif-port/parser: crate with repr(C) mirrors of AlifPToken, KeywordToken, AlifParser (35 layout values verified against the C++ header with /tmp/pcmp -> "PARSER LAYOUT MATCH").
- Key finding: the parser ENGINE primitives are already exported C++ API (alifParserEngine_fillToken, expectToken, lookahead*, insertMemo, nameToken/numberToken/stringToken,
  seq helpers, raiseError...), and the 68 alifAST_* node constructors are exported too. So the rules can be transcribed into Rust calling those, exactly like the lexer did.
- AST GATE READY: /workspace/tokdump/astdump.cpp -> /tmp/astdump <file> prints a normalized AST tree (Module/stmt/expr kinds, ctx, ops, constants via repr).
  Build: g++ -std=c++20 -O1 $INC /workspace/tokdump/astdump.cpp $(find linuxBuild/build/obj -name '*.o' ! -name 'alif.o' ! -path '*FreezeModule*' ! -name 'GetPathFreeze.o') -o /tmp/astdump
  Verified on benchmarks/b3_queens.alif (FunctionDef/For/If/Compare/Subscript/BinOp/Constant all print correctly).
  NOTE: astdump links the C++ parser, so it is the oracle for the Rust parser stage; dump the same file from the Rust parser and diff.
- Rule port order: expression atoms -> primary/unary/binop/compare/call/subscript/comprehensions/f-strings -> simple statements -> compound statements -> entry points.
- AST node field map (union member name -> fields) extracted and stored in /tmp/ast_fields.txt; kind enums: StmtK 1..25 (ClassDef..Nonlocal), ExprK 1..27 (BoolOp..Slice), ModuleK/InteractiveK/ExpressionK for Module.

## stdlib-in-Alif track (owner, 09:03)
- Inventory written to documents/مخزون_المكتبة_في_ألف.md (committed 4f6ad1d): what is already .aliflib, what can move (random distributions layer, codecs, time formatting,
  logical builtins), what cannot (posix, signal, _abc, interpreter-touching builtins) and why, plus expected cost and conversion order.

## Stdlib track: first measured cost 09:04
- /workspace/alif/stdlib/bench_sum.alif: اجمع() C++ 25.1 ms vs the same loop in Alif 56.4 ms over 2,000,000 ints -> 2.25x, identical result.
  Much better than the "one to two orders of magnitude" guess; the inventory document now carries the measured number instead.
- Builtin names matter: sum is اجمع, round is قرب, print اطبع, input ادخل; time has الان/غفوة/وقت/منسق (no الزمن).
- _CodecsModule.cpp only exposes register() over the C codec registry - nothing meaningful to convert there; the convertible codec layer is already .aliflib.

## Parser stage next steps (precise)
1. Find/construct an AlifParser from Rust: check whether AlifParser allocation+keyword tables are exported (alifParserEngine_* or ParserEngineAPI); if not, add a small extern "C" bridge in AlifParser.cpp like the lexer's.
2. Rust rule skeleton: level++/MAXSTACK guard, errorIndicator check, fillToken, mark/backtrack, EXTRA(startLineNo,startColOffset) -> alifAST_* with (startLineNo, startColOffset, endLineNo, endColOffset, astMem).
3. Port atom_rule alternatives in order (name, صح, خطأ, عدم, number, string, ellipsis, None, tuple/list/dict/set displays, comprehensions, lambda, yield, star), gating each against /tmp/astdump on expression-only files.

## Parser stage: first Rust rule works 09:05
- /workspace/alif-port/parser: mirrors verified; shim.cpp (extern "C" bridges: alifRustP_fillToken, alifRustP_nameToken, alifRustP_parserNew, alifRustP_parserFree);
  alifRustParser_atomName implements the NAME alternative of atom_rule (level guard, errorIndicator, fillToken, nameToken).
- Proof harness /tmp/prtest.cpp: creates a TokenState over "س", parserNew(eval input), calls the Rust rule, prints the node:
  "kind=25 name=س ctx=1" -> NameK / Load, exactly the C++ node. FFI pattern proven end to end.
- Build: g++ -std=c++20 -O1 -c $INC parser/shim.cpp -o parser/shim.o ; then link prtest.cpp + shim.o + --start-group libalif_parser.a $OBJS --end-group.
- Next: transcribe the remaining atom_rule alternatives (صح/خطأ/عدم/number/string/ellipsis/tuple/list/dict/set/comprehensions/lambda/yield/star),
  then the expression chain up to expression_rule, then statements; each gated against /tmp/astdump.

## STANDING RULE from the owner (Telegram 09:05, via main) - applies to every future decision
Write it in Alif wherever Alif can express it, even if slower today (it speeds up with the runtime). What Alif cannot reach goes to Rust
(libm, syscalls, tokenizer core, object model, anything the interpreter itself needs). C++ stays only as the reference implementation.
Never choose C++ for new code. Report per stage: what went to Alif, what had to stay in Rust, and why.

## Parser stage: RESOLVED 09:07 - keyword init was the missing piece
- alifParserEngine_parse sets p->keywords/nKeywordList/softKeyword before dispatching to the rule; my harness called parserNew only, so
  nKeywordList was -1 and every keyword fell through to NAME. Bridge added at the end of AlifParser.cpp (alifRustP_initKeywords) and called
  from the Rust driver. Now the Rust rule matches the C++ AST for: س (Name ctx=1), 5 (Constant 5), صح, خطأ, عدم (Constant), 3.5 (Constant).
- Commit in the repo: the AlifParser.cpp bridge.
- Next alternatives to port in atom_rule: strings (needs strings_rule + lookahead), ellipsis, parenthesized tuple/genexp, list/set displays,
  dict display, comprehensions, lambda, yield, star. Then the expression chain and statements.

## OLD open question (kept for history)
- alifRustParser_atom1 works for NAME / NUMBER / float (kind=25 name=س, kind=21 const=5, const=3.5) but returns Name for صح/عدم/خطأ,
  while the C++ parser (astdump) yields Constant for those. alifParserEngine_nameToken calls expectToken(p, NAME), so expectToken is matching
  a keyword token as NAME in my harness. Either the keyword table is not initialized the way the real entry point does it (parserNew is called
  with flags=0, featureVersion=4, startRule 257 and 258 both tried), or atom_rule guards the NAME alternative with a token-type check before
  calling nameToken. Next: instrument alifParserEngine_expectToken / dump p->keywords and nKeywordList right after parserNew in the harness
  (/tmp/prtest.cpp) and compare with the token type of صح in the token buffer.
- Everything else for the stage is ready: mirrors verified, shim bridges (fillToken/nameToken/numberToken/expectToken/lastNonWhitespace/constant/
  parserNew/parserFree/alifTrue/alifFalse/alifNone), astdump oracle, harness build line in this file.

## Parser stage: rule survey (09:08) - decides the approach
/workspace/alif-port/parser/tools/transpile_rules.py surveys AlifParser.cpp:
- 249 rule functions with the (AlifParser*) signature.
- 193 use `goto done` (trivial: labelled block), 50 use loop helpers (_loop0/_loop1), 25 use memoization, 27 use lookahead,
  6 raise errors directly, 18 touch AST unions directly.
- Only 47 have none of those features, but the template is extremely regular: prologue (level guard + errorIndicator + fillToken),
  mark/backtrack alternatives, constructor calls with EXTRA, and a single `done` label.
DECISION: hand-transcribing 249 rules is ~10x more work than a small transpiler that rewrites this template to Rust
(goto -> labelled block, _p-> -> pp., EXTRA -> the 5 args, rule calls -> alifRustParser_* exports, and/or/not -> &&/||/!).
Plan: write tools/transpile_rules.py into a real emitter, transpile rule by rule, compile, and gate each against /tmp/astdump.
Keep hand-written Rust only for the parts the emitter cannot express (memo/lookahead/loop helpers get small Rust runtime helpers first).

## Transpiler state 09:10 (work in progress, continue here)
/workspace/alif-port/parser/tools/cxxsub.py: a C++ subset lexer + recursive-descent statement parser that emits Rust.
  Working: lexing, if/else with braces, return, goto->break 'done, declarations (partially), and/or/not, nullptr.
  Current output for alif15 is structurally right but not compiling yet. Remaining fixes, in order:
  1. token re-rendering without spaces around -> . ( ) , ; [ ] (join with a formatter, not ' '.join).
  2. declarations: `Type name{}` -> `let mut name: *mut c_void = null();` (and AlifPToken* variant); `AlifIntT x = ...` -> `let x = ...;`
  3. `! pp.errorIndicator != 0` -> `pp.errorIndicator == 0`.
  4. `'done:` label: wrap the whole alternative section in `'done: { ... }` (C++ has the label near the end; emit the open right after the prologue and close before `pp.level -= 1; return res;`).
  5. rule calls: `foo_rule(_p)` -> `alifRustParser_foo(p)`; engine calls -> `alifRustP_*`; `alifAST_x(... EXTRA)` -> extern constructor with the 5 position args.
  6. prologue specialisation: MAXSTACK guard, errorIndicator guard, mark, fillToken, startLineNo/startColOffset.
  Test target: alif15 must emit Rust that compiles; then delTAtom_rule; then atom_rule; then the expression chain.
tools/emit_rule.py is the earlier line-based attempt - superseded by cxxsub.py, keep only as reference.

## Parser transpiler (cxx2rust.py) - state as of the latest run
Location: /workspace/alif-port/parser/tools/cxx2rust.py (translator), check_rule.py (one-rule compile gate).
How to run: `python3 check_rule.py <rule> [<rule> ...]` -> writes /tmp/rcheck/<rule>.rs, prints COMPILES or FAIL + first errors.
Prerequisite: /tmp/prelude.rs (struct mirrors, = head -195 of parser/src/lib.rs) and /tmp/consts.rs (generated token/grammar constants).
Consts generation (rerun after a rule needs a new constant):
  python3 - <<'EOF'  # extracts every "#define NAME N" from AlifParser.cpp + AlifCore_Token.h, drops names already in the prelude
  ...
  EOF
  (the exact snippet is in this run's transcript; it produced 113 constants, EXTRA handled separately as a macro)

Translator coverage (working):
- if/else, including C++ assignment-in-condition (x = call()) and (x = call(), cond) -> nested ifs, short-circuit preserved
- goto done / done: -> a real 'done: { } labelled block with break 'done
- while, while ((x = call())), for(init;cond;step), break, continue
- declarations (TYPES whitelist), AlifPArray{} -> Vec<*mut c_void>, push_back -> push, .size -> .len() as AlifIntT
- arrow -> dot, _p -> pp, tokens[i] -> (**pp.tokens.add(i)).field, X.lineNo -> (*X).lineNo
- EXTRA macro -> startLineNo, startColOffset, endLineNo, endColOffset, pp.astMem
- rule calls: foo_rule( -> alifRustParser_foo(, alif12( -> alifRustParser_alif12(
- error paths: alifParserEngineError_stackOverflow, alifErr_occurred, alifNew_genericSeq, ASDL_SEQ_SETUNTYPED,
  alifParserEngine_isMemorized/insertMemo -> alifRustP_* bridges declared in check_rule.py EXTRA

C++ bridges added at the end of source/AlifCore/Objects/AlifParser.cpp (needed because those functions are static there):
alifRustParser_expression, alifRustP_stackOverflow, alifRustP_errOccurred, alifRustP_newGenericSeq,
alifRustP_seqSetUntyped, alifRustParser_alif12, alifRustP_isMemorized, alifRustP_insertMemo

Rule status: alif15 COMPILES. alif15_loop1 fails on one unclosed brace (for/loop emission). slice_rule and
expression_rule fail only on things that are not in the translator yet: sibling rules not in the same file
(alif15, disjunction), missing shims (getLastNonWhitespaceToken naming, alifAST_slice), and two type mismatches.

Next step (in order):
1. Emit the WHOLE rule set into one file instead of one rule at a time, so cross-rule calls resolve.
2. Auto-generate the shim list: every alifRustP_*/alifAST_*/alifParserEngine_* referenced but not defined -> extern "C"
   wrapper appended to AlifParser.cpp (or a new bridges.cpp compiled into the same target).
3. Fix the unclosed-brace bug in loop emission and the type mismatches (AlifIntT vs i32 vs *mut).
4. Then gate the Rust parser against /tmp/astdump file by file, then the 14 programs + error messages, then the benchmarks.

## parsebench (parse-only measurement) - built and measured
- Harness: /workspace/tokdump/parsebench.cpp, committed in the repo at benchmarks/parsebench/ with a README.
- Build like astdump (link all objects except alif.o/FreezeModule/GetPathFreeze), BUT the binary must sit in
  linuxBuild/build/ next to alif, or runtime init fails with "لم يتم العثور على مكتبة المنصة المنفصلة".
- Input: /workspace/lexbench/lexbench.alif (seed 20251225, 2200 blocks, 3,048,803 bytes, 596,201 tokens, 48,400 statements).
  Verified it parses to the end (astdump exit 0, no PARSE_ERROR, last lines are block 2199).
- C++ release, 5 runs: 800.1 / 763.6 / 695.8 / 698.4 / 761.7 ms -> mean 744.0, best 695.8, asthash identical every run.
- Lexing alone is 502.7 ms, so parse is ~241 ms on top.
- Rust: run the same command once the Rust parser exists; report with token + tree dumps.

## Whole-set pipeline (run these in order)
1. `python3 tools/gen_shims.py` -> writes parser/bridges.cpp (C++ extern "C" wrappers for every alifAST_* and
   alifParserEngine_* prototype in the headers) and /tmp/shims.rs (matching Rust declarations). 124 bridges.
   Rule: C++ types map to void*/int, AlifParser*/AlifPToken* keep their Rust type.
2. `python3 tools/gen_all.py` -> transpiles all 247 rules into /tmp/all_rules.rs, compiles with rustc, prints the
   error profile (class -> count) and writes /tmp/unresolved.txt.
3. `python3 tools/check_rule.py <rule>` -> single-rule compile gate.

## Error profile trajectory (same 247 rules)
start: 2772 null() + 105 + 62 + 59 + 44 + 44 + 43 ... (4243 errors, 278 unresolved)
after name mapping for rules without the _rule suffix (RULES set from AlifParser.cpp): 238 unresolved
after gen_shims: 90 unresolved -> 49 -> then type classes dominate
current: 239 mismatched types, 183 unresolved functions, 170 unresolved values, 77+63 parse errors,
71 unknown types, 44 index-by-i32, 29 wrong arity, 24 unknown structs, 15 field errors.

Remaining work, in the order that clears the most first:
- enums: `ExprContext_::Del`, `Operator_`, `CmpOp_` -> emit `pub const` or a Rust enum; 170 unresolved values are mostly these.
- unknown types (71) and unknown structs (24): C++ type names appearing in casts (`(AlifPArray*)`, `ArgumentsTy`) ->
  map to *mut c_void in the translator.
- index by i32 (44): Vec index needs `as usize` in more places than the `children` pattern.
- arity errors (29): bridges whose generated signature dropped an argument (check gen_shims param parsing).
- parse errors (77+63): translator gaps, look at them one by one with check_rule.py on the offending rule.
## Error profile trajectory (whole 247-rule set, rustc --emit=metadata)
1. first attempt: 4243 errors, 278 unresolved functions
2. rule-name set from AlifParser.cpp (names without a _rule suffix): 238 unresolved
3. gen_shims.py (124 bridges for alifAST_*/alifParserEngine_*): 90 unresolved
4. AlifParser*/AlifPToken* typed through the bridges, casts at field access: 507 -> 239 mismatched
5. enums from AlifCore_AST.h (91 values, ExprContext_::Del -> ExprContext___Del): no change by itself
   (a broken const line earlier had aborted rustc at parse time and faked a "3 errors" result - do not trust
   a low count unless the error list has no parse errors in it)
6. DECL regex now accepts a trailing ';' and any `T* x` declaration: 171 -> 28 unresolved values
7. bare alifParserEngine_* -> alifRustP_*, alifAST_* -> alifRustAST_*: 183 unresolved functions -> 0
CURRENT: 599 errors total. Classes: 283 mismatched types, 77+63+7 parse errors, 44 index-by-i32,
29+8+6 wrong arity, 28 unresolved values (CompExprPair, TYPE_COMMENT, notInBitwise... more constants),
15 field errors, 8 duplicate names.
Next: `isMemorized` used as a bool (wrap `!= 0`), `& res` -> `&mut res`, arity mismatches in the generated
bridges (check gen_shims param parsing for const char*), the remaining constants, then the parse errors one
rule at a time with check_rule.py.
## Error profile trajectory (whole 247-rule set, rustc --emit=metadata)
4243 -> 238 -> 90 -> 599 -> 364 -> 257 -> 180 -> 164 -> 153 -> 141 -> 133 -> 109 errors. CURRENT: 109.
Classes now: 98 mismatched types (28 bool/i32, 11 *mut AlifPToken vs c_void, rest small), 15 field errors
(`b_.V.name.name` needs an Expr cast), 9 unresolved values, 15 parse errors, 8 duplicate names,
5 ambiguous numeric, 5 unresolved functions.
Fixes that moved the number, in order (each is in cxx2rust.py post() or emit_if):
- RULES set from AlifParser.cpp so rules without a _rule suffix get renamed (238 -> 90 unresolved)
- gen_shims.py: 124 bridges; AlifParser*/AlifPToken* keep their Rust type; function-pointer params split
  depth-aware (fixed lookaheadWithInt arity)
- typed token field access: (*(X as *mut AlifPToken)).lineNo
- DECL accepts trailing ';' and any `T* x`
- enums from AlifCore_AST.h (91), consts from both headers (128)
- bare alifParserEngine_*/alifAST_* renamed to their bridges
- C-style casts `(Type)` stripped before the identifier; `(void *(*)(AlifParser *))` stripped; fn pointers
  passed as `F as *const () as *mut c_void`
- `children[i]` -> `children[i as usize]` (also fixed the space-inside-brackets case)
- emit_if handles mixed and-chains: assignment clauses become nested ifs, a trailing predicate becomes
  `if (call(...) != 0)`
- bool_cond: bare int locals need `!= 0` (INT_VARS set, cleared per function before parsing, not in post())
- declarations with an initialiser are `let mut`
- newGenericSeq first arg cast to i64
TRAP: a broken const line aborts rustc at parse time and the error count collapses to a handful - never trust
a sudden drop; check that /tmp/all.err has no parse errors before believing a low number.

Fixes after that: EXTRAS no longer duplicates the generated shims; INT_VARS also covers declarations with an
int initialiser (updateMemo/isMemorized/lookahead); `X.V.name.name` -> alifRustAST_nameOf(X);
`X.V.call.args/keywords` -> alifRustAST_callArgs/callKeywords; C ternary `x ? a : b` -> an if-expression
(restrict the else branch to alifRustAST_f(y)/null()/core::ptr::null_mut(), a looser pattern eats the `)`);
`& res` -> `(&mut res as *mut *mut c_void as *mut c_void)`.
C++ still builds and tests/t5_equality passes after the three new bridges.
Next classes: 65 mismatched (19 bool/i32 left, 11 *mut AlifPToken vs c_void), 9 values, 6 duplicate names,
5 ambiguous numeric, 5 unresolved functions, 8 parse errors.
## Error profile trajectory (whole 247-rule set, rustc --emit=metadata)
4243 -> ... -> 109 -> 85 -> 69 -> 66 -> 50 -> 49 -> 45 -> 42 -> 39 -> 36 -> 32 errors. CURRENT: 32.
Remaining classes: 13 mismatched types, 5 ambiguous numeric (`!x.is_null()` on an int), 4 unresolved values,
4 unresolved functions, 3 field errors.
TRAP 1: a broken const line aborts rustc at parse time and the count collapses to a handful. Never trust a
sudden drop; check /tmp/all.err for parse errors before believing a low number.
TRAP 2: strip_comments must be string-aware (a `//` inside a message literal would eat the rest of the line).
It now is; before that fix atom_rule hung forever, so gen_all.py runs each rule with a 10s subprocess timeout.
TRAP 3: the rule wrapper must return the variable the body actually returns (`seq` for loop rules), not always `res`.

Fixes that moved the number (all in cxx2rust.py post()/emit_if unless noted):
- RULES set, gen_shims.py bridges, typed token access, DECL fixes, enums+consts, cast stripping,
  `children[i as usize]`, mixed and-chain emit_if, bool_cond/wrap_predicates/wrap_pointers,
  `let mut` declarations, newGenericSeq i64, `& res`, ternaries, X.V.name.name/call.args/call.keywords
  via alifRustAST_* bridges, RAISE_* macros via alifRustP_raise* bridges, expectTokenForced/expectSoftKeyword
  string literals as C strings, `pp.<int field>` and int locals as booleans, returning the real result var.

C++ bridges now in source/AlifCore/Objects/AlifParser.cpp: expression, stackOverflow, errOccurred,
newGenericSeq, seqSetUntyped, alif12, isMemorized, insertMemo, nameOf, callArgs, callKeywords,
raiseSyntax, raiseIndent, raiseInvalidTarget, raiseSyntax1, raiseIndent1.
NOTE: alifRustP_raiseInvalidTarget must cast to (TargetsType_) - without it the C++ build breaks
(commit 662608e fixes that; c9fefb1 was committed with the build broken for about a minute).
## MILESTONE: all 250 parser rules translate and compile
`python3 tools/gen_all.py` -> "translated 250/250 rules" + "COMPILES" (rustc --emit=metadata, ~2000 warnings,
mostly unused/unreachable in the generated code - that is fine for now, do not chase them).
Trajectory: 4243 -> ... -> 164 -> 109 -> 69 -> 50 -> 42 -> 32 -> 24 -> 19 -> 16 -> 14 -> 9 -> 4 -> 0 errors.

Last fixes that closed it:
- body_of() brace scan must skip strings/chars/comments (it ran away on atom_rule, 226KB body)
- rule-name regexes must accept `AlifParser *_p` and `void * alif33(...)` spellings
- gen_shims: `const char*` -> `*const u8` (and `const char*` on the C++ side); variadic prototypes skipped,
  so dummyName got a hand-written bridge
- raise* bridges return void* so `res = RAISE_...` type-checks
- emit_if: the comma branch must be checked BEFORE is_assign, otherwise `if ((a_ = f(p), cond))` emits
  `a_ = f(p), cond` as one statement
- int locals in loop/if assignment conditions compare `== 0`, not `.is_null()`
- enums now come from both AlifCore_AST.h and AlifParserEngine.h (94 values); ALIF_TRUE/FALSE/NONE ->
  alifRustP_alifTrue/False/None()
- `.type` -> `.type_`; `X.key`/`X.val` -> alifRustAST_compKey/compVal (KeyValuePair, NOT Comprehension -
  the first attempt cast to ComprehensionTy and broke the C++ build)
- wrapper returns the body's own final `return X;`, and `core::ptr::null_mut()` when the body has no `res`

Commit gate: `scripts/commit-if-green.sh "msg" <paths>` in the repo builds C++ + runs tests/*.alif before
committing. It refused one commit for me already (the KeyValuePair cast), which is exactly its job.

NEXT (the real gate): link the generated rules into the Rust parser crate and compare its AST against
/tmp/astdump on the 14 programs and the test files, then parsebench on lexbench.alif.

## Linking the Rust parser into a binary (works, first parse returns an error)
Recipe that links today:
1. `python3 tools/gen_shims.py` -> parser/bridges.cpp (+ /tmp/shims.rs)
2. `python3 tools/gen_all.py --crate` -> parser/src/rules.rs (uses `use crate::{AlifParser, AlifPToken, AlifIntT,
   MAXSTACK, COLON, TRUE_KW, FALSE_KW, NONE_KW};` so those consts must be `pub` in lib.rs)
3. `cargo build --release` in /workspace/alif-port/parser -> target/release/libalif_parser.a
4. compile bridges.cpp and link with astdump.cpp:
   g++ -std=c++20 -O1 $INC /workspace/tokdump/astdump.cpp /tmp/bridges.o \
       parser/target/release/libalif_parser.a $(find linuxBuild/build/obj -name '*.o' ! -name 'alif.o' \
       ! -path '*FreezeModule*' ! -name 'GetPathFreeze.o') -lpthread -ldl -lm -o astdump_rust
5. the binary must run from linuxBuild/build (platform library lookup), so copy it there
6. `./astdump_rust --rust <file>` runs the Rust rules; `./astdump_rust <file>` runs the C++ ones

Symbol traps hit while linking:
- shim.cpp is now SUPERSEDED by bridges.cpp (duplicate symbols). Do not link both.
- AlifParser.cpp must not define bridges that gen_shims already generates (isMemorized, insertMemo, alif12 were
  removed there for that reason); it keeps only the ones that wrap static functions plus alifRustP_alifTrue/
  False/None, alifRustP_lastNonWhitespace, alifRustP_constant, alifRustAST_nameOf/callArgs/callKeywords/compKey/compVal.
- gen_shims must emit `void` bridges with no return, `void*` for any pointer return, and function-pointer params
  as `RET (*)(ARGS)` casts.

CURRENT: the binary links and runs, and the first parse of tests/t5_equality.alif returns PARSE_ERROR. So the rules
compile and link but are not yet semantically right. Next: find the first rule that diverges (the C++ astdump tree
vs the Rust one), likely in the entry path (fileRun_rule) or in the token-fill/backtracking helpers.

## Where the Rust parser diverges (first finding, 25 Dec)
Reproducers live in /workspace/alif-port/repro/ (small .alif files):
  expr_name.alif    "س"        -> Rust OK, same tree as C++
  expr_binop.alif   "س + 1"    -> Rust OK
  call_noargs.alif  "اطبع()"   -> PARSE_ERROR (C++ fine)
  call_onearg.alif  "اطبع(س)"  -> PARSE_ERROR
  call_twoargs.alif "اطبع(س، ص)" -> PARSE_ERROR
So: names and binary operators parse identically; ANY call with parentheses fails. Start from primary_rule/atom_rule's
call handling, then arguments_rule -> args_rule -> arg_rule. arguments_rule's generated Rust reads correctly
(the and-chain, the lookahead, the memo insert after the label), so look next at args_rule and at the token
fill/backtracking helpers (alifParserEngine_fillToken / expectToken paths) rather than at the chain shape.
How to test: cd linuxBuild/build && ./astdump_rust --rust <file>  vs  ./astdump_rust <file>

## Parser equivalence: first real run (7/19 files identical)
Fixed a real semantic bug in the translator that made every call fail:
C++ `(x = f(), cond)` was translated as `x = f(); if !x.is_null() { if cond {...} }`, adding a null check that
does not exist in the comma form. `arguments_rule` returns null for empty parens, so every call bailed out.
Correct form: `x = f(); if cond { ... }`. Both the single-clause and the and-chain comma branches are fixed.
After that fix: calls, subscripts and attributes parse, and 7 of 19 files produce a tree identical to C++
(the 4 error tests, plus small examples).

Next divergence, with reproducers:
  "عدد = 1 / عدد += 2"  -> PARSE_ERROR   (also -=, *=, &=, |=)  => every augmented assignment fails
  Statements.alif fails at line 38, which is the first `&=` line
The augAssign_rule body itself reads correctly and alifRustP_augOperator is bridged with the right arity, so look
next at how the statement dispatcher reaches augAssign (mark reset / alternative ordering) rather than at the rule.

Command to re-check the whole set:
  cd linuxBuild/build
  for f in /workspace/alif/tests/*.alif /workspace/alif/benchmarks/*.alif /workspace/alif/examples/*.alif; do
    a=$(./astdump_rust "$f" 2>&1 | md5sum); b=$(./astdump_rust --rust "$f" 2>&1 | md5sum)
    [ "$a" = "$b" ] && echo "SAME $f" || echo "DIFF $f"; done

## PARSER EQUIVALENT (25 Dec) - the AST gate passes on every file
The bug that closed it: assignment-in-condition on an INT was translated as `if X == 0` (inverted). C++'s
`(cutVar = 1)` is truthy, so the correct Rust is `if X != 0`. That single inversion broke every augmented
assignment, because the augAssign alternative gates on `(cutVar = 1)`.
After the fix:
- identical trees on all 19 repo files (4 error tests, 6 benchmarks, 9 examples)
- identical tree on the 3 MB lexbench.alif (48,400 statements, same asthash 1025893384610339337)
- parsebench on lexbench.alif: C++ mean 714.6 ms (best 687.5), Rust mean 781.7 ms (best 766.8)
  => whole pipeline ~9% slower, but lexing is 28x faster, so the RUST PARSER ITSELF is ~764 ms against
     the C++ ~212 ms: the generated rules are ~3.6x slower. That is the parser stage's starting number.
Binaries: linuxBuild/build/astdump_rust (--rust for Rust, no flag for C++), linuxBuild/build/parsebench_rust.
Link command and traps are in the section above.

## Parser stage: full gate passed + one tuning pass (25 Dec)
Gate: the interpreter built with USE_RUST_PARSER=1 prints IDENTICAL output to the C++ build on all 14 programs
(examples + benchmarks, addresses normalised), and the AST gate passes on every file. Token stream was already equal.
Build: `make USE_RUST_PARSER=1` needs parser/bridges.o and target/release/libalif_parser.a; the Makefile has
RUSTPARSE_DEF/RUSTPARSE_LIBS wired into both link rules. REMOVE build/obj/AlifCore/Objects/AlifParser.o when
switching the flag - make does not track CPPFLAGS, so a stale object either fails the link or runs the wrong parser.

Tuning pass (owner asked for one focused pass on call overhead; measured on parsebench, 5 reps, best):
  baseline Rust            766.8 ms
  + LTO fat, codegen-units=1, panic=abort (Cargo.toml) and #[inline] on every generated rule: 728.1 ms
  bridges.cpp compiled -O2 instead of -O1: included in the same number
  C++ for comparison      699.0 ms (unchanged)
So ~5% off the Rust side; the pipeline is now within ~4% of C++ overall.
Where the rest sits: lexing is ~500 ms of the C++ total and ~18 ms of the Rust one, so the RUST PARSER ITSELF is
~710 ms against the C++ ~200 ms (about 3.5x). That gap is inside the generated rule code (per-rule bookkeeping and
one FFI call per helper), not in the lexer. The ceiling for further tuning without changing the design is the
per-helper FFI: a real fix means the object-model stage (build AST nodes in Rust, hand C++ a finished node).
Machine noise is large: single runs vary by 10%+, so always compare best-of-5 in the same session.

## Codegen stage: gates built (25 Dec)
- codedump: /workspace/tokdump/codedump.cpp, committed at benchmarks/codegen/codedump.cpp + README.
  Build like astdump; run from linuxBuild/build. Prints code name, flags, arg counts, stack size, first line,
  locals/cells/frees/frameSize, consts and names (repr), localsPlusNames, bytecode as raw 16-bit code units
  two per line, exception table bytes. NO addresses. Verified on tests/t5_equality.alif (298 bytes of bytecode).
  Traps: co->consts/names are LISTS (guard with ALIFLIST_CHECK then ALIFTUPLE_CHECK - a tuple-only guard silently
  prints 0); co->name needs ALIFUSTR_CHECK before alifUStr_asUTF8 or it segfaults; setvbuf stdout unbuffered or a
  crash hides everything printed before it.
- codebench: `./codebench --compile [--rust] <file> <reps>` = parse + compile, no execution. parsebench.cpp grew
  the --compile flag; the checksum mixes the tree plus stackSize/frameSize.
- First numbers on lexbench.alif (48,400 statements), 3 runs, best: C++ 698.1 ms, Rust parser + C++ compiler 757.7 ms.
- AGENTS.md has the three codegen gates.

## Next: the codegen port itself
Order: AlifCompile.cpp (1412 lines) -> AlifAssemble.cpp (683) -> ASTOpt.cpp (1025), each gated on the codedump
match plus identical program output, with codebench reported per part. Inventory: documents/مخزون_توليد_الشيفرة.md.
Nothing of the compiler core can be written in Alif (it exposes no AST/instruction access); Rust for the core.

## Codegen port started: compiler struct mirrors verified
New crate: /workspace/alif-port/compiler (alif-compiler, staticlib+cdylib, same release profile as the parser).
src/lib.rs holds repr(C) mirrors of AlifSourceLocation, AlifJumpTargetLabel, AlifFutureFeatures, AlifCompilerFlags,
AlifCompileCodeUnitMetadata, AlifCompileFBlockInfo, CompilerUnit (with fBlock[21]) and AlifCompiler, plus
alifRustCompiler_layout() which exports 33 sizes/offsets.
layoutcheck.cpp repeats the two private structs (they are defined inside AlifCompile.cpp, not in a header) and
compares: **33/33 match**. Build:
  cargo build --release in /workspace/alif-port/compiler
  g++ -std=c++20 -O1 $INC compiler/layoutcheck.cpp compiler/target/release/libalif_compiler.a \
      $(find linuxBuild/build/obj -name '*.o' ! -name 'alif.o' ! -path '*FreezeModule*' ! -name 'GetPathFreeze.o') \
      -lpthread -ldl -lm -o /tmp/layoutcheck && /tmp/layoutcheck

## What the compiler port needs next (the shape is different from the parser)
- The compiler's public API is accessor functions (_alifCompiler_scopeType, _alifCompiler_symTable, addConst,
  enterScope, exitScope, pushFBlock/popFBlock, instrSequence, resolveNameOp ...), so state does not have to be
  reached through mirrored fields the way the parser rules did.
- But the bulk of the work is in STATIC functions inside AlifCompile.cpp (compiler_visitExpr*, compiler_visitStmt*,
  compiler_* helpers) that take AlifCompiler*, not AlifParser*. cxx2rust.py is hard-wired to `AlifParser* _p`
  signatures, so it needs a variant that takes the compiler pointer and the mirrored struct before it can help.
- cxx2rust.py now accepts BOTH shapes: `AlifParser* _p` and `AlifCompiler* _c` (with `_c->` -> `cc.`), and the
  body regex tolerates multi-line parameter lists. Verified: compiler_setup, compiler_free, compiler_setQualname
  translate; the parser set still translates 250/250 and COMPILES (regression checked after the change).
- Run it with ALIF_SRC=/workspace/alif/source/AlifCore/Objects/AlifCompile.cpp python3 cxx2rust.py <fn>
- Bridge generator for the compiler: /workspace/alif-port/compiler/tools/gen_shims.py (a copy of the parser's,
  retargeted to AlifCore_Compile.h + AlifCore_SymTable.h, names alifRustC_*). It emits 26 bridges into
  /workspace/alif-port/compiler/bridges.cpp but they do NOT compile yet: 8 errors, all from parameters that are
  structs or enums passed BY VALUE (Location, AlifJumpTargetLabel, AlifCompileFBlockType). The mapping needs
  enums -> int and by-value structs -> const void* with a deref at the call site; my first attempt at that
  rewrote the wrong argument. Fix that generator before generating anything else from it.
- Bridges for the compiler: /workspace/alif-port/compiler/tools/gen_shims.py now generates 26 bridges for every
  _alifCompiler_* accessor and THEY COMPILE (g++ -O2, /tmp/cbridges.o). Mapping that made it work: enums -> int,
  Location -> const void* deref'd to AlifSourceLocation, AlifJumpTargetLabel -> int rebuilt into the struct,
  pointers -> void* with a cast, AlifSizeT -> long long.
- gen_all for the compiler: /workspace/alif-port/compiler/tools/gen_all.py (calls the parser's cxx2rust.py with
  ALIF_SRC pointing at AlifCompile.cpp; the parser shims path had to change to /tmp/compiler_shims.rs or the file
  is full of AlifParser types). It emits compiler/src/rules.rs and the crate builds: 30 functions, 282 compile errors.
- Current error count for the compiler crate: 227 with 31 functions translated (the count moves with the set, so
  compare like with like: the parser numbers were for its full set, this is not the compiler's full set yet).
- Big structural fix: the wrapper now mirrors the C++ signature instead of always taking only the compiler pointer
  (gen_all.rust_params + SIG). That alone took 294 -> 239 and fixed the whole "extra parameter" class. `_c` and
  `_u` are bound to `c`/`cc` and `u`/`uu` inside the wrapper when the signature uses them. `ERROR`/`SUCCESS` are the compiler's own macros
  (#define ERROR -1 / #define SUCCESS 0) - adding them as consts in compiler/src/lib.rs cleared 22.
- Tried a general multi-declarator split for the DECL handling (`AlifIntT a,b = 0;`, `AlifObject *a{}, *b{};`):
  it made the compiler count WORSE (282 -> 411) while leaving the parser at 250/250, so it was reverted and then
  re-applied ONLY for the mirrored types (CompilerUnit/AlifPToken), which is neutral (265) and safe. The general
  case still needs doing properly, scoped to statements that start with a type name and contain no assignment
  before the first comma.
- Fixed since: rule-name detection and call renaming now work for the compiler too (RULES was empty because
  _rule_names() only matched AlifParser signatures; RULE_PREFIX picks alifRustCompiler_ when SRC is AlifCompile.cpp).
  compiler_unitFree (CompilerUnit* _u shape) now translates.
- Remaining classes: ~30 mismatched types, ALIF_CLEAR macro calls (14), `_name` (10), and field access on locals
  that are still c_void. CompilerUnit* locals now get their real type; AlifPToken* locals must NOT (that change
  costs the parser 300+ errors - keep the parser's c_void + cast-at-access approach).
- ALIF_CLEAR: mapped to alifRustC_clearObj(&mut X) with a hand-written bridge in
  /workspace/alif-port/compiler/bridges_extra.cpp (ALIF_CLEAR cannot be called as a function otherwise).
  Both bridges.cpp and bridges_extra.cpp compile clean at -O2.
- State to resume from: parser crate 250 functions / 0 errors / COMPILES; compiler crate 31 functions / 227 errors.
  Every translator change must be re-checked against BOTH crates before it is kept - two changes that helped the
  compiler cost the parser 300+ errors each and had to be reverted.
- Note on judging progress: the error count moves with how many functions are in the set, so always report the pair
  (functions, errors). Parser: 250 functions, 0 errors, COMPILES.
- Coverage measured: AlifCompile.cpp has 30 top-level functions and ALL 30 (every one taking AlifCompiler* _c)
  translate without failing. What they still need is the same treatment the parser got: a gen_all variant that
  emits them as a crate, the bridges for the _alifCompiler_* accessors, and a compile pass to drive the error
  count down from whatever it starts at.
- Still to do for the compiler: `CompilerUnit* _u` style helpers (compiler_unitFree), the ALIFCOMPILERFLAGS_INIT
  macro (expands to a designated initialiser), and a gen_all equivalent for AlifCompile once the rules translate.
- Suggested order inside the file: compiler_setup / new_compiler / enterScope / exitScope / addConst first
  (they are the state machinery), then the visitors, then compiler_mod.
- The gate is ready: codedump must print identical output, and codebench gives the delta. Nothing of the compiler
  is ported yet; only the mirrors exist and are verified.

## TRAP: a duplicate definition masks the whole error count
compiler/src/lib.rs ended up with TWO `pub struct AlifJumpTargetLabel` (one added by the mirror patch,
one already there). rustc reports E0428 and stops resolving, so the error count read 46 when the real
number was 134. Always grep for E0428 / duplicate definitions before trusting a sudden drop.
Honest trajectory: 227 -> 190 -> 179 -> 167 -> 164 (all real) then, once the duplicate appeared, the
numbers below 164 were masked. Real count after removing the duplicate: 134 -> 133 (bool_cond now turns
`!f(...)` into `(f(...) == 0)`). Remaining: 55 mismatched types (8 `*mut c_void` vs usize, 7 bool vs
i32, 3 `*const u8` vs &str), ~20 field accesses on c_void locals, 3 parse classes.
A global string-literal -> b"...\0".as_ptr() rewrite in conv made it 134 -> 227: do NOT do it globally,
only per call site.
A multi-declarator int rule (AlifIntT a, b;) was added and is neutral (133 -> 133).
`AlifSizeT res{};` (scalar with empty brace init) was the real `res` bug: a stmt() rule for
`TYPE name { } ;` took 133 -> 126. CURRENT COUNT: 110.
Since 119: more names added to tools/missing.txt (alifUStr_concat, alifErr_format, alifDict_next,
alifDict_getItemRef, _alifCodegen_body, _alifCodegen_expression) and bridged by gen_extra (119 -> 112).
alifErr_format is variadic so gen_extra skips it - it still shows as unresolved and needs a hand bridge
with the exact arity of each call site.
Then: SYMBOL_TO_SCOPE bridged as i32, `_flags.flags` dereferenced, and the REALVARS cast skips struct
literals (112 -> 110).
Earlier count: 119.
Since 129: `_mod.type_` bridged, `AlifCompilerFlags*` parameters typed, the `_codeFlags` parameter name fixed
in EXTRA_SIG (it is spelled with an underscore in the C source), ALIF_CLEAR accepts nested parens, and bare
int-returning bridge calls are wrapped with `!= 0` when they start a compound condition (129 -> 119).
Earlier count: 129.
Since 134: the bit-test rule now actually fires - the text at post() time uses `and`/`or` with no spaces
around them (`and!`, `)or`), so the guard had to be a regex, not `' and ' in line` (134 -> 132). Then the
CompilerUnit deref rule moved AFTER the `.ste` rules: run before, `u.ste.symbols` came out as
`(*alifRustC_steSymbolsu.ste)` (132 -> 129, and the line is now correct).
RULE OF THUMB that has now paid five times: in post(), the specific rewrite must run before the generic one
AND after the rewrite that produces the shape it looks for. Both directions have cost hours.
Earlier count: 134.
Since 154: CompilerUnit-typed locals get `(*x).field` (154 -> 150), `&var` arguments cast through
`*mut _` instead of `*mut *mut c_void` and only at call-argument positions (150 -> 144; the old rule also
hit binary `&`, which broke `symbol & DEF_NONLOCAL`), int locals used as `&& x`/`|| x` operands get
`!= 0` (144 -> 143), and ALIF_NEWREF/DECREF/XDECREF now accept one level of nested parens, which they
needed for `ALIF_NEWREF((*u).metadata.name)` (143 -> 140).
Remaining top class: 46 type mismatches, then 3 `break` outside a loop (bodies with MORE THAN ONE goto
label - wrap_goto only handles one per body) and a handful of single field errors.
Then: switch arms drop their trailing `break;` (140 -> 137), the other two module bodies are bridged
(137 -> 135), goto wrapping hoists `let` declarations out of the loop so variables stay visible after it
(135 -> 134, and it fixes a real scoping bug: `co` was declared inside the loop and returned outside), and
multi-declarators with an initialiser (`AlifIntT scope, forceGlobal = 0;`) work.
Dead end: a text-level `x & FLAG` -> comparison rule never fires because post() sees `and`/`or` keywords at
that point, not `&&`/`||`, and even with the keyword check it did not change the line - check the actual
text at post() time before writing another rule.
Earlier count: 154.
The jump from 121 is the `T * a { }, * b { };` declaration finally translated (a post() text rule, 121 -> 167)
and then AlifObject / alifTrue / alifFalse / alifNone bridged (167 -> 154). Both are correct; the numbers
behind those parse errors had never been type-checked before.
NEW TRAP, and check.sh now catches it: a syntax error in cxx2rust.py makes gen_all.py skip rules silently,
so rules.rs shrinks to ~120 lines and rustc reports only 4 errors - the most dangerous kind of "good news".
check.sh refuses to report a count when rules.rs is under 800 lines. `git -C /workspace/alif-port checkout
parser/tools/cxx2rust.py` is the fastest way back.
Earlier count: 121.
CORRECTNESS BUG FOUND AND FIXED: the extramap name substitution was rewriting identifiers INSIDE string
literals, so the compiler's Arabic error message `alifST_getScope(الاسم=%R)...` came out as
`alifRustC_alifST_getScope(...)`. That would have failed the "identical error messages" half of the
equivalence gate for a reason nobody would have spotted in a diff of 700 lines. The substitution now runs
per text segment and skips quoted strings. Also fixed: `AlifCompilerOpType*` parameters get their real
type (130 -> 122) and bare `alifRustC_ste*(..)` if-conditions get `!= 0` (122 -> 121), the latter only
working once the rule was moved AFTER the rewrite that creates those calls.
Earlier count: 130, and the rise from 117 is the switch translation landing: both `switch` statements in
AlifCompile.cpp now become Rust `match` arms (compiler crate only, gated on ALIF_EXTRA_FUNCS so the parser
is untouched), which means their bodies are finally type-checked instead of being swallowed by a parse
error. AlifCompilerOpType and its four values are defined in lib.rs and `AlifCompilerOpType::X` becomes X.
Then two plumbing fixes: `u.metadata`-style accesses on the `CompilerUnit* u` parameter now emit
`(*(u as *mut CompilerUnit)).field` (139 -> 132) and a bare `ste.field` rewrite at the top of post()
(132 -> 130). The `u` parameter itself must stay `*mut c_void` in the generated signature - giving it the
real type raises the count, because call sites then need casts the translator does not add.
Earlier: and this is the most truthful number yet: merge_constsRecursive and
optimizeAndAssemble_codeUnit are now translated too (EXTRA_FUNCS), which unmasked the errors inside them
(93 -> 122). They are real work remaining, not regressions. Every function in AlifCompile.cpp that the
compiler needs is now translated; what is left is type plumbing, the goto/label emulation and two
declaration forms.
`flags | = X` is now `flags |= X` (a tokenizer artifact, the C source is `flags |= ...`), and the CO_*
code flags are defined. That alone raised the count 90 -> 106 because a parse error aborts the parse of the
REST of the file: fixing it exposed ~16 real type errors behind it, which came down to 98 once CO_* existed.
Do not read "the count went up" as "worse" - check whether parse-level errors went down.
The `.ste.<field>` rewrite had to move to the TOP of post(): further down, an earlier post rule had
already mangled `cc.u_.ste.type` into `(*...).ste`. With it first, the line is correct and the count is 96.
General rule: in post(), put the specific rewrites before the generic ones - the generic ones destroy the
shapes the specific ones need.
The `.ste.<field>` conditions now scalarise inside bool_cond itself (90), because conv() only rewrites
`u.ste.x` into the accessor call LATER - post() and the extramap both run after bool_cond. Same lesson as
the extramap: any rewrite a bool/condition rule depends on must happen before that rule runs.

## codedump was NOT gate-ready (fixed today, repo commits 724f998 + a444115)
Three defects in the tool itself, all now fixed:
1. it printed a debug line with the code object's ADDRESS to stderr (removed);
2. it used ALIFLIST_GET_SIZE/GET_ITEM on `co->consts`, which is a TUPLE - that was the segfault (exit 139)
   on every file after the dump; now ALIFTUPLE_* and the tool exits 0;
3. repr() of a code object and of a slice embeds their address, so two runs of the same file differed.
   printObj now scrubs `0x<hex>` to `0xADDR` and prints `<code>` for code objects.
Verified: t5, t6 and examples/Statements are byte-identical across two runs, rc=0, no addresses left.
codebench also runs clean (`./codebench <file> 5`).
The gate can be trusted now; before this it would have failed every comparison for reasons that had
nothing to do with the port.
Baselines are committed (repo commit fcbebea): benchmarks/codegen/baseline/*.dump for all 20 test/benchmark/
example files, regenerated by make-baseline.sh, compared by `benchmarks/codegen/check.sh <dump-binary>`.
Running it against the C++ binary gives "compared 20 files, 0 differ" - the harness itself is correct, so
the first Rust comparison is a real result.
Also landed: REALVARS (post() casts plain assignments to variables declared with a real type, 97 -> 96),
tuple macros bridged (ALIFTUPLE_GET_ITEM/GET_SIZE/SET_ITEM/CHECKEXACT, 96 -> 92).
The local port repo now exists: `git -C /workspace/alif-port log` - commit 7785cf5 is the first snapshot.
Commit there after every green check.sh so hours of work survive an environment rebuild.
Earlier:
BIG ONE: every generated compiler function was declared `-> *mut c_void`, including the many that return
AlifIntT/AlifSizeT. gen_all.py now derives the Rust return type from the C signature (rust_ret()):
114 -> 97. The parser's generator is a different file and its rules genuinely all return AlifObject*, so
it is unaffected - do not "fix" it the same way without re-running its gate.
const_cacheInsert is now translated by the translator (EXTRA_FUNCS in gen_all.py + ALIF_EXTRA_FUNCS env
passed to cxx2rust so call sites get the right prefix; body_of() falls back to a params-agnostic regex).
Enum constants (BlockType_/ExprContext_/ExprK_/ModK_), DEF_* bit flags, ALIF_ELLIPSIS and the exception
singletons are bridged or defined in lib.rs. The enum-prefix rewrite is gated on ALIF_EXTRA_FUNCS because
it breaks the parser crate otherwise.
Earlier:
list2dict is ported (HANDWRITTEN) and alifList_size bridged: 116 -> 118 (more code type-checked) -> 107
after rewriting the HANDWRITTEN block to use the BRIDGE names (alifRustC_*) - raw Rust text does not go
through conv, so any C name written there must be the bridged one.
NEXT static helper to port: const_cacheInsert (AlifCompile.cpp:303, ~90 lines) which merge_constsRecursive
and _alifCompiler_addConst both call. After that the compiler crate should have no unbridged statics.

KEY INSIGHT (cost several hours to find): conv() applied the /tmp/extramap.json name substitution LAST,
so every rule that keys on a bridge name (`alifRustC_*`) ran BEFORE the name was rewritten and silently
never fired. Moving the substitution to just after CAPSULE_NAME (early in the text stage) took 122 -> 120
on its own and made the earlier `!bridge(...)` / bare-`bridge(...)` / `(0)` rules actually work
(120 -> 116 with the ALIF_ID bridges). If a rule looks right but has no effect, CHECK THE NAME IS ALREADY
REWRITTEN when the rule runs - that was the bug behind three separate "neutral" experiments.
Also: ALIF_ID(__class__) needs `&` to become a void* (ALIF_SINGLETON yields the object, not a pointer).

Earlier in this stretch:
dict_byType is now PORTED (the HANDWRITTEN block is back in gen_all.py) and `sizeof(CompilerUnit)` /
`sizeof(AlifCompiler)` map to core::mem::size_of. Enabling the port raised the count 117 -> 126 because
rustc only type-checks a call's arguments once the function exists, so nine previously hidden type
errors surfaced; sizeof took it to 125. LESSON: an unresolved function name MASKS its call site's type
errors, exactly like the duplicate-definition trap. Never read the count as "work remaining" - read it
as "errors visible right now".
Earlier: adjacent C string literals merged in conv took 120 -> 117.

## check.sh
`/workspace/alif-port/check.sh` rebuilds both crates and prints exactly two lines:
`compiler errors: N` and `parser: COMPILES|BROKEN`. Use it for EVERY translator change; it takes ~13s
and it is what caught the truncated-output trap above. `./check.sh --no-gen` skips regeneration.

Tried and reverted (all measured with check.sh):
- a token-level rule for `AlifObject * k { },* v { };` (two of these still break the parse of whole
  functions): fired in the parser crate too and took the compiler to 140 with the parser BROKEN. The
  statement never reaches the DECL branch because DECL requires an `=`, and every broader guard I tried
  also matched ordinary expressions. This one needs the structural statement parser, not another regex.
- compound-assignment tokens in the lexer (`|=`, `&=`, `+=` ...) plus a stmt rule for them: 117 -> 134.
  The lexer change is semantically right but the emitters treat the new token as a binary operator
  everywhere else. Needs the structural fix in item 1 below before it can land.
- shift tokens `<<` `>>`: no separate effect, same 134.
- extending the multi-declarator DECL branch to any type with a `{ }` initialiser: 125 -> 183.
- a compound `||`/`&&` scalariser inside bool_cond: 125 -> 125 (neutral). It works when called directly,
  but `_alifCompiler_maybeAddStaticAttributeToClass`'s condition still comes out raw, so that statement
  does not reach bool_cond at all. Find the emitter that produces it before trying again. C++ brace
  initialisation `Type x { value }` is everywhere, so that branch must stay limited to empty braces.

CONCRETE SYMPTOM to chase first (worth a dozen errors): in _alifCompiler_enterScope the statement
`if (u->ste->needsClassClosure) { ... }` IS emitted, but its condition never reaches bool_cond
(ALIF_DEBUG_BOOL prints the four preceding ifs and not this one), so it comes out as a raw C condition and
rustc rejects it. It sits right after `u->metadata.cellvars = dict_byType(...);`, so the assignment looks
like it swallows the following `if`. Reproduce:
  cd parser/tools && ALIF_DEBUG_BOOL=1 ALIF_SRC=/workspace/alif/source/AlifCore/Objects/AlifCompile.cpp \
    python3 cxx2rust.py _alifCompiler_enterScope

NEXT-RUN PLAN for the compiler crate (the translator is at a local optimum; stop guessing):
1. The three rules that repeatedly blow up when added (multi-declarator brace init, `flags | = X`,
   broad `!expr` / call-in-condition wrapping) all fail for the SAME reason: stmt() sees a flat token
   list with no statement-level structure, so a pattern that looks unique on one line fires on dozens of
   others. Fix the CAUSE: give stmt() a proper declaration branch driven by a small token cursor
   (TYPE, '*', NAME, brace/init, then ',' repeats), and a proper binary-operator branch that merges
   `|` `=` into `|=` at TOKEN level (before any text is built), not with a regex on joined text.
2. Then re-apply, one at a time, each with both crates verified.
3. The Arabic format strings at rules.rs:440 need C adjacent-string-literal concatenation in fmt():
   `"a" "b" "c"` -> one literal. That is a separate, safe fix.
4. goto/labels: DONE (122 -> 117). gen_all.py wrap_goto() turns a body containing `break 'done;` into
   `'done: loop { <code before the label> break 'done; } <label code>`. Breaking out lands exactly where
   the label's code starts, and plain fallthrough lands there too, so both paths match the C original.
   It handles the label shapes the translator actually emits (`finally : stmt;`, `error : ...`) and only
   fires when a body has exactly one label; anything else is left alone and shows up as a compile error
   rather than as silently wrong code. Lesson: `gen_all.py | head -2` HID a broken parser - the profile line printed
"1 mismatched types" and the COMPILES line was cut off. Always check the tail of gen_all's output
(the parser went 118 for the compiler but BROKE the parser: `if (alifRustP_expectToken(p,DOT) != 0)`
because the new bool_cond rule wrapped a pointer-returning call). Narrowed the rule to alifRustC_*
int-returning families; parser green again, compiler 120.
History: the `_state` deref rule took 122 -> 120; before that the comprehension-state
param got its real type and AlifCompilerFlags / AlifCompileFBlockInfo joined the local-type whitelist,
which is neutral in count but removes the `no field flags/f.block` noise). Earlier in this stretch: with BOTH bridge files compiling clean at -O2 (bridges_extra.cpp and
bridges_extra_gen.cpp). Fixes since 126: bridges_extra.cpp was actually BROKEN before (it called
alifNew_dict, which does not exist - it is alifDict_new(); and it lacked the SymTable/Dict includes), so
it had never really compiled. Added AlifSTEntryObject field accessors (steSymbols/steVarNames/steType/
steNeedsClassDict/steNeedsClassClosure/... because the struct has bitfields a Rust mirror cannot
reproduce) and ASDL union accessors (astAttrCtx/astAttrAttr/astModuleBody - Expr/Module expose the union
as `V`, members `V.attribute`, `V.module`; ExprTy is `Expr*` so cast to Expr*, not ExprTy*).
The transpiler rewrites `X.ste.FIELD` and `X.V.attribute.ctx` into those calls.
alifSet_new takes AlifObject* (not a size) - the header is right and the C++ call passes 0/null. A
PARAM_OVERRIDE that made it i64 got the Rust side to 125 but broke the C++ bridge, so it was removed;
the remaining call `alifRustC_alifSet_new(0)` needs null() at the call site (conv's `(0)` -> null()
rewrite only catches some paths - the assignment path is still missed).
gen_extra now dedupes names (the list had duplicates and produced duplicate bridges).
Tried and reverted: a broad `!<anything>` -> `<anything> == 0` in bool_cond (126 -> 127).
Tried and reverted: string literal -> b"...\0".as_ptr() for call arguments only (126 -> 165).
Next classes to attack at 125: 6 `bool` vs `i32` (compound conditions where `!f(...)` sits after a `||`),
5 `*mut c_void` vs `usize`, 3 `*const u8` vs `&str` (string literals handed to bridges), ~20 field
accesses on c_void locals (needs the local's real type - the AlifPToken/state mirrors pattern).

## Codegen port progress (compiler crate error count)
227 -> 190 (ALIF_* macro bridges) -> 179 (`!ptr` -> .is_null()) -> 167 (`u as *mut c_void` at call sites)
-> 164 (AlifPToken mirror) -> 106 (AlifCompilerInlinedComprehensionState mirror + real local type)
-> 93 (RETURN_IF_ERROR statement rule, CAPSULE_NAME -> capsule_name(), ScopeType___X -> X)
-> 81 (tools/gen_extra.py auto-bridges remaining C helpers into bridges_extra_gen.cpp + /tmp/extramap.json)
-> 54 (ALIFAPI_FUNC(...) declaration form picked up by gen_extra: 31 bridges) -> 49 (ALIFLIST_GET_SIZE/
   GET_ITEM/ALIFDICT_GET_SIZE -> hand bridges alifRustC_listGetSize/listGetItem/dictGetSize)
-> 47 (exclude ste/_mod from the ".type_" -> AlifPToken cast rule) -> 46 (dict_lookupArg ported by hand
   into the generated file via gen_all.py's HANDWRITTEN block; its C dependencies were added to
   /tmp/missing.txt so gen_extra bridges them)

Things that made it WORSE and were reverted (do not retry blindly):
- gluing `| =` back to `|=` in conv: 47 -> 54.
- a `|=` statement rule in stmt(): 46 -> 53.
- a generic "declaration with brace init" scan in stmt(): 46 -> 69.
- rewriting ModK___X / ExprK___X / AlifCompilerOpType::X to bare X: no change on its own.
Still open classes at 46: dict_byType (the second static helper - same HANDWRITTEN treatment as
dict_lookupArg, needs alifDict_keys/sort/setItem/longFromSizeT bridges), ALIF_ID, `use of undeclared
label` (goto - needs a loop/label emulation, the hardest item), `flags | = X` (the tokenizer splits
`|=`), multi-declarator with brace init `AlifObject * k { },* v { };` (the DECL_BRACE rule added to
stmt_from_tokens is inert because nested statements go straight to stmt()).

dict_byType has been hand-ported to Rust already (HANDWRITTEN block, uses alifRustC_symbolToScope which is
in bridges_extra.cpp + lib.rs). It is SAVED IN /tmp/gen_all_backup.py because enabling it raised the count
46 -> 55: the 2 "cannot find dict_byType" errors go away but 9 parse-level errors surface behind them
(ternary operator, `,`, `{`, `:` inside an expression, Arabic string literals used as arguments). Those
parse errors are the real blocker and must be fixed in the translator FIRST; then re-enable the port from
/tmp/gen_all_backup.py (copy its HANDWRITTEN += block back into tools/gen_all.py).

Rule for the next run: change ONE thing at a time, rebuild, and revert anything that raises the count.
The translator is at a local optimum; the remaining wins are hand-ports and macro mappings.

Tooling added this stretch (all in compiler/tools or parser/tools):
- compiler/tools/gen_extra.py: reads /tmp/missing.txt (names rustc could not resolve), finds each
  declaration under Include/, emits extern "C" bridges to bridges_extra_gen.cpp and /tmp/extramap.json
  (+ /tmp/extramap.rs, include!d from compiler/src/lib.rs). Skips macros; RET_OVERRIDE fixes header lies
  (alifSymtable_free is declared int, really void).
- cxx2rust.extramap(): substitutes those names in generated code. Regenerate extramap BEFORE gen_all.
- Compiler crate consts added: CELL, Compiler_Scope_*, capsule_name().
Order to rebuild after a translator change: gen_extra.py -> gen_all.py --crate -> cargo build.
Verify the parser crate (gen_all.py) after EVERY translator change; it is 250/250 COMPILES as of 81 errors.

## وحدة الرياضيات: منقولة إلى رست خلف USE_RUST_MODULES=1 (26 ديسمبر)
- الشجرة: `rust-port/modules/` (حزمة `alif-modules`، staticlib). المنطق كله في `src/math.rs`،
  والجسور في `bridges.cpp` (58 جسرًا: كائنات، أعداد، أخطاء، وسائط، مترابطات، وحدة، ومكتبة الرياضيات)،
  و`math_def.cpp` وصف ABI فقط: جدول الدوال ووصف الوحدة و`alifInit_math`.
- البناء: `cd rust-port/modules && cargo build --release` ثم ترجمة `bridges.cpp` و`math_def.cpp`
  بنفس ترويسات `rust-port/build.sh`، ثم `cd linuxBuild && rm -f build/alif && make alif_release USE_RUST_MODULES=1 -j4`.
  الميكفيل يستبعد `build/obj/Modules/MathModule.o` من الربط؛ كائن ++C يبقى في الشجرة مرجعًا.
- البوابة: `tests/mod01_math.alif` + `.expected` (46 سطرًا، كل نداء بالاسم الكامل `الرياضيات.الدالة`،
  وسبعة مسارات خطأ عبر `حاول/خلل`). الناتج متطابق حرفيًا بين البناءين، والاختبارات السبعة كلها خضراء.
- إثبات أن الاختبار يقيس رست فعلًا: تحويل `alifRustMath_sqrt` إلى `x + 1` يجعل `mod01` يفشل (6 ناجح، 1 فاشل).
- القياس (`benchmarks/modules/mathbench.alif`، 300000 نداء، متوسط 3 تشغيلات، زمن الحلقة وحدها):
  الأساس (حلقة بلا نداء) 23.54 مللي مقابل 23.62؛ جذر 66.68 مقابل 67.96؛ حد_اعلى 74.80 مقابل 75.54؛
  جيب 66.25 مقابل 67.86. الكلفة الحدية للنداء 143.8 نانو مقابل 147.8 (جذر)، أي أن الزيادة 1.3%–3.6%
  من زمن النداء، وبضع نانوثانية لكل نداء؛ حلقة التقييم هي الكلفة الغالبة.
- مصائد:
  * مسار المكتبة يُحسب من موضع الملف التنفيذي. نسخة من `build/alif` إلى `/tmp` تطبع
    «لم يتم العثور على مكتبة المنصة المنفصلة» وتفشل في استيراد ما يحتاج مكتبة ألف (`استورد الوقت`).
    لذلك كل مقارنة تُجرى والملفان في `linuxBuild/build/`.
  * `/` ليست عملية قسمة في ألف؛ استخدم `* 0.001`.
  * عيب قائم في ++C لم يُصلح هنا: `الرياضيات.لوغ(-1)` (ولوغ لعدد صحيح غير موجب) يرجع بلا ضبط خطأ
    فينهار المفسر بـ«قام بالإرجاع بدون ضبط خطأ»، لأن `alifErr_setString` معلَّقة في `logHelper`.
    النقل يحافظ على السلوك نفسه، والعيب يحتاج قرارًا مستقلًا.

## وحدة برمجيات_ترميز: منقولة إلى رست خلف USE_RUST_MODULES=1 (26 ديسمبر)
- `modules/src/codecs.rs` فيه الدالة الوحيدة `سجل`؛ `codecs_def.cpp` وصف ABI (جدول دالة واحدة + وصف الوحدة
  باسم «برمجيات_ترميز» + نفس الشرائح). الميكفيل يستبعد `build/obj/Modules/_CodecsModule.o` ويضيف `codecs_def.o`.
- البوابة: `tests/mod02_codecs.alif` — يستورد `الترميزات` (الذي يسجّل دالة بحثه عبر `سجل` عند الاستيراد)،
  ثم يرمّز ويفكّ نصًا، ثم يسجّل دالةً من الاختبار مباشرة ويتحقق أن النتيجة `عدم`، ثم يمرّر 5 في مسار الخطأ.
  الناتج متطابق بين البناءين، والاختبارات 8/8.
- إثبات الحساسية: جعل `سجل` ترجع فارغًا دائمًا يجعل استيراد `الترميزات` يفشل («فشل استيراد مكتبة الترميزات»)
  وتسقط الاختبارات الثمانية. أما جعلها ترجع `عدم` دون تسجيل فلا يُسقط الاختبار، لأن ترميزات utf-8 مدمجة
  في AlifCore أصلًا ولا تمر بالبحث المسجَّل — لذلك الاختبار يغطي عقد الدالة نفسها، لا البحث الداخلي.
- القياس (`benchmarks/modules/codecsbench.alif`، 200000 دورة ترميز+فك، متوسط 3): ++C 81.60 مللي مقابل 81.17 — داخل التشتت.

## وحدة عشوائي (المولّد الأساسي): منقولة إلى رست خلف USE_RUST_MODULES=1 (26 ديسمبر)
- `modules/src/random.rs`: ميرسين-توستر كامل (genrand، init_genRand، init_byArray)، البذر من urandom أو
  من الوقت/المعرّف عند فشله، البذر من عدد صحيح (قيمة مطلقة) أو من قيمة تجزئة، واجلب_بتات_عشوائي،
  وتهيئة النوع. `random_def.cpp` فيه نوع `عشوائي.عشوائية` (TypeSpec + شرائح) وجدول الدوال والأقفال
  ووصف الوحدة، ومؤشرا الوصول إلى حالة المولّد (`alifRustC_randomState` و`alifRustC_randomIndex`)
  حتى لا نكرّر تخطيط الكائن في رست. الميكفيل يستبعد `build/obj/Modules/_RandomModule.o`.
- البوابة: `tests/mod03_random.alif` — بذرة ثابتة فالتتابع حتمي: عشوائي() مرتين، واجلب_بتات_عشوائي
  عند 0 و8 و32 و64 و100 بتة، وإعادة البذر، وبذر عبر الباني، وبذر بلا وسائط (يُفحص مداه فقط)،
  وثلاثة مسارات خطأ (بتات سالبة، بذر بنص، بذر بوسيطين). الناتج متطابق حرفيًا، والاختبارات 9/9.
- إثبات الحساسية: حذف خطوة التدريج الأخيرة `y ^= y >> 18` يغيّر التتابع فيسقط `mod03`.
- القياس (`benchmarks/modules/randombench.alif`، متوسط 3): 300000 نداء عشوائي() — ++C 45.37 مللي مقابل
  رست 47.68 (+5.1%، نحو 7.7 نانو لكل نداء)؛ 100000 نداء بتات 32 — 19.94 مقابل 20.81 (+4.4%).
  الفارق من النداء غير المباشر الإضافي عبر غلاف القفل (ماكرو ++C يُدرج في المكان).
- ملاحظات سلوك: أسماء دوال الوحدة هي `بذرة` و`عشوائي` و`اجلب_بتات_عشوائي`، ومكتبة ألف
  (`library/العشوائي.aliflib`) تغلّفها في صنف `عشوائية`. البذر بنص يرفع خطأ_فائض لأن قيمة التجزئة
  السالبة تُحوَّل إلى عدد بلا إشارة — سلوك ++C قائم والنقل يكرّره.

## وحدة الوقت: منقولة إلى رست خلف USE_RUST_MODULES=1 (26 ديسمبر)
- `modules/src/time.rs`: الدوال الأربع (الان، غفوة، وقت، منسق) وتهيئة نوع struct_time،
  وبناء القاموس، وتنسيق النص، وفحوص المدى. `time_def.cpp` فيه نوع struct_time وجدول الدوال
  وجسور `struct tm` (حقل/ضبط/نطاق/إزاحة) وفك الوسائط المتغيّرة (`alifArg_parseTuple` و`alifArg_unpackTuple`)
  والنوم بمهلة مطلقة. الميكفيل يستبعد `build/obj/Modules/TimeModule.o`.
- مطابقة السلوك الفعلي: البناء لا يعرّف `HAVE_STRUCT_TM_TM_ZONE`، لذلك `وقت` يبني مفتاحي
  «النطاق» و«الإزاحة» (لا المفتاحين 9 و10) والإزاحة من `timegm - when`، و`get_tmArg` لا يقرأ
  البندين 9 و10. النقل يحاكي هذا عبر `alifRustC_hasTmZone`.
- البوابة: `tests/mod04_time.alif` — فحوص حتمية لا تعتمد على المنطقة الزمنية (مدى كل حقل، وجود المفاتيح،
  نصان منسقان من مترابطة صريحة، غفوة 0.01 و0، وخمسة مسارات خطأ). الناتج متطابق، والاختبارات 10/10.
- إثبات الحساسية: حذف `1900 +` من السنة يجعل `منسق` يطبع 120 بدل 2020 فيسقط `mod04`.
- القياس (`benchmarks/modules/timebench.alif`، متوسط 3): 200000 نداء `الان` — ++C 38.63 مللي مقابل رست 39.15
  (+1.3%)؛ 100000 نداء `منسق` — 78.84 مقابل 69.24 (**رست أسرع 12%**، لأن التنسيق `format!` بدل
  `alifUStr_fromFormat` المتغيّرة).
- مصيدة: `%.18s` و`%.14s` في ++C تحدّان بالبايت لا بالمحرف، فأسماء الأيام العربية تُقتطع عند 18 بايت
  (9 محارف). القطع في رست يجري على حدود المحارف بحد بايتي.

## وحدة الإشارة: منقولة إلى رست خلف USE_RUST_MODULES=1 (27 ديسمبر)
- `modules/src/signal.rs`: الدالتان `alifRustSignal_init` و`alifRustSignal_isMainThread`، وتجاهل
  SIGPIPE وSIGXFZ وSIGXFSZ عند البدء. الوصول إلى `_alifRuntime_.signals` يجري عبر جسور مؤشرات
  (موضع المقبض الافتراضي، وموضع المتجاهَل، ومؤشر عدّاد `tripped` لكل إشارة) حتى لا يتكرر تخطيط
  البنية في رست؛ و`ALIF_NSIG` يأتي من جسر لا من ثابت مكتوب بيد.
- `signal_def.cpp`: يعرّف `_alifSignal_init` و`_alifOS_isMainThread` بترابط ++C ويفوّضان إلى رست،
  كما في `time_def.cpp`؛ المنطق كله في رست. الميكفيل يستبعد `build/obj/Modules/SignalModule.o`.
- البوابة: `tests/mod05_signal.alif` — البرنامج لا يبدأ إلا إذا رجعت التهيئة بالنجاح، ثم عشرون غفوة
  صفرية، وغفوتان قصيرتان، وخمس دورات مطبوعة بترتيبها. الناتج متطابق حرفيًا بين البناءين،
  والاختبارات 11/11.
- إثبات أن رست هي الحيّة: إرجاع -1 من `alifRustSignal_init` يطبع
  `Fatal Alif error: initInterpreter_main: can't initialize signals` ولا يبدأ المفسّر إطلاقًا.
- إثبات سلوك SIGPIPE: الكتابة إلى أنبوب مغلق (`alif prog | head -1`) تنتهي في البناءين بالرسالة
  نفسها ورمز الخروج 1، لا بقتل العملية بالإشارة 13.
- القياس (200 تشغيل لبرنامج يطبع سطرًا، ثلاثة تكرارات): بناء الوحدات 2106/2170/2265 مللي مقابل
  ++C 1545/1536/1783، أي نحو +0.9 مللي لكل بدء. الفرق من حجم الملف المنشور (8.4 مقابل 2.7
  ميجابايت، أرشيف رست) لا من منطق الإشارة: حصة الإشارة ثلاث نداءات setSig عند البدء، ولا مسار
  ساخن لهذه الوحدة أصلًا. تُقرأ الأرقام على أنها داخل تشتت البدء.
## Eval loop stage: started (26 Dec)
Baseline first, before any change: `benchmarks/eval-baseline.md`.
- C++ interpreter, best of 3: b1 721.6 / b2 1425.5 / b3 824.8 / b4 774.5 / b5 859.6 / b6 926.1 ms,
  total 5532.1 ms. Parse+compile of the same six is 0.744 ms, so execution is 99.99% of the time.
- 1,049,902,656 opcodes in 5.53 s = **190M opcodes/s** (counter temporarily in `DISPATCH()`, reverted).
- Top 12 opcodes are 88.5% of dispatches: LOAD_FAST_LOAD_FAST 13.4, LOAD_FAST 13.3,
  BINARY_SUBSCR 10.6, STORE_FAST 9.3, LOAD_SMALL_INT 6.6, JUMP_BACKWARD 6.6, BINARY_OP_ADD_INT 6.0,
  POP_JUMP_IF_FALSE 5.4, FOR_ITER 5.3, COMPARE_OP 5.1, BINARY_OP_SUBTRACT_INT 4.0,
  BINARY_OP_MULTIPLY_INT 3.0. Local-variable traffic alone is 35.0%.
- The gate: same six output lines as the C++ (1347257741 / 31950-2147465837 / 2680 / 1520000 / 40000 / 0),
  identical output on all 14 programs plus the tests, and not slower than 190M opcodes/s.

Port plan and what exists now (`rust-port/eval/`, crate `alif-eval`):
- `eval/tools/opcode_inventory.py` parses every `TARGET(NAME)` block in AlifEval.cpp and writes
  `eval/INVENTORY.md`: **101 handlers, 2827 lines** of dispatch code, each with its opcode id, its
  C++ size and how many `alif*` helpers it calls. That list is the port order (biggest first).
- `eval/tools/gen_handlers.py` emits `eval/src/handlers.rs`, one stub per handler, carrying the C++
  size in its doc comment.
- `eval/src/lib.rs` fixes the shape: `Step {Next, Jump, Return, Error, Unimplemented}`, a dense
  `match` on the opcode byte (rustc turns that into a jump table, the same shape as the C++ computed
  goto) and a single dispatch site. `alifRustEval_stage()` returns 0 while it is a scaffold, so the
  Makefile assertion can tell a half-wired build from a working one.
- The crate is NOT in `rust-port/build.sh` and not linked yet: adding a crate that exports nothing
  would only slow CI. It joins the build in the same commit that wires `USE_RUST_EVAL` into
  `linuxBuild/Makefile.in`.
- Trap to remember from the compiler stage: linking two Rust staticlibs duplicates `std`, so the
  link line needs `-Wl,--allow-multiple-definition`, and `alifEval.o` must be filtered out of the
  link with its symbols renamed `_cpp` (same `switch_prep.sh` trick) so the C++ path stays reachable.

### Eval wiring: DONE and gated (passthrough)
- `USE_RUST_EVAL=1` builds: `linuxBuild/Makefile.in` filters `AlifEval.o` out of the link, runs
  `rust-port/eval/switch_prep.sh` (copy to `build/AlifEval_rustc.o`, `objcopy --redefine-sym`
  `alifEval_evalFrameDefault` -> `alifEval_evalFrameDefault_cpp`), adds `eval_switch.o` and
  `target/release/libalif_eval.a` with `-Wl,--allow-multiple-definition`.
- Name convention that cost one failed build: the crate must export `alifRustEval_<plain C++ name>`,
  i.e. `alifRustEval_alifEval_evalFrameDefault`, because `switch_prep.sh` strips the `alifRustEval_`
  prefix and compares against the plain name. `alifRustEval_evalFrameDefault` renames nothing and the
  script exits with "no symbols to rename".
- `benchmarks/eval/check.sh` builds both paths and compares: 25/25 identical (6 benchmarks, 6 tests,
  8 examples, 5 repro), and it asserts both symbols are present so an inactive flag cannot pass.
- Passthrough cost, best of 3: b1 735 -> 749 ms (+1.9%), b2 1414 -> 1429 ms (+1.1%). That is the
  extra call per frame and it goes away as the loop moves into Rust.
- `rust-port/eval` is now built by `rust-port/build.sh`, so CI compiles it even though nothing links
  it yet; a crate that stops compiling must not sit unnoticed.
- Frame mirrors are in `rust-port/eval/src/frame.rs` and verified: `eval/layoutcheck.sh` prints
  **16/16 match** (sizeof AlifStackRef/AlifCodeUnit/AlifInterpreterFrame, then every offset through
  `localsPlus`). Only the fields the loop reads are mirrored; everything else goes through a bridge.
  `AlifStackRef` is `{ uintptr_t bits }` with the low bit as the deferred/immortal tag, and
  `AlifCodeUnit` is one 16-bit word: code in the low byte, arg in the high byte.
- The dispatch shape to port: `DISPATCH()` loads `opcode`/`oparg` from `*nextInstr`, then jumps;
  each handler first stores `_frame->instrPtr = nextInstr` (still pointing at its own word) and then
  does `nextInstr += 1`, so the loop is fetch at `nextInstr`, record it, advance, execute.
- **78 of the 101 handlers are all the six benchmarks ever execute** (`benchmarks/eval/opcodes-used.md`,
  measured, not guessed). That is the minimal set for the gate; the other 23 can only be exercised by
  the tests and the examples.
- First handler batch ported in `eval/src/evalLoop.rs`: CACHE, NOP, POP_TOP, END_FOR, LOAD_FAST,
  STORE_FAST, LOAD_FAST_LOAD_FAST, LOAD_SMALL_INT, JUMP_FORWARD, JUMP_BACKWARD,
  BINARY_SUBSCR, BINARY_OP, POP_JUMP_IF_FALSE, COMPARE_OP, FOR_ITER, LOAD_NAME, LIST_APPEND,
  LOAD_GLOBAL, LOAD_ATTR, STORE_SUBSCR, TO_BOOL, POP_JUMP_IF_TRUE, LOAD_CONST, LOAD_CONST_IMMORTAL,
  GET_ITER, BUILD_LIST, BUILD_TUPLE, COPY, SWAP, IS_OP, STORE_NAME, RETURN_VALUE,
  INTERPRETER_EXIT, CONTAINS_OP, LIST_EXTEND, STORE_ATTR, UNPACK_SEQUENCE, SET_ADD, MAKE_FUNCTION
  (69 of 101, and **86.9% of all dispatches**). The loop mirrors the
  C++ exactly: record `instrPtr`, advance, re-read. Unported opcodes abort with the opcode number, so
  a half-ported loop can never return a plausible wrong answer. Bridges in `eval/bridges.cpp`:
  incref/decref, small-int immortal, evalBreaker, QSBR quiescent state.
  Trap: the module cannot be called `loop` - it is a Rust keyword. It is `evalLoop.rs`.
- `SETLOCAL` closes the previous value (`ALIFSTACKREF_XCLOSE`), so a store is not a plain assignment.
- Specialization is deliberately not ported yet: the Rust loop never rewrites the bytecode, so a
  program stays on the generic `BINARY_OP`/`BINARY_SUBSCR`. That is a speed gap (the C++ specializes
  to the `*_INT` variants), never a wrong answer, and it is exactly what the value-representation
  stage has to close. `RECORD_BRANCH_TAKEN` and the adaptive counters are skipped for the same reason.
- The ported handlers cannot be verified by running a program until the loop covers every opcode the
  benchmarks use (78). Until then the only checks are: the crate compiles, the layout check is 16/16,
  and the C++ path is untouched.
- Frame switching is ported: RETURN_VALUE pops the dying frame, moves to `previous`, reloads the
  instruction pointer from `returnOffset` and pushes the value onto the caller's stack; INTERPRETER_EXIT
  hands the value back to C++ and restores `currentFrame`. The C++ does the same thing inline, which is
  why the Rust loop runs the whole call stack rather than one frame.
- NOT ported yet: the error path (`pop_N_error` -> `error` -> `exception_unwind`, including the
  static `get_exceptionHandler` varint walk). Every handler that can fail currently returns null with
  the frame still live, which is only correct once the unwind is ported. That is the next block.
- List equality was broken in the C++ object model and is fixed (26 Dec): `list_richCompare` returned
  "equal" on the first differing pair, so any two lists of the same length compared equal. That is why
  a keyed-sort mutation could not fail a test that used `==` to compare results, and why
  `tests/t5_equality.expected` encoded wrong output. Fixed by letting the first differing pair decide,
  the way CPython does; the six benchmark checksums are unchanged. Anyone verifying library work by
  `==`-comparing lists should re-run after this commit.
- The call family arrived from the call-family branch and is wired through `LoopState`. One correction was
  needed: CALL_FUNCTION_EX advances 1 code unit and sets `returnOffset = 1` in the C++, not 2 and 2.
  CALL and CALL_KW are 4 and 4, RESUME is 1 with no returnOffset. All four bridge functions in
  eval/bridges.cpp were checked against AlifCore_Call.h, AlifCore_Frame.h and the Atomics headers and
  needed no change.
- Reminder while the passthrough is still in place: benchmarks/eval/check.sh proves the wiring and the
  binary's symbols, NOT the ported handlers. The handlers only run once `run()` replaces the passthrough.
- Generators are ported too (YIELD_VALUE, RETURN_GENERATOR), through field-access bridges rather than a
  C++ reimplementation: gen state, exc-state swap, makeCoro, frame copy, popFrame, LOAD_IP with an
  explicit offset. Frame states are the C++ enum values: Frame_Created -3, Frame_Suspended -2.
- Benchmark opcodes still missing: ['BINARY_OP_ADD_INT', 'BINARY_OP_SUBTRACT_INT', 'BINARY_OP_MULTIPLY_INT', 'RESUME_CHECK', 'BINARY_OP_ADD_UNICODE', 'CONTAINS_OP_SET', 'CONTAINS_OP_DICT', 'CHECK_EXC_MATCH', 'POP_EXCEPT', 'PUSH_EXC_INFO', 'RAISE_VARARGS'].
- Loop entry, prepared but NOT wired: `eval/bridges.cpp` has `alifRustC_eval_enterFrame` (builds the
  trampoline entry frame the C++ puts on its own stack, plus the recursion accounting) and
  `evalLoop::run` now takes the entry frame explicitly. `AlifEval.cpp` exports the static
  `_alifInterpreterTrampolineInstructions_` for it.
- Trap hit while wiring: the crate now references the bridge symbols, so the link needs
  `eval/bridges.o`, and `build/freezemodule` links through the same rules - adding bridges.o there
  fails on `_alifEvalBinaryOps_` / `_alifFunctionAttributeOffsets_` even though `AlifEval_rustc.o`
  defines them. That is the next thing to sort out before `ALIF_RUST_LOOP=1` can be flipped; the
  Makefile and lib.rs changes were reverted so the tree stays green, and the work is captured here.
- The link problem is solved and the cause was worth knowing: `_alifEvalBinaryOps_` and
  `_alifFunctionAttributeOffsets_` are namespace-scope `const` in AlifEval.cpp, and in C++ a namespace-scope
  const has INTERNAL linkage - no other TU can reference it, whatever `extern` says. bridges.cpp now calls
  two one-line exports in AlifEval.cpp instead. bridges.o is part of the eval link again.
- `ALIF_RUST_LOOP=1` is wired: it builds the trampoline entry frame and calls `evalLoop::run`. First real
  run, 26 Dec: `اطبع(1)` prints 1 on the default path, and with the flag it dies with SIGBUS (exit 135)
  after entering run() - the trace shows a valid frame (0x55d312ecf4f0), a valid instrPtr
  (0x55d312edb414) and a valid stack pointer (0x55d312ecf570), and the crash happens before the first
  opcode trace line, i.e. between reading the frame and dispatching instruction 1. No gdb on the box
  (permission denied), so the next step is finer-grained tracing or a SIGBUS handler that prints the
  faulting address.
- SIGBUS/SIGSEGV hunt on the first run (26 Dec, unfinished): the entry works (frame 0x…4f0, entry frame on
  the Rust stack, ip delta 2 code units, i.e. inside the bytecode), then the process dies before the first
  loop-body statement executes - a raw `write(2, ...)` at the top of the loop never appears, and neither
  does the opcode trace, so it is not the dispatch. Ruled out so far: env lookup inside the loop (moved to a
  parameter, same crash), `eprintln!` (replaced with raw write, same crash), a stale instrPtr (delta is 2,
  valid), the link (fixed by exporting the two internal-linkage tables). Next tool: a SIGSEGV/SIGBUS handler
  with SA_SIGINFO that prints `si_addr` and the faulting RIP, or a debugger if one can be installed - gdb is
  present but not executable on this box.
- Fault tooling that works: `alifRustC_eval_installFaultHandler` (bridges.cpp) prints signal, si_addr and
  RIP relative to a known symbol. Result on the first run: SIGSEGV/SIGBUS, **si_addr = nil**, faulting
  instruction always at the same offset inside the inlined entry+run. Ruled out since: stack depth
  (ulimit -s unlimited, same), optimisation level (opt-level 1, same crash), the Rust field reads
  (swapped for C++ accessors `alifRustC_eval_instrPtr`/`_stackPointerOf`, same), env lookups, eprintln.
  Raw `write(2,...)` traces placed between the last printing statement and the fault never appear, which
  means the fault is inside the region the compiler emitted between them. Next: disassemble around
  `alifRustFaultHandler + 8320` (the rel offset the handler prints) to see the exact instruction, or get a
  working debugger.
- Fault localised further (26 Dec, still open): the frame and the instruction pointer are fine (C++ and Rust
  reads of `instrPtr` agree: 0x…4414), the trampoline frame now lives on the heap instead of the Rust stack
  (a leaked 4 KB block, so an interpreter push into `localsPlus` cannot corrupt a Rust frame) - same crash.
  Disassembling at the reported RIP puts the fault on `mov 0x8(%rsp), %rax`, i.e. a read from the Rust
  stack, which should be impossible unless the stack pointer itself is bad. Next things to try, in order:
  build the crate with `-C opt-level=0 -C force-frame-pointers=yes` (if the crash moves, it is UB in the
  port, not in the C++), then check the `#[no_mangle] extern "C"` entry for an ABI mismatch by giving it a
  plain `extern "C" fn` test harness that calls `run` with a synthetic frame.

### Loop-entry crash: build trap found, and where the evidence now stands

**Trap (cost several runs): `make` does not rebuild `eval/bridges.o`.** There is
no rule and no prerequisite for it in `linuxBuild/Makefile`; `rust-port/build.sh`
is the only thing that compiles it. So editing `bridges.cpp` and running
`make release` silently links the OLD object and every diagnostic added there is
a no-op. Always run `rust-port/build.sh` (or compile bridges by hand) before
`make`. Any earlier conclusion drawn from a bridges-side print may be stale.

With a correct build, at `alifRustC_eval_enterFrame` the frame is sound:
`_frame->instrPtr` non-null (e.g. 0x...414), `stackPointer` non-null,
`executable` non-null, `previous` nil (top-level frame).

In `run()`, the Rust-side `nextInstr` reads the same non-null value (verified
both through the frame mirror and through the `alifRustC_eval_instrPtr` bridge -
swapping one for the other changes nothing, so the mirror read is not the bug).

The crash is still `movzwl (%rbx),%ebx` (the instruction-word read) with
`%rbx` null, at a shared dispatch head that is reachable from two places: the
prologue and the exception-unwind tail (`nextInstr = bytecode(frame) + handler`).
A counter in `alifRustC_eval_bytecode` reads **0** at the fault, so the unwind
tail did not run: the null did not come from `bytecode()`.

Next experiments, in order:
1. Print `%rbx`'s producer: add `alifRustC_eval_dbg("post-read", word as ...)`
   immediately after `let word = *nextInstr;` and a dbg right before the loop
   that passes `nextInstr` - if pre prints and post never does, the value in the
   register is not the value in the Rust local (i.e. the two disagree about
   which variable holds the pointer), which points at the `'run:` loop head
   being entered from a path that resets `rbx`.
2. Build with `-C debuginfo=2` and use `addr2line` on `handler + rel` to get the
   exact source line instead of reading disassembly by hand.
3. Re-test with the exception-unwind block compiled out (`#[cfg(feature)]` or a
   `return null` at its head): if the crash disappears, the fault is inside the
   unwind tail after all and the counter is lying (e.g. the call is reached
   through a second entry into `bytecode` that skips the increment).

## 2026-12-26 21:20 — hook crash narrowed: args count mismatch at a function call

Under `ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1` the Rust loop now really runs: frames are
entered (`[rustentry]`), opcodes dispatch, and calls go out through
`alifRustC_eval_callVector` and come back (`enter`/`exit` pairs). `_MAYBE_EXPAND_METHOD`
is in place and the loop survives method calls.

Remaining crash (t1.alif): a call `type=دالة total=4 ip=56`. The bridge scans the
stackrefs (0 nulls) and the converted array `argsObj` (0 nulls, `arr=0x7ffd...f48`), then
the fault lands in `_alifEval_vector` with `r11 == arr` (the same array), `r8 == 4`,
`rdx == arr + 0x20` (one slot PAST the 4 converted args) and `r10 == 0`, i.e. the
callee's incref loop read a 5th element. So `_alifEval_vector` is being entered with
`_argCount >= 5` while we passed `total_args | ALIF_VECTORCALL_ARGUMENTS_OFFSET` with
`total_args == 4`.

Next: check `_alifObject_vectorCallThread` / `alifVectorCall_call` for an `nargs + 1`
adjustment when the OFFSET bit is set, and compare with what `alifFunction_vectorCall`
then hands `_alifEval_vector`. Also re-check whether `total_args` should include the
self slot at all on this path (the C++ CALL handler does `args--; totalArgs++` only when
selfOrNull is non-null).

Diagnostics available (all behind `ALIF_RUST_TRACE=1`): the fault handler prints
`rip`, `base` (`&installFaultHandler`, so `nm` on the binary turns the delta into a
function), and the full register set; the callVector bridge prints `enter` (callable
type, pointer, total, null count, bytecode offset), `converted nulls`, and `exit`.

## 2026-12-26 21:32 — the hook crash is gone: CALL_KW passed the wrong counts

Root cause of the `_alifEval_vector` null deref: CALL_KW. The C++ splits the counts
(`totalArgs` for the converted array, `positionalArgs = totalArgs - len(kwnames)` for the
call itself), and `_alifEval_vector` increfs `args[positional + i]` for every keyword name.
Our Rust passed one count for both, so the callee increfed one slot past the converted
array and hit the scratch guard slot, which is zero-initialised.

Fix (this commit): `alifRustC_eval_kwCount` and a separate `alifRustC_eval_callVectorKw`
that converts `total_args` entries but calls with `positional_args | OFFSET`. The inline
path also gets `positional_args`.

With that in place `t1.alif` under `ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1` no longer segfaults.
It now stops on the next real frontier: `alif-eval: opcode 30 is not ported yet`, which is
PUSH_EXC_INFO — the exception family is the next block of work (RAISE_VARARGS,
PUSH_EXC_INFO, POP_EXCEPT, RERAISE, CHECK_EXC_MATCH, CLEANUP_THROW).

## 2026-12-26 22:08 — the Rust eval loop runs whole programs

RAISE_VARARGS landed, and with it `t1.alif` runs end to end through the Rust loop
(`ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1 ./linuxBuild/build/alif /tmp/t1.alif` -> `1`, exit 0).

Test sweep under the hook, comparing against the default (C++ eval) build:
13 of 15 files in `tests/` print exactly the same output.
- `tests/t11_containers.alif` stops on `opcode 13` = FORMAT_WITH_SPEC (not ported).
- `tests/t9_delete.alif` still segfaults under the hook while the default build prints
  `صح` / `7`. Next target: DELETE_SUBSCR / STORE_SUBSCR stack handling.

### t9_delete crash, where it stands (22:19)

Not the traceback path: with `ALIF_RUST_TRACE=1` every frame handed to
`alifRustC_eval_tracebackHere` during the unwind has a live `executable`, and the guard
added on that hypothesis changed nothing, so it was removed. The fault is a null object
being increfed inside `_alifFrame_makeAndSetFrameObject` (`mov 0xc(%rbp),%eax` with
`rbp == 0`, which is why `si_addr` reads 0xc). The frame reaching it is valid, so the
null is what that function builds from the raised exception: check
`alifErr_getRaisedException` there first — during our unwind the exception may already
have been consumed by `getRaisedException` in the handler-finding step, leaving the
error state empty when the frame object is made.

### t9_delete, 22:33: the frame object is fine, the crash is after it

Instrumented `_alifFrame_makeAndSetFrameObject` and the traceback hook together. Every
frame that reaches them during the unwind is valid and has a live code object, and the
frame object gets built. The fault comes after the second pass over the same frame
(0x...f32d8): the traceback hook runs twice on that frame, the second time with the frame
object already set, and then a null object is increfed. Two passes over one frame means
the handler on that frame re-raised and the unwind came back to it, which is legitimate,
so the null is in what the handler itself did. The Frame.cpp print has been reverted; the
`[tb]` line in the bridge stays (it is trace-gated and it is what produced this).

Next: trace the handler body that re-raises. `t9_delete` is the only test that unwinds out
of a function frame, so it is also the only coverage of that path right now.

## 2026-12-26 22:55 — 14/15 tests and 5/6 benchmarks run through the Rust loop

Two more handlers landed: FORMAT_WITH_SPEC and SET_UPDATE (new bridges
`alifRustC_eval_formatWithSpec`, `alifRustC_eval_setUpdate`; the set header had to be
included in bridges.cpp).

Under `ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1`:
- `tests/`: 14 of 15 files print exactly what the C++ build prints. No file stops on an
  unported opcode any more. Only `t9_delete.alif` still crashes.
- `benchmarks/b1..b6`: b1_nested, b2_sort, b4_graph, b5_hash, b6_matmul all print the same
  checksum as the C++ build. `b3_queens` gets killed (exit 137) instead of printing 2680.

Also fixed the traceback placement: the C++ logs the traceback once on the way out of the
error path and `resume_with_error` jumps straight back to the unwind, so the call no
longer sits inside the unwind loop. That did not clear t9, which re-raises on the same
frame, but the placement now matches the C++.

Next: t9_delete and b3_queens are the same class of failure (unwinding out of a function
frame). Both need the re-raise path looked at.

### t9 / b3, 23:00: where the unwind actually goes

`[unwind]` tracing shows the unwind walking real frames and finding handlers, not looping:
`offset=92 handler=177 level=1`, then `offset=111 handler=194`, and the crash comes after
entering that handler. A guard for a null raised exception never fires, so the exception
state is intact; the null object that gets increfed is inside the handler body itself.
Both t9_delete and b3_queens end here, so the next step is to dump the bytecode of the
handler at those offsets and walk it by hand against the C++.

## 2026-12-26 23:16 — DELETE_FAST wrote zero bits, and that was t9

The crash was `_alifFrame_clearLocals` reading a local slot whose bits were 0: the C++
stores the NULL stack ref (`_alifStackRefNull_`, bits 1) when a local is deleted, and
DELETE_FAST in Rust stored `bits: 0`, which is not a stack ref at all. Frame teardown
walks every slot and dereferences it. Fixed by using the NULL bits and `setLocal` (which
closes the old value) exactly as the C++ `SETLOCAL(oparg, _alifStackRefNull_)` does.

Result: `tests/` is 15 of 15 identical to the C++ build under the hook.

`benchmarks/b3_queens.alif` is the last one: it gets OOM-killed in about a second
(the C++ build answers 2680 in 0.74s). That is a leak or a runaway recursion, not a
wrong answer, and it is the next thing to chase.

## 2026-12-26 23:20 — full equivalence under the Rust loop

The b3_queens failure was a leak, not an interpreter bug: the entry trampoline buffer was
`Box::leak`ed on every entry, and every nested call makes its own entry, so a recursive
program grew the process until the OOM killer took it. The buffer now lives exactly as
long as its entry (dropped after `evalLoop::run` returns; the loop has already popped the
entry frame by then).

Result, under `ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1` compared against the default build:
- `tests/`: 15 of 15 identical.
- `benchmarks/b1..b6`: 6 of 6 identical. b3_queens prints 2680 in 2.03s against the C++
  0.74s, so the Rust loop is about 2.7x slower on that workload, not wrong.

Phase 4 of the gate now runs every program with `ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1`, so nested
and method calls go through Rust as well. It is green on all 34 programs, and AGENTS.md
carries the updated gate description.

## 2026-12-26 23:52 — RERAISE, with its own test

`RERAISE` is ported: the exception on top of the stack becomes the raised one, and with an
oparg the saved instruction offset goes back into the frame before the unwind. New
bridges: `alifRustC_eval_isLong`, `alifRustC_eval_longAsLong`, `alifRustC_eval_setLastiTypeError`
(the Arabic "lasti" message stays in C++).

`tests/t16_reraise.alif` covers it: a raise inside an except block, caught by the outer
handler. Both builds print `داخل المعالج` / `أعيد الإطلاق` / `بعد`.

Gate, four phases, 35 programs: 35/35 in every phase.

## 2026-12-26 23:56 — the Rust object paths are broken when the loop runs everywhere

Gate phase 3 (`ALIF_RUST_LOOP=1 ALIF_RUST_OBJ=1`, no hook) is green, but that only exercises
the object paths in the outermost frame. Adding the hook turns them on for every frame and
nothing passes:

`ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1 ALIF_RUST_OBJ=1 ./linuxBuild/build/alif tests/t7_unary.alif`

fails during interpreter bootstrap with
`خطأ_نوع: اول معامل في يبدا_ب() يجب ان يكون نص او مترابطة من النصوص, وليس صحيح`
(a boolean where a string belongs), so one of the Rust object slices returns the wrong
object rather than the wrong truth value. All 16 files in `tests/` differ that way.

That is the object-model stage's real starting point: the slices were written when the loop
never ran, and now they can be exercised. Next: bisect which slice (`isTrue`,
`compactValue`, the unary and binary paths) hands back a boolean where the operand is
expected, starting from that startswith call.

### 23:57 — the object paths work now, and the reason they did not

`compactValue` read the compact-int tag off ANY object. `alifLong_isCompact` is only
meaningful for a long (the C++ callers check `ALIFLONG_CHECKEXACT` first); without that
check the Rust version read whatever bytes sat at the tag offset of a string or a bool and
called them an integer. That is what handed a boolean to `يبدا_ب()`. New bridge
`alifRustC_eval_isLongExact`, checked at the top of `compactValue`.

With that, `ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1 ALIF_RUST_OBJ=1` matches the C++ build on all
16 test files and all 6 benchmarks. Gate phase 5 now runs exactly that combination, so the
object paths are enforced in every frame.

## 2026-12-27 00:09 — the gate was comparing stale binaries, and the traceback differs

**The gate trap.** `check.sh --fast` reuses `build/alif_cpp` and `build/alif_eval` instead
of rebuilding them. Both were from 15:16 today, so every `--fast` run since then compared
two nine-hour-old binaries and reported green. It now refuses to run when either copy is
older than any source file under `source/` or `rust-port/`; a stale binary can no longer
produce a pass. Use the full run when in doubt.

**What the fresh gate says.** 29 of 35 identical, 6 differ, all six in `examples/`, and all
six only in the traceback text: the Rust path prints two extra entries before the real one,
for example in `PrimeNumbers.alif` an extra `السطر -1` and an extra `السطر 21`, the second
tagged `خلل خطأ_قيمة:`. Same final error line, same exit code.

That looks like exception chaining rather than a duplicated traceback: the extra entries are
a ValueError that the program catches at line 21, and it is showing up as the context of the
RuntimeError raised later at line 19. In the C++ the caught exception is not left where the
next raise picks it up as context. First place to look: POP_EXCEPT / PUSH_EXC_INFO leaving
the handled exception in `excInfo` (which `_alifErr_setObject` uses for implicit chaining)
when the C++ has cleared it. Do not suppress the lines; find the rule.

**Where the chain comes from, from the code.** `_alifErr_setObject`
(`source/AlifCore/Objects/Errors.cpp:186-207`) builds `__context__` from
`_alifErr_getTopMostException(_thread)->excValue` — the exception stack, not the error state.
So the extra ValueError entries mean `excInfo->excValue` still holds the caught ValueError at
the moment the later RuntimeError is set. The C++ clears it in POP_EXCEPT
(`ALIF_XSETREF(exc_info->excValue, IS(exc_value, NONE) ? nullptr : steal(exc_value))`), and
our POP_EXCEPT does the same call through `alifRustC_eval_excInfoSwap`. So the open question
is which value reaches our POP_EXCEPT: if the handler's stack top is not the exception our
PUSH_EXC_INFO pushed, we restore the wrong thing and leave the ValueError in place.
Instrument POP_EXCEPT to print the value it restores and compare it with what PUSH_EXC_INFO
stored, on `examples/PrimeNumbers.alif`.

### 00:14 — the exception stack has one item, so the chain is not a stale item

`excInfo` is only pushed/popped for generators (`giExcState.previousItem`,
AlifEval.cpp:2803 and 3796). Frames do not push an exception item, so
`_alifErr_getTopMostException` cannot walk to an older one and the "stale stack item"
idea is out. With `excInfo->excValue` proven null after POP_EXCEPT, the remaining place
`__context__` can come from is the moment `_alifErr_setObject` runs for the EOF error:
print `_alifErr_getTopMostException(_thread)->excValue` at the top of `_alifErr_setObject`
and compare it with what the C++ build has at the same point. That is a two-line,
trace-gated print in Errors.cpp, and it settles which side sets the context.

### 00:26 — the chaining is identical; the difference is in the traceback entries

Printed `_alifErr_setObject`'s value and context on both paths for
`examples/PrimeNumbers.alif`. The sequence is the same on both: the ValueError first with
no context, then the later errors with the ValueError as context. So `__context__` is not
the difference — the C++ chains exactly the same way.

What differs is how many entries end up on the traceback. The Rust path calls the traceback
bridge 17 times for this program; the C++ calls `alifTraceBack_here` directly so the bridge
cannot count it. Note that a bridge call does not always add an entry: the C++ skips frames
that cannot own a frame object (`_alifFrame_getFrameObject` returns null, as it does for the
CSTACK trampoline), and the bridge makes the same check.

Next, and it is a five-minute measurement: print inside the C++ `error:` label in
AlifEval.cpp (trace-gated) so both sides' entry counts can be compared directly, and print
the lasti each entry gets. `السطر -1` in the Rust output says one of our entries has a bogus
lasti, which is where the extra lines most likely come from.

### 00:29 — both sides log traceback entries; the difference is which exception they land on

Printed inside the C++ `error:` label (trace-gated, reverted after the measurement):
`examples/PrimeNumbers.alif` takes **15** error transitions in the C++ build and adds a
traceback entry on each. The Rust path never enters that label (it has its own loop), and its
bridge is called 17 times for the same program. So both sides are logging entries; the count
is not the difference.

What is left is which exception each entry is attached to, or what the printer walks. The next
measurement: print the raised exception pointer at both points (the C++ label and our unwind)
and check that the entries land on the same object. If they do, the difference is in the
traceback printer's walk (`__context__` vs `__cause__`, or `__suppress_context__`), which is
library code and can be read directly.

### 00:31 — the printer, and what the output shape actually says

The traceback printer is `source/AlifCore/Objects/AlifRun.cpp`. `print_exception` prints the
traceback of the raised value, then its type and message. `printException_causeAndContext`
walks `__cause__` first (message `_causeMessage_`), then `__context__` unless
`suppressContext` is set (message `_contextMessage_`), and each chained exception is printed
through `print_chained`.

The Rust output for `PrimeNumbers.alif` shows the ValueError's two entries and its
`خلل خطأ_قيمة:` line **without** the `_contextMessage_` separator text, and without the blank
line `print_chained` writes. So either the ValueError is being printed as the same exception's
traceback rather than as a chained one, or the entries are landing on the raised exception's
own traceback chain. Read `printException_causeAndContext` and `print_chained` against that
output first; it is library code and it is short. That is where the next run starts.

## 2026-12-27 00:36 — the traceback difference was our routing, and it is fixed

The C++ logs a traceback entry only on the `error:` path. RERAISE, CLEANUP_THROW and a
completed bare reraise jump straight to `exception_unwind`, so they add **no** entry. Our
loop sent every one of them through the same traceback call, so a program that reraises
inside a handler accumulated entries the C++ never had — exactly the extra lines in the six
examples.

Fixed with one flag across the dispatch loop: `logTraceback`, set true at the top of every
dispatch, cleared by RERAISE and CLEANUP_THROW, and set to `err == 0` by RAISE_VARARGS
(do_raise returns 1 for a completed reraise, which is the direct path).

Result against a freshly built reference, 35 programs: **34 identical, 1 differ**. The one
left is `examples/لعبة_اكس-او_بالذكاء_الإصطناعي.alif`, and it differs only because the Rust
loop stops with `alif-eval: opcode 91 is not ported yet` — LOAD_SUPER_ATTR, which `super()`
in a class needs. That is the honest "not ported" abort, not a wrong answer.

## 2026-12-27 00:47 — LOAD_SUPER_ATTR, and where it was hiding

`LOAD_SUPER_ATTR` (opcode 91) is ported: it builds `super(class, self)` through a new
`alifRustC_eval_callSuper` bridge, reads the attribute the oparg names, and pushes it with
the NULL marker when the oparg asks for a method. With it, the last example
(`لعبة_اكس-او_بالذكاء_الإصطناعي.alif`) matches the C++ build byte for byte.

Worth recording: that gap was found by `examples/`, not by the benchmarks. That is the
second time tonight — the first was the traceback routing, which only the examples showed.
The benchmarks are loops over numbers and lists; the examples are programs with classes,
inheritance, input and error paths. A gate that only ran benchmarks would have called this
port finished.

The gate also has `--all` now: each phase still stops on its first difference by default,
because a gate wants a fast no, but `--all` keeps going and lists every difference so "how
many are behind the first one" has an answer.

## 2026-12-27 01:03 — the release binary was not runnable on its own

`source/Modules/تحديد_المسارات.alif` resolves the standard library by searching upward from
the executable's own directory for `library/نظام_التشغيل.aliflib`. The published bare binary
sits alone, so that search finds nothing, prints `لم يتم العثور على مكتبة المنصة المنفصلة`
and exits. The gate never saw it because every test in the repo runs from a checkout where
`library/` is right there.

What the release does now:
- The bare binary is still published, for people who have a checkout.
- A tarball `alif-<version>-linux-x86_64.tar.gz` is published with the binary and `library/`
  beside it. That is the asset to download. It is 1,387,782 bytes for 0.1.0.
- The publish job unpacks the tarball into a clean temporary directory, runs
  `tests/t7_unary.alif` from there, requires the expected last line and requires the
  "cannot find library" warning to be absent. It fails before uploading otherwise.

Checked locally the same way: unpacked into a fresh directory with no repo around it, it
prints `-5 / 5 / خطأ / صح`.

## 2026-12-27 01:18 — the traceback routing is a field on LoopState now

`Flow::Error` cannot say whether the C++ would have gone to `error:` (log an entry) or to
`exception_unwind` (add nothing), so `LoopState` carries `logTraceback: bool`. Default
`true`, the dispatcher sets it back to `true` on every instruction, a handler lowers it
before returning `Flow::Error`, and a handler that forgets gets the logged route (an extra
entry you can see, not a missing one). The contract is in ABI.md; the proof is
`tests/t17_traceback_call.alif` and `tests/t18_traceback_reraise.alif`, both compared
against C++. Gate: 37/37 in all five phases.

## 2026-12-27 01:39 — the crate is built by cargo, not by make, and I was fooled by it

`make release USE_RUST_EVAL=1` links `rust-port/eval/target/release/libalif_eval.a`; it does
not build it. Nothing in the Makefile does. So `rm -f build/alif && make` after editing a
`.rs` file produces a fresh binary out of a stale library, and every test in it is a test of
code you did not write. That happened here: the 01:18 gate ran on a library from 00:46, so
the `logTraceback` field and the traceback tests were not actually exercised.

The build for a `.rs` change is:

    (cd rust-port/eval && cargo build --release)   # or rust-port/build.sh for everything
    cd linuxBuild && rm -f build/alif && USE_RUST_EVAL=1 make release -j4

`check.sh --fast` now refuses when `libalif_eval.a` is older than any file under
`rust-port/eval/src`, so the mistake fails loudly instead of passing.

## 2026-12-27 01:54 — where the port stands before the speed work

Baseline on the rebuilt binary, one run each, same box:

| program | C++ | Rust | ratio |
| --- | --- | --- | --- |
| b1_nested | 0.756 | 0.986 | 1.30 |
| b2_sort | 1.411 | 1.956 | 1.39 |
| b3_queens | 0.793 | 1.804 | 2.27 |
| b4_graph | 0.787 | 1.157 | 1.47 |
| b5_hash | 0.900 | 1.063 | 1.18 |
| b6_matmul | 0.947 | 1.232 | 1.30 |
| total | 5.594 | 8.198 | 1.47 |

b3 is the outlier: the innermost loop is function calls and comparisons, which is where a
call into C++ for every incref/decref hurts most. That points at Step 0 of the speed plan:
inline the refcount fast path (owned-by-this-thread increment and decrement) so the common
case never leaves Rust, and keep the bridge call for the shared/immortal cases.

Not reachable from source today, so not testable: END_ASYNC_FOR (needs an async iterator; no
event loop in the tree) and CLEANUP_THROW (needs `انتج من`, which dies at opcode 19
GET_YIELD_FROM_ITER in the C++ reference itself, recorded in problems-لغة-ألف.md).

## 2026-12-27 02:20 — refcount fast path inlined

`stackRefDup`/`stackRefClose` called into C++ for every incref and decref. They now read
`refLocal` and `threadID` straight out of the object header and write `refLocal` themselves
when the object belongs to this thread, which is the common case. Two slow paths still go
through the bridge: an object owned by another thread, and a decrement that reaches zero
(where the merge and the deallocator live). An immortal object (refLocal = u32::MAX) returns
without touching anything, exactly like the C++.

The offsets (threadID 0, refLocal 12, refShared 16) are now part of layoutcheck, so the Rust
mirror is checked against the C++ compiler: 22/22 object match.

Measurement, best of three on an idle box:

| program | C++ | Rust | ratio |
| --- | --- | --- | --- |
| b1_nested | 0.737 | 0.908 | 1.23 |
| b2_sort | 1.374 | 1.629 | 1.19 |
| b3_queens | 0.782 | 1.753 | 2.24 |
| b4_graph | 0.746 | 1.093 | 1.47 |
| b5_hash | 0.848 | 1.017 | 1.20 |
| b6_matmul | 0.910 | 1.089 | 1.20 |
| total | 5.397 | 7.489 | 1.39 |

Clean A/B, same session, previous commit c7f8ade1 built in a worktree, best of three each:
Rust 7.722 s before, 7.294 s after, C++ 5.299 s. That is 5.5% off the Rust total and 1.46x to
1.38x. b2 and b6 gained the most; b3 barely moved. b3_queens barely moved, so the cost there is not refcount traffic; it is the call
opcodes themselves, which is the next thing to look at.

## 2026-12-27 03:05 — the integer comparison fast path was tried and reverted

COMPARE_OP called into C++ for every comparison. I added a path for two compact ints that
compares them in Rust and pushes the boolean, mirroring the `oparg & 16` truth-value handling.
The gate stayed 38/38, so it was correct.

It moved the number by nothing. Interleaved best of three, both binaries in one session:
previous 7.384 s, with the fast path 7.412 s. b3_queens, the program I wrote it for, went from
1.707 to 1.695, which is inside the noise.

So it is reverted rather than kept: an unmeasured extra branch in the hottest arm is exactly
what makes the next measurement harder to read. The lesson for the next attempt is that the
C++ call per comparison is not what costs in b3; the cost is somewhere in the call path
itself, and the next step is to count where the time actually goes instead of guessing
another arm.

## 2026-12-27 03:24 — counted the opcodes, and the fast paths are gated on a flag nobody sets

`ALIF_RUST_COUNT=1` (new) prints the instruction mix. b3_queens, 1.9M instructions into the
program and about 210M dispatched:

LOAD_FAST_LOAD_FAST 35.3M, BINARY_OP 25.6M, LOAD_FAST 24.1M, COMPARE_OP 20.3M,
BINARY_SUBSCR 20.1M, POP_JUMP_IF_FALSE 14.1M, FOR_ITER 9.6M, STORE_FAST 9.2M,
POP_JUMP_IF_TRUE 8.0M, JUMP_BACKWARD 7.6M.

That explains the earlier 0% result: the integer fast path in BINARY_OP sat behind
`rustObjectEnabled()` (ALIF_RUST_OBJ=1), which no benchmark run sets, so the path I added to
COMPARE_OP and the one already in BINARY_OP both never executed in the default build.

Turning both on unconditionally was measured interleaved against 3c122366, best of three:
previous 7.394 s, with them 7.395 s. b3_queens did improve, 1.679 to 1.605, and b6_matmul got
worse, 1.084 to 1.111, so the two cancel.

The reason is visible in the code: `compactValue` calls `alifRustC_eval_isLongExact` across the
bridge for each operand, so a "fast path" still pays up to two C++ calls and saves one. The
next attempt has to read the type pointer directly (TYPE_OFFSET is already in object.rs) and
compare it with the long type, with no call at all, before any of this is worth enabling.

## 2026-12-27 03:44 — the integer check with no call behind it

`compactValue` asked the bridge `isLongExact` per operand, so every "fast path" paid two C++
calls to save one. `compactValueFast` in object.rs reads the type pointer at `TYPE_OFFSET` and
compares it with `&_alifLongType_` (fetched once through the new `alifRustC_eval_longType`
bridge and cached), then decodes the tag and digit exactly as `compactValue` does. BINARY_OP
and COMPARE_OP use it, and neither is gated on `ALIF_RUST_OBJ` any more: that gate is what hid
the old path from every benchmark run.

Interleaved, best of three, both binaries in one session: 7.586 s before, 7.283 s after, 4.0%
off. b3_queens 1.708 to 1.585, b2_sort 1.697 to 1.550. Gate 38/38 in all five phases, layout
22/22, run-tests 27/27.

Against C++ at 5.299 s the ratio is now 1.37x, from 1.47x at the start of the night.

## 2026-12-27 04:05 — the list subscript, and 8.3% off

`BINARY_SUBSCR` called into C++ for every list index, 20.1M of b3's instructions. The fast
path takes a list indexed by a non-negative compact int: the exact list type is compared
through `&_alifListType_`, the length is read at `VAR_SIZE`, the item at `LIST_ITEM`, and the
element is incref'd and pushed. A negative index, an out-of-range one, a dict, a string or a
subclass all fall through to the C++ `getItem`, so the error a user sees is still the one the
C++ raises.

Interleaved, best of three, both binaries in one session: 7.213 s before, 6.612 s after, 8.3%
off. b6_matmul 1.077 to 0.830, b3_queens 1.597 to 1.452, b2_sort 1.567 to 1.392.

Against C++ at 5.299 s that is 1.25x, from 1.47x at the start of the night: refcount 5.5%,
integer check 4.0%, list subscript 8.3%.

The release notes also had a broken copy-paste line: the unpack command was written with a
literal `<version>` placeholder inside a double-quoted bash string, so the published page told
the user to run `./alif- -linux-x86_64/alif`. It interpolates `$VERSION` now, and the speed
line carries 7.283 / 5.299 / 1.37, the numbers from the measurement before this change.

## 2026-12-27 04:27 — cached True/False bits: measured, reverted

POP_JUMP_IF_FALSE and POP_JUMP_IF_TRUE asked the bridge for the True/False stack-ref bits
on every jump: 22M calls in b3 alone for a value that never changes. Caching both in a static
looked free. It was not: interleaved, best of three, same host, previous 9.343 s against
9.536 s with the cache, slower on every one of the six programs. Reverted.

The measurement is also a warning about the box: a sandbox restart moved every number by about
40% (C++ b1 went from 0.708 to 1.090 for the same binary). Absolute seconds are only
comparable inside one session on one host; the ratio and interleaved A/B are the only honest
comparisons, which is why every decision tonight was made that way.

## 2026-12-27 04:48 — the breaker read, inlined, measured, reverted

JUMP_BACKWARD ran 7.6M times in b3 and called the bridge twice each: the QSBR quiescent state
and the eval breaker. The breaker is one relaxed load of `AlifThread::evalBreaker` at offset 24,
so reading it directly (offset verified by layoutcheck, 23/23 while it was in) removes one call
per backward jump.

Interleaved, best of three: 9.469 s before, 9.462 s after. b3 improved 1.957 to 1.910 and b1
got worse by the same amount. Net zero, so it is reverted.

Two zero results in a row on this host, and the reason is probably the host itself: since the
restart at 04:15 every number is about 40% higher and the spread between runs is wider, which
is enough to hide a 2% effect. The honest conclusion is that single-opcode micro-optimisation
has run out of room at this noise level, and the next step is the one the plan already had
after this stage: the value representation, not another arm.

## 2026-12-27 04:59 — integer baseline for the representation stage

`ALIF_RUST_COUNT=1` now also counts the integers the loop builds, split into the cached small
ones (no allocation) and the ones that become a new long object (one allocation each).

| program | integer results | from the small cache | allocated |
| --- | --- | --- | --- |
| b6_matmul | 31.4M | 8.1M | 23.3M |
| b2_sort | 31.9M | 0.25M | 31.6M |
| b3_queens | 25.6M | 23.9M | 1.7M |

That is the case for the stage in one table. In b6 three of every four integer results become
an allocated long object that is freed shortly after, and in b2 it is 99 of every 100. b3 is the
opposite: it works almost entirely inside the small-int cache, which is exactly why no integer
change moved it and why its remaining cost is the call path.

The plan for the stage, following main's rules:
- a stack slot may hold an unboxed integer as an immediate, distinguished from a pointer by a
  tag the refcount code never produces;
- every crossing into a bridge or a container boxes first, and that boundary is the only place
  the two forms meet;
- `ALIF_RUST_ASSERT=1` builds the loop with a check at every boundary that the boxed and
  unboxed forms agree, and the gate runs with it on while the representation changes;
- the layout offsets go into layoutcheck before anything reads them.

## 2026-12-27 05:24 — the boundary check exists before the representation changes

`ALIF_RUST_ASSERT=1` makes every crossing out of the loop refuse an unboxed value, and the gate
now runs all 38 programs with it on (phase 6, "assert boundary"). The representation is
unchanged, so today it proves only that the check is wired: 38/38 in all six phases.

The tagging, in one place in evalLoop.rs:
- `0b...000` pointer, owned and refcounted;
- `0b...001` pointer, immortal (`obj | 1`);
- `0b...010` immediate integer, value in the top 61 bits.
Objects are 8-byte aligned, so the three cannot collide. `isImmediate`, `immediateBits` and
`immediateValue` are the only code that knows the tag.

`boundary(bits, opcode)` is what BINARY_OP, COMPARE_OP, BINARY_SUBSCR and FOR_ITER now call
before handing a slot to C++. It is the single place the rule lives, so a new arm gets the
check by using it.

`ALIF_RUST_ASSERT_SELFTEST=1` makes the first boundary call report a violation on purpose. Run
it once and you see `alif-eval: ASSERT an unboxed value reached a boundary (opcode 67, bits
0x3a)` and the process aborts. A check nobody has seen fire is not a check; that is what the
self-test is for.

Still to do before any arithmetic is unboxed: the CALL family passes its arguments from
call_handlers.rs, and those slots do not go through `boundary` yet.

## 2026-12-27 05:42 — the CALL boundary is closed

CALL, CALL_KW and CALL_FUNCTION_EX hand an array of slots to a callee's frame, which is the
one place an unboxed value could leave this frame and turn up in someone else's.
`checkArgSlots` walks the whole array before both the inline push and the vector call, and in
assertion mode refuses an immediate in any slot. Gate: 38/38 in all six phases.

## The boxing rule for the first unboxed arithmetic (written before the code)

The next change puts an immediate in a slot instead of allocating a long object. Three places
have to know about it, and only three:

1. `stackRefClose` and `stackRefDup`: an immediate is not a pointer and owns nothing, so both
   become no-ops for it. This is the refcount rule and it is why the tag was chosen so a
   pointer can never look like an immediate.
2. `compactValueFast`: reads an immediate's value directly instead of dereferencing it. Without
   this, the comparison and arithmetic paths would dereference a tagged integer as an address.
3. `boundary`: it stops refusing and starts boxing. It has to hand the caller both the object
   and the fact that the object was created, because that object is a new reference and the
   caller must release it after the bridge call returns. The shape to use is a small guard:

       let arg = Boundary::new(slot.bits, opcode);   // boxes if needed, remembers it
       let ptr = arg.ptr();                          // what the bridge sees
       ... bridge call ...
       // arg drops here and releases the boxed temporary

   An arm that forgets the guard leaks one integer object per execution; an arm that releases
   twice frees a live object. That is why the guard owns it rather than each arm remembering.

Until all three are in, nothing gets unboxed: a half-applied representation is exactly the
failure main warned about, where small inputs still print the right answer.

## 2026-12-27 06:02 — the groundwork for unboxing, and why the last step is not done

In: `stackRefClose`/`stackRefDup` treat an immediate as owning nothing; `compactValueFast`
reads an immediate instead of dereferencing it; `Boundary` boxes an immediate into a real
object for a bridge call and releases the temporary on drop, and BINARY_OP, COMPARE_OP,
BINARY_SUBSCR and FOR_ITER use it. Gate 38/38 in all six phases, plain and assertion builds.

Not in: an actual immediate on the stack. The reason is a count, not a doubt. An unboxed value
that survives one instruction can reach any arm that reads a slot and hands it to C++, and
there are 56 such reads (42 in evalLoop.rs, 14 in call_handlers.rs). TO_BOOL is the smallest
example: it calls `objIsTrue(value.asObjectBorrow())`, which would dereference a tagged integer
as a pointer. Converting all 56 to the owning helper is mechanical, but each one has to be read
for who owns the boxed temporary, and that is a session of its own rather than the last ten
minutes of this one.

The order for that session: convert the 56 reads to `Boundary` first with the representation
unchanged (the gate proves no behaviour moved), then put the first immediate on the stack in
BINARY_OP, then measure.

## 2026-12-27 06:24 — 16 of the slot crossings go through the guard

The boundary rule only means something if every place that hands a slot to C++ uses it. Of the
42 reads in evalLoop.rs, 16 now build a `Boundary` and pass `.ptr()`: BINARY_OP, COMPARE_OP,
BINARY_SUBSCR (both the int and the slice form), FOR_ITER, SET_UPDATE, FORMAT_WITH_SPEC,
UNARY_NEGATIVE/INVERT, TO_BOOL, GET_ITER, IS_OP, CONTAINS_OP, DELETE_SUBSCR, LOAD_ATTR's
getMethod, STORE_SUBSCR, STORE_ATTR, SET_ADD, STORE_NAME, DICT_MERGE.

The rest are not stack slots (they read `frame.globals`, a local cell, or a code object), or
they pass a value the C++ STEALS, where the guard's release would be wrong. Those need the
other half of the rule: for a stolen slot the loop must box and then let the callee own it, and
that is a different helper.

Gate: 38/38 in all six phases, plain and assertion. Nothing is unboxed, so this run's only job
was to prove the conversion changed nothing, and it did not.

## 2026-12-27 06:44 — the stolen half of the boundary rule

`stolen(bits)` is the other helper: an immediate is boxed and the box becomes the callee's, so
nothing is released here. `Boundary` (the owning guard) and `stolen` are the two ways a slot
may cross, and which one applies is decided by the bridge's ownership, not by taste.

Converted to `stolen`: LIST_APPEND (value), STORE_DEREF's cell set (value, boxed then passed as
a reference), RETURN_VALUE, and the two `asObjectSteal` sites in LOAD_ATTR's method path and the
store path.

Still raw, and listed rather than guessed: UNPACK_SEQUENCE, BUILD_SLICE and the BUILD_LIST /
BUILD_TUPLE arrays take bits or a whole array rather than one object, so they need a
box-then-bits form rather than either helper. None of them can see an immediate today because
nothing is unboxed yet, which is why the gate is still a true statement.

Gate: 38/38 in all six phases, plain and assertion.

## 2026-12-27 07:06 — the last four raw sites are closed, and the first unboxing went red

Closed: UNPACK_SEQUENCE and BUILD_SLICE take bits and steal, so `stolenBits` boxes an immediate
and hands over the bits of that new object; BUILD_LIST and BUILD_TUPLE take a whole array, so
`boxSlotsInPlace` replaces every immediate in it before the bridge steals the array. Gate 38/38
in all six phases with the representation unchanged.

Then the first immediate on the stack, in BINARY_OP add/subtract/multiply: three of the 27 test
programs went red, in both the plain and the assertion build. The failing output was a missing
line rather than a wrong one, which points at an arm that consumed the value in a way the
boundary helpers do not cover yet.

Reverted that one change, kept the four site fixes, and the gate is green again. The next
attempt starts by finding which three programs failed and which opcode consumed the immediate:
run each of them with ALIF_RUST_COUNT=1 and a one-line trace of the arm that sees an immediate.
That is a question with an answer, not a design problem, but it needs the failing arm named
before anything else is unboxed.

## 2026-12-27 07:36 — the failing arm is named: the C++ frame teardown

Re-applied the BINARY_OP immediate and bisected to a nine-line program:

    دالة عمل(ن):
        ج = 0
        لكل س في مدى(ن):
            ج = ج + س
        ارجع ج
    اطبع(عمل(5))

Segfault. The same loop at module level is fine, and a function without the loop is fine, so
the difference is an immediate stored in a **local**. `STORE_FAST` and `LOAD_FAST` are harmless
(the loop's own refcount helpers know immediates), and `RETURN_VALUE` boxes through `stolen`.
What breaks is the frame teardown: the C++ `frameClearAndPop` walks `localsPlus` and decrefs
every slot as a pointer, and an immediate there is not a pointer.

So the locals are a boundary, and the boundary rule as written did not include them. Three
things fell out of the hunt and are kept, because they are correct whether or not anything is
unboxed:
- IMPORT_NAME passed `level` (an integer, so the first immediate in any program with an import)
  straight to the bridge as an object: now boxed.
- FORMAT_SIMPLE passed the value to `isExactUStr`/`format` raw: now boxed. This is the one that
  broke the progress-bar example, a nested format spec `{ملء:░<{الطول+1}}`.
- `slotInt` reads a slot that may already be an immediate, so the arithmetic and comparison fast
  paths stop treating one as a pointer.

The unboxing itself is reverted again. Next attempt has to box the frame's locals on the way out
(or keep immediates out of locals entirely, which is simpler and probably the right first step:
unbox only values that live on the stack between two instructions, never in a local).

## 2026-12-27 07:51 — the first unboxed values, measured

`setLocal` boxes an immediate before writing a local slot, so a local never holds one and the
C++ teardown cannot walk into it; that is the whole safety argument in one sentence, and it is
enforced at the single function every local store goes through. With that in place BINARY_OP
returns an immediate for add, subtract and multiply when the result fits in 61 bits.

Gate: 38/38 in all six phases, plain and assertion. run-tests 27/27.

Interleaved, best of three, both binaries in one session:

| program | before | after |
| --- | --- | --- |
| b1_nested | 0.993 | 0.840 |
| b2_sort | 1.493 | 1.453 |
| b3_queens | 1.549 | 1.453 |
| b4_graph | 1.040 | 1.077 |
| b5_hash | 0.989 | 0.991 |
| b6_matmul | 0.890 | 0.724 |
| total | 6.954 | 6.538 |

6.0% off, with b6_matmul down 19% and b1 down 15%. Against C++ measured in the same session
(5.274 s) the ratio goes from 1.32x to 1.24x.

## 2026-12-27 08:10 — integer remainder in the fast path

`\\` is modulo, and b1_nested spends its inner loop on it: `ج = ج + (س * ص) \\ 7`. NB_REMAINDER
now computes the truncated remainder and moves it into the divisor's sign, which is what the
C++ `l_mod` does; a zero divisor falls through so the C++ raises its own error. Checked against
C++ on all three sign combinations (-7 \\ 3 = 2, 7 \\ -3 = -2, -7 \\ -3 = -1) and on all six
benchmarks.

Interleaved, best of three: total 6.652 before, 6.525 after, 1.9%. b1_nested 0.842 to 0.655,
which is 22% on the program that actually uses the operator. The total is inside the noise this
host carries, so the honest claim is b1's 22% and not the total; b2 and b3 moved the wrong way
by amounts I cannot distinguish from run-to-run spread.

## 2026-12-27 10:57 — test names collide with the library branch

The branch `alif-library` on `instinct-skepr/AlifRust` (at `817e167a`) has its own `tests/`
directory. Only six file names are shared with ours. Their `mod01`..`t20` are library work
(sum parity, asctime, sorted, minmax, round, octal, tuple args, range len, max default, float
exp, list eq, arg errors); our `mod01`..`t19` are the port's (unary, slice, delete, exceptions,
containers, truthiness, integers, arithmetic, listcomp, reraise, tracebacks, with/except).

So a merge collides on names, not only on content: the same file name means two different
tests on the two sides, and `run-tests.sh` would happily run whichever copy survived. Whoever
merges has to renumber one side first and re-check the expected files after renumbering.

## 2026-12-27 11:09 — the inline-call path is dead, and turning it on is not a one-liner

Measured first: a loop with no calls is 1.24x the C++ (36 vs 29 ms); the same loop with 300k
tiny calls is 3.62x (141 vs 39 ms). So a call costs us about 350 ns against their 33 ns, and
that is the b3 gap, not the opcode fast paths.

Why: every Alif call goes Rust CALL -> C++ `tryFramePushAndInit` declines -> C++ `callVector`
-> C++ eval -> Rust `run()`. The frame counter (`ALIF_RUST_COUNT=1` prints `frames entered`)
shows 300,269 entries for 300,000 calls, and b3 makes 1,974,901 entries.

The decline is the `evalFrame == nullptr` guard. `AlifInterpreter::evalFrame` is value-
initialised to null and nothing in the tree ever assigns it, yet reading it through
bridges.cpp gives a non-null value (0x55…), so the guard fails on every call. The other two
conditions are satisfied: the callable's type is `دالة` and its vectorCall equals
`alifFunction_vectorCall`.

I dropped that one condition and rebuilt. It does reach the inline path - frames on the
call microbenchmark fell from 369 to 9 - but it breaks argument passing: the interpreter dies
in the bootstrap with `الخصائص_من_المحمل() مفقود 2 معامل مكاني` (a call arriving with no
positional args). So the inline path has never been exercised and its argument/stack bookkeeping
is wrong somewhere; finding it needs its own pass with the bootstrap as the test, not a rushed
edit. Reverted; the guard stays.

Next time: start from the C++ `_DO_CALL` inline block and compare it against
`call_handlers::call` slot by slot, especially `args`/`total_args` when `selfOrNull` is null
and when the callee is a method. The frame counter is the instrument: 369 entries for 100
calls means nothing is inlined; 9 means it is.

Second probe, same session: with the guard dropped, the inline calls that DO happen are sound - the
bridge logged total=2 pos=2 and total=4 pos=4 frames with sane stackPointer, localsPlus and
instrPtr. The failure comes later and lands on a call that is NOT inlined (a builtin reached
through vectorcall, `الخصائص_من_المحمل`), which reports both of its positional args missing.
That points at the caller's stack pointer left behind by the inline call rather than at the
frame push: after an inline call we set the caller's sp to `original - 2 - oparg` and the result
lands there on return, and the next call in that frame then reads its callable/self/args from
slots that no longer line up. Check that against the C++'s `stackPointer += -2 - oparg;` plus
`DISPATCH_INLINED`, and against how `_alifFrame_getStackPointer` reads back the field, before
touching anything else.

Third probe: our RETURN_VALUE resumed the caller at `instrPtr` with no offset, while the C++ does
`LOAD_IP(frame->returnOffset)` - `nextInstr = frame->instrPtr + returnOffset`, with 4 recorded on
the caller before an inline call. That is a real difference and worth fixing on its own, but
fixing it did NOT move the bootstrap failure: it still dies on
`الخصائص_من_المحمل() مفقود 2 معامل مكاني`. So the wrong-instruction theory is out, and the
inline frame's own argument/stack state is where to look next. Both probes reverted; tree green.

Fourth probe, the one that narrows it properly: with the guard dropped I logged every call reaching
the bridge. The failing call arrives with `total=2` and a `دالة` callable - so our slot arithmetic
is right and the frame IS pushed inline - yet the callee reports both positional arguments missing.
The loss therefore happens inside `_alifEval_framePushAndInit` / `initialize_locals`, not in the Rust
handler. Its inputs match the C++ caller's (same function stack ref, same args pointer, same
positional count, same null kw_names, same previous frame, locals null when CO_OPTIMIZED), so the
next thing to check is the caller's stack pointer as `_alifThreadState_pushFrame` sees it, and
whether the new frame's memory overlaps the arguments. Needs a debugger; this box has none.

## 2026-12-27 11:39 — inline calls land: total 1.19x -> 1.022x

Two lines. The `evalFrame` guard in the bridge was wrong (the field is value-initialised to null and
never assigned, but read non-null through that translation unit), and with frames inlined each frame
that unwinds has to record its own traceback entry the way the C++ `error:` block does - gated on
`frameIncomplete`, NOT on the reraise flag.

Numbers, one session, interleaved, best of five: total 5284 vs 5170 = 1.022x. b1 0.92, b2 0.85,
b3 1.10, b4 1.37, b5 1.24, b6 0.80. The call microbenchmark 141 -> 43 ms. Gate 38/38 six phases,
tests 27/27 both modes.

Left: b4 (1.37) and b5 (1.24), both dict-heavy and no longer call-bound. b5 is 2.16M dict lookups
through a method call plus 15M string builds.

## CLI stage: ported to Rust, and the two things it inherited on purpose

`rust-port/cli` is a line-by-line translation of `source/Alif/alif.cpp`: the entry point, the
initialisation order, running a file, running a command string (`-ص`), the empty module branch (`-ك`),
the stdin path, and the exit codes. The C++ entry stays in the binary and `ALIF_CPP_CLI=1` selects it,
which is what `rust-port/cli/check.sh` compares against.

Two reference behaviours are kept rather than fixed, because a port that answers differently fails the
gate and a fix hidden in a port is how the two diverge for good (both in `عيوب-الـ-C++-الأصلية.md`, defect 12):

- **There is no REPL.** `alifMain_runStdin` returns 2 and every interactive call in `alif.cpp` is
  commented out, so `alif`, `alif -` and a piped program all exit 2 without reading a byte. The three
  cases the port is tested on (empty input, a syntax error on stdin, Ctrl-D) are therefore all "exit 2,
  nothing printed", and that is what the `cli08`-`cli11` tests record.
- **The interactive path segfaults.** With a real tty, `stdin_isInteractive` is true, `alifMain_runStartup`
  runs, its startup object stays null because the ALIFSTARTUP lookup is commented out, and it calls
  `_alif_fOpenObj(nullptr, "r")`. The Rust port makes the same call and crashes the same way: the gate's
  pty step requires the same status (139) and the same bytes from both binaries.

Also inherited, and not a CLI bug: `-ص` with a successful program prints nothing through a pipe
(exit 0) while errors reach stderr. The buffering is in `AlifRun.cpp`; the port adds no flush.

The gate (`rust-port/cli/check.sh`) builds the C++ reference and the Rust CLI, then requires identical
bytes and identical exit status on the 12 `tests/cli*.sh` transcripts, on all 27 language programs, and
on the pty surfaces. It refuses a stale build: `make` links the crate rather than building it, and
changing `CPPFLAGS` does not rebuild `Alif.o` on its own.


## تخصيص الحلقة على علمي العدّ والتتبع: الإجمالي 0.966x من C++ (٢٧ ديسمبر)

- **الملاحظة:** فحصا العدّ والتتبع (`counting`, `tracing`) كانا في رأس حلقة الإرسال، فيُدفع ثمنهما
  مرة لكل تعليمة. هما ثابتان خلال الحلقة، لكن المُصرِّف لا يستطيع إخراجهما من حلقة جسمها هو المفسّر كله.
- **التغيير:** `run` صارت تختار واحدة من أربع نسخ مُخصَّصة بـ const generics
  (`runInner::<COUNTING, TRACING>`) مرة واحدة عند الدخول. النسخة التي تُشحن (العلمان مُطفأان) لا تحمل
  أيًّا من الفرعين، ونسخة العدّ ما زالت موجودة ويعمل بها `ALIF_RUST_COUNT=1`.
- **الأثر** (عشر جولات متبادلة، أفضل زمن لكل برنامج، والبرامج الستة تُخرج ناتجها الحقيقي):
  b1 0.879، b2 0.751، b3 1.058، b4 1.369، b5 1.222، b6 0.723، والإجمالي 0.966x
  (5094 مقابل 5276 مللي ثانية). مقارنةً بالنسخة السابقة وحدها: الإجمالي −5.8%.
- **البنائي المنشور:** يبنى بـ USE_RUST_LEXER/PARSER/COMPILER/EVAL/CLI=1، ويحمل أربع نسخ
  `runInner` ومدخل التقييم في رست. `ALIF_RUST_LOOP` مفعّل افتراضيًا حين لا يُضبط المتغير، فالثنائي
  المنشور يأخذ نسخة (false,false). تحقّق على الثنائي نفسه بلا متغيرات: b1 0.874، b6 0.721.
- **خطأ ربط أُصلح:** `RUSTCLI_LIBS` كانت في سطر ربط الهدف `freeze` لا `alif`، فبناء الإصدار كان
  يفشل بـ `undefined reference to alifRustCli_main`.
- **نتائج صفرية هذا اليوم، لا تُعاد:** حذف كتابات `frame->stackPointer` المكرَّرة (b4 −1.0%، b5 +0.4%)؛
  تخزين قاعدة جدول الأعداد الصغيرة بدل نداء `smallInt` (−3% معزولًا، +0.9% على b4 وb5)؛ حذف كتابة
  `instrPtr` في `LOAD_FAST_LOAD_FAST` (b2 +4.6%، b4 +3.9%)؛ مسار رست السريع لـ BINARY_SUBSCR على قاموس
  (0.97x، لا مكسب).
- **ما بقي:** b4 (1.369) وb5 (1.222). أغلبهما LOAD_ATTR وSTORE_SUBSCR على قاموس، والطريقة التي نفعت
  هي التخصيص لا تقليم داخل الذراع.

## ثقب في المنفذ: حارس عمق التكرار غائب من حلقة رست (٢٧ ديسمبر)

- **الثقب:** حلقة رست لا تفحص حدّ عمق التكرار. المرجع يرفع
  `خطأ_اثناء_التشغيل: تجاوز الحد الأقصى لعمق التكرار` عند ١٠٠٠ (و٩٠٠ تمرّ)، والبناء الذي
  يحمل مسار رست ينفّذ ٢٠٠٠٠٠ بلا حدّ وبلا خطأ ورمز خروج ٠.
- **المُعيد:** `tests/conformance/147_deep_recursion.alif`، وجدته مجموعة المطابقة عند f41dd98d.
- **الموضع في C++:** `alifEval_evalFrameDefault` عند الدخول: `cppRecursionRemaining -=
  (ALIF_EVAL_CPP_STACK_UNITS - 1)` ثم `_alif_enterRecursiveCallThread` (حارس مكدس C)، ثم
  `_alif_enterRecursiveAlif` عند مسار `throwflag` (حارس عمق ألف: `alifRecursionRemaining <= 0`
  ← `_alif_checkRecursiveCallAlif`، AlifEval.cpp:210). والزيادة/النقصان في
  `_alif_enterRecursiveAlif` / `_alif_leaveRecursiveCallAlif` (AlifEvalMacros.h:154-162).
- **حالة المنفذ:** حارس مكدس C موجود (`alifRustC_eval_bumpCppRecursion` عند موضعين في
  evalLoop.rs)، وحارس عمق ألف غائب تمامًا: لا نداء ولا جسر.
- **الإصلاح:** جسر إلى `_alif_enterRecursiveAlif` + نقصان `alifRecursionRemaining` عند كل دفع إطار
  في الحلقة، وزيادته عند كل خروج، مع نفس الرسالة ونفس رمز الخروج ونفس شكل التتبّع المختصر.
- **درس:** نجاح المجموعة لم يكشف هذا لأن لا برنامج فيها يتكرّر عميقًا. لكل حارس في C++ يجب أن
  يكون في المجموعة برنامج يطلقه، وإلا يمرّ المنفذ وهو خاطئ. عدد فروق المجموعة هو بوابة الإصدار،
  لا لوحة نتائج.

## Specialisation is not what b4 is missing (27 December 2026)

The C++ rewrites bytecode at run time: `_alifSpecialize_binaryOp` and
`_alifSpecialize_containsOp` in `source/AlifCore/Objects/Specialize.cpp`, gated by
`ADAPTIVE_COUNTER_TRIGGERS` (`AlifEvalMacros.h:129`). Ten specialisations exist -
eight `BINARY_OP` variants and `CONTAINS_OP_DICT`/`CONTAINS_OP_SET`. `FOR_ITER`
has a specialise call that rewrites to no new opcode, so it adds no family.

The Rust loop does not rewrite anything, so it always runs the generic instruction
with type dispatch inside. To price what that costs the reference, build the C++
with the trigger forced to 0 and compare it against the pristine C++ (four
interleaved rounds, same session):

| program | C++ with spec | C++ without | what spec buys |
|---|---|---|---|
| b4_graph | 789 ms | 804 ms | 1.9% |
| b5_hash | 898 ms | 871 ms | -3.1% (noise) |
| b2_sort | 1405 ms | 1779 ms | 26.6% |
| b6_matmul | 917 ms | 1328 ms | 44.8% |

So specialisation pays on the two arithmetic-heavy programs, where the Rust loop
already beats the C++ (0.80x on b2, 0.76x on b6), and it pays nothing on b4 or b5.
The useful comparison is generic against generic: b2 1101 Rust vs 1779 unspecialised
C++ (0.62x), b6 665 vs 1328 (0.50x). The Rust generic loop is much faster than the
C++ generic loop; the C++ only competes on b2 and b6 because it rewrites the hot
arithmetic instruction.

b4 is still 1.30x slower than an unspecialised C++ (1047 against 804), so its gap
is neither specialisation nor dispatch. The unspecialised build is the right control
for hunting it, because it removes the "they are running different instructions"
confound.

## Three ways a measurement can be of the wrong thing (27 December 2026)

All three happened on this port in one day, and each one produced a confident wrong
answer before it was caught:

1. **A stale binary.** The release shipped with objects compiled without the final
   defines, so the artefact was 8-16% slower than a local build of the same commit.
   Fixed by deleting the objects before the final build and by a CI step that fails
   when any guarded object predates it.
2. **An un-emitted opcode.** A test for `EXTENDED_ARG` that never emitted it proved
   nothing. The fix is to prove the opcode appears in the bytecode, not that a program
   ran.
3. **Executed opcodes counted as if they described the code object.** Counting
   executed opcodes said `EXTENDED_ARG` was never emitted; it was in the bytecode the
   whole time, inside branches that never ran. A function with more than 256 executed
   constants proves it: the shipped binary aborted on "opcode 66 is not ported yet"
   while the C++ printed the answer.

4. **A pipe drops the exit code.** `prog | tail -1` reports tail's status, so a
   program that printed its first line and then died with SIGSEGV looks like a clean
   run. That is how a `خلل*` program was first reported as working on the reference
   when the reference was crashing: the output was there, the exit code was not.
   Capture the status of the binary, never of the pipeline.

The rule that covers all four: a measurement has to name the thing it measured and
show that thing actually happened - the artefact that was downloaded, the instruction
that was executed, the opcode that was emitted, the exit code of the process itself.

## The twelve aliased opcode arms are coverage, not a foundation (27 December 2026)

`BINARY_OP_ADD_INT`, `BINARY_OP_SUBTRACT_INT`, `BINARY_OP_MULTIPLY_INT`, the three
float variants, the two unicode variants, `CONTAINS_OP_DICT` and `CONTAINS_OP_SET`
execute the generic body in the Rust loop. That is correct today only because those
opcodes are unreachable: the compiler never emits them and the Rust loop does not
rewrite instructions.

They must not be used as the basis for specialisation. The C++ specialised handlers
own their operands differently: `ALIFSTACKREF_CLOSE_SPECIALIZED` frees the object
outright (`alifMem_objFree`), while the generic body decrefs it. Run a specialised
instruction through the generic body and the operands are freed once and then
decrefed again - a double free. Measured, not theorised: switching the adaptive
counter on with these arms in place segfaulted b1_nested, b4_graph and b6_matmul
while b2_sort and b5_hash survived.

So specialisation needs native arms with the C++ ownership rules first, and the
counter only after them. Any native arm states in a comment which operand it owns
after the instruction.

## Where the Rust loop actually loses to the C++ (27 December 2026)

Four micro-programs, each a hot loop whose body is one category of work, measured
with the loop's instruction counter so the cost is per instruction:

| category | instructions | Rust | C++ | Rust ns/instr | C++ ns/instr | gap |
|---|---|---|---|---|---|---|
| plain loop + locals | 450.0M | 1562 ms | 1247 ms | 3.47 | 2.77 | +0.70 |
| subscript (list index) | 144.0M | 730 ms | 619 ms | 5.07 | 4.30 | +0.77 |
| function call | 36.0M | 241 ms | 167 ms | 6.69 | 4.64 | +2.05 |
| builtin call (`طول`) | 18.0M | 236 ms | 112 ms | 13.10 | 6.22 | +6.88 |

Stack and local traffic is the cheapest category - the same 0.70 ns as raw dispatch,
because LOAD_FAST/STORE_FAST are already plain loads and stores against the frame.
The loss is in calls, and it grows with how much of the call is C++: +2.05 ns for a
function call and +6.88 for a builtin. That is the cost to attack, and it explains
both b5 (46% of its instructions in the name path, 2.16M `احضر` calls, 1.22x) and
b4 (4.6M CALLs, 1.41x).

Specialisation, measured the same day and rejected: porting the C++ adaptive counter
and a native `BINARY_OP_ADD_INT` made b2_sort 16% slower, because every unboxed
integer pair has to deopt back to the generic instruction. Our generic arithmetic is
already faster than their specialised arithmetic.

## b5's remaining gap is the name path's crossings (27 December 2026)

b5_hash is 1.176x after the getenv fix, and 46% of its instructions are LOAD_NAME
and STORE_NAME because it runs at module level. Each of those pays several bridge
crossings today:

- LOAD_NAME: `codeName` (fetch the name object), `loadName`, `refFromSteal`, plus two
  stack-pointer round-trips through the frame struct.
- STORE_NAME: `codeName`, `storeName`, the ref close, plus the same round-trips.

23.7M name operations in b5 means roughly 80M crossings at about a nanosecond each,
which is most of the remaining 176 ms. The two that should not be crossings at all:
`codeName` can be one bridge per frame that returns the names array, indexed in Rust
afterwards, and `refFromSteal` is a header read and a bit-or.

The next three call-path items, in the order they should be measured: cache the names
array per frame, inline `refFromSteal`, batch the argument decrefs into one bridge.

## b4: every hypothesis tested, none of them it (27 December 2026)

b4_graph has been the slowest program all day. Each of these was measured and none
of them explains it:

| hypothesis | test | result |
|---|---|---|
| dispatch overhead | synthetic single-opcode loop | 0.70 ns/instr, ~85 ms of b4's gap |
| the recursion guard | GUARD_ELIDED build, ten rounds | 2.8% total, of which the bridges were 0.7% |
| C++ specialisation | C++ built with the adaptive counter off | 1.9% on b4 (26.6% on b2, 44.8% on b6) |
| working set / cache | b4 with 500 nodes instead of 4000 | 1.210 at 500, 1.172 at 4000 - no |
| call path crossings | getenv caching, names array, decref batching | first two won 5-11%, batching lost 4% |
| instruction footprint | symbol sizes | Rust loop 27,178 bytes, C++ 28,508 - ours is smaller |

What remains is a uniform 10-30% per execution across every category in the
microbenchmark table, which is per-instruction overhead inside the handlers rather
than any one of them. There is no profiler on this box (no perf, no gdb, no valgrind),
so the next attempt needs either one or a much more careful differential experiment.

The WIDE variants of the loop are 38.9-39.4 KB against 27.2 KB for the shipped one:
a run that executes a wide-operand frame pays 44% more instruction footprint. Worth
remembering if a large program ever slows down after EXTENDED_ARG.

## PGO: the biggest single win of the port so far (27 December 2026)

Build the eval crate with `-Cprofile-generate=/tmp/pgo`, link the instrumented
binary with rustc's own runtime (`libprofiler_builtins-*.rlib` from the target
libdir, wrapped in `--whole-archive` - without whole-archive the binary runs but
writes no profile at all), run the training workload, `llvm-profdata merge`, then
rebuild with `-Cprofile-use=<repo>/rust-port/eval/pgo/eval.profdata`. `ALIF_PGO=1`
does the last step; the profile and its training list are committed.

Measured on the published artifact against the C++ reference, ten interleaved
rounds, medians: total 0.837 (0.915 before PGO). Per program: b1 0.811, b2 0.696,
b3 0.917, b4 0.949, b5 1.069, b6 0.684. b4 went from 1.19 to 0.95 - the program
that was the hole all day is level with a profile.

Regenerate the profile whenever the eval loop, the handler set, or the training
list changes materially. A stale profile does not fail; it quietly costs a few
percent. The shipped binary must carry no `__llvm_profile` symbols and CI fails
the build if it does.

What is still behind, per category, on the PGO build: dict subscript 1.187,
function calls 1.174, builtin calls 1.162, for-loop control 1.216. List subscript
and list append are level (0.995 and 1.008). So b5's remaining gap is the dict
lookup, and the next two are the call path and the for-loop.

* **Dict subscript fast path: correct now, and slower. Does not land.**
  Three attempts. The first two crashed every program, and the cause was not the dict at all:
  the stack slot's raw `bits` were handed to the C++ as the object pointer. A stack ref's bits
  are not always a bare pointer - `boundary(bits, op)` resolves them - and the C++ dereferenced
  the tag, so even `س = 1; اطبع(س)` died, because the standard library subscripts dicts while it
  loads. With `boundary()` on both operands the path is correct: 223/223. Two facts that make it
  safe: `alifDict_getItemWithError` returns a BORROWED reference (incref before storing, which is
  what the earlier segfaults were), and a miss returns null with the exception already set, so the
  loop falls through and the generic path raises the error the C++ always raised.
  Then measured, nine interleaved rounds, same tree, only this change differing:
  b5_hash dict/nodict 1.051, b2_sort dict/nodict 1.066. It costs 5-7% on both - including b2,
  which barely subscripts a dict - so the price is the extra arm in the hot dispatch, not the
  call it saves. Reverted. b5 has to be closed on the call path, not on this opcode.

* **b5 closed: no single opcode. The gap is the name path, and it is diffuse.**
  Instruction mix for b5 (`ALIF_RUST_COUNT=1`), 51.86M instructions: LOAD_NAME 15.1M (29%),
  STORE_NAME 8.6M (17%), then FOR_ITER / JUMP_BACKWARD / LOAD_SMALL_INT / BINARY_OP /
  FORMAT_SIMPLE at 4.32M each, then CALL / LOAD_ATTR / STORE_SUBSCR at 2.16M each, and
  LOAD_FAST at 1,044 - b5 is module-level code over globals, not functions. That is also
  why its 2.16M calls are all builtin: `احضر` is a builtin, not a plain call.
  Isolated, five interleaved rounds each: a module-level name loop runs 1.094 against the
  C++ (321.9 vs 294.2 ms) while a STORE_SUBSCR-into-dict loop runs 0.988 - the store path
  is faster than the reference, the name path is slower.
  The name path is not one slow opcode: `alifRustC_eval_loadName` is a thin wrapper over
  `_alifEval_loadName`, the same function the reference calls. What is left is the loop's
  per-instruction bookkeeping around it - three `frame.stackPointer` stores per instruction,
  the names-cache check, `refFromSteal` - spread over every instruction, not fixable in one
  arm. Call-path probe for the same question: per call inside the handler, method expansion
  and push+bind are inside probe noise, and the vectorcall that both interpreters run is the
  bulk of it. So the call path is closed as an explanation too.
  Decision: b5 is accepted as a known gap and named in the release body; effort goes to
  finishing the port (runtime, modules, strings) instead of the last percent here.

* **Next after the port: the loop's per-instruction overhead, as its own slice.**
  Named concretely by the b5 work: three `frame.stackPointer` stores per instruction, the
  names-cache check, `refFromSteal` in every handler - a uniform cost on every instruction in
  every program, which is what the dispatch measurement (0.70 ns) and the flat 10-30% in the
  per-category table were showing. Not part of b5 and not to be started before the port is
  finished. The safe shape when it starts: keep the frame's stack pointer authoritative only at
  boundaries - a handler that crosses into C++, a frame push or pop, an exception - and hold it
  in a local the rest of the time. Same treatment as the recursion guard: one change, one
  measurement, the full suite, revert if it does not pay.

* **Types slice 1 landed: creation and allocation, behind `USE_RUST_TYPES=1`.**
  New crate `rust-port/types` with the same shape as eval: `bridges.cpp` for the slot calls,
  `types_switch.cpp` owning the ported names, `switch_prep.sh` renaming them to `<name>_cpp` in
  `TypeObject_rustc.o`, and a Makefile block that filters `TypeObject.o` out of the link.
  First function: `alifType_genericNew` - one slot call, `type->alloc(type, 0)`. It is deliberately
  the smallest thing that proves the wiring end to end, the way `eval_switch.cpp`'s passthrough did.
  Gate: 223/223, coverage 101 targets / 0 gaps, and seven interleaved rounds of the types build
  against the same tree without the flag - b1 0.978, b2 0.998, b3 0.985, b4 1.008, b5 0.993,
  b6 0.974, total 0.991. Flat to slightly faster; nothing regressed beyond noise.
  The workflow does NOT enable the flag yet: the release keeps building the proven path until the
  slice set is complete, and `make` without `USE_RUST_TYPES=1` still builds the C++ one.
  Next slices, in order: `alifType_allocNoTrack`, `alifType_genericAlloc`, then `type_call` and
  `clear_slots` - each one gated the same way.

* **Types slice 2 (allocNoTrack + genericAlloc) landed and was reverted: the bridges cost more
  than the port saves.** Same crate, same gate. Nine interleaved rounds against the same tree
  without the flag: b1 0.995, b2 1.003, b3 1.011, b4 1.007, **b5 1.049**, b6 1.001, total 1.013.
  A second run reproduced b5 (1.037). The cause is the method, not the code: every primitive the
  C++ function uses - `alifObject_varSize`, `alifType_preHeaderSize`, `alifInline_valuesSize`,
  `alifObject_mallocWithType`, `ALIFTYPE_IS_GC`, `alifObject_gcLink`, `alifObject_init`,
  `initVar`, `initInlineValues` - is a `static inline` in a header, so the C++ pays nothing for
  it, while the Rust version pays a real call for each, about ten per allocation. b5 allocates on
  every `م"{س}"`, so it is the benchmark that shows it.
  **Rule for the object-model port:** a hot function is not ported by wrapping its inline
  primitives. Either the primitives come across too - layout constants in Rust, checked by a
  layout program the way `eval/layoutcheck.cpp` checks the frame - or the function stays in C++.
  `alifType_genericNew` stays: it is one slot call and measured flat (0.991 total).

* **Layout verifier for TypeObject is in, and it is what made the second attempt measurable.**
  `types/src/layout.rs` holds the offsets the crate may read (type 24, basicSize 48, itemSize 56,
  flags 176, alloc 312, the three TPFLAGS values, sizeof(void*)), and `types/layoutcheck.sh` builds
  a C++ program that compares every one of them against `offsetof` and the macros: **10/10 match**.
  A wrong offset is a wrong answer rather than a crash, so this runs before anything reads a field.
  With the arithmetic moved into Rust (varSize and preHeaderSize inlined, flags read with a relaxed
  atomic load), the allocation slice went from b5 1.049 to **b5 1.022, total 1.014** - better, still
  slower than C++. The remaining tax is `alifObject_mallocWithType`: inline in C++, and behind it
  the mimalloc thread state and heap selection. That is the allocator, and it is its own slice.
  So `allocNoTrack` and `genericAlloc` stay in C++ for now, with this measurement next to the
  decision. `alifType_genericNew` stays in Rust (0.991, flat).

* **The boundary itself is the tax: measured with a passthrough control.**
  Slice 2 (`alifType_isSubType`, no allocation, one tuple walk) is performance-neutral against
  slice 1: nine interleaved rounds, total 0.999 (b1 0.985, b2 0.992, b3 1.006, b4 0.990,
  b5 1.004, b6 1.016). But against the same tree with the flag off, the crate costs about
  1.6-2% overall and 3-4% on b5, and slice 2 is not what pays it.
  The control that proves it: `alifType_genericNew` ported as a **pure passthrough** to
  `alifType_genericNew_cpp` - the Rust body does nothing but call the C++ original - measured
  total 1.022, b5 1.044. Same tax as the real port. So the cost is the call where C++ had a
  direct inline, paid once per object creation, not anything the Rust code does.
  **Consequence for the plan:** taking a hot chain out one function at a time shows a regression
  at every step, because the callers are still C++. The tax only disappears when a whole chain -
  creation and the code that calls it - is in Rust. So either port chains whole, or accept a
  temporary regression and gate on the finished chain, and never judge a single function of a
  hot chain by its own measurement.
  Measurement note: always alternate the order of the two binaries inside a round. Running A then
  B every round gave slice 1 an optimistic 0.991 that alternating order does not reproduce.

* **Rule: a slice is a chain, not a function.** Object creation plus the direct callers that
  call it, ported together, gated at the end of the chain. Intermediate states are not measured
  for regression: the boundary tax guarantees they look worse (the passthrough control above).
  The gate is a fully-Rust chain against a fully-C++ chain, same tree, same flags otherwise.
  Every chain keeps the C++ path behind `USE_RUST_TYPES`, so a broken chain is one flag away.
* **Measurement trap 5: alternate the two binaries inside every round.** Running A for the whole
  round and then B gave slice 1 an optimistic 0.991 that alternating order does not reproduce
  (the first binary in a round pays the cache warm-up). Every number since has alternated.
* **Static functions are a boundary problem for chains.** `type_call`, `clear_slots` and the
  other members of the creation chain are `static` in TypeObject.cpp, so they have no symbol to
  rename and no way for Rust to take them over. A chain that contains one needs the C++ file to
  drop the `static` (a visibility change only, no behaviour change, the C++ path unchanged), or
  the chain has to be entered from the nearest public symbol - which for creation is
  `alifType_ready` setting the slot, a much bigger surface. Decide this per chain, and record
  which way it went.

* **`static` dropped from `type_repr`, `type_call` and `clear_slots` - and the C++ reference did not
  move.** Visibility only, no behaviour change; it is what makes the creation chain reachable from
  Rust at all. Measured before and after on the C++ build alone, ten rounds alternating inside each
  round: b1 1.003, b2 0.981, b3 0.999, b4 1.009, b5 0.985, b6 1.002, total **0.995**. Flat, so the
  baseline is intact and the chain can be entered at `type_call`.

* **Trap: the rename trick cannot take over a function whose address is taken in its own
  translation unit.** `type_call` is assigned to `_alifTypeType_.call` inside TypeObject.cpp.
  `switch_prep.sh` renames the symbol in TypeObject_rustc.o to `type_call_cpp`, and that
  rename follows the *internal* reference too - so the type slot kept pointing at the C++
  function while the switch's Rust-backed `type_call` sat in the binary unreferenced. The build
  linked, 223/223 passed, and nothing had actually moved. Two guards came out of it:
  `switch_prep.sh` only renamed names starting with `alif`, so `type_call` was skipped and the
  count said 2 instead of 3 - read the rename count against the list you expect, every time;
  and after any slice, check `nm` on the switch object for `<name>_cpp` *and* that the plain
  name in the binary is the one the interpreter reaches. A port that links and passes is not
  evidence that the port is live.
  The `static` removal stays (it is still needed, and measured flat); the `type_call` port was
  reverted. A chain that contains such a function needs its entry point re-bound from the
  switch - for creation, that means taking `alifType_ready` (which sets the slots) or adding an
  init hook, not renaming `type_call`.

* **Two gates now catch the dead-port trap automatically.** `switch_prep.sh` reads
  `types/ported.txt` and fails, naming the symbol, if the crate exports a function the object did
  not rename - that is the check that would have caught `type_call` (the count said 2 and nobody
  was counting). `scripts/check-port-symbols.sh <binary> <ported.txt>` asserts, for every ported
  name, that `<name>_cpp` exists and that the plain name is defined in the binary (demangled: the
  switch may be C++). Both were tested against a bogus list entry and both fail loudly.
  The full gate for a types slice is now: build, layoutcheck, 223, check-port-symbols,
  check-opcode-coverage, then the benchmark comparison at the end of a chain.

* **The creation chain, first landing: `type_call` is live, and proven live.** `alifType_ready` was
  the wrong hook - the type type's slots are set in its static initializer, so a wrapper there never
  fires (the probe printed nothing and the port was dead again, which is exactly why the probe
  exists). `alifStaticType_initBuiltin` is the right hook: the interpreter visits every static type
  through it at startup. The switch takes that name over, calls the C++ one, and when the type type
  comes past it binds `_alifTypeType_.call` to the Rust `type_call` and reads the slot back; a
  mismatch aborts. Probe run confirmed the slot moving from the C++ function to the Rust one.
  `type_call` is therefore not in `ported.txt`: it is not renamed, it is re-bound, and its proof is
  the bind's read-back rather than a symbol.
  Measured as it stands, ten rounds alternating, against the same tree with the flag off:
  b1 1.019, b2 1.013, b3 1.027, b4 1.002, b5 1.058, b6 1.013, total 1.023. Still slower, and
  expected to be: the slots it calls - tp_new, tp_init - are still C++, so the boundary is where it
  was. The chain is not finished until creation is Rust on both sides of the call.

* **The chain's tp_new side cannot be re-bound at startup: `alifType_ready` never runs for the
  static types.** Probed twice - a wrapper on `alifType_ready` printing on the first rebinds
  printed nothing, both when the hook only watched the type type and when it watched every type.
  The static types come up already ready from their initializers, so their slots are set before any
  of our code runs and nothing re-enters ready for them. Consequence: `alifType_genericNew` sits in
  the crate and in the switch, but the slot still points at the C++ one, so the chain is Rust only
  on the `type_call` side. Making the tp_new side live needs a hook that runs after static type
  setup and before user code - the interpreter's own init path - which is a C++ edit and has to be
  measured like the `static` removal was. Not done yet; recorded so the next attempt does not
  repeat the two dead ends.

## نقل دوال النص الساخنة إلى رست: التقطيع والوصل والبصمة (٢٧ ديسمبر)

- **ما نُقل:** `alifUStr_subString` و`alifUStr_concat` و`uStr_hash` إلى
  `rust-port/eval/src/ustr.rs`. رست لا يرى `AlifASCIIObject` كاملًا (فيه حقل بتّي)، فكل قراءة
  لطول أو بيانات أو حالة تمر بدالة في `ustr_bridges.cpp`؛ لا منطق جديد هناك، غلاف رقيق فقط.
- **التخطيط:** الإزاحات التي يفترضها رست تُقارن بإزاحات ++C قبل أول استعمال
  (`alifRustC_ustrLengthOffset`، `ustrHashOffset`، `ustrObjectSize`)، فإن تغيّر التخطيط يتوقف
  التنفيذ بدل قراءة ذاكرة خاطئة. المقاسات المقيسة: AlifObject 32، ASCIIObject 56،
  CompactUStrObject 72، UStrObject 80؛ الطول 32، البصمة 40، الحالة 48، utf8Length 56، utf8 64،
  البيانات 72.
- **المفتاح:** `ustr_switch.cpp` يحمل الاسمين الأصليين ويُناديان رست، و`ustr_switch_prep.sh` ينسخ
  `UStrObject.o` ويعيد تسمية `alifUStr_subString` و`alifUStr_concat` إلى `_cpp`، فالمسار المرجعي
  حاضر في الملف التنفيذي نفسه ويبقى قابلًا للنداء.
- **لماذا لا تُبدَّل البصمة في الثنائي:** `uStr_hash` دالة `static` داخل `UStrObject.cpp`،
  ونداءاتها تُحلّ داخل الكائن نفسه، فلا تنفع معها إعادة تسمية objcopy. هي منقولة ومختبرة، لكن
  تمريرها إلى رست في البناء يحتاج سطرًا واحدًا في `UStrObject.cpp` (قرار المالك، لا أعدّله هنا).
- **الوصل المطلوب من المالك:** سطر `pub mod ustr;` في `rust-port/eval/src/lib.rs`، وكتلة في
  `linuxBuild/Makefile` على غرار `USE_RUST_EVAL` تستدعي `ustr_switch_prep.sh` على
  `$(OBJ_DIR)/AlifCore/Objects/UStrObject.o` وتضيف `ustr_bridges.o` و`ustr_switch.o` إلى الربط.
  لم أُضف أيا منهما لأن الملفات المشتركة ممنوعة عليّ في هذه المهمة؛ الأمران اللذان جُرِّبا للقياس:
  بناء الكرين بعد إضافة السطر، ثم `make release USE_RUST_EVAL=1` مع
  `RUSTE_LIBS` يحمل `ustr_bridges.o ustr_switch.o` والكائن المسبوق.
- **البوابة:** `tests/ustr01_strings.alif` مع `.expected` مولَّد من بناء ++C: تقطيع عربي ولاتيني
  وثلاثي ورباعي البايت، وحدود مقلوبة وفارغة، ووصل ٥٠٠ مرة في حلقة، وقاموس بمفاتيح نصية. الناتج
  مطابق بايتًا ببايت على المسارين، والمجموعة كلها 34/34 على مسار رست.
- **إثبات أن رست يعمل:** تغيير متعمَّد في الطول (`end - start + 1`) جعل الاختبار يتوقف عند حد
  المهلة بلا ناتج، وتغيير آخر (إرجاع النص كاملًا) فعل الشيء نفسه؛ وبعد الرجوع عاد الناتج مطابقًا.
  والإثبات النظيف: سطر تشخيص مؤقت في `alifRustUStr_subString` يطبع على stderr، ظهر فعلًا مرة
  واحدة والناتج على stdout مطابق تمامًا، ثم أُزيل.
- **القياس** (بناء `USE_RUST_EVAL=1` في الحالتين، سبع جولات، الوسيط): b2 1216 ← 1231 مللي ثانية
  (+1%)، b5 1087 ← 1072 (−1%). الفرق داخل ضجيج الجولات: تكافؤ، ولا تراجع.
- **ما بقي:** التنسيقات والتنسيقات الباردة في `UStrObject.cpp`، وبقية دوال النص.
- **البصمة في الثنائي (بموافقة المالك):** `uStr_hash` صارت غلافًا: الجسم الأصلي انتقل حرفيًا إلى
  `uStr_hashCpp`، والاسم `uStr_hash` يمرّر إلى `alifRustUStr_hash` حين يُبنى الكائن بالعلم
  `ALIF_RUST_USTR`، وبلا العلم يعود إلى `uStr_hashCpp` كما كان. لا تغيير في التوقيع ولا الحساب ولا
  البذرة، وبناء ++C المرجعي لا يتأثر.
- **اختبار البصمة:** `tests/ustr02_hash.alif`: ٧٨٤ مفتاحًا عربيًا من حرفين، وستون مفتاحًا بادئاتها
  متقاربة (حرف واحد مكرر من ١ إلى ٤٠ ثم بادئاته)، ومفاتيح فارغة ولاتينية ورباعية البايت، ثم مجموع
  القيم وترتيب المرور والبحث والحذف. الناتج مطابق بايتًا بين بناء ++C وبناء رست.
- **إثبات أن بصمة رست تعمل:** سطر تشخيص مؤقت في `alifRustUStr_hash` ظهر على stderr مرة واحدة،
  والناتج على stdout مطابق تمامًا، ثم أُزيل.
- **b5 بالبصمة وحدها:** الوسيط 1146 مقابل 1087 مللي ثانية (خمس جولات: 1117-1172 مقابل 1052-1122).
  لا مكسب، وربما أبطأ قليلًا؛ المكسب المنتظر من إخراج كود ++C من الربط لا من سرعة الدالة.
- **المقارنة والمساواة في رست (بموافقة المالك):** `uStr_compare` صار غلافًا وجسمه الأصلي في
  `uStr_compareCpp`، و`uStr_eq` (وهي `inline` في `StringLib/Equal.h`) تُوجَّه إلى رست في هذا الملف
  وحده عبر `#define` تحت العلم `ALIF_RUST_USTR`. بلا العلم الملف كما كان حرفيًّا.
- **خطأ كشفه الانهيار، ويستحق التسجيل:** أول نسخة من `alifRustUStr_eq` قارنت نقاط الترميز، فعدّت
  `"a"` بنوع ١ بايت مساوية لـ `"a"` بنوع ٢ بايت، بينما `Equal.h` يشترط **تساوي النوع** أيضًا. الفرق
  لم يظهر كمخرجات خاطئة بل كـ Segmentation fault في خطوة تجميد الوحدات عند الإقلاع، لأن جدول النصوص
  المدموجة يعتمد على شرط المساواة هذا. بعد مطابقة الشرط حرفيًّا (الطول ثم النوع ثم memcmp) اختفى
  الانهيار. الدرس: المساواة الداخلية تُختبَر بالانهيار وبالترتيب، لا بطباعة قيمة.
- **اختبار المقارنة** `tests/ustr03_compare.alif` مع `.expected`: نصان متساويان بايتًا من مصدرين
  (حرفي مقابل وصل)، واختلاف في آخر بايت فقط، وعربي مقابل لاتيني ببادئة متقاربة، ورباعي البايت مقابل
  ثلاثي مقابل لاتيني، وبادئة أطول، وفرز إدراجي لقائمة نصوص مختلطة، وقاموس بمفاتيح من أنواع مختلفة.
  الناتج مطابق بايتًا بين بناء ++C وبناء رست، والمجموعة 36/36.
- **إثبات أن الاثنتين تعملان:** سطرا تشخيص مؤقتان في `alifRustUStr_compare` و`alifRustUStr_eq`
  ظهرا على stderr، والناتج على stdout مطابق تمامًا، ثم أُزيلا.
- **القياس بعد المقارنة والمساواة** (خمس جولات، بناء `USE_RUST_EVAL=1` في الحالتين): b2 الوسيط 1236
  مقابل 1216 (+1.6%)، b5 الوسيط 1274 مقابل 1087 (+17%). أي أن نقل البصمة والمقارنة والمساواة أبطأ
  b5 اليوم. لا تحسين الآن: الأولوية إخراج كود ++C من الربط، والقياس النهائي على الشجرة كاملة.
- **إزالة عبور الجسر من الحلقة الساخنة (بعد +17% على b5):** السبب كان شكل النقل لا رست. كل
  مساواة كانت تعبر الجسر ست مرات (طول ونوع ومؤشر لكل نص)، وكل بصمة خمس مرات. الآن: الطول والبصمة
  يُقرآن من الحقل مباشرة (الإزاحتان 32 و40 متحقَّق منهما في `ensure_layout` قبل أول استعمال)، والنوع
  والمؤشر بنداء واحد `alifRustC_ustrDataKind`، والحلقة نفسها على مؤشرين خامّين بلا أي نداء.
- **الأثر على b5** (خمس جولات، الوسيط): 1274 ← 1116 مقابل 1087 للمرجع، أي من +17% إلى +2.7%.
  وb2: 1236 ← 1191 مقابل 1216 (−2%). والمجموعة 36/36 والناتج مطابق في ustr02 وustr03.
- **ما بقي من كلفة:** `alif_hashBuffer` نفسها نداء جسر واحد لكل بصمة غير مخزَّنة، وهي دالة ++C
  المرجعية فلا تُنقل (تغيير البذرة أو الحساب يفسد كل قاموس).
- **بصمة المحتوى في رست:** `alif_hashBuffer` و`sipHash_13` منقولتان حرفيًا إلى `ustr.rs`، والبذرة
  تُقرأ من `_alifHashSecret_` عبر جسر مرة واحدة، وحدّ التقطيع من جسر. النص الفارغ صفر، والنتيجة -1
  تصير -2 كما في ++C.
- **بند يُسجَّل:** `ALIF_HASH_CUTOFF` غير معرَّف في الشجرة كلها، فشرط `#if ALIF_HASH_CUTOFF > 0`
  في ++C يساوي صفرًا ومسار djbx33a (النص الأقصر من الحد) **كود ميت**. النقل يبلّغ بالصفر كما هو الواقع،
  ولا يُنفّذ مسارًا لا ينفّذه ++C.
- **دليل النقل الرقمي:** فحص تفاضلي مؤقت داخل `rustHashBuffer` يقارن قيمة رست بقيمة ++C على **كل**
  بصمة ويُجهض عند أي اختلاف. شُغّل على b5 (٢.١٦ مليون مفتاح قصير) وعلى ustr02 (مفاتيح عربية وطويلة
  وفارغة) وعلى المجموعة 36/36: ولا اختلاف واحد. ثم أُزيل الفحص.
- **القياس المتبادل (خمس جولات متبادلة على b5):** ++C الصافي 823 مللي ثانية (815-852)، و++C مع تبديل
  الحلقة `USE_RUST_EVAL=1` 1087، وهذا البناء مع نص رست 1104-1194. أي أن **تبديل الحلقة وحده يكلّف
  نحو +26% على b5**، وهو أكبر من أثر شريحة النص كلها. يُقاس الأثر على الشجرة كاملة لا على b5 وحده.
- **بذرة البصمة ليست عشوائية:** `_alifHashSecret_` يُهيَّأ أصفارًا ولا شيء في الشجرة يبذره، فالبصمة دالة
  محتوى حتمية لا تعتمد على العنوان ولا على ASLR. هذا ما يجعل الدليل الرقمي ممكنًا، ويُسجَّل حتى لا
  يظنّ أحد أن اختلاف القيم بين تشغيلين عيب في النقل.
- **تشخيص الـ26% على b5 (ثلاثة أبنية، جولة واحدة لكل خلية، b5 وثلاثة برامج جزئية):**

  | البناء | إنشاء فقط | إدخال | بحث | b5 |
  |---|---|---|---|---|
  | ++C الصافي | 278 | 326 | 451 | 852 |
  | الحلقة المبدَّلة | 324 | 377 | 652 | 1078 |
  | الحلقة + نص رست | 313 | 384 | 654 | 1083 |

  أي أن **الحلقة وحدها** تكلّف +46 في الإنشاء و+51 في الإدخال و**+201 في البحث** و+226 في b5،
  وشريحة النص كلها تكلّف −11 و+7 و+2 و+5. الخلاصة: التراجع كله من مسار النداء في الحلقة المبدَّلة
  (‏`احضر` تُستدعى ٢.١٦ مليون مرة)، لا من النص. وجزء البحث وحده: 173 مللي ثانية في ++C مقابل 328 في
  الحلقة المبدَّلة (+89%).
- **مفكّك UTF-8 في رست:** `alifRustUStr_decodeUTF8` ينقل مسار النجاح من `unicode_decodeUTF8`:
  النص الفارغ، وبايت لاتيني واحد من الذاكرة، ومسار ASCII السريع، ثم فكّ إلى وحدات وبناء بأضيق نوع.
  و`alifUStr_decodeUTF8Stateful` صار غلافًا: `errors == nullptr` إلى رست، وأي مسار آخر إلى ++C
  (`..._StatefulCpp`) حتى يُنقل، فلا يتغيّر أي نداء قائم.
- **ثلاث عقبات كلّفت وقتًا، وكلها من فروق لم تظهر إلا بالتشغيل:**
  1. `alifUStr_new(len, 0)` يعطي النص الفارغ المدموج، فالكتابة فوقه تمحو الذاكرة. ++C ينشئ دائمًا
     بحد أدنى 127 ثم يوسّع، فالنقل يمرّر `max(127, maxChar)` مثله.
  2. حجم سالب (`size = -4`) يصل من مسار خطأ المحلل. ++C يتعامل معه بأسلوبه، والنقل يمرّره إليه
     كما هو بدل تحويله إلى `usize` (كان ذلك Segmentation fault فوريًا).
  3. حقل `maxChar` يُقارن أيضًا لا الطول وحده، لأن النوع يتحدّد منه.
- **الدليل:** فحص تفاضلي مؤقت داخل المفكّك يقارن الطول والنوع والحد الأقصى والبايتات و`consumed`
  مع ++C على **كل** نداء فكّ. شُغّل على المجموعة كاملة 36/36 وعلى الأمثلة: ولا اختلاف واحد. ثم أُزيل.
- **`tests/ustr04_utf8.alif`:** تشكيل عربي، ورباعي البايتات، ونص مختلط، ومئتا حرف، ومفتاح قاموس
  مركّب. الناتج مطابق بايتًا بين البناءين، والمجموعة 37/37.
- **القياس** (جولات متبادلة، مقابل ++C الصافي): b5 861 ← 1107 (+28.6%)، وb2 1390 ← 1147 (−17.5%).
  المفكّك ليس على المسار الساخن، فلم يغيّر الصورة؛ الفرق كله من حلقة التقييم كما في تشخيص b7/b8/b9.
- **فحص نص تفاضلي دائم:** `rust-port/eval/ustrcheck.sh` يبني مسار ++C ومسار رست، ويشغّل برامج
  النص (`ustr01`-`ustr04` وبرنامجًا مولَّدًا بنصوص طويلة ومختلطة) على البنائيْن، ويقارن الناتج بايتًا
  ببايت: سطر نجاح واحد، وفشل بصوت عالٍ عند أول اختلاف. مضاف إلى `scripts/commit-if-green.sh` بعد
  `layoutcheck.sh`، فكل التزام يمرّ به. وحتى يصل وصل `lib.rs` من العامل الرئيسي يضيفه الفحص مؤقتًا
  ويعيده كما كان في نهاية التشغيل، فلا يتغيّر الملف في الشجرة.
- **مدخلا الإنشاء في رست:** `alifUStr_fromStringAndSize` و`alifUStr_fromString` نُقلا (الطول من
  النص المنتهي بصفر، ورسالتا خطأ النظام بنصّهما الحرفي، ثم المفكّك). المرجع ++C محفوظ باسم
  `...Cpp`، والغلافان يختاران بالعلم `ALIF_RUST_USTR` كما في بقية الدوال. كل حرفي نص في الشجرة
  يمرّ من هنا، فالمجموعة كاملة (38/38) صارت تغطي المسار.
- **`tests/ustr05_literals.alif`:** حرفيات من كل نوع (فارغ، لاتيني، عربي، مشكول، ثلاثي، رباعي،
  مختلط، طويل) وأطوالها وتقطيعها ومفاتيح قاموس منها. الناتج مطابق بايتًا لبناء `alif-cpp` المرجعي.
- **فرق في أداة القياس لا في النقل:** نسخة `alif` المنقولة إلى `/tmp` تطبع سطرًا إضافيًا
  «لم يتم العثور على مكتبة المنصة المنفصلة» لأنها تفقد مسار مكتباتها. المرجع الصحيح للمقارنة هو
  `linuxBuild/build/alif-cpp` داخل الشجرة، لا نسخة منقولة خارجها.
- **المرجع دائمًا نسخة داخل الشجرة:** `linuxBuild/build/alif-cpp` أو بناء ++C في مكانه. نسخة `alif`
  منقولة إلى `/tmp` ليست مرجعًا: تفقد مسار مكتباتها فتطبع سطرًا إضافيًا وتغيّر الأرقام.
- **حدّ `fromFormat`: لا يُنقل، والسبب بنيوي لا تفصيلي.** `alifUStr_fromFormat(const char*, ...)`
  و`alifUStr_fromFormatV(const char*, va_list)` مدخلان متغيّرا الوسائط، ومحرّك التنسيق كله يقرأ
  `va_arg` من `va_list*` (`uStr_fromFormatArg` عند 1715، وفيها ١٢ قراءة `va_arg`). لا رست المستقرة
  تعرّف دوال C متغيّرة الوسائط ولا تقرأ `va_list`، فأي «نقل» هنا يكون غلافًا يعيد النداء إلى ++C
  بلا فائدة. الخيار الوحيد الحقيقي: إضافة مدخل غير متغيّر يأخذ مصفوفة وسائط، يجمع فيه ++C الوسائط
  ثم يمرّرها إلى محرّك منقول. هذا تغيير في واجهة التنسيق وقرار المالك، لا شيء أفعله من جهتي.

## عقد محرّك التنسيق: الحدّ بين ++C ورست (٢٧ ديسمبر)

المدخل المتغيّر الوسائط يبقى في ++C دائمًا، لأن رست لا تعرّف دوال C متغيّرة ولا تقرأ `va_list`.
لكن **قراءة الوسائط تحتاج معرفة أنواعها، والنوع تحدّده مواصفة التنسيق لا المستدعي**، فمن يقرأ
`va_arg` لا بد أن يكون من قرأ المواصفة. لذلك الحدّ الطبيعي ليس «++C يجمع ورست تنسّق» كما بدا أولًا،
بل:

- **++C (يبقى):** `alifUStr_fromFormat`/`fromFormatV`، وتقطيع نص التنسيق، وقراءة الأعلام والعرض
  والدقة (بما فيها `*` التي تقرأ عرضًا من الوسائط)، وقراءة الوسيط الواحد بالنوع الذي تحدّده
  المواصفة. أي أن `uStr_fromFormatArg` تبقى في ++C.
- **رست (ينتقل):** كل تحويل بعد قراءة الوسيط: تحويل الأعداد إلى نص في أي أساس، والحشو والضبط
  والعلامة، وتحويل الأعداد الحقيقية، والنصوص العريضة، والمحارف، والنسبة المئوية، ثم الكتابة في
  المخزن مع إدارة النوع (1/2/4 بايت) والتوسيع.

**العقد بينهما** دالة واحدة في رست لكل تحويل، تستقبل ما قرأه ++C:

```
struct AlifFormatSpec {        /* كل ما تقرأه المواصفة قبل الوسيط */
    int conversion;            /* 'd','u','x','X','o','c','s','U','A','S','R','p','%' ... */
    int flags;                 /* F_LJUST | F_ZERO | F_ALT كما في ++C */
    long long width;           /* -1 يعني بلا عرض */
    long long precision;       /* -1 يعني بلا دقة */
};
```
والوسيط يصل في اتحاد واحد مع نوعه:
```
struct AlifFormatValue {
    int type;                  /* ALIF_FMT_INT / LONG / LONGLONG / SIZE / PTRDIFF / INTMAX /
                                  DOUBLE / STR / WSTR / OBJ / PTR */
    union { long long i; unsigned long long u; double d; const void* p; void* o; } value;
};
```
والمدخل في رست:
```
int alifRustUStr_formatOne(void* writer, const AlifFormatSpec* spec, const AlifFormatValue* value);
```
يعيد 0 أو -1. المخزن `AlifUStrWriter` يبقى في ++C (هو ملك الكائن النصي)، ورست يكتب فيه عبر
دوال جسر ضيقة: `writeCharInline`، `prepare(len, maxChar)`، `writeStr`، `writeUTF8`، `writeWideChar`.
هكذا لا يعرف رست تخطيط المخزن، ولا يعبر الجسر لكل بايت.

**لماذا هذا التقسيم:** أي تقسيم آخر يجبر ++C على تقليد قراءة `va_arg` في مكان آخر، أو يجبر رست
على معرفة نوع لم يُعلَن لها. وهذا التقسيم يجعل كل تحويل قابلًا للاختبار وحده بمقارنة ناتجه بناتج
`uStr_fromFormatArg` على نفس المواصفة والقيمة.
- **جدول التنسيق (بوابة `fromFormat`):** `rust-port/eval/formatcases.cpp` ينادي `alifUStr_fromFormat`
  على ٣١ حالة (كل تحويل، والأعلام، والعرض والدقة، و`*`، والسالب، والـ`%%`، ونصّان في مواصفة واحدة)،
  ويطبع لكل حالة الطول والنوع والحد الأقصى والوحدات بالنظام السادس عشر. المرجع محفوظ في
  `formatcases.expected`، و`formatcases.sh` يبنيه ويقارن. عمود رست يُضاف إلى نفس الملف حين يُكتب
  المحرّك، فتصير المقارنة بايتًا ببايت على نفس الجدول.
- **عيب جديد (١٥):** `%5c` يُنهي البرنامج بانهيار في ++C، ومُعيده `defects/d10_format_width_char.cpp`
  لأنه لا يُعبَّر عنه من مستوى ألف (التنسيق ليس معاملًا في اللغة). سُجّل في `عيوب-الـ-C++-الأصلية.md`
  وأُخرج من الجدول حتى لا يُسقِط البوابة، والنقل سيكرّره حين يصل إلى مسار التنسيق.
- **ملاحظة عن نوع الناتج:** كل نواتج `alifUStr_fromFormat` تخرج بنوع ٢ بايت وحد أقصى 65535، لأن
  `uStr_fromFormat` يزيد `minLength` بمقدار 100 ويضع `overAllocate`، فيبدأ المخزن واسعًا. هذا جزء من
  السلوك المطلوب تقليده لا تفصيل عرض.
- **محرّك التنسيق في رست — الشريحة الأولى (الأعداد):** `alifRustUStr_formatOne` يستقبل ما قرأه ++C
  (`AlifFormatSpec` + `AlifFormatValue`) ويحوّل d وi وu وo وx وX بكل أعلام ++C، ويكتب الناتج كاملًا
  بنداء جسر واحد (`alifRustC_writerWriteUnits`). و`formatcases.cpp` صار يقارن في نفس التشغيل: كل حالة
  تُنسَّق بمحرّك ++C وبمحرّك رست ويُقارن الناتج نصًّا. **٢٢/٢٢ متطابقة**، و`formatcases.sh` في البوابة.
- **سلوكان في ++C خالفا المعيار، فقُلِّدا ولم يُصلَحا:** `%#x` يعطي `ff` لا `0xff` (العلم # لا يُطبَّق
  في هذا المسار)، و`%.0d` مع الصفر يعطي `0` لا الفراغ. النقل يكرّرهما حرفيًا لأن بوابة التطابق تشترط
  سلوكًا واحدًا من البنائيين، وأي إصلاح قرار لغة لا قرار نقل.
- **حيلة بناء لازمة للجدول:** حزمة eval تحمل مدخل الحلقة، فيكفي الجدولَ رمزُ `alifEval_evalFrameDefault_cpp`
  موجودًا (سطر واحد يعيد nullptr) مع `--allow-multiple-definition`، وإلا لم يُربط.
* **Release-body numbers are only reproducible on the machine that measured them.** Checked at
  midnight on the same box: the *previous* artifact - the one the body says is b1 0.81 and b5 1.07 -
  measures **b1 0.743 and b5 1.103** against a reference built from the same commit here. The ratio
  itself moves with the machine (the C++ reference runs 1106 ms on b1 here against 590 ms when the
  body was written), so a local ratio cannot be compared with a published one.
  What is comparable is artifact against artifact on one box: the string port's artifact measures
  **b1 1.002, b5 1.035** against the previous one, ten rounds alternating. So the honest statement
  about the string port is "b5 about 3.5% slower, everything else level", and the body's absolute
  numbers can only be refreshed by a measurement on the publishing environment - which means in CI,
  not on a worker's box.
- **تحويلات النص في المحرّك:** `%s` (نص C ب UTF-8) و`%U` (كائن نص) و`%c` نُقلت إلى نفس
  `alifRustUStr_formatOne`: الدقة تحدّ عدد المحارف، والعرض حشو مسافات، و`%c` يرفض العرض والدقة كما
  يرفضهما ++C. والحالة الشائعة `%U` بلا عرض ولا دقة تمرّ بنداء جسر واحد يكتب الكائن كما هو
  (`alifRustC_writerWriteStr`) بدل نسخ وحداته. **٢٩/٢٩ حالة متطابقة** في `formatcases.sh`.
- **درس في البوابة نفسها:** أول تشغيل للجدول أعطى «٢٢/٢٢ متطابقة» وهو **دليل دائري**، لأن كائن
  `UStrObject.o` في `build/obj` كان مبنائيًّا بالعلم فعمود «++C» كان يمرّ برست. الآن `formatcases.sh`
  يبني كائن المرجع بنفسه بلا علم ويستبعد كائن الشجرة من الربط، فلا يمكن أن يحدث ذلك مرة أخرى.
- **عبور واحد لكل تحويل (تصميم جاهز، غير موصول):** `alifRustUStr_formatTo(out, cap, spec, value)` يكتب
  التحويل في مخزن يستدعيه ++C ويعيد طوله، و++C يكتب الوحدات في المخزن النصي بنفسه. أي عبور جسر واحد
  بدل عبورين (`formatOne` صار غلافًا حول `formatTo` للبوابة). القياس (خمس جولات متبادلة، مرجع ++C
  خالص): b1 664 ← 672 (+1.2%)، b5 1073 ← 1059 (−1.3%). أي تكافؤ داخل ضجيج الجولات، ولم يُوصَل في
  المسار الحيّ بعد لأن الشرط هو ألا يزيد شيء على b1 أو b5.
- **`ustrcheck.sh` صار شرطيًا:** لا يعمل إلا إذا تغيّر شيء تحت `rust-port/eval/src` أو
  `rust-port/eval/ustr_bridges.cpp` أو `ustr_switch.cpp` أو `source/AlifCore/Objects/UStrObject.cpp`
  (مع `USTRCHECK_FORCE=1` للإجبار). السبب: دقيقتان على كل التزام في الشجرة تجعل الناس تلتف على البوابة.
- **قاعدة القياس في هذا المستودع (بعد ثلاث حالات من نفس الغلطة):** **لا يُحتسب أي قياس حتى يُثبت أن
  البنائين مختلفان فعلًا**، ببصمة على رمز في الملف التنفيذي أو بسلوك متعمَّد يظهر في أحدهما ولا يظهر
  في الآخر. القياس الذي يكون فيه الجانبان يعملان الكود نفسه ليس قياسًا، بل ضجيج يُقرأ تقدّمًا. الحالات
  الثلاث: «٢٢/٢٢ متطابقة» وعمود ++C يمرّ برست، و«الموصول مقابل غير الموصول» والبناءان غير موصولين،
  وقياس سابق مقابل بناء الحلقة حسب تقدّمًا وهو تراجع.
- **الحالة الرابعة، وهي الأسوأ لأنها كانت بوابة لا قياسًا:** جدول التنسيق نفسه. كان يبني المواصفة
  بيده بقيم رست (F_ZERO=2، F_ALT=4) وينادي المحرّكين بها، فكان يقارن المحرّك بالمحرّك لا الوصل
  بالوصل. مرّ من تحته عيبان حيّان — `%x/%X/%o/%u` تطبع صفرًا لأن الحرف كان ثابتًا `'d'`، و`%05d`
  يحشو مسافات لأن ++C يرقّم الأعلام 1/2/4/8/16 — ومرّ العيبان من ٢٣٠/٢٣٠ اختبارًا أيضًا. **القاعدة
  تُوسَّع إذن: قبل أن تُصدَّق أي مقارنة، أثبت أنها تستطيع أن تفشل.** لكل بوابة: أعد العيب الذي
  تحرسه عن قصد مرة واحدة، وأثبت أن البوابة تسقط. أُثبت ذلك هنا بإرجاع `'d'` الثابت فسقطت الحالات
  ٥٩ و٦٣ و٧٦ و٧٧. البوابة التي لا تُسقط نفسها ليست بوابة.
- **حدّ `fromFormat` عمليًا:** المحرّك في رست مكتمل ومبوَّب (٢٩/٢٩) لكنه **غير موصول**، ووصله لا يحذف
  كود ++C بعد: قراءة المواصفة و`va_arg` تبقى في ++C. يُوصل في الالتزام الذي يحذف المنسّق ++C نفسه،
  ومعه قياس b1-b9 كامل.
- **`%S` و`%p` في المحرّك:** `%S` يمرّ بـ`alifObject_str` ثم نفس مسار النص، و`%p` يقلّد ++C حرفيًا:
  سداسي عشري صغير بلا أصفار بادئة، وبادئة `0x` دائمًا، و**بلا عرض ولا حشو** (++C يكتبه بـ
  `writeASCIIString` مباشرة). والعنوان الصفري يعطي `0x(nil)` لا `0x0`، لأن glibc يطبع `(nil)` ثم
  ++C يضيف `0x` أمامها. **٣٣/٣٣ حالة متطابقة**.
- **`%R` مؤجّل، والسبب في المُشغّل لا في المنتج:** `alifObject_repr` تنادي `_alifThread_get()` ثم
  `_alif_enterRecursiveCallThread(thread, ...)`؛ وفي برنامج تحقق مستقل بلا خيط مرتبط يعود المؤشر
  فارغًا فينهار. ليس عيبًا في ++C — البرنامج الحقيقي يربط خيطًا. فحتى يصير للمُشغّل خيط، يبقى `%R`
  في ++C. (كنت أظنّه عيبًا رابعًا، والتشخيص أثبت أنه أداة.)
- **`%V` و`%ls` في المحرّك:** `%V` يأخذ وسيطين (كائن قد يكون فارغًا ونص C) ويفضّل الكائن كما يفعل ++C،
  و`%ls` نص عريض (wchar_t عرضه ٤ بايت على لينكس) بنفس قواعد العرض والدقة. **٣٧/٣٧ حالة متطابقة**.
- **`%A` غير موجود أصلًا:** فرعه معلَّق في `uStr_fromFormatArg`، فلا شيء يُنقل.
- **توسيع الجدول إلى ٤٨ حالة كشف ثلاثة فروق حقيقية كانت مخفية** (وهذا هو سبب توسيع البوابة لا مجرد
  زيادة عدد):
  1. **`F_ZERO` يلغي الدقة في ++C:** `%08.3d` مع 7 يعطي `00000007` لا `     007`. ++C يجعل
     `precision = width - sign` حين يكون `F_ZERO`، فيصير الحشو أصفارًا حتى العرض. النقل يقلّده.
  2. **الدقة على نص UTF-8 بعدد البايتات لا المحارف:** `%10.3s` مع «مرحبا» يعطي `م` واحدة لا ثلاث
     محارف. النقل يحدّ البايتات أولًا.
  3. **الذيل المقطوع يُسقط ولا يُخطئ:** حين تقطع الدقة منتصف محرف، ++C يُسقط البايتات الناقصة ويكمل
     بدل أن يرفض. النقل يفعل ذلك، وأي بايت غير صالح في الوسط يبقى خطأً.
- **`%A` غير موجود أصلًا** (فرعه معلَّق في ++C)، و**`%R` مؤجّل** لغياب خيط في مُشغّل التحقق.
- **تمرين ما قبل الوصل:** وُصلت الأعداد مؤقتًا (`formatTo` + كتابة ++C) وشُغّلت المجموعة كاملة:
  **٢٢٨/٢٢٨ ناجحة**، أي أن المحرّك ينتج نفس الناتج في كل رسائل الخطأ والتنسيق التي تمرّ بها الشجرة.
  ثم أُزيل الوصل. هذا يجعل التزام الوصل القادم منخفض الخطر: الفرق المتوقع أن يكون في السرعة فقط.
- **بوابة ما قبل الوصل — قاعدة لكل المسارات (٢٨ ديسمبر):** قبل أي التزام يُدخل مكوّنًا منقولًا في
  المسار الحيّ: **وصّله مؤقتًا، شغّل المجموعة كاملة، ثم أزِل الوصل**، ولا تكتفِ بجدول حالات مختارة.
  الحالات المختارة تُثبت ما فكّرت فيه؛ المجموعة تُثبت ما لم تفكّر فيه. ثم الالتزام الحقيقي يصير
  شكليًا من جهة السلوك، ويبقى فيه قرار السرعة وحده. تنطبق على مسار النص ومسار الوقت التشغيلي
  ومسار نموذج الكائنات سواء.
- **`%R` غير قابل للتحقق اليوم، ولذلك لم يُنقل:** وصّلته مؤقتًا بفحص تفاضلي داخل المفسّر (مقارنة
  حرفية مع مخرج ++C) وشغّلت المجموعة ٢٢٨/٢٢٨، ثم وضعت أثرًا مؤقتًا في الفرع لأعرف إن كان يُستدعى
  أصلًا: **لم يُستدعَ ولا مرة**، لا في المجموعة ولا في عشرة برامج خطأ جرّبتها (نداء غير قابل للنداء،
  صفة غير موجودة، حرفيات عددية مشوّهة، استثناءات، تتبع عكسي). أي أن الفرع الوحيد الذي يستعمله
  (`AlifAST.cpp:863`) غير قابل للوصول من مستوى اللغة في هذه الشجرة.
  فالقاعدة تُطبَّق: **لا يُنقل ما لا يمكن إثباته**. أُزيل كود رست لـ`%R` وأُزيل الوصل، ويبقى `%R` في
  ++C حتى يوجد مُشغّل يوقظه (اختبار وحدة على `alifErr_format` نفسها مثلًا).

* **Symbol checks happen before the strip, or not at all.** The published artifact has zero
  symbols: `nm` on the downloaded binary returns nothing, so "is the Rust path in what ships" cannot
  be answered from the artifact. The workflow proves it from `linuxBuild/build/alif` before
  `strip`, the same way it proves the Rust CLI is there, and the size delta between two artifacts is
  not proof of anything on its own.

* **The tp_new slot has nothing to bind: measured, twice, two ways.** A hook installed from a
  static initialiser and called by the interpreter after it sets up each static type fires
  (probed: كائن, نوع, مصفوفة_ثمانية come past), but **no type's `new_` ever equals
  `alifType_genericNew_cpp`** - each static type carries its own tp_new, and a heap type inherits
  its base's slot rather than the default. So `alifType_genericNew` is a default the slot machinery
  rarely stores, and binding it by pointer comparison binds nothing.
  Two dead ends recorded so the next attempt does not repeat them: `alifType_ready` is not called
  for static types (their slots are set in the initialisers), and the startup hook sees only types
  that already have their own tp_new. The remaining route is different in kind: make the Rust
  `type_call` call the Rust `genericNew` directly when the slot still points at the C++ one (one
  comparison per call), or take over `alifType_ready`'s slot assignment itself. Neither is done.

* **Three dead ends in one place: our model of static type initialisation is wrong.** Collected
  here so the next attempt starts from the measurements instead of the assumption.

  What we expected: `alifType_ready` fills a type's slots, so wrapping it and rebinding
  `new_`/`call` there would move the Rust functions into the live slots; and if that missed the
  static types, a hook called by the interpreter after each `alifStaticType_initBuiltin` would
  catch them.

  What we measured, in order:
  1. A wrapper on `alifType_ready` that printed whenever the type type came past printed **nothing**:
     static types never reach ready, their slots come from their initialisers.
  2. `alifStaticType_initBuiltin` **does** fire for every static type (probed: كائن, نوع,
     مصفوفة_ثمانية), and a hook called from `alifTypes_initTypes` after it fires too - so the
     startup path is reachable. `type_call` was bound successfully this way and is live.
  3. But **no type's `new_` equals `alifType_genericNew_cpp`**: each static type carries its own
     tp_new, and a heap type inherits its base's slot. `alifType_genericNew` is a default the slot
     machinery rarely stores, so a rebind guarded on that comparison binds nothing. Probed twice,
     with the hook on the static path and on the ready path.

  What that tells us: slots are not "filled by ready and then left alone". For a static type they
  are set in the initialiser before any of our code runs; for a heap type they are copied from the
  base during ready; and the default `genericNew` appears in neither. So a binding strategy has to
  target the slot's *current* value per type (whatever it is) rather than a single expected
  default - or take over the assignment itself. Neither is done, and neither should be attempted
  without deciding that first.

## clear_slots: a caller in the same object defeats the rename

`clear_slots` (TypeObject.cpp:782) is called from `subtype_dealloc`, which lives in the same
object, so `objcopy --redefine-sym clear_slots=clear_slots_cpp` rewrote that internal reference
too and the C++ copy kept running: the port linked, all 228 tests passed, and the Rust function
was never entered. Found with an env-gated `eprintln` inside the Rust body - zero lines printed
until the call site was redirected.

The fix is the pattern `ported.txt` now carries as `override:<name>`: the C++ call site goes
through a weak forwarder, and `types_switch.cpp` defines the same name strongly, so the linker
picks the Rust one; without `USE_RUST_TYPES=1` the weak definition is the C++ path.

```cpp
__attribute__((weak)) void clear_slots_port(AlifTypeObject* t, AlifObject* s) { clear_slots(t, s); }
```

`check-port-symbols.sh` proves an `override:` entry is live by disassembling it and requiring a
jump into `alifRustTypes_<name>` - a rename check would pass on the dead version. It also had to
be taught the mangled name: `objdump --disassemble=` does not demangle.

The path was never covered by a test: no test in the tree used `__slots__`, so `clear_slots` had
never run under either implementation. `tests/conf186_slots.alif` now covers it (base with
`__slots__`, subclass, instance deleted), and the Rust body is entered with n=1 for that base.

A housekeeping trap in this workspace: the checkout carries the exec bit on files the repository
has as 644, so `git add -A` stages 663 mode changes and buries the real diff. Stage explicit paths
(the repository now sets `core.fileMode false`), and read `git show --stat` before pushing.

## subtype_dealloc: what it needs, and the one obstacle

Read in full (TypeObject.cpp:817-936). Two branches: a short one for objects that are not GC
tracked, and the GC branch, which is where the work is.

Bridges it needs: `alifObject_callFinalizerFromDealloc`, `alifObject_clearWeakRefs`,
`_alifObject_computedDictPointer`, `alifObject_gcUnTrack`/`gcTrack`, `_alif_decRefType`, plus slot
reads for `del`, `finalize`, `weakListOffset`, `dictOffset` and the flag words (offsets, checked in
layoutcheck first).

The obstacle: `ALIF_TRASHCAN_BEGIN`/`ALIF_TRASHCAN_END` are macros that declare locals in the
calling frame and use `goto endlabel` to leave the function. A Rust function cannot open a
trashcan in C++'s frame, so the GC branch cannot be ported as written without either exposing the
trashcan as a begin/end function pair with an explicit handle, or keeping that branch in C++ and
porting only the non-GC branch (which would leave the hot path unported and the gain at zero).

So the next slice is not subtype_dealloc, and not the subtype check either: `typeIsSubType_baseChain`
and `isSubType_withMro` are already Rust (`isSubTypeWithMro`/`baseChain` in the crate), so that
ground is taken. subtype_dealloc waits for a decision on the trashcan, and the next slice has to be
picked from what is genuinely still C++ in that object.

Also: the weak forwarders are GCC/Clang only. MSVC has no weak attribute and the switch is not
built for it, so both forwarders go through `ALIF_PORT_WEAK`, which is empty on `_MSC_VER`. Without
that guard the Windows job fails on the attribute alone - it did, on c72f2c91.

## What is actually still C++ in TypeObject.cpp

181 function definitions in that object, 175 of them still C++ only (the three the switch owns, plus
clear_slots and type_repr, are the ported ones). The largest, by the size of the body:

| lines | line | name |
|---|---|---|
| 360 | 2494 | `alifType_fromMetaclass` |
| 171 | 3558 | `inherit_slots` |
| 118 | 829 | `subtype_dealloc` |
| 73 | 3051 | `_alifType_getAttroImpl` |
| 72 | 4758 | `update_oneSlot` |
| 65 | 3243 | `object_new` |
| 65 | 1220 | `mro_implementationUnlocked` |
| 60 | 4073 | `type_ready` |
| 60 | 3483 | `inherit_special` |

Order of value, not of size: the attribute walk (`_alifType_lookupRef`, `findName_inMro`,
`_alifType_getAttroImpl`) is on every attribute access and is the only hot ground left in this
object that is not a dealloc path. Class creation (`alifType_fromMetaclass`, `best_base`,
`mro_implementationUnlocked`, `type_ready`) is startup and import only. `object_new` is allocation
and pairs with the alloc chain that already measured worse as a single function.

Whatever comes next, it goes as a chain: one function of a hot chain has measured worse every time
it was tried here (see the allocNoTrack entries).

## The attribute chain: what the measurements say before any code

Two benchmarks, same box, medians of five alternating runs (b11 is two million reads of one
attribute on a one-field instance; the local variant is the same loop reading a local):

| loop | Rust | C++ | ratio |
|---|---|---|---|
| local variable | 125 ms | 102 ms | 1.224 |
| attribute read | 207 ms | 184 ms | 1.126 |

The cost of the attribute read itself is the difference between the two rows, and it is 82 ms in
both binaries. So the lookup is at parity; the whole gap is per-iteration overhead in the Rust
eval loop, about 11 ns per iteration. Porting `_alifType_lookupRef` and `findName_inMro` on their
own would therefore buy nothing, which is the same lesson as allocNoTrack in a different place.

The plan, in the order the evidence puts it:

1. Port the lookup chain as one piece - cache probe, `findName_inMro`, and the LOAD_ATTR arm that
   calls them - because the chain is what a port can own, not because it is where the time is.
2. Keep the hot path inline by mirroring the cache entry in Rust rather than bridging it: add
   `TypeCacheEntry` (version, sequence, name, value) and the `versionTag` offset to layoutcheck,
   then probe with `core::sync::atomic` on those addresses. Worth noting the seqlock is not inlined
   today - `_alifSeqLock_beginRead`/`endRead` are out-of-line functions in Lock.cpp, two calls per
   lookup - so doing the protocol inline in Rust removes two calls rather than adding any.
3. Then measure. If b11 is still above the C++ number, the remaining gap is the loop itself, and the
   first suspect is the `(*frame).instrPtr = nextInstr` store the Rust loop makes on every opcode
   where the C++ keeps the instruction pointer in a register. That change touches tracebacks, so it
   goes last, behind the full suite and the traceback outputs.

Gate for the slice: b11 at or below the C++ median, plus run-tests, layoutcheck, symbols, coverage.
b11 is now part of the release benchmark set - six benchmarks never noticed a 15% regression on
attribute reads, so the set was the problem as much as the path.

## The loop overhead is not the instrPtr store

Question asked: is the `(*frame).instrPtr = nextInstr` store per opcode the ~1.3 ns the Rust loop
costs over the C++ one? Measured, not fixed.

Stable numbers first, twenty million iterations, five alternating rounds, medians (short runs on
this box are too noisy to say anything: the same 2M loop moved between 1.02 and 1.24 across two
measurements):

| loop | Rust | C++ | ratio |
|---|---|---|---|
| `لكل … : مرر` | 525 ms | 441 ms | 1.189 |
| `ج = ج + 1` | 1068 ms | 952 ms | 1.122 |
| read a local | 1057 ms | 956 ms | 1.105 |

Three opcodes cost 84 ms over C++, five cost about 110 ms: roughly 1.2 to 1.4 ns per executed
opcode, about four cycles.

The store, measured by doubling it: every arm that writes `instrPtr` now also did a
`write_volatile` of the same value, which the compiler cannot fold away. Result: empty loop 531 ms
against 525 ms, local loop 1057 ms against 1057 ms. One extra store per opcode costs about
0.1 ns. So the existing store is not the cost, and the traceback-touching change that would have
removed it is not worth making.

Also measured, and worth recording: removing all 76 write-backs makes the binary abort
immediately, because a frame that returns or unwinds reads its own `instrPtr` to resume. That is
why the experiment has to be a doubled store rather than a removed one.

Where the 1.3 ns actually is: not answered yet. The next thing to measure is the dispatch itself -
the C++ uses a computed goto per opcode, the Rust a `match` on the opcode byte - and that needs
either assembly reading or a variant that fuses the two hottest arms, not another guess.

## The dispatch: a jump table on both sides, and the bounds check is free

Generated code, the two loops side by side, same opcode path.

C++ (`alifEval_evalFrameDefault_cpp`, computed goto):
```
movslq 0x0(%r13,%rax,4),%rax
add    %r13,%rax
notrack jmp *%rax
```

Rust (`evalLoop::runInner::<false,false,false>`, `match` on the opcode byte):
```
cmp    $0xd4,%r15b
ja     <slow path>
mov    %r12d,%ebp
shr    $0x8,%ebp
movslq 0x0(%r13,%r15,4),%rax
add    %r13,%rax
jmp    *%rax
```

So the match does compile to a jump table, not a comparison chain, and there is exactly one
structural difference: a range check the C++ does not pay. Measured by telling LLVM the opcode is
in range (`core::hint::assert_unchecked`), which removes the `cmp`/`ja` from the generated code:
empty loop 525 ms against 525 before, local loop 1055 against 1057. Nothing.

Two hypotheses now dead by measurement, both of which looked obvious from the source: the
`instrPtr` store (0.1 ns per opcode when doubled) and the dispatch bounds check (0). The remaining
~1.3 ns per opcode is inside the arms themselves - the stack-ref handling and the refcount work
each arm does - not in the dispatch. That is where the port's case already rests, and chasing the
dispatch further is chasing nothing.

## The lookup chain: bridge inventory, written before the code

`_alifType_lookupRef` (TypeObject.cpp:2997) is exported and called from other objects, so the plain
rename works for those callers. It is also called from `_alifType_getAttroImpl` in the same object,
so that one call site has to go through the `override:` forwarder or it will keep reaching the C++
copy - the clear_slots trap again, in a function that has both kinds of caller.

Layout is already checked (26/26): `TypeCacheEntry` 24 bytes, version 0, sequence 4, name 8,
value 16, and `AlifTypeObject::versionTag` at 384. `lookup_tpMro` is literally `type->mro`, so the
MRO offset 352 covers it; `lookup_tpDict` needs its offset added to the same check.

Bridges, all thin, none of them a hot inner loop:

| bridge | C++ | notes |
|---|---|---|
| `typeCache()` | `get_typeCache()` | the table base |
| `interp()` | `_alifInterpreter_get()` | for the version tag |
| `tryIncRef(o)` | `alif_tryIncRef` | static inline today; becomes a call |
| `beginTypeLock()` / `endTypeLock()` | `BEGIN_TYPE_LOCK` / `END_TYPE_LOCK` | critical section macros |
| `assignVersionTag(interp, type)` | `assign_versionTag` | static |
| `updateCache(entry, name, version, res)` | `updateCache_gilDisabled` | static |
| `hashFast(name)` | `alifObject_hashFast` | static inline today; becomes a call |
| `typeReady(type)` | `alifType_ready` | |
| `dictGetItemRefKnownHash(dict, name, hash, out)` | `alifDict_getItemRefKnownHash` | |
| `isReadying(type)` | `is_readying` | static inline |
| `cacheableName(name)` | `MCACHE_CACHEABLE_NAME` | macro |
| `yieldNow()` | `alif_yield` | the seqlock spin |

The seqlock itself goes inline in Rust, which is where the win is: `_alifSeqLock_beginRead` and
`_alifSeqLock_endRead` are out-of-line functions in Lock.cpp today, two calls per lookup, and the
protocol is a load, a spin while the sequence is odd, and a fence plus compare at the end.

Against that, `tryIncRef` and `hashFast` are inlined today and become calls. If b11 comes out worse
after the first stage, the answer is to inline those two the same way - the refcount is an atomic on
a layout-checked field - rather than to bridge them.

## The lookup chain, built and measured: parity, so it stayed off main

Branch `dalida/types-lookup` (05aaf42b) has the whole chain: the cache probe in Rust with the
seqlock inline, the miss path (type lock, MRO walk, version tag, cache update) left in C++ behind
one bridge, and `_alifType_lookupRef` reached by both mechanisms at once - the link-time rename for
callers in other objects and the `override:` forwarder for the five call sites inside
TypeObject.cpp. Gated while it was there: symbols 7/0, run-tests 230/230, layoutcheck 26/26.

Twenty million iterations, seven alternating rounds, medians:

| | Rust | C++ | ratio |
|---|---|---|---|
| attribute read | 1881 ms | 1774 ms | 1.060 |
| read a local | 1056 ms | 945 ms | 1.116 |

The attribute cost above a local read, which is the only number that isolates the lookup: 825 ms
Rust, 828 ms C++. At parity before the port and at parity after it. The gate is b11 at or below the
C++, so the slice stayed off main. What it does buy is a checked `TypeCacheEntry`/`versionTag`
layout, which is on main, and a measured answer that the attribute path cannot pay for itself.

The lesson for the next hot-path candidate: measure the delta against a loop with the same opcode
count before writing the port, not after. This one was measurable in an hour and was known to be at
parity before the first line was written.

Housekeeping trap that cost two build cycles here: `bash rust-port/build.sh | grep '^error'`
reports zero errors when the script exits 1 early, because the failure prints as a compiler message
rather than a line starting with "error". Read the exit status, not the grep.

## The gate rule, refined

A slice must not increase the isolated cost of the path it touches, and the whole benchmark must
not regress beyond noise.

Why not "b11 at or below the C++ number": b11 as a whole is dominated by the eval loop's ~1.3 ns per
opcode, which predates every TypeObject slice and which no port in that object can move. Gating on
the whole number would have blocked every correct piece of work in that area forever, and the first
one it would have blocked was a port that left the attribute path at parity (825 ms against 828 ms
for the attribute cost above a local read).

This is a refinement, not a waiver: the isolated number still has to hold, and the whole number
still has to stay within noise. A slice that makes its own path slower is rejected whatever else it
does - that was the allocNoTrack rule and it has not changed.

One more build trap, met twice tonight: after a `git checkout` or a merge, cargo can decide the
types crate is already up to date and leave `libalif_types.a` from the previous tree - the link
then fails with the new symbols undefined, or worse, succeeds against the old ones. `touch
rust-port/types/src/*.rs` before building after any branch switch, and check the archive with
`nm ... | grep <symbol>` when a symbol the source exports is reported missing.

## Refcount traffic per opcode: it matches, so the 1.3 ns is not refcounts

Counted in the source, arm against arm, for the opcodes of the local-read loop:

| opcode | C++ | Rust |
|---|---|---|
| LOAD_FAST | 1 incref (`alifStackRef_dup`) | 1 incref (`stackRefDup`) |
| STORE_FAST | 1 close of the old slot (`ALIFSTACKREF_XCLOSE`) | 1 close of the old slot, plus `boxSlot` when the value is an immediate |
| BINARY_OP | number-slot path | same path, bridged |
| FOR_ITER | range fast path | range fast path, no calls, no refcounts |
| JUMP_BACKWARD | none | none |

The one place Rust looked like it could be doing extra work is `boxSlot` on STORE_FAST, which boxes
an immediate into an object the slot owns where the C++ stores the bits. Measured directly: a loop
storing a small int every iteration is 1.169 of C++, a loop storing a value that grows to twenty
million is 1.167. If boxing were the cost, the second would be far worse. It is not.

So the count matches, and by the rule we set that is the end of the chase: the remaining ~1.3 ns per
opcode is in the plumbing every opcode shares, not in what the arms do with references.

## Open question: the ~1.3 ns per opcode

Status: open, and parked on purpose. Three hypotheses were tested and falsified in one night - the
`instrPtr` store (0.1 ns when doubled), the dispatch bounds check (zero, with the assembly to prove
the check was gone), and refcount traffic (the count matches, and boxing an immediate on STORE_FAST
shows no difference between storing a small int and storing twenty million).

What is left is the plumbing every opcode shares. The next step is not another hypothesis: it is a
real profile. `perf record` both binaries on the same workload, `perf report` with samples per
symbol and per instruction, and compare where the samples land for the same opcode. That needs a
machine with perf and daylight, not intuition at 3am.

Do not change the Rust loop to fit a theory before that profile exists. The loop is correct, it is
1.2-1.4 ns per opcode behind, and every attempt to explain that from the source has been wrong so
far.

## The class-creation block: plan for the next slice

Order: `inherit_special` (60 lines, TypeObject.cpp:3505), then `inherit_slots` (171), then
`type_ready` (60) and `alifType_fromMetaclass` (360). Smallest first, and each one gated on its own
so a failure never takes the block down with it.

All four are static and called from inside the same object, so each needs the `override:` forwarder
rather than a plain rename - the clear_slots trap.

`inherit_special` needs, in this order: layout constants for `traverse`, `weakListOffset`,
`dictOffset` (flags 176, basicSize 48, itemSize 56 are already checked), the flag bits it sets
(`ALIF_TPFLAGS_BASE_EXC_SUBCLASS`, `TYPE_SUBCLASS`, `LONG_SUBCLASS`, `BYTES_SUBCLASS`, and the rest
of that ladder), and bridges for the global type addresses it compares against
(`_alifExcBaseException_`, `_alifTypeType_`, `_alifLongType_`, `_alifBytesType_`, `_alifUStrType_`,
and the tail of the ladder). The subtype test itself is already Rust (`isSubTypeWithMro`), so the
body is flag arithmetic and slot copies once the constants exist.

None of it can move a benchmark: it runs when a class is created, not when one is used. That is the
point - it is the largest safe C++ deletion left in the file, and the goal is removing C++, not
only removing slow C++.
- **الوصل: منسّق ++C خارج المسار، والمحرّك في مكانه (٢٨ ديسمبر).** فروع `uStr_fromFormatArg` صارت:
  `#if defined(ALIF_RUST_USTR) && !defined(ALIF_NO_RUST_FORMAT)` → رست، و`#else` → كود ++C كما هو.
  فبناء ++C المرجعي لم يتغيّر حرفًا، وبناء رست لا يشغّل منسّق ++C. `ALIF_NO_RUST_FORMAT` مفتاح
  قياس مقصود: يعطي نفس الشجرة بعلم واحد وبدونه، وهذا هو الفرق الحقيقي المطلوب قياسه.
- **قياس A/B على نفس الشجرة** (ثلاث جولات متبادلة، `ALIF_NO_RUST_FORMAT` مقابل بدونه): b1 688 ← 685
  (−0.4%)، b5 990 ← 993 (+0.3%). أي تكافؤ داخل الضجيج، والشريحة تصلح للدمج.
- **عيب أُصلح قبل القياس:** أول وصل أعطى ٥٩ فشلًا في المجموعة كلها على اختبارات عمق التكرار، والسبب
  أن مخزن التحويل كان `MAX_INTMAX_CHARS + 8` وحدة (نحو ٣٠)، فسطور التتبع العكسي الطويلة تُرجع `-1`
  وتضيع الرسالة كلها. المخزن صار ٤٠٩٦ وحدة، والمجموعة ٢٣٠/٢٣٠. الدرس: الرسالة التي تفشل في التنسيق
  لا تفشل كرسالة ناقصة بل كخطأ مفقود بالكامل، وهو أسوأ من خطأ خاطئ.
- **الرسالة التي تفشل في التنسيق لا تخرج ناقصة، بل تختفي.** خمسة وخمسون اختبارًا فشلت برسالة
  «النظام.إخراج_الخطأ مفقود» لأن مخزن التحويل كان نحو ثلاثين وحدة وسطر التتبع العكسي أطول منه، فكان
  `formatTo` يُرجع `-1` ويُسقط الرسالة كلها. الخطأ الظاهر إذن ليس «رسالة مشوّهة» بل «لا رسالة»، وهذا
  أسوأ لأنه يشبه خطأً آخر تمامًا. أي مخزن ثابت في مسار التنسيق يجب أن يُقاس بأطول رسالة في الشجرة لا
  بأقصرها.
- **رمز ++C يُصرَّح به يدويًا في ملف جسر: المتغيّرات خارج كتلة `extern "C"`.** كائن النص كان
  يصرّح `extern AlifHashSecretT _alifHashSecret_;` داخل كتلة `extern "C"`، فطلب رباطة C اسمًا غير
  مشوّه، والتعريف في `AlifHash.cpp` برباطة ++C. على لينكس لا يظهر الفرق أبدًا: GCC/Itanium لا
  يشوّه أسماء المتغيّرات العامة، فالرمز نفسه. وMSVC يشوّها، فسقط الربط على ويندوز وحده بـLNK2001
  بعد بناء كامل ناجح على المنصتين الأخريين. القاعدة: كل رمز يُصرَّح به بيد في ملف جسر يبقى برباطة
  ++C إن كان متغيّرًا (خارج الكتلة)، ولا بوابة لينكس تستطيع كشف هذا الصنف.
- **`grep -q` في أنبوب تحت `set -o pipefail` فحصٌ لا يُعتمد عليه.** خروج `grep -q` عند أول
  مطابقة يقتل المنتج بـSIGPIPE، فيصير حال الأنبوب فاشلًا ولو وُجد النمط: بوابة التنسيق نجحت
  مرتين ثم أسقطت نفسها مرة، والسبب أن `nm | grep -q` سبق `nm`. الحل: `nm > file` ثم
  `grep -q pattern file`. أي فحص وجود رمز في هذه الشجرة يُكتب هكذا.
- **الجدول التفاضلي الذي يبني المواصفة بيده لا يفحص الوصل.** أول ٥٨ حالة كانت تمرّر مواصفة
  مبنية في الملف نفسه، فكانت تقارن المحرّك بالمحرّك، لا الوصل بالوصل: عيبان حيّان (حرف التحويل
  الثابت 'd'، وقيم الأعلام) مرّا من تحتها ومن ٢٣٠/٢٣٠ معًا. الفحص الصحيح يبني نفس ملف الكائن
  مرتين — مرة ++C ومرة رست — وينادي المدخلين بنفس الوسائط ويقارن النص الكامل.
- **أرقام b1-b9 لا تُقارن بين المسارات حتى يُعرف إعداد البناء.** القياس في هذه الملاحظات جرى بإعداد
  مختلف عن إعداد غيره (PGO، وعلم الحلقة، وملف الإعداد)، والفرق بين إعدادين قد يتجاوز أثر الشريحة
  نفسها. القاعدة: لا يُقبل رقم من مسار آخر إلا ومعه إعداد بنائه؛ وحتى يثبّت العامل الرئيسي إعدادًا
  واحدًا، تُقرأ كل الأرقام كتقديرات لا كحقائق.
- **`ALIF_NO_RUST_FORMAT` أُزيل:** كان مفتاح قياس A/B، وبقاؤه يعني احتمال بناء منسّق ++C بالخطأ
  وتسليمه على أنه رست. القياس المسجّل أعلاه أُخذ به ثم أُزيل المفتاح. وبقاء `ALIF_RUST_USTR` علمًا
  اختياريًا في `UStrObject.cpp` مؤقت: جعله دائمًا يحتاج تعريفه للكائن وحده في `Makefile` وربط
  `ustr_bridges.o` في البناء الافتراضي، وهو ملف العامل الرئيسي.

## The one canonical benchmark build

Every number quoted for this project must come from this configuration, or say plainly that it did
not. It is what the release job builds (makebuild.yml, the last build step, whose output is what
ships):

```
./configure
ALIF_PGO=1 bash rust-port/build.sh          # Rust 1.101.0, PGO profile committed
find build/obj -name "*.o" -delete; rm -f build/alif
make release USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 \
             USE_RUST_CLI=1 USE_RUST_USTR=1
```

and the reference it is measured against is `build/alif_cpp`, copied from a plain `make release`
before any Rust object is linked in. No `USE_RUST_TYPES`, no `USE_RUST_MODULES`, no other flag: a
build with extra defines is a different binary and its numbers do not belong in the same table.

Audit of tonight's numbers against it:
- The release body's numbers (0.84 / b5 1.07) were taken on an older tree, not this configuration,
  which is why they are already marked as not reproducible.
- My b1..b6 and b11 numbers were taken with `USE_RUST_TYPES=1` and `USE_RUST_MODULES=1` on top of
  the canonical set, and with PGO on. They are not canonical. The relative shapes hold, the absolute
  ratios may not.
- The strings worker's b4 +21.8% / b5 +20.5% / b9 +23.3% came from a different configuration again,
  which is why his same-tree A/B disagreed with them.

So: the honest answer is that most numbers reported tonight were not taken under the canonical
configuration. The ones that matter - the release body - get re-taken on the published artifact with
the configuration above, in CI, before the body is edited again.

## Blocker: making the strings flag permanent drags the eval crate in

Tried it: USTR_DEF/OBJ/FILTER/PREP/LIBS made unconditional in Makefile and Makefile.in, so the
default `make release` would build the Rust strings. It does not link: the strings code lives in the
eval crate, so linking `libalif_eval.a` in the default build needs `alifRustC_eval_*` from
eval/bridges.o, and with those comes the Rust eval loop - which turns the plain `make release`
reference build into a Rust build.

Decision (feb8788a): option 1. The strings code is its own crate (`rust-port/ustr`), the default
build links only that crate, and the plain `make release` reference is C++ except for strings. The
`#else` body was dead weight and is deleted in this merge.

Build trap, one line: this workspace sets `core.fileMode false` (a checkout here carries spurious
exec bits), so a new script must be given its bit in the index - `git update-index --chmod=+x path` -
or the workflow's mode gate fails with "mode is , expected 100755".

## What the shipped binary actually runs

The canonical build now carries LEXER, PARSER, COMPILER, EVAL, CLI, USTR (permanent), TYPES and
MODULES. So the released binary runs Rust for the lexer, parser, compiler, eval loop, CLI, the
string engine, the type-object ports and the modules; the C++ left in those files is the reference.

Turning TYPES and MODULES on was decided on measurement, not readiness. Against the same tree with
both off: total 1.014, b1 1.049, b3 1.060, b2 0.980, the rest within 1% - inside this box's noise,
no consistent regression in either direction. Code that measures the same is code we ship; the goal
is deleting C++, not only deleting slow C++.

A gate note: when a mode check reports "mode is , expected 100755", the empty field means the file
is not in the index at all - usually because it moved. Print the file and say "missing", not an
empty mode, or the reader goes looking for a permissions problem that is not there.

## Windows is the C++ reference build until the strings crate builds for MSVC

The formatter deletion left `UStrObject.cpp` compiling only with `ALIF_RUST_USTR`, and the Windows
project has neither the define nor the crate: 81 errors, the first being `'spec': undeclared
identifier` and `alifRustUStr_formatTo` not found. The C++ bodies are back behind
`#ifndef ALIF_RUST_USTR`, marked temporary in the source, and the two helpers the C++ path needs
were restored with them. Linux and android run Rust strings; Windows runs C++.

What removing that guard needs, as a list someone can start from:
1. cargo on the Windows runner, with the MSVC target installed (`x86_64-pc-windows-msvc`), built in
   the workflow before msbuild runs - the same shape as the android job's `rustup target add`.
2. The crate built for that triple: `cargo build --release --target x86_64-pc-windows-msvc`, giving
   `libalif_ustr.a` for MSVC. The strings crate is pure Rust with no C dependencies, so nothing
   else is needed for the archive itself.
3. The vcxproj linking it: add `rust-port/ustr/target/x86_64-pc-windows-msvc/release/libalif_ustr.a`
   to the FreezeModule and AlifCore link inputs, and define `ALIF_RUST_USTR` in those projects'
   preprocessor definitions - the define has to reach UStrObject.o only, which in msbuild means the
   per-file setting rather than the project's.
Then delete the guard, and the C++ formatter is gone from every platform at once.

## شريحة `_alifWStringList_*` (قائمة النصوص)

- نُقلت `_alifWStringList_clear/_copy/insert/append/extend` إلى Rust في `rust-port/runtime/src/wstrlist.rs`،
  مع دوالّ وصول للمؤشر المعتم (`AlifWStringList*` يبقى بناءً ++C كما هو، ولا تُحاكى بنيته في Rust).
  التعريفات ++C في `InitConfig.cpp` محاطة بـ`#ifndef ALIF_RUST_RUNTIME`.
- الجسر يوفّر `alifRustC_wcsDup/dataAlloc/dataRealloc/dataFree` لتبقى كل عمليات الحجز والتحرير
  على `alifData_Alloc/Realloc/Free` نفسها التي يستعملها ++C، فيصحّ أن يحرّر أي طرف ما حجزه الآخر.
- خطأ وقع وأُصلح: حجز مصفوفة `wchar_t*` بـ`WCHAR_SIZE = 4` بدل `ITEM_SIZE = 8` (`sizeof(wchar_t*)`)،
  فظهر `free(): invalid size` عند البدء و0/33 اختبارًا. بعد التصحيح 33/33. الخطأ لا يظهر وقت الترجمة.
- **فشل متعمّد على قائمة النصوص:** جعل `alifRustWStringList_insert` يعيد `NO_MEMORY` دائمًا
  يفشل **البناء** في خطوة التجميد بـ`Fatal Alif error: alifWStringList_append: فشل الحجز في الذاكرة`
  (`Error 1`). أي أن دوالّ القائمة في رست على مسار البدء الحيّ لا نسخة ميتة. أُعيد الملف بعده.
- **فخّ الكائنات القديمة يتكرّر:** ملف ثالث فيه تعريف محاط (`InitConfig.cpp`) بقي مترجمًا مع التعريف
  بعد بناء بالعلم، ففشل بناء بلا علم بالربط. لذلك أُضيف `InitConfig.o` إلى `RUNTIME_PREP`/`RUNTIME_REBUILD`
  في `Makefile.in`: كل ملف فيه تعريف محاط يُعاد بناؤه قسرًا في كل بناء. أي ملف جديد يُضاف إلى القائمة.
- **بوّابة نصّ الاستخدام:** دُمب النصّ من البنائيْن ببيئة وأسماء برامج مضبوطة (`env -i PATH=/usr/bin:/bin`،
  من مجلد بناء ليس جذر المستودع) و`-م`، ثم `--خيار_غير_معروف`. الفرق الوحيد هو `argv[0]` في السطر الأول؛
  بعد تطبيعه الملفان متطابقان بايتًا ببايت، ورمز الخروج متساوٍ (0 لـ`-م`، 1 للخيار المجهول).
  والرجرجة (طباعة «خيار غير معروف» أربع مرات) مطابقة أيضًا: أي أن السلوك المعيب منقول كما هو.

## شريحة `alifStatus_*` (حالة التهيئة)

- نُقلت `alifStatus_ok/error/noMemory/exit/exception` إلى `rust-port/runtime/src/status.rs`.
  `AlifStatus` صنف ++C يُعاد بالقيمة، فرست تملأ حقوله عبر حواشٍ (`alifRustC_statusSet*`)
  ولا تحاكي تخطيطه؛ التعريفات ++C محاطة بـ`#ifndef ALIF_RUST_RUNTIME`، والمُمرِّرات في الجسر.
- تفصيل مقصود: `alifStatus_error` يضع `func = "alifStatus_error"` (أي `__func__` داخله)،
  و`alifStatus_noMemory` يحمل «لم يتمكن من الحجز في الذاكرة» لا `ALIFSTATUS_NO_MEMORY_ERRMSG`
  («فشل الحجز في الذاكرة»). النصّان مختلفان في المرجع، ونُقل كلٌّ في موضعه.
- **فشل متعمّد (على بناء فيه رست فعلًا):**
  1. جعل `alifStatus_ok` يعيد `ERROR` بدل `OK`: البناء ينجح، والاختبارات **0/33**،
     والرسالة عند كل تشغيل `Fatal Alif error: <message not set>`. أي أن الحالة تصل إلى
     المُفسِّر ويوقف التنفيذ.
  2. جعل `alifStatus_exception` يعيد 1 دائمًا: **البناء نفسه يفشل** في خطوة التجميد
     برسالة `Fatal Alif error: alif_exitStatusException() يجب أن لا يتم إستدعاء هذه الدالة
     في حال انتهى التنفيذ بنجاح` ثم `Aborted`. هذا أقوى دليل على أن الدالة على المسار الحيّ.
  أُعيد الملف إلى حالته الصحيحة بعد كل تجربة، والبناء الأخير أخضر 33/33 بالعلم وبلا علم.
- **فجوة وصول:** لا توجد واجهة من Alif (ولا من C) لطباعة قيم التكوين (`_مسار_ألف` والمسارات
  الأربعة). القاموس `التكوين` يُبنى في `GetPath.cpp` ويُسلَّم لسكربت «تحديد_المسارات» المجمَّد
  فقط؛ لا وحدة `تكوين` مستوردة ولا دالة تُظهره. لذلك اختبار `mod08_config` الذي يطبع تلك
  القيم كـ`عدم` يحتاج إحدى اثنتين: حاشية قراءة للقراءة فقط، أو اختبار على مستوى ++C/رست.
  السؤال مرفوع إلى المنسّق قبل أن أخترع واجهة.

## تصحيح منهجي: كيف يُبنى بالعلم

`./configure` **لا يعرف** `USE_RUST_MODULES` ولا `USE_RUST_RUNTIME`؛ هما متغيّرا `make`.
فكتابة `./configure USE_RUST_RUNTIME=1 && make release` تُنتج بناءً بلا العلم بصمت.
هكذا قِيست في جلسة سابقة مقارنةٌ بين بناءين كلاهما بلا علم، وظهرت «نتيجتان سلبيتان» كاذبتان
(فشل متعمّد لا يفشل شيئًا لأن الكود لم يُربط أصلًا). الطريقة الصحيحة:

    export PATH="$HOME/.cargo/bin:$PATH"
    ./rust-port/build.sh                      # يبني الجسور والحزم (cargo مطلوب على PATH)
    cd linuxBuild && make USE_RUST_MODULES=1 USE_RUST_RUNTIME=1 release -j4

والتحقق من أن رست فعلًا في الملف: `nm build/alif | grep alifRustStatus_ok` (يجب أن يوجد).
ولذلك مُدّت `scripts/commit-if-green.sh`: تبني بالعلم، تفحص الرموز الثلاثة بـ`nm`، تشغّل
الاختبارات على البناءين، ثم تعيد البناء الافتراضي. صار الخطأ نفسه غير قابل للتكرار بصمت.

## قياس على الشجرة كاملة (البرامج الستة في `benchmarks/`)

البناء بالعلم مقابل بلا علم، تشغيلان لكل برنامج وأخذ الأفضل، من جذر المستودع:

| البرنامج | بلا علم | بالعلم | البصمة |
|---|---|---|---|
| b1_nested | 772 ms | 770 ms | 1347257741 |
| b2_sort | 1439 ms | 1421 ms | 31950-2147465837 |
| b3_queens | 817 ms | 808 ms | 2680 |
| b4_graph | 805 ms | 777 ms | 1520000 |
| b5_hash | 902 ms | 900 ms | 40000 |
| b6_matmul | 965 ms | 953 ms | 0 |

البصمات متطابقة في الستة، والفرق في الزمن داخل الضجيج (البالغ ~±3% في هذا الجهاز)،
ولا يظهر أي انحدار من نقل وقت التشغيل.

## مُقارن حقول التكوين (بدل اختبار Alif)

لا يوجد سطح لغوي يُظهر التكوين، ولا نضيف واحدًا لأجل اختبار. المُقارن على مستوى ++C:
`tests/config_check.cpp` يُبنى بنفس ملفات الكائنات لكن بمدخل `main` بديل (هدف `configcheck`
في `Makefile.in`)، ويقرأ التكوين بنفس ترتيب `alif.cpp`: `_alifRuntime_initialize`، ثم
`alif_mainMemoryInit`، ثم الإعداد المسبق، ثم `_alifConfig_read(&config, 0)`.

يقارن **نوع** القيمة لا قيمتها: `عدم` (مؤشر فارغ أو قائمة بلا عناصر ومؤشرها فارغ)
مقابل `نص_فارغ` مقابل `نص`، ومقابل `قائمة_فارغة` مقابل `قائمة`. الفرق بين `عدم`
وقائمة فارغة هو الذي يمرّ صامتًا ثم يظهر كخطأ استيراد لاحقًا، ولهذا يُفصل النوعان.
الحقول: `programName`, `alifPathEnv`, `home`, `platLibDir`, `moduleSearchPaths`،
و`_alifPathConfig_getGlobalModuleSearchPath()` (نتيجة GetPath التي يقرأ منها `_مسار_ألف`).

`scripts/check-config.sh` يبني الوضعين، ويشغّل كلًّا منهما من جذر المستودع ومن مجلد آخر
بمسار نسبي، ويفشل إن اختلف الناتج بين المجلدين أو بين المسارين، ثم يتحقق بـ`nm` أن بناء
رست فيه `alifRustStatus_ok` فعلًا. سطر النجاح: `config: OK (both paths, repo root and
another directory, relative path)`. وهو موصول بـ`commit-if-green.sh`.

تجربة فشل متعمّد على المُقارن نفسه (بتغيير المتوقّع لا القيمة):

    FAIL: field=home expected=نص_فارغ actual=عدم
    FAIL: field=moduleSearchPaths expected=قائمة_فارغة actual=عدم (length=0)
    config: FAILED (2)

أي أنه يفشل بصوت عالٍ ويسمّي الحقل والمتوقّع والفعلي، ولا يمرّر اختلاف نوع.

## شريحة `_alifConfig_read`

- المنقول هو **الترتيب** لا الدوالّ التي يناديها: `_alif_preInitializeFromConfig`،
  `config_getGlobalVars`، `core_readPreCMDLine`، `config_readCMDLine`، `config_read`
  كلها ساكنة في `InitConfig.cpp` وتبقى ++C في هذه الشريحة. رست تحمل التسلسل والتحقق
  في `rust-port/runtime/src/config.rs`، وتصل إليها عبر حواشٍ `alifRustC_cfg*`
  معرَّفة في `InitConfig.cpp` نفسه (حيث تُرى الدوالّ الساكنة) لا في الجسر، حتى لا
  يتغيّر ارتباط أي دالة ساكنة.
- `AlifPreCmdline` بنية ++C لا يعرف رست حجمها: تُنشأ وتُحرَّر بحاشيتين
  (`alifRustC_preCMDLineNew/Delete`)، وتُصفَّر بـ`_alifPreCMDLine_clear` نفسها.
- تفصيل محفوظ كما هو: الشرط `origArgv.length == 0 and not (argv.length == 1 and
  wcscmp(argv.items[0], L"") == 0)` منقول حرفيًا، وكذلك وضع `isolated` الذي يضبط
  `safePath=1` و`useEnvironment=0` و`userSiteDirectory=0` **بعد** قراءة سطر الأوامر
  المسبق وقبل `config_readCMDLine`، والحالة `OK` تُكتب صراحةً عند النجاح كما في `goto done`.
- **فشل متعمّد:** إرجاع `NO_MEMORY` من أول `alifRustConfig_read` يُفشل **البناء** في
  خطوة التجميد بـ`Fatal Alif error: alifStatus_error: لم يتمكن من الحجز في الذاكرة`
  (`Error 1`). أي أن الدالة على مسار البدء الحيّ.
- **سلبيّة صادقة، ثم سُدَّت ثغرتها:** حذف نداء `config_getGlobalVars` من النسخة المنقولة
  لم يُسقط أي اختبار (33/33) — كان ذلك ثغرة تغطية لا معلومة. السبب أن `alifConfig_initAlifConfig`
  يضبط `configInit = ALIF`، والدالة تعود فورًا إن لم يكن `COMPAT`، فلم يكن مسارها يُنفَّذ
  في المُقارن أصلًا. أُضيف في `config_check.cpp` سيناريو ثانٍ: تكوين `COMPAT` عبر
  `_alifConfig_initCompatConfig`، مع ضبط المتغيرات العامة التي تقرأها الدالة
  (`_alifVerboseFlag_=1`, `_alifOptimizeFlag_=2`, `_alifNoSiteFlag_=1`) ثم التحقق أن
  التكوين أخذها (`verbose=1`, `optimizationLevel=2`, `siteImport=0` — الأخير مقلوب).
  الآن حذف النداء يُسقط المُقارن:

      globals: verbose=-1 optimizationLevel=-1 siteImport=-1
      FAIL: field=verbose expected=1 actual=-1
      FAIL: field=optimizationLevel expected=2 actual=-1
      FAIL: field=siteImport expected=0 actual=-1
      config: FAILED (3)
- `config_check` صار يفحص أثر `_alifConfig_read` نفسه أيضًا: `origArgv` يجب أن يكون
  قائمة بعنصر واحد نصّه `alif` بعد القراءة، في المسارين.

## جدول التغطية بأثر رجعي (لكل دالة منقولة: ماذا يسقط إن حُذفت؟)

طريقة القياس: تعطيل الدالة في المسار المنقول، إعادة البناء، ثم تشغيل الاختبارات
والمُقارن. النتيجة كما قيست لا كما تُوقّع:

| الدالة المنقولة | ما يسقط عند تعطيلها |
|---|---|
| `_alifWStringList_clear` | كان لا شيء (33/33). صار: `config_check` → `clear.length` و`clear.items` |
| `_alifWStringList_copy` | 0/33 في الاختبارات، و`config_check` → `origArgv` |
| `alifWStringList_insert` / `append` | البناء نفسه: `Fatal Alif error: alifWStringList_append: فشل الحجز في الذاكرة` |
| `_alifWStringList_extend` | كان لا شيء. صار: `config_check` → `extend.length` و`copy.length` |
| `alifStatus_ok` | 0/33 (`Fatal Alif error: <message not set>`) |
| `alifStatus_error` | كان لا شيء. صار: `config_check` → `type` و`func` و`errMsg` |
| `alifStatus_noMemory` | كان لا شيء. صار: `config_check` → `type` و`errMsg` |
| `alifStatus_exit` | كان لا شيء. صار: `config_check` → `type` و`exitcode` |
| `alifStatus_exception` | البناء نفسه يفشل في خطوة التجميد |
| `_alifConfig_read` | البناء يفشل عند إرجاع `NO_MEMORY` |
| نداء `config_getGlobalVars` | `config_check` → `verbose` و`optimizationLevel` و`siteImport` |

**خطأ حقيقي كشفه الفحص الجديد:** كتبت `alifStatus_error` في رست لتضبط
`func = "alifStatus_error"` (على قاعدة أن `ALIFSTATUS_ERR` يضبط `__func__`). المرجع لا يضبط
`func` في هذه الدالة إطلاقًا: يبني `type` و`errMsg` فقط. المُقارن أسقط ذلك فورًا
(`FAIL: field=alifStatus_error.func expected=<null> actual=alifStatus_error`)، وصُحّح النقل.
درس: النصّ المشترك في الترويسة ليس هو ما تُنفّذه الدالة.

`scripts/check-config.sh` صار يبني الحزم (`rust-port/build.sh`) قبل أي مقارنة، لأن تشغيل
المُقارن على حزمة قديمة يقارن مسارًا لم يُبنَ بعد — نفس فخّ الكائنات القديمة.

## `scripts/coverage-audit.sh` — التدقيق الأثري كسكربت

بدل تكرار «عطّل، ابنِ، شغّل» يدويًا في كل شريحة، صار السكربت يأخذ الحالات من
`rust-port/coverage/*.py` (كل ملف يعطّل دالة واحدة بمرساة نصّية دقيقة، ويفشل
بصوت عالٍ إن تغيّر المرسى)، ويبدأ كل حالة من نسخة نظيفة وينتهي بها.

الحكم: `BUILD FAILED` (محروسة بالبناء، أقوى ما يكون)، `TESTS FAILED`،
`CHECK FAILED` (مُقارن التكوين)، أو `NOT COVERED` (تُسجَّل صريحة).

**فخّان اكتشفهما السكربت في نفسه، وكلاهما من نوع «قياس نسخة قديمة»:**
1. تعديل المصدر في نفس الثانية التي كُتب فيها يجعل cargo يعدّ الحزمة حديثة
   فيتخطى الترجمة، فتُقاس نسخة سابقة. الحل: `touch` لكل `.rs` قبل البناء،
   وفحص أن ملف `libalif_runtime.a` تغيّر، وإلا فالحالة تُعلَن «غير حاسمة».
2. الحالة الأولى أعطت `NOT COVERED` كاذبة لـ`wsl_clear_noop` قبل الإصلاح،
   وصارت `BUILD FAILED` بعده. أي أن التدقيق نفسه يحتاج تدقيقًا.

**السبب الحقيقي لكل التناقضات، وحلّه:** cargo لم يكن يعيد ترجمة الحزمة في بعض
الحالات، فكان السكربت يقيس نسخة قديمة. الطوابع الزمنية وحذف البصمة لم يكفيا.
الحل النهائي شيئان: `cargo clean` للحزمة قبل كل حالة، و**علامة رمز** تزرعها كل حالة
داخل الشيفرة (`SABOTAGE_<name>`)، ويُتحقق من وجودها في `libalif_runtime.a` بـ`nm`.
فإن غابت العلامة تُعلَن الحالة «غير حاسمة» بدل أن تُصدَّق نتيجتها. هذا يحوّل
«أظن أن التعطيل دخل» إلى دليل قابل للفحص.

**الجدول الكامل المقيس بهذه الطريقة (١١ حالة، كلها محروسة):**

| الحالة | النتيجة |
|---|---|
| `wsl_clear_noop` | CHECK FAILED |
| `wsl_extend_noop` | CHECK FAILED |
| `wsl_copy_noop` | TESTS FAILED (0/33) |
| `wsl_insert_nomem` | BUILD FAILED |
| `status_ok_error` | TESTS FAILED (0/33) |
| `status_error_ok` | CHECK FAILED |
| `status_nomem_ok` | CHECK FAILED |
| `status_exit_ok` | CHECK FAILED |
| `status_exception_true` | BUILD FAILED |
| `config_read_nomem` | BUILD FAILED |
| `config_globals_skip` | CHECK FAILED |

لا حالة `NOT COVERED` بعد اليوم. والقياس اليدوي يطابق السكربت في الحالتين
اللتين جُرّبتا يدويًا (`wsl_insert_nomem`, `wsl_clear_noop`).


**تناقض لم يُحسم بعد:** حالة `wsl_insert_nomem` (إرجاع `NO_MEMORY` من
`alifRustWStringList_insert`) أعطت سابقًا فشلًا في البناء عند تشغيلها يدويًا
(`Fatal Alif error: alifWStringList_append: فشل الحجز في الذاكرة`)، وأعطت
بالسكربت `NOT COVERED` ثلاث مرات متتالية، حتى بعد إزالة بصمة cargo والناتج
معًا قبل كل بناء. أحد الاحتمالين: السكربت لا يطبّق الحالة كما أطبّقها يدويًا،
أو أن السكربت يقيس بناءً لم تدخله الشيفرة. لا يُعتمد على السكربت في هذه الحالة
حتى يُحسم ذلك بالقياس المباشر.

## `AlifRun`: `parse_exitCode` (أول قطعة)

- `parse_exitCode` نُقلت إلى `rust-port/runtime/src/run.rs`، والقرار فيها (هل الكائن
  `AlifLong`؟ هل هو `-1` مع خطأ معلّق؟ هل هو `ALIF_NONE`؟) وكل عمليات الكائنات تبقى
  في ++C عبر حواشٍ: `alifRustC_objIsLong`, `alifRustC_longAsLongLong`,
  `alifRustC_runErrOccurred`, `alifRustC_runErrClear`, `alifRustC_objIsNone`.
- أسماء الحواشٍ تبدأ بـ`run` لأن `alifRustC_errOccurred`/`errClear` موجودتان في
  `rust-port/modules/bridges.cpp`، والربط فشل بـ`multiple definition` قبل التسمية.
- التعريف ++C محاط بـ`#ifndef ALIF_RUST_RUNTIME`، والمُمرِّر في `AlifRun.cpp` نفسه
  (الدالة ساكنة هناك). و`AlifRun.o` أُضيف إلى `RUNTIME_PREP`/`RUNTIME_REBUILD` في
  نفس الالتزام الذي أحاط تعريفه، كما تقتضي القاعدة.
- 33/33 بالعلم وبلا علم. **التغطية لم تُقس بعد** لهذه القطعة: حالة التعطيل لم تُكتب،
  والاختبارات الحالية لا تمرّ على `SystemExit`، فمن المرجح أن تكون `NOT COVERED`
  حتى يُكتب اختبارها.

### تغطية `parse_exitCode` (أُضيفت قبل القطعة التالية)

- اختباران جديدان: `tests/t20_system_exit.alif` (رسالة غير رقمية → رمز خروج 1)
  و`tests/t21_system_exit_code.alif` (`خروج_نظام(7)` → رمز خروج 7).
- **قاعدة جديدة في `run-tests.sh`:** يُقارن رمز الخروج فقط إذا وُجد ملف `.exit`
  بجانب الاختبار؛ وإلا بقي السلوك كما كان (المخرَج وحده). أُضيفت لأن
  `خروج_النظام` برمز رقمي لا يترك أثرًا في المخرَج، فالاختبار بلا رمز خروج لا يفحص شيئًا.
- خطأ في الطريق: `got="$("$BIN" "$t" 2>&1 | norm)"` يجعل `$?` رمز `norm` لا رمز
  الثنائي، فكان رمز الخروج يُقرأ صفرًا دائمًا. صار المخرَج يُلتقط أولًا ثم يُطبَّع.
- حالة التدقيق `parse_exit_always_ok` (تعامل مع كل رمز كأنه رقم 0) →
  **TESTS FAILED**، أي أن القطعة محروسة الآن. الاختبارات صارت 35/35 في الوضعين.

### `_alif_handleSystemExit` و`handle_systemExit`

- المنطق في `rust-port/runtime/src/run.rs`: فحص `inspect`، ثم مطابقة
  `خروج_نظام`، ثم `fflush(stdout)`، ثم قراءة السمة `code`، ثم `parse_exitCode`
  (المنقولة أصلًا)، ثم الكتابة على الخطأ القياسي، ثم `alif_exit` بالرمز.
- كل عمليات الكائنات في ++C عبر حواشٍ: `alifRustC_runCfgInspect`,
  `runExceptionMatchesSystemExit`, `runFflushStdout`, `runGetRaisedException`,
  `runExcCodeAttr`, `runDecRef`, `runPrintToStderr`, `runExit`.
- `ALIF_SETREF(exc, code)` صار تحرير القديم وتبنّي الجديد صراحةً في رست.
- ترتيب الترويسات: `AlifCore_SysModule.h` و`FileObject.h` تُدرجان **بعد**
  ترويسات النواة، وإلا فشلت الترجمة (`AlifIntT does not name a type`).
- 35/35 بالعلم وبلا علم. حالة التدقيق `sysexit_not_matched` (إسقاط مطابقة
  `خروج_نظام`) → **TESTS FAILED**، أي أن القطعة محروسة باختباري الخروج الجديدين.

### `alifRun_fileObject` — أول قطعة تلمس مسار التشغيل

- نُقلت إلى `run.rs`: الاسم الافتراضي `???` إن لم يُعطَ اسم، ثم نداء
  `alifRun_simpleFileObject`، ثم تحرير الاسم. فرع الوضع التفاعلي معلَّق في ++C
  فلم يُنقل (نقلُه كان سيعني تشغيل ما لا يعمل في المرجع).
- حواشٍ جديدة: `alifRustC_runUStrFromString`, `alifRustC_runSimpleFileObject`.
  ويجب أن تكون داخل `extern "C" { }` — أول محاولة أضافتها خارج الكتلة ففشل الربط
  بـ`undefined reference` من داخل الحزمة، وهو خطأ يظهر في الرابط لا في الترجمة.
- `AlifRun.o` كان مضافًا إلى `RUNTIME_PREP`/`RUNTIME_REBUILD` في الالتزام السابق،
  فالتعريف المحاط الجديد يُعاد بناؤه قسرًا بلا تعديل إضافي.

**القياس (تشغيلات متبادلة، ٥ لكل برنامج، من جذر المستودع):**

| البرنامج | بلا علم (وسيط) | بالعلم (وسيط) | الفرق |
|---|---|---|---|
| b2_sort | 1402 ms | 1426 ms | +24 ms (+1.7%)، مع قيمة شاذة واحدة 1528 |
| b5_hash | 831 ms | 822 ms | −9 ms (−1.1%) |

لا انحدار يزيد على 2%، والمدى متداخل في الاثنين. هذه أول قطعة تلمس مسار التشغيل
لا مجرد التهيئة، ولهذا قيست بأرقام مطلقة لا بوصف.

- حالة التدقيق `run_fileobject_fail` (إرجاع -1 دائمًا) → **TESTS FAILED**.

### تأكيد القياس بـ١٥ تشغيلًا متبادلًا (b2 وb5)

القياس الأول (٥ تشغيلات) أعطى b2 +1.7%، ولم يُقبل كضجيج فورًا. أعيد بـ١٥ تشغيلًا
متبادلًا لكل جهة، من جذر المستودع، والوسيط:

| البرنامج | بلا علم | بالعلم | الفرق |
|---|---|---|---|
| b2_sort | 1358 ms | 1346 ms | −12 ms (−0.9%) |
| b5_hash | 834 ms | 841 ms | +7 ms (+0.8%) |

القيم الخام لـb2 — بلا علم: 1341 1326 1358 1369 1395 1368 1354 1336 1348 1385 1345 1353 1386 1364 1379.
بالعلم: 1343 1343 1332 1346 1437 1469 1408 1338 1343 1348 1346 1399 1331 1356 1381.
الفرق الذي ظهر في الخمس تشغيلات كان ضجيجًا: وسيط الـ١٥ يقلب الإشارة، والمدى متداخل.
**لا انحدار على مسار التشغيل.** سُجّل الرقم هنا كي لا يُعاد فتح النقاش.

### `alifRun_simpleFileObject`

- نُقلت إلى `run.rs`: تضبط `__file__` و`__cached__` في الوحدة الرئيسية إن لم يكونا
  مضبوطين، تشغّل الملف عبر `alifRun_file`، ثم تعيدهما بالـ`pop`. الفروع المعلَّقة
  في ++C (ملفات `.alifc` و`set_mainLoader`) لم تُنقل.
- **قاعدة جديدة:** `alifRun_file` و`flush_io` **ساكنتان** في `AlifRun.cpp`، فلا
  يستطيع الجسر نداءهما؛ المُمرِّران `alifRustC_runFile` و`alifRustC_runFlushIO`
  يُعرَّفان داخل `#ifdef ALIF_RUST_RUNTIME` في `AlifRun.cpp` نفسه. أي دالة ساكنة
  تُنقل لاحقًا تحتاج مُمرِّرًا في ملفها، لا في `bridges.cpp`.
- حواشٍ في الجسر: `runAddMainModuleRef`, `runModuleDict`, `runDictContainsString`,
  `runDictSetItemString`, `runDictPopString`, `runNone`, `runErrPrint`.
- 35/35 بالعلم وبلا علم. حالة التدقيق `simplefile_no_run` (عدم تشغيل الملف) →
  **TESTS FAILED**.

### `run_mod` و`alifRun_file`

- نُقلتا إلى `run.rs`. `run_mod`: تحقّق المصدر التفاعلي (الفرع الحيّ
  `ALIF_INCREF(interactiveFilename)`؛ فرع `_generateNewSource` معلَّق في ++C فلم يُنقل)،
  ثم `_alifAST_compile`، ثم `runEval_codeObj`، ثم تحرير الشيفرة.
  `alifRun_file`: ذاكرة AST، تحليل الملف، إغلاق إن طُلب، `run_mod`، تحرير الذاكرة.
- `runEval_codeObj` ساكنة في `AlifRun.cpp`، فمُمرِّرها `alifRustC_runEvalCodeObj`
  معرَّف هناك داخل الحظر (نفس قاعدة الدوال الساكنة).
- حواشٍ في الجسر: `runThreadGet`, `runIncref`, `runASTMemNew`, `runASTMemFree`,
  `runParseAstFromFile`, `runASTCompile`, `runFClose`. وتحتاج ترويسات
  `AlifCore_Compile.h` و`AlifCore_Parser.h` **بعد** ترويسات النواة.
- لم يُلمس ملف حلقة التقييم (`AlifEval.cpp`) — العمل عليه عند عامل آخر الآن.

**القياس (١٥ تشغيلًا متبادلًا):** b2 1376 → 1390 (+14 ms، +1.0%)، b5 841 → 835
(−6 ms، −0.7%). الفرقان متعاكسان وداخل 1%، أي لا أثر قابل للقياس على مسار التشغيل.

- حالة التدقيق `runmod_no_eval` (تخطّي التنفيذ) → **TESTS FAILED**.

## GetPath: تعبئة قاموس التكوين (الشريحة الأولى)

- نُقلت `wchar_toDict` و`decode_toDict` و`int_toDict` إلى `rust-port/runtime/src/getpath.rs`:
  القيم التي يقرأها سكربت «تحديد_المسارات» المجمَّد في كل بدء.
- كل واحدة محاطة على حِدة في `GetPath.cpp` (لا كتلة واحدة) لأن `env_toDict`
  و`progname_toDict` تقع بينها وتبقيان ++C في هذه الشريحة.
- حواشٍ: `gpUStrFromWideChar`, `gpDecodeLocale`, `gpDataFree`, `gpNoneRef`,
  `gpDecRef`, `gpDictSetItemString`, `gpLongFromLong`.
- **المُقارن غير متاح الآن:** `scripts/check-config.sh` لا يربط على تركيبة main
  (`undefined reference to alifRustC_structSeqSetItem` من حزمة الوحدات). لذلك
  التغطية هنا من الاختبارات لا من المُقارن، والالتزام يمرّ بـ`SKIP_CONFIG_CHECK=1`
  ويقول ذلك في رسالته — لا تخطٍّ صامت.
- حالة التدقيق `getpath_decode_none` (جعل كل قيمة `عدم`) → **TESTS FAILED**.

## `USE_RUST_MODULES` على main: الربط كان مكسورًا

- بعد دمج main، البناء بـ`USE_RUST_MODULES=1` **لا يربط**: `undefined reference to
  alifRustC_posixStateBillion / longFromTimeT / longFromUnsignedLongLong` من حزمة
  الوحدات. السبب أن `MODULES_LIBS` في `Makefile.in` لم يبقَ فيه `posix_def.o`.
  أُعيد، فرَبَط البناء و**233/233** اختبارًا تمرّ.
- القياس (٣ تشغيلات متبادلة، وسيط، بلا وحدات → مع الوحدات):
  b1 600→597، b3 718→715، b4 950→922، b6 643→640، b7 306→298، b8 384→379،
  b9 547→558. الفروق متعاكسة وداخل 3%، ولا انحدار ثابت في أي برنامج.
- أي أن حزمة الوحدات قابلة للشحن من ناحية الربط والاختبارات والقياس؛ إضافة العلم
  إلى `build-release.sh` قرار افتراضي إصدار، وهو عند العامل الرئيسي لا عندي.

## GetPath: `env_toDict`

- نُقلت إلى `getpath.rs` بنفس السلوك المعيب: الاسم يُقرأ من `&key[4]` (تخطّي
  بايتات بادئة `ALIF`)، وهو صحيح للمفاتيح اللاتينية وخاطئ لأي مفتاح عربي. النقل
  يكرّر ولا يصلح — كما اتفقنا في مسألة متغيّرات البيئة.
- حواشٍ: `gpGetenv`, `gpUnsetenv`, `gpErrClear`.
- **سلبيّة صادقة:** حالة `getpath_env_none` (تجاهل `getenv` تمامًا) →
  **NOT COVERED**: لا اختبار في المجموعة يضبط متغيّر بيئة `ALIF*`، فتجاهل القراءة
  لا يغيّر شيئًا مرئيًا. تغطيتها تحتاج تشغيلًا بمتغيّرات بيئة مضبوطة، وهذا يحتاج
  قدرة في مشغّل الاختبارات (ملف `.env` بجانب الاختبار) واختيار متغيّر آمن الأثر —
  لم أفعلها هنا لأن كل متغيّرات المسار تؤثر في إيجاد المكتبة القياسية.
- 233/233 بالعلم (وبلا علم في التحقق المنفصل).

### فخّ الكائنات القديمة يطال `GetPath.o` أيضًا

- `GetPath.cpp` صار فيه تعريفات محاطة بـ`#ifndef ALIF_RUST_RUNTIME`، فوجب أن
  يُعاد بناؤه قسرًا مثل `InitConfig.o` و`AlifRun.o`. لم يكن في القائمة، فبقي
  كائنًا قديمًا في بعض البناءات: الرابط يطلب `alifRustGetPath_*` أو يحوّلها إلى
  المسار ++C بصمت حسب آخر بناء. الأعراض: `undefined reference to
  alifRustC_gpMethodCount` من الحزمة بينما الكائن لا يحمل رموز رست أصلًا.
- الحل: أُضيف `GetPath.o` إلى `RUNTIME_PREP`/`RUNTIME_REBUILD`. القائمة الآن:
  `AlifState`, `AlifLifeCycle`, `InitConfig`, `AlifRun`, `GetPath`.
- تحقّق: بعد الإضافة، `nm` على الكائن وعلى الثنائي يجد `alifRustGetPath_wcharToDict`.

### القائمة اليدوية استُبدلت بقائمة مشتقّة (وبوّابة)

- `RUNTIME_PREP`/`RUNTIME_REBUILD` في `Makefile.in` لم تعُد مكتوبة باليد:
  `RUNTIME_GUARDED_SRCS` تُحسب بـ`grep -rl 'ifndef ALIF_RUST_RUNTIME'` على
  `source/`، والكائنات تُشتق منها بـ`patsubst`، والبناء القسري بـ`foreach`.
  أي ملف جديد فيه تعريف محاط يدخل القائمة تلقائيًا.
- وبوّابة `scripts/check-runtime-guards.sh` تتحقق أن الاشتقاق يغطي كل مصدر فيه
  تعريف محاط، وموصولة بـ`commit-if-green.sh`. جرّبتها بالفشل: بتضييق الـgrep إلى
  ملف واحد قالت `GUARD CHECK FAILED (4 ملفًا)` وسمّت الأربعة، وبالإرجاع قالت
  `guard check: OK (5 كائنًا)`.
- السبب أن القائمة اليدوية أخطأت أربع مرات: `AlifState`, `AlifLifeCycle`,
  `InitConfig`, `AlifRun`, `GetPath` — كل واحدة أُضيفت بعد عطل.

### سبب فشل الربط الحقيقي: رابط مجرد الشيفرة بلا GetPath.o

- `build/freezemodule` يُبنى من `OBJECTS` التي تستبعد `GetPath.cpp` صراحةً،
  لكنه يحمل `$(RUNTIME_LIBS)`. وحزمة رست كائن CGU واحد كبير: سحب أي رمز منها
  يجرّ كل مراجعها غير المعرّفة، ومنها حواشي `GetPath`. فلا يجد الرابط تعريفًا
  لأن `GetPath.o` ليس في الرابط أصلًا. خمس محاولات سابقة ظنّت أنه كائن قديم.
- الدليل الحاسم: `nm build/obj/AlifCore/Objects/GetPath.o` يعرض الحواشي `T`
  (معرَّفة) والرابط يقول `undefined reference` في الوقت نفسه.
- الإصلاح: `$(OBJ_DIR)/AlifCore/Objects/GetPath.o` يُضاف صراحةً إلى رابط
  `freezemodule`. تجربة العكس (إسقاط `$(RUNTIME_LIBS)`) تفشل بـ
  `undefined reference to _alifRuntime_initialize()` من `AlifLifeCycle.o`،
  لأن كائنات مجرد الشيفرة تُترجم بالتعريف وتنادي رست.

### قاعدة البوابات: كل بوابة جديدة تُشحن بفحص ذاتي يُثبت أنها تفشل

- `scripts/check-runtime-guards.sh` هو النمط: لا يفحص القائمة، بل يقرأ **أمر
  الترجمة الفعلي** من `make -n -B freeze_release` و`make -n -B alif_release`
  ويفشل إن غاب `-DALIF_RUST_RUNTIME` عن أمر ترجمة أي مصدر محاط (5 × 2 = 10).
- ومعها `scripts/check-runtime-guards-selftest.sh`: يزيل التعريف من
  `Makefile.in`، يتوقع الفشل ويتحقق أنه فشل للسبب الصحيح، يعيد الملف، يتوقع
  النجاح. بوابة لم تُثبت أنها تفشل ليست بوابة. هذا النمط يتبع لكل بوابة جديدة.
- و`RUNTIME_REBUILD` صار `set -e` بلا `|| true`: خطأ ترجمة مبلوع يظهر سابقًا
  كخطأ ربط، وهذا سبب ضياع خمس محاولات.

### الشرائح: funcs_toDict ثم progname_toDict وlibrary_toDict

- `funcs_toDict`: رست تكرّر الدوالّ وتكتبها في القاموس بحواشٍ صريحة
  (`gpMethodCount`/`gpMethodAt`/`gpMethodName`/`gpFuncNew`/`gpWarnMethod`)،
  ونفس عقد الأصل: 1 نجاح، 0 عند أول فشل، وتحرير المرجع في كل مسار.
- `progname_toDict` و`library_toDict`: على لينكس تُكتب `عدم` كما في الأصل؛
  فروع ويندوز/أبل/إطار Next تبقى ++C خارج التعريف، والمسار الرستي للبقية.
- إثبات أن المسار الرستي هو المنفَّذ: بذر تخريب يرجع 0 يجعل كل بدء يفشل بـ
  `Fatal Alif error: error evaluating initial values` ورمز 1، وبلا التخريب
  نفس الثنائي يمرّ. الرموز الثلاثة موجودة في `nm` على الثنائي.

## Division by zero: the raise was commented out, and the error type was not exported

Division by zero took the interpreter down instead of raising. `1 \ 0`, `1 \* 0` and
`1 \\ 0` all segfaulted (rc 139) on the port and on the C++ reference alike, which is why
it looked like a shared defect rather than a port bug. Three things were true at once:

1. `LongObject.cpp` carried the ZeroDivisionError raise commented out at the three places
   that need it (`long_divrem`, `long_rem`, `long_trueDivide`), and the single-digit fast
   paths (`fast_floorDiv`, `fast_mod`) never looked at the divisor at all. A null came
   back with no error set, and the caller used it.
2. `_alifExcZeroDivisionError_` does not exist in this core, and `ZeroDivisionError` is
   commented out of the language's exception table in `Exceptions.cpp`, so restoring those
   lines as written could not compile. That is why they were commented in the first place.
3. `_alifExcArithmeticError_` was defined in `Exceptions.cpp` but not declared in
   `AlifErrors.h`, so no other file could raise it either.

What the fix does: guards the divisor before every fast path, restores the raise at the
three slow-path sites, and raises `_alifExcArithmeticError_` ("القسمة على صفر"), declaring
it in `AlifErrors.h`. ArithmeticError rather than a new type because it is the language's
existing arithmetic base and the corpus already catches `خطأ_حسابي`; inventing
ZeroDivisionError means inventing its Arabic name, which is the owner's call, not ours.
If he wants the narrower type, the change is the exception table plus these six sites.

Evidence, both engines on one tree: `tests/conf160_div_zero_vars.alif` uses variables, not
constants, because constant operands are folded and never reach the runtime path that was
broken. All three operators raise, are caught, and normal division still returns 3.5, 3, 1.
`conf120_try` and `conf155_div_by_zero` had empty `.expected` files and were on the
known-crash list; both now pass with real tracebacks, `conf122_traceback` with them, and
the known-crash list is down from seven to four. Port and reference each report
227 passed, 0 failed.

### The zero-division fix is one instance of a file-wide pattern

`LongObject.cpp` still has eighteen commented-out error raises, every one of them a path
that returns null or -1 with nothing set for the caller to see. Two are typos that could
never have compiled (`alifExcOverflowError_` with no leading underscore at 835, and
`alifExc_typeError` at 1205), which is the tell: these were commented to get a build, not
because the errors were wrong.

	114, 132, 157   alifErr_noMemory        (allocation failures)
	835             OverflowError, typo    "int too big to convert"
	891             TypeError              "expect int, got"
	897             ValueError             "Cannot convert negative int"
	1205            TypeError, typo
	1480            TypeError              intToDecimalString returned a str
	1552, 1611      ValueError             _MAX_STR_DIGITS (to string)
	2033            ValueError             string too large to convert
	2310, 2457, 2486 ValueError            _MAX_STR_DIGITS (from string)
	2337            ValueError             int() base out of range
	3684            ValueError             (int_from_string tail)
	4033, 4119      ValueError, typo       "negative shift count"

Each is the same shape as the division bug: the guard fires, no exception is set, a null
travels, and whatever uses it next decides whether the process survives. The reachable ones
worth a test each, cheapest first: `int("x", 1)` (2337), `1 << -1` (4033/4119), and
`int(b"\xff", ...)` negative-native-bytes (897). Fix the typo'd ones by writing the call
correctly rather than uncommenting it.

### شريحة `_alifConfig_initPathConfig` (863)

- نُقلت كاملة إلى `alifRustGetPath_initPathConfig` في `rust-port/runtime/src/getpath.rs`:
  قراءة التكوين العام، ثم بناء قاموس المسارات بنفس ترتيب الأصل، ثم تشغيل شيفرة
  `GetPath` المجمّدة، ثم قراءة النتائج إلى `_config`.
- الحالة عبر الحدود: `AlifStatus` صنف ++C يُرجع بالقيمة، فالحواشي تستخدم بنية
  مسطّحة `AlifRustGpStatus {type, errMsg, exitcode}`، والدالّة ++C في فرع
  `#ifdef` تحوّلها إلى `ALIFSTATUS_ERR/EXIT/OK`، فتبقى بصمة الدالّة كما هي
  لمن يناديها من ++C.
- ثوابت البناء (اسم النظام، `PREFIX`, `EXEC_PREFIX`, `ALIFPATH`, `VPATH`,
  `PLATLIBDIR`, أرقام الإصدار، `WITH_NEXT_FRAMEWORK`) تُحقن من ++C ببنية
  `AlifRustGpConsts`، فلا تُنسخ قيم المنصّة إلى رست.
- خطأ أول تشغيل: نسيت `funcs_toDict` من سلسلة التعبئة، فمات كل بدء بـ
  `error evaluating path` (230 فاشلًا). إضافتها أعادت 230 ناجحًا. وهذا نفسه
  إثبات أن الجسم الرستي هو المنفَّذ: الخطأ من نصّ رست، لا من ++C.

### Progress on the eighteen: three fixed, one that is not where it looked

Restored and pinned: negative shift count (LongObject.cpp `long_rShift`, `long_lShiftMethod`),
item assignment on a non-sequence (Abstract.cpp `alifSequence_setItem`), item deletion on one
(`alifSequence_delItem`). Each has a test that raises, catches, and proves the normal case
still works: conf161_negative_shift, conf54_str_immutable_slice (now passing), conf162_del_item_typeerror.
Known-crash list: seven -> three, and the three left are the missing-name import family.

`int("x", 1)` already raised correctly; it was never one of the eighteen, so it is a test to
keep rather than a fix to make.

One site is not where the inventory put it: `طول(1)` does not reach `alifObject_size`, so the
commented raises at Abstract.cpp 1039/1042 are not what it hits. It reports
"خطأ_نظام: ... قام بالإرجاع بدون ضبط خطأ" - a builtin returning -1 with no error set, which is
the same disease one layer up, in whatever `طول` is implemented as. Restoring the two len
raises is harmless and done, but it does not fix `طول`; that needs its own trace from the
builtin's call site.

### The known-crash list is empty

Seven on the morning of 2026-12-28, zero by 09:13. The last three were the missing-name
import family, and they were one commented line in `_alifEval_importFrom`: the function
built a precise message ("cannot import name X from Y"), then called a helper that does not
exist in this core, so the line was commented, the message was freed, and null came back
with no error set. It now raises `_alifExcImportError_` with that same message, translated,
and the three tests pin it.

That is the shape of all eighteen: not missing logic, but finished logic with the last line
switched off, because the helper it called was absent or misspelled. When the helper is
missing, raise the type directly rather than deleting the raise.

### طول(1) was alifMapping_size, not alifObject_size

Traced after the list went empty. `alifObject_size` hands anything that is not a sequence
straight to `alifMapping_size`, and that is where the raise was commented - so the builtin
returned null with nothing set and the caller invented a SystemError about a builtin
"returning without setting an error". The inventory pointed at 1039/1042 in the same file,
which is a different function; the two raises restored there were harmless and fixed nothing.
conf163_len_typeerror pins the real one, and طول still works on a string, a list and a dict.

Lesson for the rest of the list: an inventory of line numbers is a lead, not a location.
Follow the call, not the grep.

### Four expectations had recorded the defect

conf68, conf69, conf72 and conf84 exercised the digit limit and their `.expected` files
captured what the broken build did: conf84 literally expected "التقطنا: <صنف 'نص'> قام
بالإرجاع بدون ضبط خطأ", a SystemError naming the defect. Restoring the ValueError made four
tests fail by being right. Their expectations are regenerated from the fixed build.

That is worth a rule: when a fix turns a test red, read what the test expected before
changing either side. An expectation written from a broken build is a copy of the bug, and
a suite can hold a defect in place for as long as nobody reads it.

### شريحة `PreConfig` — طبقة التهيئة المسبقة (الجزء الأول)

- نُقلت إلى `rust-port/runtime/src/preconfig.rs`: `_alifPreConfig_initCompatConfig`,
  `alifPreConfig_initAlifConfig`, `alifPreConfig_initIsolatedConfig`,
  `preconfig_copy`, `_alifPreConfig_initFromPreConfig`, `preconfig_getGlobalVars`,
  `preConfig_setGlobalVars`, و`_alif_getEnv`.
- `AlifPreConfig` صنف ++C بحقول `AlifIntT` فقط، فتُعكس بنيته في رست كـ`#[repr(C)]
  PreConfig` بتسعة حقول، وفي ++C `static_assert(sizeof(AlifPreConfig) == 9 *
  sizeof(int32_t))`: أي حقل جديد هناك يفشل البناء هنا بدل أن ينحرف التخطيط بصمت.
- الأعلام العامة (`_alifIsolatedFlag_`, `_alifIgnoreEnvironmentFlag_`,
  `_alifUTF8Mode_`) والبيئة (`getenv`) تعبر عبر حواشٍ صغيرة، فتبقى في ++C.
- `PreConfig.cpp` صار تلقائيًا في قائمة إعادة البناء القسرية المشتقّة (6 كائنات الآن).
- إثبات التنفيذ: بذر تخريب يجعل `initAlifConfig` يضع وضع العزل بدل وضع ألف،
  فتصير النتيجة 0 ناجح / 239 فاشلًا مع `ALIF_SABOTAGE=1`، وبلا التخريب 239/0.
- المتبقي في الملف: `_alifPreConfig_initFromConfig`, `_alifPreConfig_getConfig`,
  `_alifArgv_asWStrList`, و`_alifPreCMDLine_*` و`precmdline_parseCmdline`.

### شريحة `PreConfig` — الجزء الثاني

- نُقلت أيضًا: `_alifPreConfig_initFromConfig`, `_alifPreConfig_getConfig`,
  `preCMDLine_getPreConfig`, `preCMDLine_setPreConfig`.
- `AlifPreCmdline` تُعكس في رست كـ`#[repr(C)] PreCmdline`، ومعها
  `static_assert(sizeof(AlifPreCmdline) == 48)` في ++C.
- حقول `AlifConfig` تُقرأ عبر حاشية واحدة بالفهرس (`alifRustC_pcCfgGetInt`:
  parseArgv, isolated, useEnvironment, devMode, configInit)، فتبقى بنية
  `AlifConfig` الكبيرة في ++C ولا تُنسخ إلى رست.
- البوابة السلوكية: مخرجات البرامج السبعة (b1..b6, b11) مطابقة حرفيًا لمخرجات
  المرجع ++C (`alif-cpp-current`)، صفر فروق. القياس (3 جولات): النسبة الكلية
  0.953، والمدى 0.904–1.033.
- المتبقي في الملف: `_alifArgv_asWStrList`, `_alifPreCMDLine_clear`,
  `_alifPreCMDLine_setArgv`, `_alifPreCMDLine_setConfig`, `preCmdline_parseCmdline`.

### ك as a class name does not parse; س and كريم do

Observed while writing `tests/conf166_ascii_compare.alif`: `صنف ك:` fails with خطأ_نسق at the
class line, column 5, while `صنف س:` and `صنف كريم:` parse and run. The contrast is the
evidence - it is the single letter, not the class syntax, not the indentation (a tab and four
spaces fail the same way), and not the position in the file (it fails on line 1).

What it suggests: the lexer treats ك as a prefix particle - the Arabic "like/as" - so a bare ك
is not an identifier where a name is expected. If that is what is happening, refusing it as a
class name is the language working as designed, which is why this is a note and not a defect:

Second sighting, different area and a different person: while writing `tests/conf174_find_count.alif` a
loop variable named ك failed to parse at `ك = ""` with the same خطأ_نسق. Two independent sightings, one
in a class name and one in a variable, is enough to call it a property of the language rather than a
curiosity: ك alone is not an identifier wherever a name is expected. It stays a note, not a defect -
nothing has shown that a *needed* name cannot be written, only that this one cannot.
a defect entry would assert a bug that nothing here has established. When a slice shows a class
name that genuinely cannot be written, that is when it becomes one.
### شريحة `PreConfig` — الجزء الثالث: قراءة سطر الأوامر

- نُقلت `preCmdline_parseCmdline` و`_alifPreCMDLine_read` إلى preconfig.rs:
  حلقة `getopt` على `-E` و`-I` و`-X`، ثم قواعد العزل والبيئة، ثم devMode
  (`-X dev` أو `ALIFDEVMODE`)، ثم تحذير الترميز (`-X warnDefaultEncoding` أو
  `ALIFWARNDEFAULTENCODING`).
- الحواشي: `pcResetGetOpt`, `pcSetOptErr`, `pcGetOpt`, `pcOptArg`,
  `pcWStrListAppend`, `pcGetXOption`؛ والحالة تعبر ببنية `AlifRustPcStatus`.
- البوابة: 239 اختبار لغوي + 12 اختبار CLI ناجحة في البناءين، ومخرجات b1..b6
  وb11 مطابقة حرفيًا للمرجع ++C (صفر فروق)، والقياس 3 جولات: النسبة الكلية
  0.938 والمدى 0.923–0.966.
- المتبقي في الملف: `_alifArgv_asWStrList`, `_alifPreCMDLine_clear`,
  `_alifPreCMDLine_setArgv`, `_alifPreCMDLine_setConfig`, `_alif_strToInt`.

### جدول صفات النص: أي مدخل غلاف رقيق وأي مدخل ما زال يعمل

الجدول `_uStrMethods_[]` يعرض 19 عملية، ولا يعني ظهور العملية فيه أنها منقولة:
الغلاف في `clinic/UStrObject.cpp.h` يبقى ++C في كل الحالات، والسؤال هو ما يناديه.

- **غلاف رقيق إلى رست**: اربط (join)، اقسم (partition)، اقسم_ع (rpartition)،
  استبدل (replace)، جرد وجرد_يسار وجرد_يمين (strip)، افصل وافصل_ع (split)،
  هل_ترميز_بدائي (isascii)، هل_حرف_عدد (isalnum)، ازل_سابقة وازل_لاحقة
  (removeprefix/removesuffix)، و__تنسيق__ الذي يمرّ إلى منسّق رست.
- **ما زال يعمل في ++C**: اوجد (find)، كم (count)، يبدا_ب (startswith)،
  ينتهي_ب (endswith)، حرف_صغير (lower).

السبب في بقاء الأغلفة: الملف المولَّد يصرّح بها ويستدعيها، وحذفها يعني تعديل
مولَّد clinic لا الشيفرة اليدوية. فعند قراءة الجدول كتقدّم، اقرأ العمود الثاني
لا الأول: 14 مدخلًا غلاف رقيق، و5 ما زالت تعمل.

### الانحراف عن ++C لا يُثبَّت بتوقّع مولَّد من رست

شريحة قد تنحرف عن ++C حين يكون ++C مخطئًا بيّنًا - كخطأ_قيمة يُضبط ثم يُفقد
فيظهر خطأ_نظام «قام بالإرجاع بدون ضبط خطأ». لكن الانحراف يُسجَّل، لا يُعاد
توليد التوقّع عليه:

1. ملف `.expected` يُولَّد من بناء ++C كما في كل اختبار مطابقة، لا من بناء رست.
2. الحالة المنحرفة تُخرَج من الاختبار وتوضع في `defects/` بسطر يشرح أي جهة
   تخطئ ولماذا، وبتعليق في ملف الاختبار يشير إلى مدخل العيب.
3. إن لم يكن الانحراف قابلًا للتثبيت (رسالة تحمل عنوانًا متغيّرًا مثلًا)، فهذا
   سبب إضافي لإخراجه من الاختبار لا لتوليد التوقّع من الجانب الجديد.

السبب: توقّع مولَّد من رست يجعل الاختبار يوافق نفسه، فلا يبقى في الشجرة سجل
للفرق، ولا يستطيع أحد بعد أشهر أن يقول هل السطر يطابق ++C أم يخالفه. عندها لم
يعد «السلوك المتطابق» يعني شيئًا، ولا يمكن تفريق إصلاح عن انحراف.

## كيف نقيس ما بقي من ++C في نقل النص

ثلاثة أعمدة، وكل واحد منها يكذب وحده:

- **الرموز (`_cpp`)**: 30 رمزًا في الملف التنفيذي، ولا واحد منها من ملف النص.
  الأجساد الثمانية حُذفت، وألف سطر من ++C خرجت من الملف، والعمود لم يتحرك.
- **ما يستطيع البرنامج تسميته**: 19 عملية على نوع النص، 15 منها ما زالت تنفّذ
  ++C: كم، اوجد، هل_ترميز_بدائي، هل_حرف_عدد، حرف_صغير، جرد، جرد_يسار،
  جرد_يمين، ازل_سابقة، ازل_لاحقة، افصل، افصل_ع، يبدا_ب، ينتهي_ب، __تنسيق__.
  والأربع المنقولة: اربط، اقسم، اقسم_ع، استبدل.
- **ما يناديه المحرّك بلا اسم**: 89 دالة ++C ظاهرة في UStrObject.cpp و85 ساكنة،
  ولا واحدة منها قابلة للتسمية من برنامج: الترميز وفكّه، asUTF8 وأخواتها،
  الكاتب، النسخ، وآلة repr. كل اطبع وكل str() يمرّ ببعضها.

الجملة التي توفّق بينها: **عدّ الرموز يقول صفرًا للنص بينما 15 من 19 عملية
قابلة للتسمية ما زالت ++C، و89 دالة أخرى تعمل على مسارات لا يسمّيها برنامج؛
فلا هذا العدد ولا ذاك هو «كم بقي من ++C»، والصادق أن ملف النص ما زال أغلبه
++C بالسلوك الذي يصل إليه المستخدم، وكله ++C بالحجم، ولا يساهم برمز `_cpp`
واحد.**

من يقرأ «30 رمزًا، ولا واحد منها نصّي» سيستنتج أن النص انتهى، وهو بعيد عن ذلك
بخمس عشرة عملية. ومن يقرأ «15 من 19» سيظن أن ما بقي صغير، ووراءه 89 دالة
تعمل في كل طباعة.

ودرس القياس: ألف سطر خرجت ولم يتحرك عدّاد. العدّاد يقيس ما بقي مربوطًا لا ما
بقي مكتوبًا، والاثنان افترقا في هذا الملف.

### The MSVC project renamed ported symbols with preprocessor defines, and nothing tested that list

`UStrObject.cpp` was compiled on Windows with a hand-maintained list in `AlifCore.vcxproj` and
`FreezeModule.vcxproj`:

    ALIF_RUST_USTR=1;alifUStr_subString=alifUStr_subString_cpp;alifUStr_concat=alifUStr_concat_cpp;

That is the MSVC equivalent of what `ustr/switch_prep.sh` does with objcopy on Linux, and its own
comment said "if the crate ever exports another original name, add it to this list". Three slices
added six names - join, joinArray, compareWithASCIIString, equalToASCIIString, fill, fastFill - and
none of them touched it, so the Windows link would have had `switch.cpp` and `UStrObject.cpp` both
defining all six: a duplicate-symbol failure on a shipping platform that the Linux gate cannot see.

The fix is not a better-kept list. All eight C++ bodies are deleted now, so there is nothing to
rename and both projects compile that file with `ALIF_RUST_USTR=1` alone. A future slice that keeps a
C++ body must add its name in the same change; the only reliable reminder is that the list and the
crate's exports have to match, and the list is checked by nothing.

### android was never the reason to keep the C++ strings

A comment in `linuxBuild/Makefile` said "the android job passes USE_RUST_USTR=0 ... until the crate is
built for that target, that build keeps the C++ strings". True once, stale since: the android job
installs the aarch64 target, cross-builds the crate with `USTR_TARGET=aarch64-linux-android`, passes
the NDK's `llvm-objcopy` to the rename step, and verifies with readelf that the objects are AArch64.
Nothing in `.github/workflows` passes `USE_RUST_USTR=0`. The comment was corrected in `Makefile.in`
and the generated Makefile. Read the workflow before believing a Makefile comment about a platform.

### شريحة `PreConfig` — الجزء الرابع: سطر الأوامر إلى قائمة نصوص

- نُقلت `_alifArgv_asWStrList` و`_alifPreCMDLine_clear` و`_alifPreCMDLine_setArgv`.
- `_alifArgv_asWStrList`: مسار البايتات يفكّ كل وسيط بـ`alif_decodeLocale` ويبني
  القائمة في Rust؛ ومسار الحروف ينسخ القائمة القائمة. خطأ الفكّ يتبع
  `DECODE_LOCALE_ERR` كما هو: `len == -2` يعني «cannot decode …»، وغيره لا ذاكرة.
- `AlifArgv` و`AlifWStringList` تُعكسان بـ`#[repr(C)]` في رست.
- الحواشي: `pcDataAlloc`, `pcDecodeLocale`, `pcWStrListClear`, `pcWStrListCopy`.
- البوابة: 240 اختبارًا + 12 اختبار CLI في البناءين، ومخرجات b1..b6 وb11 مطابقة
  للمرجع ++C (صفر فروق).
- المتبقي في الملف: `_alifPreCMDLine_setConfig`, `_alif_strToInt`.

### بوابة رموز المكتبات الثابتة

- `scripts/check-staticlib-symbols.sh`: يجمع كل رمز `alifRust*` تحتاجه كائنات
  البناء (في `linuxBuild/build/obj` وفي `rust-port`) ثم يتحقق أن كائنًا أو
  مكتبة ثابتة تعرّفه، ويفشل مسمّيًا الناقص.
- السبب: cargo يعتبر الحزمة حديثة أحيانًا بينما `libalif_*.a` أقدم من المصدر بعد
  دمج، فيظهر العطل كـ«undefined reference to alifRust...» من داخل الرابط بعد
  دقائق من البناء. الفحص يقرأ الرموز فعليًا بدل الاعتماد على بصمة cargo.
- العلاج الذي يسمّيه الفحص: `touch rust-port/<الحزمة>/src/lib.rs` ثم
  `cargo build --release`، وهو ما احتاجه ustr اليوم (fill/fastFill ثم
  partition/rpartition/replace ثم xStrip/doStrip).

### شريحة `PreConfig` — الجزء الخامس والأخير من الملف

- نُقلت `_alifPreCMDLine_setConfig` و`_alif_strToInt`.
- `setConfig`: تمديد `xoptions` في التكوين عبر حاشية، ثم نقل أربعة حقول
  (isolated, useEnvironment, devMode, warnDefaultEncoding) بحاشية فهرس واحدة.
- `strToInt`: القرار في رست (`strtol` عبر حاشية، ثم `errno == ERANGE`، ثم حدود
  `int32`)، والنتيجة -1 عند أي فشل كما في الأصل.
- `PreConfig.cpp` صار بلا دوالّ ++C في مسار التهيئة المسبقة: كل ما فيه محاط
  بتعريف ويقابله جسم رست.
- البوابة: 246 اختبارًا + 12 اختبار CLI في البناءين، ومخرجات b1..b6 وb11
  مطابقة للمرجع، وفحص رموز المكتبات الثابتة يمرّ (135 رمزًا).

### The failure changed shape, which is why an exit status is not evidence

When `inherit_special` was replaced by an empty Rust body this morning, class creation segfaulted.
The same configuration on the afternoon tree produced no output at all and exited 0: the program
ran, did nothing, and reported success. Same defect, different face, and only the tests with a
`.expected` caught it - a runner that scores by exit status would have called that run green.

The two controls that separate the questions:
- the port running ALONGSIDE the C++ (both calls at the site, a print in the Rust body) proves the
  switch, the weak forwarder and the objcopy rename are sound, and it passes;
- an empty body replacing the C++ proves only that the program cannot live without the function.

Neither says anything about the other. `inherit_special`'s C++ effects are eleven lines (GC gate and
traverse copy, preheader, basicSize, itemSize, weakListOffset, dictOffset, mro, the eight-step
subclass ladder, MATCH_SELF, ITEMS_AT_END). `lookup_tpMro` turned out to be a plain field read, so
the one line that looked different is identical; the open difference is now `typeIsSubType_baseChain`
against the Rust `baseChain`.

### تحويل الافتراضي: وقت التشغيل من رست صار هو الإصدار

- `USE_RUST_RUNTIME` افتراضيه 1 في `linuxBuild/Makefile.in`؛ والبناء بلا رست صار
  استثناءً صريحًا `USE_RUST_RUNTIME=0` يُستعمل للمقارنة.
- البوابة على لينكس: البناء الافتراضي (رست) 247 ناجح / 0 فاشل و12 اختبار CLI،
  و`nm` يجد `alifRustRuntime_initialize` في الثنائي؛ والبناء بـ`=0` أيضًا
  247/0، فالمساران قائمان.
- المنصّات: `winBuild` لا يشير إلى `libalif_runtime` أصلًا (لا تعريف ولا ربط)،
  ولا يوجد بناء أندرويد في الشجرة. لذلك التحويل لينكس فقط، والباقي يُقلب حين
  يُوصل بناؤه بالحزمة — مسجّل كتعليق في `Makefile.in` لا كصمت.
- القاعدة المتفق عليها: C++ يُحذف من كل ملف بعد أن يكتمل نقله وبوّابته، لا قبل.

## inherit_special is ported: the bug was an address where a value belonged

Four ports failed. The probe found it in one diff.

`_alifExcBaseException_` is an `AlifObject*` - a pointer VARIABLE - while every other entry in the
ladder (`_alifLongType_`, `_alifTupleType_`, ...) is a static `AlifTypeObject` struct. The C++ writes
`(AlifTypeObject*)_alifExcBaseException_`, the VALUE. The bridge table I wrote used
`(size_t)&_alifExcBaseException_`, the ADDRESS OF THE VARIABLE. So the first rung of the ladder
compared the base's mro against a stack of bytes that is not a type object, never matched, and no
type ever received ALIF_TPFLAGS_BASE_EXC_SUBCLASS - 0x40000000, visible as the only difference
between the two transcripts once the probe printed flags before and after.

Two smaller defects came out of the same probe and were fixed first:
- the two feature flags (MATCH_SELF, ITEMS_AT_END) were rows inside the ladder loop, so a type that
  matched a subclass flag `break`ed past them. In the C++ they are checked after the if/else chain,
  unconditionally. One type in sixty was missing 0x400000 because of it.
- `lookup_tpMro` is `return _self->mro;`, and `isSubType_withMro` matches the Rust predicate exactly,
  so two suspicions were closed by reading rather than by building.

Evidence: 248 passed, 0 failed with the port in place, port symbols 8 checked 0 bad, layout 29/29.

The method is the finding: eleven lines of C++ written as a checklist, a probe that prints the same
fields in both configurations, and a mechanical diff. Three theories (flag width, GC block, ladder
order) and three full ports found nothing; the diff named the field on the first run.

### اوجد وكم: أي خوارزمية تبنيها الشجرة، وأين يقف التسليم فعلًا

- الحالات السبع عشرة في `conf174` كلها تقع في `defaultFind`. هذا قياس لا استنتاج:
  بُني برنامج يشمل `FastSearch.h` نفسه (نسخة فيها أثر) ويستدعي
  `ucs2Lib_findSlice`/`ucs2Lib_count` بنفس وسائط الحالات، فظهر `DISPATCH default`
  في كل حالة متعددة المحارف، و`findChar` في الأحادية، ولا مرة `twoWay` ولا
  `adaptiveFind`. ومخرجاته تطابق `conf174.expected` سطرًا سطرًا.
- السبب: `m < 6` في `FASTSEARCH` يسبق كل اختيار، فإبرة من أربعة محارف في نص 3004
  تبقى في `defaultFind`. الحالة التي سُمّيت في `conf174` «عبور حدّ التسليم إلى
  two-way» لا تعبره.
- شروط الاختيار كما هي في ++C: `n < 2500` أو `(m < 100 and n < 30000)` أو `m < 6`
  فـ`defaultFind`؛ وإلا فـ`two-way` حين `(m >> 2) * 3 < (n >> 2)`، وإلا
  `adaptiveFind`. وداخل `adaptiveFind` يقع التسليم حين `hits > m / 4` و`w - i > 2000`.
- `conf175` يقيس هذه الحدود: 2500 بالضبط و2499 قبله، وtwo-way مباشرة، وتسليم في
  `find` عند الإزاحة ثلاثة (الجواب 2600 لا 2597)، وتسليم في `count` بعد مطابقة
  (الجواب 2 لا 1).
- `res + count` لا يُلاحَظ إلا بمطابقة قبل التسليم، وهي ممكنة فقط إن بقي
  `i < w - 2000` بعد قفزة `mlast`: إبرة 3000 في نص 9000، مطابقة عند الصفر، والتسليم
  عند 3007. الإبرة الأقصر (1400) تجعل أول مطابقة تقفز إلى ما بعد الحدّ فيبقى
  `count` صفرًا، ولا يفرّق الاختبار بين `res` و`res + count`.

### fastsearch في رست: خطآن يُمسكان بالاختبار لا بالقراءة

- **المؤشر يتقدّم بالوحدات لا بالبايت.** كل تقدّم داخلي في ++C هو `s + i` و
  `s + start` و`haystack + index`، أي `i` وحدة. أول ترجمة كتبت
  `offset(i)` فقرأت u16 على عنوان فردي، وأجهض رست العملية برسالة محاذاة.
  الآن كل تقدّم يمر بـ`elem::<K>(p, i)` الذي يضرب في عرض الوحدة. الخطأ صاخب
  هنا، لكنه في نوع 8 بت صامت تمامًا، فالقاعدة تُكتب مرة في مكان واحد.
- **مسار المحرف الواحد يبحث داخل `[start, end)` ثم يضيف `start`.** ++C يمرّر
  `buf1 + kind1*start` و`end - start` إلى `find_char`، ثم `start + result`.
  البحث في النص كله ثم إضافة `start` يعطي 5 حيث يعطي ++C 6 في
  `س.اوجد("ج", 3)`. هذا فرق محرف واحد لا يظهر في أي اختبار تكون فيه `start`
  صفرًا، وهو بالضبط ما نجا من كل حالات conf174: كلها تبدأ من الصفر أو تستعمل
  إبرة أطول من المحرف.
- الاختباران معًا في `rustc --edition 2021 --test src/fastsearch.rs`: 3 اختبارات،
  conf174 (17 جوابًا) وconf175 (8) وحالة 8 بت، وكلها تمر. والوحدة غير معلنة في
  `lib.rs` بعد، فالبناء كما كان حرفيًا.

### حذف أجساد ++C من PreConfig.cpp

- 399 سطرًا (كل فرع `#ifndef ALIF_RUST_RUNTIME`) حُذفت من `PreConfig.cpp`، وبقيت
  الحواشي فقط: الملف 620 سطرًا بلا جسم ++C واحد لمسار التهيئة المسبقة.
- النتيجة المقصودة: `USE_RUST_RUNTIME=0` لم يبق مسارًا صالحًا لهذا الملف — الربط
  يفشل بلا `libalif_runtime`. هذا مقبول لأن الافتراضي صار رست، والمرجع ++C
  للقياس هو `alif-cpp-current` لا بناء `=0`.
- البوابة بعد الحذف: 249 ناجح / 0 فاشل، 12 اختبار CLI، ومخرجات b1..b6 وb11
  مطابقة حرفيًا للمرجع (صفر فروق).
- القاعدة: كل ملف يُحذف جسمه ++C في نفس التغيير الذي يُكمل نقله، لا قبله.

### `AlifEvalGIL` — الجزء الأول: تهيئة الـGIL وإنهاؤه

- نُقلت إلى `rust-port/runtime/src/gil.rs`: `gil_created`, `init_sharedGIL`,
  `init_ownGIL`, `alifEval_initGIL`, `alifEval_finiGIL`. التسلسل والقرار في رست،
  و`create_gil`/`destroy_gil` تبقى ++C لأنها تسلسلات ماكرو على mutex/cond.
- عشر حواشٍ: gilCreate/gilDestroy/gilLoadLocked، interpSetGil/interpOwnGil/
  interpGil/interpGilAddr/interpMain، threadInterp/threadAttach — فلا يُنسخ
  تخطيط `AlifInterpreter` أو `AlifThread` إلى رست.
- `scripts/gil-stress.sh`: ضغط بعمليات متوازية، كل واحدة بمهملة زمنية، والتعلّق
  يُحسب منفصلًا عن الفشل. شغّلته 4 عمال × 2 جولات: ok=8 fails=0 hangs=0.
- البوابة: 250 اختبارًا + 12 اختبار CLI، وخمسة رموز alifRustGIL_ في الثنائي.
- المتبقي: drop_gil/take_gil ومسار القفل (الجزء الثاني، ومعه فحص الثوابت أولًا)،
  ثم المكالمات المعلّقة والإشارات (الثالث).

### اوجد و كم صارا في رست: التصحيح، والبوابة، وعيب في formatcases ليس من هنا

- **تصحيح لما كتب أعلاه.** قلت إن خطأ «البحث في النص كله ثم إضافة البداية» لا
  تكشفه conf174. هذا غير صحيح: الحالة الرابعة فيها `س.اوجد("ج", 3)` ببداية
  غير صفرية وإبرة من محرف واحد، وهي التي أسقطت الوحدة أول مرة (5 بدل 6). لكنها
  تكشفه لأن `ج` لا تظهر قبل الموضع 3. أُضيفت حالة أصعب إلى conf175:
  `س.اوجد("ب", 3)` حيث `ب` تظهر قبل البداية أيضًا، فالبحث في النص كله يعطي 4
  والصواب 5، ومثلها في العدّ `س.كم("أ", 4)`.
- المنقول: `uStr_findImpl` و`uStr_countImpl` صارا سطرًا واحدًا يمرّر إلى رست،
  و`any_findSlice` حُذف (لم يكن له نداء آخر)، و`find_char` بقي (له ثلاثة نداءات
  أخرى). الوحدة `fastsearch.rs` معلنة الآن، ومدخلها في `lib.rs` يتبع
  `any_findSlice`/`uStr_countImpl` خطوة بخطوة.
- البوابة: 250 ناجح / 0 فاشل (conf173 وconf174 وconf175 بينها)، وفحص المكتبات
  الساكنة نظيف، ومخرجات b1..b6 مطابقة للمرجع ++C حرفًا بحرف.
- **عمود الفرع، لا الجواب فقط.** الوحدة تطبع أثرها على stderr حين يُضبط
  `ALIF_FASTSEARCH_TRACE`، فيُقارن بأثر `tools/fastsearch-trace` سطرًا بسطر.
  على حالات conf175 العشر: 63 سطرًا في كل جانب، متطابقة، بما فيها
  `HANDOFF i=3 hits=404 w-i=2597` مرتين و`HANDOFF i=3007 hits=808 w-i=2993 count=1`.
  فالشجرة لا تصل إلى الجواب نفسه بطريق آخر.
- **formatcases لا يُربط، والعيب ليس من هذه الشريحة.** بعد تحويل وقت التشغيل صار
  البناء الافتراضي `USE_RUST_RUNTIME=1`، وكائنات الشجرة تطلب
  `alifRustRuntime_initialize`، و`rust-port/eval/formatcases.sh` لا يربط حِزمة
  وقت التشغيل. وإضافة الحزمة وحدها لا تكفي: الحزمة تطلب جسورها
  (`alifRustC_wslItems`)، ثم تطلب `alifRustC_gpConfigFromDict` من `GetPath.o`
  وهو مستثنى في السكربت أصلًا. أُعيد السكربت كما كان ولم يُترك نصف إصلاح؛
  الإصلاح يخصّ شريحة وقت التشغيل: إضافة الجسور والحزمة، وإدخال `GetPath.o`
  في المجموعة.

### `AlifEvalGIL` — فحص الثوابت قبل مسار القفل

- `alifRustC_gilCheck(interp, phase)` في `AlifEvalGIL.cpp`، يُنادى من رست بعد
  كل تهيئة (phase 0) وبعد كل إنهاء (phase 1)، والخرق يُسقط التشغيل برسالة
  `GIL INVARIANT: ...` عبر `abort()`.
- إثبات أنه يصرخ: تخريب بمتغيّر بيئة يجعل `alifRustGIL_init` يتخطى التهيئة ثم
  يفحص، فتصير النتيجة Aborted ورمز 134 ورسالة «GIL INVARIANT: after init».
  وبلا التخريب 250 ناجح / 0 فاشل.
- نتيجة مهمة: تخريب مسار الإنهاء لم يُطلق الفحص، أي أن `alifEval_finiGIL` لا
  يُنفَّذ في التشغيل العادي بgil غير فارغ؛ فمسار الإنهاء يحتاج تغطية صريحة في
  الجزء الثاني، لا افتراضًا.

### حرف_صغير إلى رست، و++C من تحته محذوف

- المنقول: `uStr_lowerImpl` صار تمريرًا إلى `alifRustUStr_lower`. المساران كما
  هما: نص أسكي يُبنى بطول النص و`maxChar = 127` ثم تُهبط بايتاته، وغير الأسكي
  يمرّ محرفًا محرفًا على جدول الهبوط الكامل مع حالة سيجما الطرفية.
- المحذوف في الالتزام نفسه: `ascii_upperOrLower`، `handle_capitalSigma`،
  `lower_ucs4`، `do_upperOrLower`، `do_lower`، `case_operation` - 118 سطرًا.
  لا مستدعي لها غير `uStr_lowerImpl`، إذ لا يوجد في الجدول سوى 19 مدخلًا ليس
  فيها `حرف_كبير`.
- الجدول نفسه بقي في ++C، والجسر يمرّره: `_alifUStr_toLowerFull` هو المرجع
  الوحيد لخرائط المخطوطات، ونسخه في رست يعني جدولين يحتاجان مزامنة عند كل
  تحديث يونيكود. وكذلك `_alifBytes_lower`: المسار الأسكي في ++C جدول 256
  مدخلًا لا حلقة `if a-z`، فتمريره يحفظ السلوك بدل إعادة كتابته.
- تصريح `_alifBytes_lower` في `bridges.cpp` خارج `extern "C"`: التصريح داخله
  يعطيه ربطًا C، والتعريف في `BytesMethods.cpp` ربط ++C، فيفشل الربط. أما
  `_alifUStr_toLowerFull` وأخواتها فمعلنة في الترويسة أصلًا، وتصريحها مرة
  ثانية داخل `extern "C"` هو نفس الخطأ.
- البوابة: 251 ناجح / 0 فاشل، وفحص المكتبات الساكنة نظيف، وb1..b6 مطابقة
  للمرجع، و`conf176_lower` مخرَجه من ثنائي ++C المرجعي: أسكي، ونص بلا حالة،
  وسيجما في المواضع الثلاثة، و`İ` التي تهبط إلى محرفين، و`ẞ`، وطول نص أسكي
  طويل بعد الهبوط.

### جدول التجزئة إلى رست: مرآة التخطيط، والنداءات الراجعة عبر ++C

- المنقول كاملًا: `round_size`، `alifHashTable_getEntryGeneric`،
  `alifHashTable_getEntryPtr`، `_alifHashTable_set`، `hashTable_rehash`،
  `_alifHashTable_get`، `_alifHashTable_newFull`، `_alifHashTable_destroyEntry`،
  `_alifHashTable_destroy`، و`_alifHashTable_hashPtr`/`_alifHashTable_compareDirect`.
  كلها في `rust-port/runtime/src/hashtable.rs`، و`HashTable.cpp` صار أغلفة تحمل
  الأسماء نفسها تحت `#else`.
- البنية `AlifHashTableT` تبقى في ترويسة ++C لأن غير هذا الملف يقرأها، ولها في
  رست مرآة `#[repr(C)]` تُقارن 16 إزاحة وحجمًا بإزاحات ++C قبل أول استعمال،
  وتُجهض العملية بصراحة إن اختلفت. هذا نفس ما فعله نقل النص، والفرق أن الجدول
  بنية واحدة لا كائن بمؤشرات.
- **النداءات الراجعة لا تُطابق توقيعاتها في رست.** `hashFunc` و`compareFunc`
  ودوال التحرير والتخصيص تبقى مؤشرات مبهمة، وتُنادَى من جسور ++C بتوقيعها
  الأصلي. مطابقة توقيع مؤشر دالة ++C في رست تعمل على منصّة وتنكسر على أخرى،
  والثمن هنا نداء واحد لكل عنصر لا أكثر.
- **عناوين الدوال تُقارن كما يراها ++C.** `newFull` يختار `getEntryFunc` بمقارنة
  `hashFunc == _alifHashTable_hashPtr`، وهذان رمزان في ++C يمرّرهما مستدعونه؛
  فالمقارنة تمرّ بجسر يعيد عنوانيهما ++C، لا عنواني نظيريهما في رست، وإلا صار
  كل جدول «غير مباشر» بلا أن يظهر خطأ.
- البوابة: 254 ناجح / 0 فاشل، وفحص المكتبات الساكنة نظيف، وb1..b6 مطابقة
  للمرجع. و`conf177_hashtable` مخرَجه من ثنائي ++C المرجعي: 500 مفتاح رقمي
  (إعادة توزيع من 16 إلى 512 دلوًا، أي ستّ مرات)، وبحث عن كل مفتاح، واستبدال
  لا يزيد العدد، وحذف نصف المفاتيح، ثم 300 مفتاح نصي على مسار المقارنة.
- الحارس: `HashTable.cpp` يحمل `#ifndef ALIF_RUST_RUNTIME`، فقائمة إعادة البناء
  الإجبارية في Makefile تراه.

### جدول التجزئة — المقارنة بعنوان ++C، لا بعنوان رست

- `newFull` يختار دالة الإدخال بمقارنة `hashFunc` بـ`_alifHashTable_hashPtr`، وكلاهما
  رمز ++C يُقارن بعنوانه. المقارنة يجب أن تستعمل عنواني ++C.
- لو قورنت نظائرهما في رست، لما تحققت المساواة أبدًا، فتصير كل الجداول من النوع
  غير المباشر الأبطأ، ولا يسقط اختبار واحد: النتيجة صحيحة دائمًا، والسرعة وحدها هي
  التي تنزل. عيب سلوك صامت، لا يكشفه إلا القراءة أو قياس.

### محلّل مواصفة التنسيق إلى رست: الشريحة الأولى من FormatterUStr

- المنقول: `parseInternal_renderFormatSpec` ومساعداتها `get_integer`
  و`is_alignmentToken` و`is_signElement`، في
  `rust-port/runtime/src/formatspec.rs`. الباقي في الملف - التوزيع بحسب النوع
  والكتابة - ما زال ++C، والحدّ بينهما هو هذه الدالة: نص ومواصفة يدخلان،
  و`InternalFormatSpec` يخرج.
- `InternalFormatSpec` و`LocaleType` نقلا من داخل `FormatterUStr.cpp` إلى
  `AlifCore_FormatSpec.h`، لأن الجسر يحتاج أن يراهما. ولهما في رست مرآة
  `#[repr(C)]` تُقارن عشر إزاحات وأحجامًا قبل أول استعمال.
- **قيم `LocaleType` هي رموز المحارف لا ترتيبها**: `LT_DEFAULT_LOCALE = ','`
  و`LT_UNDERSCORE_LOCALE = '_'` ثم التالي. أول ترجمة كتبت 1 و2، فكل مواصفة
  فيها فاصل آلاف انتهت بخطأ تجزئة داخل المنسّق ++C، لأن القيمة لم تعد تعني
  ما يتوقعه. أمسكها الاختبار لا القراءة.
- الرفض الصامت منقول عمدًا (انظر `defects/d16_format_spec_silent_failure.txt`).
- الأرقام الهندية في العرض والدقة مقبولة كما في ++C، ومثبّتة في `conf178`
  (`م"{س:٥ع}|"` و`م"{ع:.٢ه}"`).
- البوابة: 255 ناجح / 0 فاشل، وفحص المكتبات الساكنة نظيف، وb1..b6 مطابقة
  للمرجع، و`conf178_formatspec` مخرَجه من ثنائي ++C المرجعي: عشرون مواصفة
  مقبولة، ومحاذاة بأربعة وجوه، وحشو، وإشارة، وصفر، وبديل، وفواصل، ودقة،
  ونص، وأرقام هندية.

### التوزيع وعرض النص إلى رست: الشريحة الثانية من FormatterUStr

- المنقول: `_alifUStr_formatAdvancedWriter` (المواصفة الفارغة تعني `str(obj)`،
  ثم المحلّل بقيمتَي 's' و'<'، ثم `'s'` وحده مقبول لأن مدخل النص لا يقبل غيره)،
  و`format_stringInternal` (الإشارة والصفر السالب القسري والبديل و`=` ممنوعة،
  والمسار السريع حين لا عرض ولا دقة، ثم قصّ الدقة، ثم الحشو، ثم النسخ)،
  و`calc_padding`.
- المخزن `AlifUStrWriter` بقي في ++C، ورست لا يعرف تخطيطه: أحد عشر جسرًا
  (كتابة نص، تحضير، حشو، نسخ، تقديم الموضع، أقصى محرف، إلخ) موضوعة في
  `FormatterUStr.cpp` نفسها لأن `format_obj` و`fill_padding` و
  `ALIFUSTRWRITER_PREPARE` محلية هناك.
- `fill_padding` و`calc_padding` مشتركتان مع المسارات العددية، فـ`fill_padding`
  بقيت في ++C ويُنادَى بجسر، و`calc_padding` نُقلت لأنها دالة صافية.
- البوابة: 257 ناجح / 0 فاشل، وفحص المكتبات الساكنة نظيف، وb1..b6 مطابقة.
  واختباران جديدان مخرجهما من ثنائي ++C المرجعي: `conf179_stringformat`
  (مواصفة فارغة، عرض، أربع محاذاة، حشو، قصّ دقة، نص فارغ)،
  و`conf180_stringformat_error` (رفض `=` على النص برسالة ثابتة، بخلاف رفض
  المحلّل الصامت في d16).

### المنسّق ثلاثة مداخل لا مدخل واحد بثلاث حالات

`FormatterUStr.cpp` ليس مسارًا واحدًا يتفرّع على النوع. فيه ثلاثة مداخل مستقلة،
لكل واحد قيمه الافتراضية في المحلّل وخريطته الخاصة من الحروف العربية:

- `_alifUStr_formatAdvancedWriter`: نص. الافتراضيان 's' و'<'، ويقبل 's' وحدها.
- `_alifLong_formatAdvancedWriter`: أعداد صحيحة. الافتراضيان 'ع' و'>'، ويقبل
  ث/ز/ع/م/س/ر ثم يحوّلها إلى b/c/d/o/x/n، ويمرّر ه/ف/ط/% إلى مسار العائم.
- `_alifFloat_formatAdvancedWriter`: عوائم. الافتراضيان '\0' و'>'، ويقبل
  '\0' و ف/ه/ط/% و'%'.

فمن يقرأ الملف على أنه «توزيع واحد» سيظن أن تعديل حالة واحدة يكفي، وثلاثتها
لها قيم افتراضية مختلفة، وثلاثتها تُنادَى من مواضع مختلفة في الكائنات.

### مدخل الأعداد الصحيحة إلى رست

- المنقول: `_alifLong_formatAdvancedWriter` وحده - المواصفة الفارغة
  (`_alifLong_formatWriter` أو `str(obj)`)، ثم المحلّل بقيمتَي 'ع' و'>'، ثم
  خريطة الحروف العربية إلى اللاتينية، ثم التوزيع بين المسار الصحيح والعائم.
- ما زال في ++C ومسنَّم باسمه: `format_longInternal` (171 سطرًا)،
  و`fill_number`، و`calc_numberWidths`، و`get_localeInfo`/`LocaleInfo`،
  و`_alifLong_format`، و`_alifUStr_insertThousandsGrouping`. هذه هي الشريحة
  التالية، وحجمها أكبر من المدخل: ست دوالّ ومعلومات اللغة تُشارك مسار العائم.
- البوابة: 258 ناجح / 0 فاشل، والمكتبات الساكنة نظيفة، وb1..b6 مطابقة،
  و`conf181_longformat` مخرجه من ثنائي ++C المرجعي: الحروف الستة، والبديل مع
  ثلاثة أنواع، والسالب، والإشارة، والصفر، والمحاذاة، والفاصلان، و'ز' (محرف)،
  و'ه' (عائم).
- ملاحظة سلوك لاحظتها ولم أحكم عليها: `م"{45:س}"` يطبع `2ث` لا `2d`،
  و`م"{45:#ث}"` يطبع `0ث101101`. البناءان متطابقان، فالنقل أمين؛ هل هذا مقصود
  في نظام الأرقام العربية أم عيب، هذا سؤال لصاحب المشروع لا للنقل.

### المسار الصحيح إلى رست: format_longInternal

- المنقول: `format_longInternal` كاملة (171 سطرًا) - منع الدقة ومنع الصفر
  السالب القسري، وحالة 'ز' التي تطبع محرفًا، وحساب القاعدة وما يُتخطّى من
  بادئة، والمسار السريع، وتتبّع الإشارة والبادئة، ثم التجميع والكتابة.
- ما زال في ++C ومسنَّم: `get_localeInfo`/`LocaleInfo`، و`calc_numberWidths`،
  و`fill_number`، و`_alifLong_format`، و`_alifUStr_insertThousandsGrouping`.
  `NumberFieldWidths` و`LocaleInfo` مبهمتان في رست: حجز بمحاذاة ثمانية وحجم
  من ++C، فلا يعرف رست تخطيطهما.
- **فخ القيم مرة أخرى**: `LT_CURRENT_LOCALE` قيمته 97 لا 4، لأن قيم `LocaleType`
  رموز محارف. كتبتها 4 أول مرة، فكل تنسيق بالنوع 'ر' (الذي يقرأ إعدادات اللغة)
  انتهى بخطأ تجزئة. هذا ثالث موضع في ليلتين تُقرأ فيه قيمة enum كأنها ترتيب؛
  القاعدة: اقرأ التعريف لا الموضع.
- البوابة: 260 ناجح / 0 فاشل، والمكتبات الساكنة نظيفة، وb1..b6 مطابقة.
  `conf181` (خريطة الحروف التسعة، سطر لكل حرف، والبديل والإشارة والصفر
  والمحاذاة)، `conf182` (تجميع بثلاثة، والنوع 'ر'، و'ز' مع 65 و0x1F600)،
  `conf183` (رفض الدقة على الصحيح برسالة ثابتة).
- ملاحظة: `ك` وحدها ليست اسمًا صالحًا، فسقط أول سطر في `conf182` عند
  `ك = 1234567`. هذه المشاهدة الثالثة لقاعدة الجزيئات المُلحقة، وهذه المرة في
  موضع اختبار لا في التسمية.

## البناء المرجعي: ما ظننته مرجعًا لم يكن مرجعًا (2026-12-28)

- `make release` وحدها **ليست بناء ++C**. `linuxBuild/Makefile` فيها
  `USE_RUST_RUNTIME ?= 1`، فالبناء الافتراضي يُمرّر `-DALIF_RUST_RUNTIME`، وكل
  تعريف ++C محاط بـ`#ifndef ALIF_RUST_RUNTIME` يُستبعد. عشرة مصادر تسير في رست
  في البناءين معًا: `FormatterUStr`، `HashTable`، `AlifState`، `AlifLifeCycle`،
  `AlifRun`، `InitConfig`، `PreConfig`، `PathConfig`، `GetPath`، `AlifEvalGIL`.
  الدليل في الملف نفسه: `nm build/alif | grep alifRustRuntime_initialize` يعطي 1،
  والبناء الذي سمّيته `alif-cpp` يصدّر `alifRustFormat_stringWriter` و
  `alifRustFormat_longWriter` و`alifRustFormat_parseSpec` و`alifRustC_fmtFindMaxChar`.
- البناء المختلط (تقييم ++C وكائنات ++C وعشرة مقاطع من رست) بناء قائم وليس مرجعًا،
  ولا يُعاد بناؤه للقياس: كل اتفاق فيه على تلك المقاطع هو تنفيذ واحد يوافق نفسه.
- القاعدة: **البناء المرجعي هو ما استُبعدت منه كل الأجساد المنقولة**، أي
  `make release USE_RUST_RUNTIME=0 USE_RUST_USTR=0`. ما دام مقطع منقول داخل
  المرجع، فالمقارنة عليه خالية من الدليل، والمقارنة على بقية المقاطع صحيحة.
- أثر ذلك على ما كُتب أعلاه في هذا الملف: عبارات مثل «البناءان متطابقان، فالنقل
  أمين» صحيحة على المقاطع غير المنقولة فقط. مسار التنسيق (`FormatterUStr`) وترتيب
  جداول التجزئة (`HashTable`) من المقاطع المنقولة، فالاتفاق فيهما لم يكن دليلًا.

## اقرأ الفرع الذي يعمل، لا الفرع الذي تتوقّعه (2026-12-28)

- خطأان في ليلة واحدة، وكلاهما من قراءة فرع خاطئ: الأول أن `make release` ظُنّ بناء
  ++C وهو يمرّر `-DALIF_RUST_RUNTIME` فيسقط كل جسم محاط بـ`#ifndef`؛ والثاني أن
  `_alifLong_formatAdvancedWriter` ظُنّ خاليًا من الأنواع الجذرية، والحقيقة أنها موجودة
  في قسم `#ifndef ALIF_RUST_RUNTIME` بحروف عربية: ث (b)، م (o)، س (x)، هـ (e)، ف (f)،
  ر (n)، ز (c). فما «أضافه المنفذ» هو الأسماء اللاتينية وحدها، لا الأنواع.
- **القاعدة**: قبل أي حكم على سلوك، اقرأ الجسم الذي يعمل فعلًا - قسم `#ifndef` للمرجع
  وقسم `#else` للبناء المختلط - لا أول تعريف تصادفه في الملف. الملف يحمل تعريفين
  للاسم نفسه، وأول تعريف في الترتيب ليس هو الذي يعمل في البناء الذي تقيسه.

## الدرس الذي كلّف الليلة: الرقم المتحرّك هو ما كشف كل خطأ (2026-12-28)

- كل انحراف في هذه الليلة جاء من قراءة ملف وتصديق أول فرع فيه: بناء المرجع
  (`make release` وهو يمرّر `-DALIF_RUST_RUNTIME`)، ثم مفتاح الأنواع في
  `_alifLong_formatAdvancedWriter`، ثم مسار ميت ظننته المسار الحيّ في رست.
  ولم تكشفها اختبارات، بل **رقم تحرّك حيث لا ينبغي**: 456 صار 454، ثم 454 صار 455،
  ثم ظهر خامس مختلف بعد إصلاح المرجع وحده.
- القاعدة العملية: إذا تحرّك عدد بعد تغيير لا يمسّه، فالخطأ في فهمك للمسار لا في
  العدد. اتبع الرقم قبل أن تتبع حدسك.
- ومسار التنسيق في رست يمرّ بـ`alifRustFormat_longInternal` في حزمة runtime
  (أُثبت بأثر تشخيص عند الغلاف)، لا بمسار `formatTo` في حزمة ustr: الأول لسلاسل
  التنسيق `م"..."`، والثاني لـ`%` على نمط libc. خلطهما يضيّع الإصلاح في مكان لا
  يُنفَّذ.
## Judge a build by the archives on its link line, never by the prefix of its symbols

Counting `alifRust*` symbols said a hybrid build was pure and a pure build was
hybrid, in the same evening, and it cost the night. `alifRustC_`, `alifRustP_`,
`alifRustAST_` and `alifRustParser_` are C++ bridge functions the Rust crates
call; `alifRustUStr_` is the only Rust code the reference build carries, and it
carries it because no C++ formatter exists to carry instead. The evidence that
settles it is which `rust-port/*/target/release/lib*.a` archives appear on the
link command, and `scripts/build-reference.sh` prints exactly that.

The opposite mistake is the same mistake. "Both builds agree" meant 266 green
tests that cannot see formatting at all, because both binaries format strings
through the same Rust engine. A corpus that passes under both builds is evidence
about what it exercises, and it exercises nothing on that path.

## حقيقة لغة لا عيب: الأصناف المعرَّفة في ألف لا تُحمّل المؤثرات (2026-12-28)

- المقيس (`tests/conformance/dunder01_operators.alif`، والبناءان متطابقان): صنف
  يعرّف `__add__` و`__radd__` و`__eq__` و`__len__` و`__str__` لا يُستدعى منه شيء.
  `ا + ب` يرفع «عملية غير مدعومة +: 'ع' و 'ع'»، و`5 + ا` يرفع «... 'صحيح' و 'ع'»،
  و`ا == ب` يعطي خطأ (هوية لا `__eq__`)، و`طول(ا)` يرفع «ليس للكائن من النوع 'ع' طول».
- الأسماء العربية (__جمع__) تُهمَل أيضًا، فليست المسألة تسمية: **تحميل المؤثرات
  غير موجود لأصناف المستخدم** في هذه اللغة. حدّ تصميم لا خلل، ويُكتب هنا حقيقةً
  ليُعرف قبل أي عمل على توزيع الأصناف: «دعم المؤثرات» يعني بناء ميزة، لا نقلها.
- ما يعمل: الباني (`باني`/`__init__`) و`__اخرج__` (مدير السياق) — مثبّتان في
  برامج أخرى؛ وما لا يعمل مثبّت الآن بالرسائل نفسها في البرنامج أعلاه.
## alif-cpp-current is not a reference

alif-cpp-current is a snapshot from 27 December. It disagrees with 23 expectations
that are in tests/ today, it segfaults on 8 of the 203 conformance programs, and on
11 more it answers "قام بالإرجاع بدون ضبط خطأ" where the current build gives the real
error. Recording a baseline from it pins old behaviour and makes the port look worse
than it is. The regression gate records from the shipped default build instead;
equivalence against C++ is the 462-program corpus, which uses a real reference build.


## أبجدية تنسيق الأعداد العربية: 0-9 لاتينية و10-15 أبجدية (2026-12-29)

المقيس بالبايت على المرجع بعد إصلاح d17 (main 9211e0d3؛ وقياسي المحلّي على
linuxBuild/build/alif-reference md5 3db22915399356271d3e80946973bea4 يطابق):

- م"{45:س}"    -> 32 d8 ab                     «2ث»
- م"{45:#ث}"   -> 30 d8 ab 31 30 31 31 30 31   «0ث101101»
- م"{45:#س}"   -> 30 d8 b3 32 d8 ab            «0س2ث»
- م"{4095:#م}" -> 30 d9 85 37 37 37 37         «0م7777»

الحرف الأبجدي هو قيمة الرقم لا عرضٌ للعيب: 13 يُطبع «ث»، فـ45 في الست عشري
«2d» باللاتينية و«2ث» بألف، قبل الإصلاح وبعده سواء. وبادئات الصيغة البديلة
حروف عربية أيضًا: 0ث ثنائي، 0س ست عشري، 0م ثماني؛ إعادة تثبيت بـ«0b»/«0x»/«0o»
خطأ. وما غيّره d17 هو الوصلة وحدها: م"{255:>8س}" انتقل من
5b 20 20 20 b3 d8 ad d8 ad 5d 0a إلى 5b 20 20 20 20 20 20 d8 ad d8 ad 5d 0a،
أي بايت شارد واحد زال وثلاث مسافات صارت ستًّا، والأرقام نفسها لم تتغيّر.
مثبَّت في tests/conf181_longformat و tests/conf188_fillnumber، وكلا البناءين
يطابقهما (2026-12-29).


## rust-port/lexer ليس محلّل النسخة المشحونة، بل هارنس قياس (2026-12-29)

`rust-port/lexer` (الحزمة `alif-lex`) محلّل مستقلّ يُبنى كبرنامج قياس وحده. المحلّل
الذي يشحنه المفسّر هو `rust-port/abiport` (الحزمة `alif-lexer-abi`)، وهو ما يدخل
البناء عند `USE_RUST_LEXER=1` (linuxBuild/Makefile:40). فلا يُشترط أن يتطابق
الاثنان، ولا أن ينتقل إصلاح من أحدهما إلى الآخر:

- إصلاح «5.» (النقطة تبقى في العدد أمام أي محرف غير رقم) وقع في abiport وحده،
  لأن الخطأ المقيس كان في المفسّر المشحون. مثبَّت في
  tests/conformance/numedges02_trailing_dot.alif.
- ما يفعله alif-lex بالنقطة لا يقيس المشحون، كما أن رقم «28x» القديم لم يكن
  مقارنة نقل أصلًا: جاء من alif-lex لا من abiport (AGENTS.md، و
  benchmarks/lexbench/README.md). رقمه الحالي 2.7x على lexbench، ومن
  benchmarks/lexbench/cpplex.cpp في الطرفين.
- كل رقم يُنسب إلى alif-lex يجب أن يقول ذلك بلفظه: هارنس، لا محلّل مشحون.


## عمود المطابقة صار يشمل tests/ — وتغيير الأساس موثَّق (2026-12-29)

- **قبل**: `scripts/conformance.sh` كان يمشي على `tests/conformance/` وحدها:
  470 برنامجًا، 466 متطابق و4 مختلف.
- **بعد**: يمشي على `tests/conformance/` و`tests/`: 560 برنامجًا، 554 متطابق و6
  مختلف. الاختلافان الإضافيان هما `conf328_int_percent` و`conf430_format_specifiers`،
  وهما التثبيتان القديمان للانحراف نفسه الموثَّق في `scripts/conformance_known_diffs.txt`
  (% على الصحيح، ورموز التنسيق) فلا جديد.
- **السبب**: البوابة كانت تقارن `tests/*.alif` بتوقّعاتها، ولا شيء كان يقارنها بناءً
  ببناء، فانحراف في التسعين برنامجًا هناك لا يظهر إلا كتوقّع قديم على بناء واحد —
  أي أن الفرق بين البناءين كان غير مرئي في ذلك القسم.
- **ما يقيسه الأمر الآن**: `sh scripts/conformance.sh <reference> <candidate> <label>`.
  ومن يريد إعادة الرقم القديم: `ALIF_CONF_EXTRA=conf` يقصر المشي على
  `tests/conformance/` وحدها.
- **النتيجة**: تسعون برنامجًا قيست بناءً ببناء لأول مرة، وكلها متطابقة إلا الاثنين
  المعروفين. القسم القديم صمد لاختبار لم يمرّ به قبل اليوم.
## Which profile runs the _io Rust code

IOBase.cpp is guarded by ALIF_RUST_MODULES, not by ALIF_RUST_RUNTIME, because the
modules crate only enters the link with USE_RUST_MODULES=1. Consequence, measured:
in the default build the _io Rust code never runs - nm IOBase.o has zero references
to alifRustIO* - and in the all-rust build it runs on every text-IO operation.
Sabotaging the five exported _io functions to return nullptr leaves the default build's
corpus fully green (561/0) and fails all of it in the all-rust build (563/563). Any
sabotage aimed at _io has to run against the all-rust profile, or it measures nothing.
Two of my own "the gate does not reach this" conclusions came from running the
experiment in the wrong profile.

## IOBase.cpp: what is left is not reachable

Everything still in C++ in IOBase.cpp is a base-class default that every real file
object overrides, so porting it would add code nothing runs:

| function | overridden by |
|---|---|
| closeImpl | Buffered/TextIO close |
| readlineImpl | TextIO.cpp:1457 _ioTextIOWrapper_readlineImpl — والغطاء نفسه ميت، انظر القسم الأخير |
| seekableImpl | BufferedIO.cpp:274, FileIO.cpp:482 |
| readableImpl | BufferedIO.cpp:280, FileIO.cpp:470 |
| writableImpl | BufferedIO.cpp:286, FileIO.cpp:476 |
| ioBase_traverse | subclass GC slots |

The live code is in BufferedIO.cpp, FileIO.cpp and TextIO.cpp. That is where the next
slice belongs.

## The buffered read unit, sized before it is written

`_io_Buffered_readImpl` is 19 lines but dispatches into two statics that carry the read
machine:

| function | lines | distinct C++ APIs |
|---|---|---|
| `_bufferedReader_readAll` | 90 | 18, including `alifBytes_fromStringAndSize`, `alifBytes_concat`, `alifList_new/append`, `ALIF_SAFE_DOWNCAST(READAHEAD(...))` |
| `_bufferedReader_readFast` | 64 | 13, including the buffer protocol (`alifBuffer_fillInfo`, `ALIFBUF_CONTIG_RO`) and type-identity checks against `alifBufferedWriterType` and `alifFileIOType` |

So the unit is about 170 lines and roughly 25 bridges, and the halves are not separable:
`readFast` falls through to the buffer fields `readAll` resets. That is two sittings at
the pace the rest of this file has gone, and the first one should be `readAll` plus the
buffer-field accessors, with `readFast` and `readImpl` after it.

## ما لا تستدعيه اللغة من _io: ثلاث قياسات من مسار المدونة (٢٩ ديسمبر)

قِيست هذه في مسار المدونة على الغلاف النصي، لا بالقراءة في المصدر، وهي تحدّ ما يستحق
النقل:

1. **لا قراءة بالأسطر.** `قرا_سطر` و`سطر` و`قراءة_سطر` ترفع `خطأ_صفة` على الغلاف
   النصي: الصفة غير موجودة أصلًا، فليست دالةً تفشل بل دالةً لا تُرى.
2. **لا تكرار على ملف نصي.** `لكل س في ن` يرفع `خطأ_نوع: كائن لا يمكن التكرار عليه`،
   فالمسار الذي يقرأ سطرًا لكل دورة في `_ioTextIOWrapper_iterNext` لا يُبلغ.
3. **`اقرا(n)` يعمل**، وكذلك القراءة بلا وسيط.

**تصحيح (٢٩ ديسمبر، من حارة المدونة):** الاسم الذي يعمل هو **`اقرا_سطر`**، ويرجع
السطر ومعه سطر جديده. الأسماء التي كنت سجّلتها ترفع `خطأ_صفة` هي `قرا_سطر` و`سطر`
و`قراءة_سطر` — أي أن الخطأ كان في التهجئة لا في الغياب. فالاستنتاج التالي عن
«عائلة readline الميتة» يسقط: `_ioTextIOWrapper_readline` **حيّة** عبر `اقرا_سطر`،
و`_io_IOBase_readlineImpl` وحده غير مُبلَغ لأنه مغطّى.

**الدرس في الجدول نفسه:** ثلاثة تهجئات خاطئة أعطت `خطأ_صفة` فقُرِئت «الصفة غير
موجودة». الاسم الصحيح كان موجودًا. هذا هو الدرس نفسه الذي علّمنا إياه المستدعي
المعلَّق: تحقّق من الاسم في المصدر قبل أن تستنتج من رسالة الخطأ.

الأثر على الشريحة القادمة: الجدول أعلاه يقول إن `_io_IOBase_readlineImpl` يغطيه
`_ioTextIOWrapper_readlineImpl` — صحيح، لكن **الغطاء نفسه ميت** بحسب القياس الأول.
فالعائلة كلها (`readlineImpl`، `_ioTextIOWrapper_readline`، `iterNext`، و`readAll` من
جهة النص إن وُجد) تبقى في ++C ولا تُنقل: نقلها يضيف سطحًا لا يبلغه برنامج. وهذا
استثناء صريح من «انقل ما بقي»: البقية هنا لا يسقط شيء بحذفها، والفرق بين «لم أبلغها»
و«لا يمكن بلوغها» هو ما يجعل الحذف آمنًا.

في المقابل، مسار `اقرا` حيّ بالقياس الثالث، فوحدة القراءة المخزَّنة
(`_bufferedReader_readAll` ثم `readFast` ثم `readImpl`) تبقى كما وُزِّنت في القسم
السابق. الشرط الذي أضعه على كل دالة في هذه الوحدة: أن يكون لها مستدعٍ في مسار
`اقرا` وحدها، وإلا بقيت في ++C.

**خطأان مختلفان لنفس خطأ المستخدم.** القراءة من كاتب مغلق ترفع `خطأ_صفة`، ومن قارئ
مغلق ترفع `خطأ_قيمة`. مسجَّل في `problems-لغة-ألف.md` ومتروك بلا إصلاح: توحيد الصنف
قرار في اللغة لا في المنفذ.

## أساس جديد: سلسلة الأدوات 1.83.0 (٢٩ ديسمبر)

بعد أن تقدّم main إلى `5a46ec9a` (تثبيت 1.83.0، وUSE_RUST_OBJECTS افتراضيًّا، وحذف
حلقة التقييم ++C)، أُعيد البناء من الصفر على الفرع `io/readline` = `b157bdc9`:

- البناء: `rm -rf linuxBuild/build` + `rust-port/build.sh` + `make release` بالأعلام
  الثمانية، بلا PGO.
- البوابة: **574 ناجحًا، 0 فاشل، 0 متخطّى**، مع 4 فروق معروفة و2 انهيارات معروفة
  (`scripts/conformance_known_diffs.txt` و`scripts/known_crashes.txt`).
- هذا هو الأساس الذي تُقاس عليه الشرائح التالية. الأرقام القديمة (568/0/0 على
  `639689b6`) كانت على سلسلة أدوات سابقة ولا تُقارن بها: المدونة نفسها كبرت من 568
  إلى 574 برنامجًا.
- الدرس: «احذف مجلد البناء» تعني `linuxBuild/build` و`rust-port/*/target`، لا
  `linuxBuild` كلها — فيه ثلاثة ملفات متتبَّعة.

## `_bufferedReader_readAll`: ما يجب أن يُنقل حرفيًا، وفَرْعٌ لا يُبلَغ (٢٩ ديسمبر)

قُرئ الجسم كاملًا قبل الكتابة، وخرج منه شيء يجب أن يُقال قبل النقل:

- **الفرع الأول** (الصفة `readall` موجودة على الخام) يُرجع بايتات الخام كما هي، وهو
  المسار الذي يسلكه كل برنامج في المدونة: `FileIO` تعرّف `readall`، فـ`اقرا()` على
  قارئ ملف مخزَّن تنتهي هنا.
- **الفرع الثاني** (لا `readall`: حلقة `chunks` ثم `alifBytes_join`) **لا يُبلَغ** في
  المدونة، وفيه عيب قائم: عند نهاية التدفق مع `currentSize != 0`، سطر
  `alifBytes_join` معلَّق في ++C، فيُسنَد `res = tmp` و`tmp` هو nullptr. أي أن
  الدالة تُرجع nullptr بلا استثناء مرفوع، وهذا ما يسمّيه المفسّر
  «SystemError: returned NULL without setting an exception». **يُسجَّل ولا يُصلَح**،
  ويُنقل حرفيًا عند النقل: إصلاحه أثناء نقل شريحة يعني تغيير سلوك لم يُطلب.
- **قاعدة النقل** إذن: `_bufferedReader_readAll` تُنقل بحرفها، بما في ذلك الفرع
  الميت، ويُقاس أثرها في البوابة بالبرامج الأربعة عشر التي تستدعي `اقرا()` بلا
  وسيط. إن لم يسقط منها شيء عند التخريب، فالشريحة لم تكن حيّة وأُعيدت.

الجسور المطلوبة (14، كلها في `BufferedIO.cpp` تحت `ALIF_RUST_MODULES`، على نمط
`alifRustC_bufOk`): `readahead` (من `READAHEAD`)، `bufferAt`، `advancePos`،
`bytesFromStringAndSize`، `callNoArgs`، `bytesCheck`، `bytesGetSize`، `bytesConcat`،
`listNew`، `listAppend`، `setTypeError`، `xincref`، `decref`، و`nonePtr` (موجود).
`alifRustC_ioGetOptionalAttr` موجود بالفعل، ولا حاجة إلى `alifBytes_join` لأنه
معلَّق في المرجع نفسه.

## `_bufferedReader_readAll` نُقلت، وما قاسه التخريب (٢٩ ديسمبر)

الشريحة على `aa2f9d3f` (فوق main = `f2667e45`): ثمانية أعلام، PGO لم يُشغَّل.

- البوابة قبل التخريب: **574 ناجحًا، 0 فاشل، 0 متخطّى**، 4 فروق معروفة، 2 انهيارات.
- التخريب في البناء المُشحون: **0 ناجحًا، 575 فاشلًا**، وأول فشل
  «فشل استيراد مكتبة الترميزات» لا برنامج ملفات.
- بعد الاسترجاع: 574/0/0.
- البناء الافتراضي: `BufferedIO.cpp` تُصرَّف وحدها بنجاح (38,256 بايت)؛ كل الإضافات
  داخل الحارس.

**الدرس الأهم:** `readAll` ليست دالة ملفات، بل على **مسار الإقلاع**: استيراد
المكتبة القياسية يقرأ ملفات `.alif` بـ`اقرا()`، فتخريبها يقتل المفسّر قبل أول
اختبار. لذلك لا يوجد بناء تكون فيه ميتة، وهذا برهان حياة أقوى من قائمة برامج،
وأخشن. إن أُريد قياس أدقّ لاحقًا، فالتخريب يجب أن يكون جزئيًّا (إرجاع بايتات ناقصة)
لا كليًّا، حتى تبقى البوابة قادرة على الإقلاع.

**نقطتان تقنيتان كلّفتا تصحيحًا:**
- `alifBytes_concat` ترجع `void` في هذا المشروع، لا `int`. فحص ناتجها لا يُصرَّف.
- اثنان من الجسور التي كنت أعددتها للكتابة كانا موجودين أصلًا في حزمة الموديولات
  (`alifRustC_bytesFromStringAndSize` و`alifRustC_bytesCheck`)، فالمكتوب ثمانية لا
  عشرة. اقرأ `rust-port/modules/src/rt.rs` قبل كتابة جسر.
- `alifRustC_listNew()` في حزمة الموديولات بلا وسيط، و`ALIF_CLEAR(x)` تعني
  إسناد nullptr بلا إنقاص مرجع، لأن القائمة أخذت المرجع.

**التالي:** `_bufferedReader_readFast` (٦٤ سطرًا، بروتوكول المخزن وفحص الهوية أمام
`alifBufferedWriterType` و`alifFileIOType`)، ثم `_io_Buffered_readImpl` (المُوزِّع،
وفيه `CHECK_INITIALIZED` و`CHECK_CLOSED`)، ثم `read1Impl`، ثم `flushImpl` و
`buffered_flushAndRewindUnlocked`.

### البناء الافتراضي كاملًا، لا كائنًا واحدًا (٢٩ ديسمبر)

طلب من حارة البناء: «كائن يُصرَّف ليس ثنائيًّا يُربَط». نُفِّذ على `0943372d`:

- `make release` بلا أي علم: بُني ورُبط، الثنائي 9,125,056 بايت.
- البوابة على الثنائي الافتراضي: **574 ناجحًا، 0 فاشل، 0 متخطّى**، نفس 4 فروق و2 انهيارات.
- `nm build/obj/Modules/_io/BufferedIO.o` في هذا البناء: **صفر** إشارات إلى
  `alifRustBuf_readAll`، أي أن الحارس أخذ جسم ++C كما يجب.
- ثم أُعيد بناء الأعلام الثمانية (والثنائي فيه إشارة واحدة إلى الدالة)، فالشجرة
  تركت في حالة الشحن.

هذا هو الفحص الكامل للوجهين: البناء الافتراضي يربط ويعمل، والمُشحون ينفّذ رست.

## readFast: لماذا رجعت إلى ++C (٢٩ ديسمبر)

نُقلت `_bufferedReader_readFast` إلى رست في `606c606e` ثم أُعيدت إلى ++C في
الالتزام التالي، والسبب مقيس لا مُقدَّر:

- تخريب قراءة قصيرة (n-1) في البناء المُشحون: **574 ناجحًا، 0 فاشل** — البوابة لا ترى.
- `tests/conformance/io07_read_units.alif` (نصي): a/bc/de/f في البناءين.
- مقبض ثنائي `افتح(مسار,"قث")`: `اقرا(1)` تُرجع `عدم`، و`اقرا()` تُرجع b'abcdef'،
  ثم `اقرا(1)` تُرجع `عدم`. المقبض النصي وحده يعمل بعدد البايتات.

السبب البنيوي: `readFast` تخدم المخزن، ولا شيء يعبّئ المخزن إلا `readAll` وهي
تُفرغه، و`readGeneric` (التي تعبّئه) **معلَّقة في المرجع**. فشرط `n <= readahead`
لا يتحقق أبدًا. أي أن السطح كله غير مُبلَغ، والعيب مسجَّل في
`problems-لغة-ألف.md`: القراءة بعدد بايتات من ملف ثنائي ترجع `عدم`.

القاعدة المستفادة: «لا برنامج يبلغها» ليست عيبًا في المدونة وحدها؛ ابحث أولًا عن
السبب في المرجع — هنا كان سطرًا معلَّقًا.

## قاعدة: لا برنامج يبلغها ⇒ اقرأ المرجع أولًا (٢٩ ديسمبر)

حدث مرتين في يوم واحد، فصار قاعدة لا ملاحظة:

1. `_io_Buffered_readImpl` بلا وسيط (n == -1) يذهب إلى `readAll`، وهي حيّة.
2. `readFast` لم يحرّكها تخريب قراءة قصيرة، ولم يبلغها برنامج كتبته.
3. `readAll` بلا وسيط كان يعمل في كل برنامج، لكن تخريبها الكلي قتل الإقلاع.

في الحالتين كان الجواب في المرجع لا في المدونة: `_bufferedReader_readGeneric`
**معلَّقة** في `BufferedIO.cpp`، وهي وحدها تعبّئ المخزن. فشرط `n <= readahead` في
`readFast` لا يتحقق، و`readImpl` في فرع `n >= 0` تُرجع ALIF_NONE دائمًا. أي أن
«لا برنامج يبلغها» كانت أثرًا لسطر معلَّق، لا ثقبًا في المدونة.

**القاعدة:** حين لا يبلغ برنامجٌ دالةً، اقرأ جسمها ومستدعييها في المرجع قبل أن
تكتب برنامجًا جديدًا. إن كان المستدعي معلَّقًا أو الشرط غير قابل للتحقق، فالجواب
«غير قابلة للبلوغ» ويُوثَّق بالسبب، لا برنامج يُكتب عبثًا.

## جدول الوصول في وحدة القراءة المخزَّنة (٢٩ ديسمبر، بالقياس)

| الدالة | الحالة | الدليل |
|---|---|---|
| `_bufferedReader_readAll` | **حيّة، منقولة إلى رست** | تخريبها يقتل الإقلاع: 0/575 |
| `_bufferedReader_readFast` | **غير قابلة للبلوغ** | تخريب قراءة قصيرة: 574/0 لا يتغيّر؛ بقيت في ++C |
| `_io_Buffered_readImpl` (n == -1) | حيّة عبر `readAll` | كل `اقرا()` في المدونة |
| `_io_Buffered_readImpl` (n >= 0) | غير قابلة للبلوغ | ترجع ALIF_NONE لأن المخزن لا يُعبَّأ |
| `_io_Buffered_read1Impl` | **حيّة** — تصحيح | `TextIO.cpp:1058` تنادي `Read1` على المخزن حين `hasRead1`، فكل `اقرا(n)` على ملف نصي يمرّ بها: تخريبها يجب أن يُسقط تلك البرامج |
| `_io_Buffered_readlineImpl` | غير قابلة للبلوغ | لا قراءة بالأسطر في اللغة |
| `_buffered_flushAndRewindUnlocked` | لم تُقس | — |

تصحيح لتعليمات سابقة: `read1Impl` ليست ميتة كـ`readImpl`. لها فرع بديل حين
`readahead == 0` (تكرار مباشر من الخام عبر `_bufferedReader_rawRead`)، وهو المسار
الذي يسلكه الغلاف النصي. `readImpl` وحدها هي التي لا ينجح فرعها `n >= 0`.

**قرار مؤجَّل للغة لا للمنفذ:** فكّ تعليق `readGeneric` يُحيي `readFast` و`readImpl`
معًا، لكنه تغيير في سلوك اللغة نفسها، ومقارنة المرجع تصير بلا معنى إن سبقها المنفذ.
يُسجَّل ولا يُنفَّذ.

## read1Impl نُقلت: العمود الوحيد الذي يميّزها (٢٩ ديسمبر)

- البوابة قبل التخريب: **575 ناجحًا، 0 فاشل** (ثمانية أعلام، PGO لم يُشغَّل).
- التخريب في البناء المُشحون — قراءة قصيرة ببايت في `alifRustBuf_read1`:
  **573 ناجحًا، 2 فاشلان**، والاثنان برنامجان في `examples/` يقرآن بعدد بايتات.
- بعد الاسترجاع: 575/0/0.

فـ`read1Impl` حيّة ومقيسة، بخلاف `readImpl` و`readFast`. ثلاثة مواضع للإدراج في
ملف واحد (`BufferedIO.cpp`): إعلانات في كتلة `extern "C"` العليا، وجسور بعد
تعريفات المقدَّمات، وجسم الدالة. وكتابة الثلاثة في تصحيح واحد كلّفت نافذة: كتلة
`extern "C"` في غير موضعها تبتلع كل تعريف بعدها بروابط C.
والماكروان `ENTER_BUFFERED`/`LEAVE_BUFFERED` يفكّان وسيطهما، فلا يُمرَّر إليهما
`(Buffered*)_self` مباشرة.

## لا بحث ولا موضع على المقبض النصي، والملف الثنائي ميت في الاتجاهين (٢٩ ديسمبر)

- **لا `موضع()` ولا `ابحث()` على مقبض نصي.** `موضع(0)` و`ابحث(0)` ترفعان `خطأ_صفة`
  داخل `حاول`، ولا تحرّكان الموضع: القراءة بعدهما تكمل من حيث كانت. فأي نقل
  ينفّذ بحثًا أو موضعًا على مقبض نصي يخالف المرجع، والبوابة لا تكشفه لأن لا شيء
  يستطيع نداءه.
- **الملف الثنائي ميت في الاتجاهين، في المرجع لا في المنفذ** (حارة المدونة،
  `07e3c30a`): قراءة N بايت تُرجع `عدم` من أول قراءة بلا خطأ، و`اقرا_سطر` ترفع
  `خطأ_نظام_تشغيل` لأن `اقرا` أعادت `عدم` حيث وُعدت بايتات، والكتابة الثنائية
  تترك الملف فارغًا. سلوك متطابق على البناءين.
  **الأثر على النقل:** لا تُنقل أي قراءة أو كتابة ثنائية كسطح يعمل، ولا يُسمح لمنفذ
  أن يُظهرها حيّة: لو أعادت رست بايتات حيث يُرجع المرجع `عدم`، فهو اختلاف يراه
  المستخدم ولا تراه البوابة.
  **قواعد الوضع، من محلل المرجع (`_IOModule.cpp`) و`objio21`:**
  حروف الفعل: `ض` إضافة، `ق` قراءة، `ك` كتابة. وحروف العلم: `ث` ثنائي،
  `x` إنشاء، `+` تحديث، `t` نص. والحروف العربية أوائل الكلمات (قراءة، كتابة،
  إضافة، ثنائي)، واللاتينية تعمل كما هي (`rb`، `r+b`). الترتيب لا يهم، فـ`قث`
  و`ثق` تفتحان.
  **و`ث` علم لا وضع:** يجب حرف فعل واحد من `ض/ق/ك`، وبدونه يبني المحلل وضعًا
  خامًا فارغًا، ويأخذ `FileIO` فرع الوضع السيئ، ورسالة ذلك الفرع **معلَّقة**،
  فـ`ث` وحدها ترفع `خطأ_نظام` عاريًا لا `خطأ_قيمة`.
  فالصواب: «`ث` علم الثنائي؛ القراءة الثنائية `قث`، والكتابة الثنائية `كث`،
  وأيٌّ منهما بلا حرف فعل خطأ_نظام عارٍ».
  والتكرار والحروف المجهولة والنص مع الثنائي مرفوضة كلها بـ`خطأ_قيمة`.
  وأثران مؤكَّدان: `كث` تقصّ الملف عند الفتح ثم لا تكتب شيئًا (ضياع صامت)،
  ومقبض `قث` **لا يملك `اكتب` أصلًا**، فمحاولة الكتابة عليه `خطأ_صفة` لا خطأ
  «للقراءة فقط».

## التخزين المؤقت: العتبة تعتمد على حجم الكتابة (٢٩ ديسمبر، من حارة المدونة)

- كتابة أربعة حروف **لا تُرى** من مقبض ثانٍ حتى يُغلق الكاتب.
- كتابة مئة ألف حرف **تُرى كاملة** قبل الإغلاق.
- فالدفعة تُفرَّغ حين تمتلئ، ورؤية القارئ تعتمد على حجم الكتابة لا على الإغلاق.
- **ولا دالة تفريغ في اللغة**: `فلاش` ترفع `خطأ_صفة`.
- البناءان متطابقان في ذلك، فهو سلوك المرجع لا المنفذ.

**الأثر على النقل:** أي نقل لمسار كتابة مخزَّنة يجب أن يفرّغ عند العتبة نفسها وفي
اللحظة نفسها داخل الملء. لو فرّغت رست عند عتبة مختلفة، فبرنامج يكتب ثم يقرأ في
نفس التشغيل يعطي جوابًا مختلفًا، وقد لا تلاحظه البوابة. العتبة الدقيقة من ثابت
المخزن في المرجع، وحارة المدونة تثبّتها.

## تأجيل مُسمّى: وحدة `_abc` (٢٩ ديسمبر)

`source/Modules/_abc.cpp` هي وحدة ++C الوحيدة الباقية بلا نقل، بعد أن صارت
math/codecs/random/time/signal/posix/io في رست. **ولا تُنقل بلا برنامج يبلغها:**
لم أجد في المدونة برنامجًا يستعمل الصنف المجرد، فالنقل الآن سيكون جسمًا مخلصًا لا
يقيسه شيء — وهو الدرس نفسه الذي كلّفه `readFast` نافذة.

**أول مُخرَج في تلك الحارة برنامجٌ يبلغ `_abc`، لا نقلها.** وإن بلغها برنامج،
فساعتها تُقاس بالطريقة المعتادة: تخريب في البناء المُشحون وإسقاطه.

(ونظير ذلك في ويندوز: `statCall` و`pathToNarrow` مؤجَّلتان بالسبب نفسه — لا سطح
حيّ، لأن ويندوز لا يربط حزمة الموديولات.)

## `_textIOWrapper_readline`: الجرد قبل الكتابة (٢٩ ديسمبر)

الجسم `TextIO.cpp:1308` = **147 سطرًا**، ومعه `_ioTextIOWrapper_readlineImpl`
(٤ أسطر: `CHECK_ATTACHED` ثم نداء) فلا يُفصلان.

**الجرد:** 23 موضع نداء في الجسم، منها 19 واجهة ++C حقيقية و6 حقول في `TextIO`:

| ما | العدد | ملاحظة |
|---|---|---|
| دوال ++C ساكنة تُنادى ولا تُنسخ | 3 | `_textIOWrapper_writeFlush`، `textIOWrapper_readChunk`، `textIOWrapper_setDecodedChars` |
| ماكروان | 2 | `CHECK_CLOSED` (نص IO مركّب)، `CHECK_ATTACHED` |
| `_alifIO_findLineEnding` | 1 | سبعة وسائط، ومنها الأعلام الثلاثة — جسر واحد |
| `_alifIO_trapEintr` | 1 | |
| نصوص: DATA، الطول، KIND، concat، subString، join، Empty | 7 | |
| قوائم: new، append | 2 | موجودة أصلًا في الحزمة |
| مراجع: NEWREF، DECREF، XDECREF | 3 | موجودة أصلًا |
| حقول: decodedChars، decodedCharsUsed، snapshot، readtranslate، readuniversal، readnl | 6 | |

**الحصيلة: نحو 18 جسرًا جديدًا** (بعد استثناء ما هو موجود في الحزمة)، أي فوق
عتبة الدزينة التي اتفقنا عليها. والوزن الحقيقي ليس في السطور بل في
`findLineEnding` (سبعة وسائط وأعلام) وفي `CHECK_CLOSED` المركّب.

**الخيط الطبيعي إن أُريد التقسيم:** لا يوجد داخل الجسم — الحالة تنتقل بين دورات
الحلقة. التقسيم الوحيد الممكن هو بالتبعية: تبقى الدوال الثلاث الساكنة في ++C
خلف جسور، وهذا ما يجعل الشريحة 147 سطرًا لا 400.

## `_io` مغلقة: جدول التغطية النهائي (٢٩ ديسمبر)

| الدالة | الحالة | الدليل |
|---|---|---|
| `_bufferedReader_readAll` | **منقولة، مُبرهنة** | تخريب: 0/575 (الإقلاع نفسه يسقط) |
| `_io_Buffered_read1Impl` | **منقولة، مُبرهنة** | تخريب قراءة قصيرة: 573/2 |
| `_textIOWrapper_readline` + `readlineImpl` | **منقولة، مُبرهنة** | تخريب: 501/78، والمجموعة تُقلع |
| `_bufferedReader_readFast` | غير قابلة للبلوغ | `readGeneric` معلَّقة في المرجع؛ بقيت في ++C |
| `_io_Buffered_readImpl` (n >= 0) | غير قابلة للبلوغ | لا شيء يعبّئ المخزن |
| `_io_IOBase_readlineImpl` | مغطّاة | `TextIO` تعرّفها؛ و`اقرا_سطر` يبلغ نسخة النص |
| `_io_Buffered_seekable/readable/writable/fileno`، `simpleFlush`، `closedGet`، `closed`، `__deallocWarn` | منقولة | شرائح سابقة، كل واحدة بتخريبها |

**الخلاصة: لا سطح حيّ غير منقول في `_io`.**

## الحارة التالية: CLI ثم مسار الطباعة في AlifRun (٢٩ ديسمبر)

**CLI مغلقة أصلًا.** `source/Alif/alif.cpp` (492 سطرًا) منقولة: `main` يوجّه إلى
`alifRustCli_main` عند `ALIF_RUST_CLI`، ويبقى مسار ++C مرجعًا يُختار بـ`ALIF_CPP_CLI`
(الطريقتان موثَّقتان في AGENTS). وحزمة `rust-port/cli` = 488 سطرًا.

**الباقي في عائلة التشغيل:** `AlifRun.cpp` = 1130 سطرًا، منها سبع دوالّ منقولة
(`fileObject`، `simpleFileObject`، `parseExitCode`، `handleSystemExit`،
`handleSystemExitAndExit`، `file`، `runMod`) — أي مسار التشغيل نفسه. والباقي
++C هو **مسار طباعة الاستثناء والتتبّع**، نحو 590 سطرًا (٣٤١–٩٣٢):

| الدالة | سطور | ملاحظة |
|---|---|---|
| `_alifErr_printEx` | 67 | يطبع التتبّع |
| `_alifErr_print`، `alifErr_printEx`، `alifErr_print` | 3+4+3 | أغلفة |
| `print_exception` وأخواتها | نحو 200 | قلب الطباعة |
| `alifErr_display`، `alifErr_displayException` | 15+3 | |
| `flush_ioStream`، `flush_io` | 8+7 | |

**هل السطح حيّ؟** نعم: كل برنامج يرفع خطأً يطبع تتبّعًا، والبوابة تقارن نص الخطأ
(برامج `conf16x` والانهيارات المعروفة). فالتخريب هنا يجب أن يُسقط برامج لا أن
يقتل الإقلاع.

**الشريحة الأولى المقترحة:** الأغلفة الثلاثة + `alifErr_display` +
`alifErr_displayException` + `flush_io`/`flush_ioStream` (نحو 45 سطرًا) — سطح حيّ
ومقيس، وقبل الجسم الكبير (`print_exception`) كما فُعل في readline.

## جرد ما بقي ++C على المسار المُشحون (٢٩ ديسمبر)

**قبل الأرقام، الجملة التي تمنع قراءة خاطئة:** عدد الأسطر في هذه الشجرة يقيس
نصًّا لا تنفيذًا. عائلتان تُختاران بآلية مختلفة عن الحارس: `switch_prep` تعيد
تسمية رموز ++C إلى `<الاسم>_cpp` فيسقط الاسم الأصلي من الربط، والحارس
`#ifndef ALIF_RUST_*` يستبعد الجسم أصلًا. فمن قرأ «١٢٦ ألف سطر ++C» ظنّ أن
التنفيذ ++C، والقياس على الثنائي يقول غير ذلك.

**القياس على الثنائي المُشحون (`build/alif`، ثمانية أعلام):**

| | العدد |
|---|---|
| رموز نصية كلها | 8,224 |
| دوال رست (`alifRust*`) | 1,525 |
| دوال ++C (مُشوَّشة `_Z`) | 6,303 |
| رموز ++C مُعاد تسميتها (`_cpp`) | 32 |

أي أن رست نحو **١٩٪ من الدوال** في الثنائي، و++C ٧٧٪. والـ٣٢ رمزًا المُعاد
تسميتها هي حدود العائلات الخمس لا أجسامها: العائلة تُنقل بمدخلها، وما لم يُسمَّ
يبقى ++C يُنادى من الداخل.

**الأسطر، بثلاث آليات** (134 ملفًا، 129,968 سطرًا):

| الآلية | ملفات | أسطر | الحالة في الثنائي |
|---|---|---|---|
| `switch_prep` (إعادة تسمية) | 6 | 16,527 | المدخل رست، والأجسام غير المُسمّاة تبقى ++C حيّة داخليًا |
| حارس `#ifndef ALIF_RUST_*` (Modules، _io، AlifRun، alif.cpp) | 14 | 11,017 | جسم ++C مُستبعَد، و405 أسطر مُحوِّلات رست |
| ++C دائمًا (لا آلية) | 114 | 102,424 | ++C حيّ، لم يُنقل |

**العائلات وأسبابها:**

| العائلة | الملفات | لماذا هي كما هي |
|---|---|---|
| المحلّل (`AlifParser.cpp` 15,343، `AlifAST.cpp` 9,633، `FlowGraph`، `SymTable`، `Codegen`) | 6 | المحلّل إلى رست، لكن ++C يبقى للقراءة والمقارنة؛ لم تُقس ليفيّة أي جزء منه حيًّا |
| الأنواع (`TypeObject.cpp` 5,350) | 1 | مدخلها أعيد تسميته (`_cpp`)، وبقية الملف ++C حيّ |
| نصوص (`UStrObject.cpp` 7,165) | 1 | 10 رموز أُعيد تسميتها؛ الباقي ++C |
| كائنات (`SliceObject` 202، `TupleObject` 606) | 2 | 3 رموز لكل عائلة أُعيد تسميتها |
| تقييم ومترجم (`AlifEval.cpp` 1,791، `AlifCompile.cpp` 1,413) | 2 | المدخل رست (حلقة التقييم منقولة)؛ البقية ++C |
| كائنات أساسية (`LongObject` 4,730، `DictObject` 3,595، `ListObject` 2,459، `Abstract`، `GetArgs`، `Marshal`، `Import` 2,437، `BltinModule` 2,012، `FileUtils` 1,840، `InitConfig`، `dtoa` 2,278) | نحو 25 | ++C حيّ بلا آلية نقل — **هذه هي الكتلة الكبيرة الباقية** |
| وحدات (`Modules/*.cpp` 4,600) | 7 | محروسة: النقل عبر ملفات `*_def.cpp` في حزمة الموديولات، والأصل يبقى مرجعًا |
| `_io` | 5 | مغلقة: readAll وread1Impl وreadline منقولة ومُبرهنة، والباقي غير قابل للبلوغ أو مغطّى |
| تشغيل (`AlifRun.cpp`) | 1 | مسار التشغيل منقول؛ **مسار الطباعة** منقول جزئيًّا: `print_exception` (~200) و`_alifErr_printEx` (67) ما زالا ++C |
| CLI (`alif.cpp`) | 1 | مغلقة: `main` يوجّه إلى `alifRustCli_main`، ومسار ++C مرجع بـ`ALIF_CPP_CLI` |
| `PosixModule.cpp` | 1 | ++C على لينكس (النسخة المرجعية)؛ ويندوز يربطه، ولذلك `posix_def_win.cpp` ناقص وظيفتين |

**ما لم يُقَس ويجب أن يُقال:** لم أتحقق رمزًا برمز أن أجسام العائلات الخمس
(أنواع، نصوص، كائنات، تقييم، مترجم) لم يبقَ منها شيء حيّ؛ قِيس أن مداخلها رست
وأن 32 رمزًا فقط أُعيد تسميتها. الحكم «كم بقي حيًّا داخل تلك العائلات» يحتاج
جرد رموز لكل عائلة، وهو الخطوة التالية إن أُريد رقم لا تقدير.

**الجواب المختصر عن السؤال «أي عائلات فيها سطح حيّ غير منقول»:** نعم، وأكبرها
**الكائنات الأساسية** (نحو 25 ملفًا، ~40 ألف سطر: Long، Dict، List، Abstract،
GetArgs، Import، Marshal، BltinModule، FileUtils، InitConfig، dtoa)، ثم بقيّة
مسار الطباعة في `AlifRun.cpp` (~270 سطرًا)، ثم `PosixModule` لويندوز.

## تدقيق بلوغ العائلات الخمس (٢٩ ديسمبر): نتيجتان تختلفان، والسبب مكتوب

**الطريقة:** بناء رسم نداء من relocations كل الأقسام (نصًّا وبيانات: جدول دوال
النوع مؤشرات في `.data.rel.ro`، وإغفالها يجعل دوالًّا حيّة تبدو ميتة)، ثم BFS من
جذور = كل ما تناديه حزم رست + `main` + `_start`.

**على مستوى الكائن** (كائن يُعدّ حيًّا إن أشار إليه شيء): 141 من 162 كائنًا حيّ،
و3,886 من 3,910 دالة — أي «كل شيء تقريبًا حيّ». وهذا **مبالغ فيه**: كائن واحد
مُشار إليه يجعل كل دواله تُعدّ حيّة.

**على مستوى الرمز** (رمز يُعدّ حيًّا إن أشار إليه كائن حيّ): **1,222 من 3,910**،
و2,688 غير مُشار إليها. وهذا **ناقص**: النداء غير المباشر (مؤشر يُركَّب في وقت
التشغيل) لا يظهر في relocations ثابتة.

**فالحقيقة بين الرقمين، والرقم الذي يمكن الدفاع عنه اليوم:** الثنائي فيه
**1,525 دالة رست** و**6,303 دالة ++C**، ومن ++C **1,222 على الأقل** يبلغها نداء
من رست أو من `main`.

| عائلة | دوال | مُشار إليها | غير مُشار إليها |
|---|---|---|---|
| TypeObject | 96 | 31 | 65 |
| UStrObject | 144 | 76 | 68 |
| LongObject | 93 | 32 | 61 |
| DictObject | 99 | 43 | 56 |
| ListObject | 59 | 13 | 46 |
| Abstract | 88 | 65 | 23 |
| Import | 56 | 21 | 35 |
| AlifParser | 100 | 1 | 99 |
| AlifAST | 98 | 71 | 27 |
| Codegen | 52 | 7 | 45 |
| AlifEval | 33 | 27 | 6 |
| AlifRun | 33 | 11 | 22 |

`AlifParser` بعمود 1 من 100 هو أوضح دليل: المحلّل رست فعلًا، وجسم ++C ميت.
و`Abstract` 65 من 88 يقول العكس: معظمه حيّ.

**الطريقة الحاسمة للتشغيل التالي، لأن الاستدلال بلغ حدّه:** بناء بأداة تعداد
تنفيذ (`-finstrument-functions` أو gcov) وتشغيل المدونة عليه، ثم عدّ دوال ++C
التي **نُفِّذت** فعلًا. هذا يقيس التنفيذ لا الإشارة، ويحسم الـ2,688.

## عدّ التنفيذ: `perf` غير مثبَّت، والقياس بالاعتراض

`perf` غير موجود على الجهاز (`perf: command not found`)، و`gprof`/`ltrace`/`strace` موجودة
ولا تنفع لهذا السؤال: الأول يحتاج بناء `-pg` يقيس زمنًا لا عددًا، والآخران يراقبان نداءات
النظام لا دوال C++. فالطريق الثاني هو الاعتراض: `-finstrument-functions` عبر
`RELEASE_FLAGS` مع خطّاف `__cyg_profile_func_enter` يكتب العنوان مرة واحدة في ملف، ثم
`setarch -R` لإطفاء العشوائية و`nm -n` لترجمة العنوان إلى رمز (الأساس `0x555555554000`).

ثلاث عقبات كلّفت محاولتين، وكلها في البناء لا في الفكرة: خطوة الختم (freeze) تنهار مع
الخطّاف، فالحل نسخ `freezemodule` العادي فوق المبني؛ والخطّاف يستدعي نفسه فيعود بلا نهاية،
فالحل `__attribute__((no_instrument_function))`؛ و`cargo` ليس في `PATH` بل في
`$HOME/.cargo/bin` (و`/root/.cargo/bin` في `PATH` ممنوع القراءة، فيفشل البناء بـ127).

**القياس** (الشجرة `a1079d0a`، البناء المُعترَض، البناء المُشحون ليس هو المقيس):
482 برنامجًا في `tests/conformance`، مع `examples` و`benchmarks`، تحت بناء فيه
15,915 رمز نصّي، منها 13,849 رمز C++ (`_Z`). نُفِّذ منها **3,077 رمزًا مختلفًا**:
2,778 C++ و146 جسر Rust و153 أخرى (بناة عامّون و`main`).
أي أن عائلة C++ تبقى أغلب ما يجري: 2,778 من 3,077 أي نحو 90% من الرموز المنفَّذة C++.

هذا يصحّح قراءة التدقيق الساكن السابق: 1,222 من 3,910 رمزًا «قابل للبلوغ» كان حدًّا أدنى،
لأنه يعدّ ما يبلغه برنامج ما، لا ما يبلغه كل برنامج. الأرقام لا تُقارَن رمزًا برمز بين
البناءين (المُعترَض 15,915 رمزًا والمُشحون 8,224، لاختلاف الأعلام والـLTO)، فالنسبة
إرشادية؛ الذي يثبت هو العدد المطلق: آلاف دوال C++ تُنفَّذ على المدونة.

كلفة القياس على الشجرة صفر: الخطّاف حُذف، والبناء المُشحون أُعيد، والبوابة رجعت
579 ناجحًا / 0 فاشلًا / 0 متجاوَزًا، انهياران معروفان.

## عيب المنفذ: `اذا س هو ليس عدم` يدخل على `عدم` إذا جاء من اشتراك قاموس داخل دالة

البرنامج الذي كشفه (‏`objmod07_double_failed_import` في حارة المدونة) ينهار عند
الاستيراد الفاشل الثاني بـ`خطأ_صفة: الكائن 'عدم' لا يملك هذه الصفة 'اوجد_الخصائص'`
داخل `_اجلب_الخصائص` في `Importlib._bootstrap_external`. السبب ليس آلة الاستيراد:

- أول استيراد فاشل يمرّ على `النظام.مسار` كله، وعند المدخل الأخير `/workspace/alif/lib`
  (مجلد غير موجود) يكتب `_مخبأ_مستورد_المسار` قيمة `عدم` في `النظام.مخبأ_مستورد_المسار`.
  وهذا سلوك صحيح، ولا استيراد يمسحه.
- كل استيراد لاحق يجد `عدم` في المخبأ، فيجب أن يتجاوزه الحارس
  `اذا الموجد هو ليس عدم:`، ولا يتجاوزه.

الأدنى الذي يعيده، بلا استيراد ولا آلة استيراد:

```
ذ = {"أ": 1, "ب": عدم}
دالة ع():
    لكل مفتاح في ["أ", "ب"]:
        م = ذ[مفتاح]
        اذا م هو ليس عدم:
            اطبع("دخل", مفتاح)
ع()
```

المتوقّع: `دخل أ` وحدها. الحاصل: `دخل أ` و`دخل ب` — أي أن الشرط صار صحيحًا على `عدم`.

ما يقوله التقصّي، وهو ما يضيّق الموضع:

| الشكل | النتيجة |
| --- | --- |
| `م = عدم` ثم الحارس نفسه داخل دالة | صحيح (لا يدخل) |
| `م = ذ[مفتاح]` وقيمته `عدم`، على مستوى الوحدة | صحيح |
| `م = ذ[مفتاح]` وقيمته `عدم`، داخل دالة | **خاطئ** |
| `اذا ليس م هو عدم:` بدل `اذا م هو ليس عدم:` | صحيح |
| `اطبع(م هو عدم)` قبل الحارس | يطبع `صح` — أي أن القيمة `عدم` فعلًا |

فالقيمة سليمة والطباعة تراها سليمة، والصيغة الإيجابية سليمة؛ الذي يخطئ هو الشرط
السالب وحده، وحين تأتي القيمة من اشتراك قاموس داخل دالة. هذا يضع الموضع في توجيه
`هو ليس` داخل دالة (نوع الأمر الذي يولّده المترجم، أو مقارنة الهوية في حلقة التقييم)،
لا في الاستيراد ولا في المخبأ.

التالي: تفكيك الدالة لمعرفة هل يولّد المترجم `POP_JUMP_IF_NOT_NONE` أم
`COMPARE_OP(is not)` ثم قفزة، ثم إصلاح الموضع. وإن كان الموضع في `evalLoop.rs` أو
`AlifEval.cpp` فهما خارج ما يُسمح لي بتعديله، ويحتاج القرار إلى الأب.

**وحُلّ**: الموضع كان `POP_JUMP_IF_NOT_NONE` في حلقة التقييم. مكدس المرجع موسوم: البت 0 يعني «كائن خالد ومرجعه مؤجَّل»، وقيمة `عدم` تصل من اشتراك قاموس موسومة ومن ثابت غير موسومة. وكان المعالج يقارن `value.bits` الخام بـ`noneBits`، فتقرأ الموسومة «ليست عدم» فيُنفَّذ جسم الشرط. صار يقارن مؤشّر الكائن لا الوسم. والمقارنة في التعبير كانت سليمة دائمًا لأنها تمر بـ`COMPARE_OP` و`richCompare`، وهذا ما جعل العيب يبدو محصورًا في الشرط وحده.

الاختبار `262_opcode_pop_jump_if_not_none.alif` يفشل قبل الإصلاح وينجح بعده، ولُحق بالإصلاح في الـcommit نفسه. والبرنامج الذي كشفه — استيرادان فاشلان في برنامج واحد — صار يطبع السطرين ويكمل بدل أن يسقط بـ`خطأ_صفة`.

## تدقيق الوسم في صندوق التقييم: ثمانية مواقع، صنف واحد منها كان العيب

قاعدة المكدس: البت 0 وحده وسم، ومعناه «كائن خالد ومرجعه مؤجَّل». فمقارنة `bits` الخام بمؤشّر أحد الثوابت (`عدم`/`صح`/`خطأ`) تقرأ الصورة الموسومة كائنًا آخر. الحل الواحد لكل المواضع دالة `sameObjectBits(a, b)` تقارن `a & !1` بـ`b & !1`.

| الموضع | المقارنة | الصنف | القرار |
| --- | --- | --- | --- |
| evalLoop.rs POP_JUMP_IF_NONE/NOT_NONE | noneBits | 2: الوسم يُضبط فعلًا (عدم يصل موسومًا من اشتراك قاموس) | أُصلح، ومعه الاختبار 262 |
| evalLoop.rs UNARY_NOT | falseBits | 3: المعامل منطقي طازج من المترجم، غير موسوم | حُصّن |
| evalLoop.rs POP_JUMP_IF_FALSE | falseBits | 3: نفس السبب؛ اذا قيمة: على 0 و"" و[] صحيحة | حُصّن |
| evalLoop.rs POP_JUMP_IF_TRUE | trueBits | 3: نفس السبب | حُصّن |
| exception_handlers.rs pop_except | noneBits | 3: يدفعه PUSH_EXC_INFO من الجسر غير موسوم، لا بيانات مستخدم — أقربها إلى الصنف 2 | حُصّن |
| evalLoop.rs DELETE_FAST | nullBits | 3: الفراغ ليس كائنًا ولا يُوسم | كما هو |
| evalLoop.rs نتيجة جسر | nullBits | 3: نفس السبب | كما هو |
| exception_handlers.rs has_self | nullBits | 3: نفس السبب | كما هو |
| evalLoop.rs LOAD_FAST/DELETE_FAST | صفر | ليس مرجع مكدس أصلًا | كما هو |

التطعيم على الصنف 3 لا يغيّر سلوكًا: على غير الموسوم `a & !1 == b & !1` هي نفس المقارنة الخام. فهي تصحيح احتياطي لا إصلاح عيب مُثبت، ولهذا لم يُلحق بها اختبار يفشل قبلها — لا يوجد برنامج يبلغها اليوم بالوسم.

البوابة بعد التطعيم: 776 ناجحًا / 0 فاشلًا / 0 متجاوَزًا، 5 انهيارات معروفة.

## مسح التخريب على عائلة الطباعة: المدخل الحقيقي `_alifErr_display`

قبل نقل أي دالة من العائلة كسرتُها في مكانها ونظرت هل يتحرك شيء، لأن نقل دالة لا
يستدعيها شيء يضيف صيانة بلا اختبار. النتائج على الثنائي المُشحون:

| التخريب | الأثر |
| --- | --- |
| `_alifErr_display` يعود في أوله | **اختفى كل تتبع عكسي** من كل برنامج — فهو من يطبع |
| `printException_traceback` يعود قبل العنوان | اختفى بلوك «التتبع العكسي» وبقي سطر «خطأ_مكتبة_غير_موجودة: …» |
| `_alifErr_printEx` يعود داخل كتلة `setSysLastVars` | **لم يتغيّر شيء** |

الثالث هو موضع السؤال. الدالة تُستدعى فعلًا: علامة كتابة على `stderr` في أول
`alifRustRun_errPrintExInner` ظهرت عند تشغيل `105_import_missing`. ومع ذلك فإن
إرجاعًا مبكرًا في وسطها لم يُسقط الإخراج. وكل نداءات `alifErr_displayException`
في ++C داخل `_alifErr_printEx` وحدها (الأسطر 415 و417 و426)، فلا مسار عرض ثانٍ
معلن في ++C. فأحد الأمرين: الكود المنقول لم يُنفَّذ إلى ما بعد الكتلة في ذلك
البناء (خطأ في طريقتي لا في الشيفرة)، أو هناك مسار عرض لا يظهر في هذا الملف.
يُحسم في الجولة القادمة بعلامة توضع **بعد** الكتلة: إن ظهرت مع الإرجاع المبكر
فالإرجاع لم يُنفَّذ؛ وإن لم تظهر وبقي التتبع فالمسار غيره.

**ترتيب النقل** إذن من الداخل إلى الخارج: `printException_traceback` أولًا (نصه هو
ما يظهر)، ثم `printException_message` و`fileAndLine`، ثم `print_exception`، ثم
`printException_recursive`، ثم `_alifErr_display` أخيرًا. ولا يُنقل `_alifErr_printEx`
أكثر من ذلك: نُقلت بالفعل وهي مرتبطة، لكن إسقاط البوابة لم يُثبتها بعد.

## تصحيح: `_alifErr_printEx` حيّة، والقياس الأول كان خطأ بناء لا نتيجة

الخلاصة السابقة — أن `_alifErr_printEx` منقولة ومرتبطة لكنها ليست على المسار —
**خطأ**، وأصحّحها هنا صريحة. السبب أن بناء التخريب الأول لم يُعِد الربط، فلم يصل
التخريب إلى الثنائي، فقرأت «لا شيء تغيّر» على أنه «ليست على المسار».

الدليل الجديد، في بناء واحد: علامة على `stderr` في أول
`alifRustRun_errPrintExInner` مع إرجاع بعدها مباشرة. ظهرت `MARKER-INNER`
**واختفى التتبع العكسي كله**. فالدالة تُستدعى وهي التي تطبع. وبعد إزالة التخريب
وإعادة البناء رجع التتبع والبوابة 777/0/0.

وعلامة في `alifRustRun_errPrintNoArgs` لم تظهر أبدًا، فمسار
`alifRustC_cli_errPrint` ← `alifErr_print()` ليس هو المسار. السلسلة الحقيقية:

`_alifErr_print(thread)` في ++C ← `alifRustRun_errPrint(thread)` ←
`alifRustRun_errPrintExInner` ← `alifErr_displayException` ← `_alifErr_display`
← `printException_recursive` ← `print_exception` ← `printException_traceback`.

**القاعدة التي خرجت من هذا**: كل تخريب يُلحق به علامة في البناء نفسه. بناء صامت
لم يُعِد الربط أعطى نتيجة سالبة كاذبة مرتين، وكانت ستُبقي printEx في خانة «ميتة»
بلا سبب. والعلامة هي الفرق بين «لم يتغيّر السلوك» و«لم يصل التغيير».
## بناء الوحدات: `build.sh` لا `make release`، وتعريف عشوائي لا يُنادى

**إجراء البناء**: `random_def.cpp` و`math_def.cpp` وما شابههما يصرّفها
`rust-port/build.sh` إلى `modules/*.o` ثم يربطها `make release`. فمن يحرّر
`rust-port/modules/*.cpp` ثم يشغّل `make release` وحده لا يرى أثره أبدًا — كلّفني
ذلك دورة بناء كاملة ظننت فيها أن التعديل فاشل. بعد كل تحرير في `rust-port/modules`
شغّل `bash rust-port/build.sh` كاملًا.

**عشوائي**: أضفت `.methods = _alifRustRandomMethods_` إلى تعريف الوحدة في
`random_def.cpp` وأعدت البناء، فبقيت `بذرة` و`اجلب_بتات_عشوائي` غائبتين. ثم قِست
المسار بعلامات:

- علامة في `alifInit__random` **لم تُطبع أبدًا**: دالة الإقلاع التي تعيد
  `_alifRustRandomModule_` لا يناديها شيء.
- وعلامة عند موضع إنشاء الوحدة من التعريف طبعت `SPEC:الرياضيات methods=1` و
  `SPEC:عشوائي methods=0`: فالرياضيات تصل بتعريفها الكامل، وعشوائي تصل بتعريف
  بلا دوال، لا هو `_alifRustRandomModule_`.

فالاستنتاج: تعريف `random_def.cpp` للعشوائي **رمز ميت** — جدول دوال موجود، وإقلاع
لا ينادى، ووحدة تُنشأ من تعريف آخر. وإضافة `.methods` كانت تصحيحًا بالفحص لا
بالقياس، فأرجعتُها. والفرع العامل للعشوائي في هذه الشجرة هو حزمة المكتبة
`library/العشوائي.aliflib`، لا الوحدة المضمنة.

الخطوة التالية: من ينشئ تعريف «عشوائي» الذي يصل إلى موضع الإنشاء؟ ليس
`Config.cpp` (فيه `alifInit__random` ولا يُنادى) وليس رست (لا تعريف فيها). يُطلب
بعلامة تطبع من كل موضع يُنشئ تعريفًا باسم وحدة، لا من موضع الإنشاء وحده.
## عشوائي: المضمّنة فارغة في المرجع أيضًا — عيب مرجع لا عيب منفذ

قياس على مرجع `d4d5688c` (`alif-cpp-current`):

- `عشوائي.بذرة(7)` ← `خطأ_صفة: الوحدة 'عشوائي' لا تملك الصفة 'بذرة'`
- `عشوائي.عشوائي()` ← نفس الخطأ.

أي أن الوحدة المضمّنة فارغة **في المرجع نفسه**، لا في المنفذ وحده. وتعريف
`_RandomModule.cpp` في ++C ليس فيه جدول دوال أصلًا، وتعريف `random_def.cpp` في
رست يحمل جدولًا لا يصل إلى الوحدة. فالمسار العامل في الاثنين هو حزمة المكتبة
`library/العشوائي.aliflib`:

`العشوائي.عشوائية().عشوائي() > 0.0` ← `صح` في المرجع وفي المنفذ.

ولذلك رُجعت إضافة `.methods`: هي تجعل المنفذ يخالف المرجع (دوال موجودة حيث لا
دوال)، وحارة المدونة تثبّت سلوك المرجع في `objmod15_two_namespaces` («المضمّنة
فارغة والحزمة تعمل»). فإن أراد الفريق ملء المضمّنة فهو افتراق مقصود يُسجَّل
`deliberate`، لا إصلاح صامت.

**ولو اعتُمد الافتراق، فيه عيب كامن يجب إصلاحه أولًا**: `عشوائي.عشوائي()` يسبب
panic في `rust-port/modules/src/random.rs:47` — `index out of bounds: len 624,
index 18446744072937119904`، أي فهرس سالب يُقرأ `usize`. والسبب أن دوال الوحدة
تصل إليها `self` وهي **الوحدة** لا نسخة `عشوائية`، لأن `random_exec` (في ++C
وفي رست) ينشئ الصنف ولا ينشئ نسخة على مستوى الوحدة تربط الدوال بها. فقراءة
`randomIndex(module)` تقرأ ذاكرة ليست حالة مولّد. ومرة يعمل فيطبع `0.6519…`
ومرة ينهار لأن ما يُقرأ يعتمد على محتوى الوحدة لا على مولّد مهيأ.

## `_alifTraceBack_print`

آخر نداء من رست إلى ++C في مسار طباعة الأخطاء. صار الجسم في
`rust-port/runtime/src/run.rs` (`alifRustRun_traceBackPrint`)، وبقيت في ++C
`tb_printInternal` وحدها: هي التي تنزل على الإطارات وتطبع أسطرها، ونقلها يعني
نقل طباعة الإطار كلها لا هذه الدالة.

العدّ: جسران جديدان (`alifRustC_runTracebackLimit`، `alifRustC_runTbPrintInternal`)
وحذف جسر واحد (`alifRustC_runTraceBackPrint`)، فالسطح يبقى عند خمسين. كتلة
`tracebacklimit` كاملة في جسر واحد لأن التمييز الذي يهمّ — «لا حدّ» مقابل «حدّ
صفر أو سالب» مقابل «فائض» — قرار لا قراءة، فمكانه رست؛ والقراءة نفسها تبقى في ++C.
`ALIFTRACEBACK_CHECK` أعيد استعمال جسره القائم.

الدليل: تخريب `alifRustRun_traceBackPrint` في الإصدار المشحون (كتابة رأس ثابت
`SAB-TB` وإسقاط نداء `tb_printInternal`) أعطى 78 فاشلًا و699 ناجحًا، والعلامة
ظهرت 78 مرة في السجل؛ فالدالة المنقولة هي التي تنفّذ، وجسمها هو ما يقرّر الخرج.
بعد الإرجاع: 777 ناجحًا، 0 فاشل، 5 انهيارات معروفة، والعلامة غائبة عن الثنائي
والرمز الجديد حاضر فيه.

## بناء يكذب: ثلاثة أشكال

تكرّرت في ثلاث حارات ثلاثة أشكال لنفس العيب — بناء يبدو ناجحًا وليس هو ما تظنه:

1. `rust-port/build.sh` وحده يصرّف الصناديق ويخرج بصفر دون أن يعيد ربط الثنائي.
   صفر يعني «تُرجمت الصناديق»، لا «تغيّر الثنائي». `scripts/build-release.sh` وحده
   يعطي ثنائيًا مربوطًا.
2. `make` لا يتتبّع اعتماد الترويسات إطلاقًا: تعديل ترويسة لا يعيد تصريف الكائنات
   التي تُضمّنها، فيبقى الثنائي سابقًا. حتى تُضاف `-MMD -MP` في حارة البناء:
   بعد أي تعديل على ترويسة، `rm -rf linuxBuild/build/obj` ثم البناء.
3. الأرشيفات القديمة: `libalif_runtime.a` و`AlifRun.o` تبقى بعد رفع التخريب،
   و`touch` قد لا يحرّك وقت التعديل في هذه الصناديق — أعد كتابة الملف واحذف
   الأثر القديم.

القاعدة الواحدة التي تغطي الثلاثة: لا تصدّق بناءً حتى ترى الرمز الجديد حاضرًا
والقديم غائبًا، أو تجزئة الثنائي متحرّكة. العلامة في `strings` أو `nm` قبل أي
رقم، وبعد رفع التخريب أيضًا لا قبله فقط.

## عائلة الوحدات: تُنادى لا تُنقل

مسح وصول على `ModuleObject.cpp` (896 سطرًا، 21 دالة، وصفر جسر رست يلمس الوحدة
قبل هذا التغيير). العمود الحاسم هو عدد وصولات الحقول: كل `->` على بنية ++C
يحتاج جسر وصول أو تقليد بنية، والتقليد ممنوع.

| الدالة | أسطر | حقول | نداءات خارجية |
| --- | --- | --- | --- |
| `createInitialized` | 232 | 29 | 17 |
| `fromDefAndSpec2` | 130 | 12 | 9 |
| `execDef` | 82 | 14 | 9 |
| `getAttroImpl` | 143 | 3 | 15 |
| `isPossiblyShadowing` | 48 | 2 | 4 |
| `module_dealloc` | 25 | 15 | 5 |
| الجوّابات (`getDict`, `getDef`, `getState`, `getAttro`, `getName*`) | 102 | 1 | 12 |

الخلاصة المسجَّلة: `createInitialized` و`fromDefAndSpec2` و`module_dealloc` ليست
قرارات بل نسخ حقول وحياة كائن (GC، `offsetof`، `dictOffset`)؛ نقلها يعني ~25 جسرًا
تحمل حقولًا، وهذا عمل المحرّك لا عمل هذه العائلة. والجوّابات تمرير محض: جسر مقابل
ثمانية أسطر — خسارة صافية. و`isPossiblyShadowing` تعمل على `wchar_t` و`AlifConfig`.
فالعائلة تُنادى لا تُنقل، والدالة الوحيدة التي تستحق النقل هي `getAttroImpl`.

## `alifModule_getAttroImpl`

143 سطرًا، ثلاثة وصولات حقل، وسبع رسائل خطأ عربية. صارت في
`rust-port/runtime/src/run.rs` (`alifRustRun_moduleGetAttroImpl`)، والرسائل نُقلت
بحرفها آليًا من المصدر لا يدويًا.

العدّ: 13 جسرًا جديدًا (`modDict`, `modGenericGetAttrWithDict`, `modErrOccurred`,
`modErrMatchesAttr`, `modKey`, `modDictGetItemRef`, `modCallOneArg`,
`modSysGetObject`, `modSpecGetFileOrigin`, `modSpecIsInitializing`,
`modIsPossiblyShadowing`, `modAnySetCheck`, `modErrFormat`, `modDecRef`) مقابل
143 سطر ++C خارج المسار المشحون. أُعيد استعمال `runErrClear` و`runSetContains`
و`runXDecRef` و`runUStrCheck` القائمة. أي ~11 سطرًا لكل جسر، أفضل من عائلة
الطباعة (6.3 سطرًا لكل جسر).

فرق مقصود: في ++C يبقى بعد `else` فرعٌ `if (rc_ > 0)` لا يُبلَغ أبدًا (لأن
`rc_ == 0` هناك)، ورسالته «لا يمكن الوصول إلى الوحدة الفرعية» ميتة. لم أنقل
الفرع الميت؛ السلوك مطابق لأن الشرط لا يتحقق.

الدليل: تخريب `MOD_MSG_PLAIN` في الإصدار المشحون إلى `SAB-MOD` أعطى 774 ناجحًا
و3 فاشلة (132_math_floor، 133_math_pi، codecs01_stubs) والعلامة ظهرت 4 مرات.
بعد الإرجاع: العلامة غائبة، الرمز حاضر، 777/0/0.

## توضيح عن ae63556f

التزام `ae63556f` ملاحظات فقط (قسم «بناء يكذب»)، لا كود فيه: الشجرة فيه بايتًا
مطابقة لـ`0bb7f648` الذي مرّ بالبوابة 777/0/0، ولذلك لم تُعَد الاختبارات معه.

## `alifModule_execDef`

82 سطرًا، 14 وصول حقل، ورسالتا `SystemError`. صارت في
`rust-port/runtime/src/run.rs` (`alifRustRun_moduleExecDef`). تبقى في ++C:
`AlifModuleDef` وخاناته، وتخصيص حالة الوحدة (`modEnsureState`) — التخصيص ملك
المحرّك. الخانات تُقرأ برقم لا ببنية: `modDefSlots` و`modSlotKind` و`modSlotValue`،
والحلقة تنتهي عند الخانة الصفرية كما في ++C.

العدّ: 8 جسور (`modGetName`, `modDefSize`, `modEnsureState`, `modDefSlots`,
`modSlotKind`, `modSlotValue`, `modCallExec`, `modErrFormatSystem`) مقابل 82 سطرًا.

الدليل: تعطيل فرع `ALIF_MOD_EXEC` في الإصدار المشحون (`if false && ...`) أسقط كل
شيء: 0 ناجح، 778 فاشل. هذا دليل حياة قاطع لا حساسية: لو كان جسم ++C هو العامل
لما أثّر التخريب شيئًا. وبعد الإرجاع: العلامة غائبة، الرمز حاضر، 777/0/0.

## عائلة الوحدات: التقرير الثاني

| الدالة | أسطر ++C | جسور | أسطر لكل جسر |
| --- | --- | --- | --- |
| `getAttroImpl` | 143 | 14 | 10.2 |
| `execDef` | 82 | 8 | 10.2 |
| **المجموع** | **225** | **22** | **10.2** |

فصل الجسور: 12 تمرّر نداءً (`modGenericGetAttrWithDict`, `modCallOneArg`,
`modCallExec`, `modSpecGetFileOrigin`, `modSpecIsInitializing`,
`modIsPossiblyShadowing`, `modDecRef`, `modErrOccurred`, `modErrMatchesAttr`,
`modAnySetCheck`, `modSysGetObject`, `modGetName`)، و10 تحمل بيانات أو قرارًا
(`modDict`, `modKey`, `modDictGetItemRef`, `modDefSize`, `modDefSlots`,
`modSlotKind`, `modSlotValue`, `modEnsureState`, `modErrFormat`,
`modErrFormatSystem`).

الحكم على النسبة: 10.2 سطر لكل جسر، مقابل 6.3 في عائلة الطباعة و13 في
`getAttroImpl` وحدها. الشرط الذي وضعه المالك — الجسور تُضاف **مع** حذف ++C في
التغيير نفسه — محقَّق في الالتزامين. والسطح يتوقف هنا: ما بقي في الملف نسخ بنى
(`createInitialized`, `fromDefAndSpec2`, `module_dealloc`) أو تمرير محض (الجوّابات)،
ونقلها يزيد السطح بلا حذف قرارات.

## جرد `ListObject.cpp` (قبل أي نقل)

2458 سطرًا، 91 دالة، صفر جسر رست يلمس القوائم قبل هذا التغيير. ثلاث مجموعات:

| المجموعة | دوال | أسطر | وصول حقل | نداءات خارجية |
| --- | --- | --- | --- | --- |
| آلة الفرز (binarySort … list_sortImpl) | 22 | 920 | 87 | 16 |
| قرارات ورسائل | 11 | 400 | 15 | 28 |
| الباقي (بناء المصفوفة، الجوّابات، الامتدادات) | 52 | 851 | 56 | 62 |

سبب كل استبعاد:
- **الباقي**: بناء المصفوفة (`list_resize` 42 سطرًا و9 وصولات، `alifList_new` 36 و6)
  نسخ حقول وإدارة ذاكرة؛ والجوّابات (`alifList_size`, `list_length`, `list_clear`)
  تمرير محض: جسر مقابل ثلاثة أسطر.
- **القرارات الصغيرة**: نسبتُها 5.5 سطر لكل جسر إن نُقلت وحدها — تغليف لا نقل،
  كما حكم المالك.
- **آلة الفرز**: أكبر كتلة، و87 وصول حقل على بنية واحدة `MergeState`. لكنها كلها
  مؤشرات وحدود ومصفوفات ثابتة، فلا شيء فيها لا يُقلَّد. تُقلَّد، ويُتحقق من كل
  إزاحة من مترجم ++C.

## `merge_init` ومرآة `MergeState`

`MergeState` مقلَّدة في `rust-port/runtime/src/run.rs` بحرفها: `minGallop`,
`listLen`, `baseKeys`, `a_` (`SortKey` مؤشران), `alloced`, `n_`,
`pending[64]`, `temparray[256]`, ومؤشرات المقارنة الثلاثة. والتحقق
`ensure_merge_layout` يقارن 14 رقمًا (الحجم و13 إزاحة) بما يعطيه
`alifRustC_listMergeStateLayout` من `offsetof`/`sizeof` في ++C، ويُجهض عند أول
اختلاف.

`merge_init` نفسها (20 سطرًا، 15 وصول حقل) صارت في رست. جسر واحد
(`alifRustRun_listMergeInit`) مقابل 20 سطرًا — نسبة سيئة وحدها، لكنها بوابة
للباقي: بقية الآلة تصير حساب فهارس على بنية مقلَّدة.

ما تعلّمناه عن التغطية، وهو أهم من الشريحة: **لا اختبار واحد في المجموعة يفرز
قائمة** (لا كلمة «فرز» في `tests/` ولا في `examples/`). آلة الفرز تُستدعى من
++C نفسه — ترتيب صفات الأنواع في `TypeObject.cpp`, و`AlifCompile.cpp`,
و`Marshal.cpp`, و`SysModule.cpp` — أي عند الإقلاع وعند بناء الوحدات المجمّدة.
لذلك:
- تخريب رقم واحد في التحقق (`min_gallop` + 1) أسقط **البناء** لا الاختبارات:
  خطوة `freezemodule` تُجهض لأن التحقق يعمل عند أول فرز. هذا دليل حياة قاطع
  للمرآة وللدالة معًا، وأقوى من دليل بوابة.
- تخريب الفرع ذي المفتاح (`a_.values` متراكبة مع `a_.keys`) لم يُسقط أي اختبار:
  **البوابة عمياء عن الفرع ذي المفتاح**، لأن لا اختبار يمرّر مفتاحًا. سجّلت ذلك
  كفجوة تغطية، لا كنجاح.

البوابة بعد الإرجاع: 777 ناجحًا، 0 فاشل، 5 انهيارات معروفة.

## `binarySort`

77 سطرًا، وصولا حقل، وصفر جسور: المقطع `SortSlice` وحالة `MergeState` مقلَّدتان،
والمقارنة مؤشر دالة محفوظ في البنية نفسها. هذه هي الفائدة الحقيقية من المرآة —
بعد أن دُفع ثمنها مرة واحدة في `merge_init`، صارت الدالة التالية مجانية على
مستوى السطح.

الدليل: تعطيل حلقة الإزاحة في الإصدار المشحون (`while m_ > l_ && false`) لم
يُسقط اختبارًا — **أسقط البناء بانهيار تجزئة** في خطوة `freezemodule`. أي أن
`binarySort` تعمل في كل بناء، لا في اختبار عابر. الدليل حياة وحساسية معًا:
البنية المنقولة تُنتج الخرج، وتغيير جسمها يغيّر النتيجة حتى في مسار الإقلاع.

الملاحظة نفسها تتكرر: المجموعة لا تفرز قائمة، فالبوابة صامتة عن هذه الكتلة،
والإقلاع هو ما يغطيها.

## أوبكود بلا حالة: `ALIF_UNREACHABLE` كسلوك غير معرّف

`DELETE_ATTR` (59) و`DICT_UPDATE` (65) يُصدرهما مولّد الشيفرة في ++C فعلًا
(`Codegen.cpp:5004` لـ`DELETE_ATTR`، و`3413`/`3423`/`3429`/`3442` لـ`DICT_UPDATE`)،
وحلقة التقييم ++C **لا تملك حالة لهما**: 101 `TARGET(...)` في `AlifEval.cpp` ولا
واحد منهما.

ونهاية `switch` في تلك الحلقة ليست `default`، بل:

```
ALIF_UNREACHABLE();
printf("يبدو أنه يوجد حالة غير مكتملة في مفسر اللغة...");
exit(-7);
```

و`ALIF_UNREACHABLE()` في `AlifMacro.h:67` هي `__builtin_unreachable()` في بناء
الإصدار. أي سلوك غير معرّف: المترجم حرّ في ما يتركه بعدها. والثنائي المشحون لا
يُخرج بـ-7 ولا يطبع الرسالة — بل يتجاوز الأمر ويُكمل، **فيُتخطّى الأوبكود بلا أثر
على المكدس**.

وهذا هو ميكانيزم عيبين في المرجع نفسه، لا في المنقولة:
- `احذف ن.س` لا يحذف: الصفة ما زالت تُجيب بعد الحذف.
- `{**أ}`: القاموس المصدر يبقى على القمة، فيصير الناتج هو المصدر نفسه، والتعديل
  في الناتج تعديل في الأصل.

السلوك نفسه ظهر على ثنائيين مستقلين: لقطة 27 ديسمبر (`ddd34d93`) وإعادة بناء
d4d5688c (`c6b7d52a`). البرنامجان:
```
صنف ع:
    س = 5
ن = ع()
ن.س = 7
اطبع(ن.س)
احذف ن.س
اطبع("تم الحذف")
اطبع(ن.س)
```
```
أ = {"س": 1}
ب = {**أ}
ب["ص"] = 2
اطبع(أ)
اطبع(ب)
```
الأول: 7، «تم الحذف»، 7. الثاني: القاموس بمفتاحيه مرتين.

ومحاولة النقل الساذجة — تقديم مؤشر التعليمات بايتين وعدم مسّ المكدس — لا تكفي:
في حلقة رست أخذ `اطبع("تم الحذف")` الكائن المتروك كأنه الدالة. فالفرق في انضباط
المكدس عند `CALL`، لا في الأوبكودين. لا تُكتب حالة لهما قبل فهم ذلك: كتابة حالة
حقيقية إصلاحٌ لا نقل، ويكسر التكافؤ في برنامجين يعملان في المرجع اليوم.

## هوية المرجع: رقمان لا رقم

- `164af019a7da7f60fb72d0c2d63d8c30` بحجم 7,443,600: الأرشيف، بناء نظيف على
  d4d5688c بأداة مثبَّتة على صندوق ثالث (`.github/workflows/reference-archive.yml:44`,
  `AGENTS.md:801`). هذا هو المرجع.
- `c6b7d52a6776c41ccaffe8c3f204af7a` بحجم 8,353,304: ما ينتج عند استئناف كائنات
  بُنيت بأداة سابقة (نفس المصدر `AGENTS.md:790`). ليس مرجعًا، ولا يُنقل عنه رقم.
- `ddd34d93` بحجم 2,736,152: لقطة 27 ديسمبر (`alif-cpp-current`)، ليست المرجع.

ولا رقم بلا اسم المرجع وملفه الشخصي معه.

## نقل الأوبكودين: تخطٍّ بحجمه الصحيح

بعد معرفة الميكانيزم، صار النقل سطرين: تقديم مؤشر التعليمات بحجم الأوبكود
الصحيح، بلا مسّ المكدس. الحجم ليس تخمينًا: `DELETE_ATTR` وحدة واحدة،
`DICT_UPDATE` وحدة واحدة — جرّبت 2 لـ`DICT_UPDATE` فأخطأ المسار (`ب` غير
معرّف)، و1 طابق المرجع حرفًا.

النتيجة على البرنامجين: `7 / تم الحذف / 7`، والقاموس بمفتاحيه مرتين — مطابق
للمرجع وللقطة، أي أن العيبين ينتقلان كما هما. سُجّلا في `defects/d10` و`d11`
ببرنامج لكل واحد، والبوابة 777/0/0.

## تدقيق أحجام التعليمات: لا خلاف واحد

مقارنة كل أوبكود في المرجع (101 `TARGET`) بحجمه في المنقول. المرجع يُقرأ من
`AlifEval.cpp` في `ref-d4d5688c` (مجموع `nextInstr += / -=` و`JUMPBY` قبل أول
`DISPATCH`)، والمنقول من سلسلة `nextInstr.add()/.sub()` في كل ذراع، مع متابعة
الأذرع التي تُمرّر إلى مساعد (`call_handlers`, `exception_handlers`).

النتيجة: **صفر خلاف**. التوزيع:
- 86 ذراعًا مسارًا واحدًا: متطابقة.
- `POP_JUMP_IF_FALSE/TRUE/NONE/NOT_NONE`: المرجع 2 ثم `JUMPBY(oparg*flag)`،
  والمنقول `add(2)` ثم `add(oparg)` في الفرع المأخوذ — متطابق.
- `JUMP_BACKWARD`: 2 − oparg في الاثنين. `EXTENDED_ARG`: تسليم لحلقة العريض.
- 13 أوبكود تُمرَّر إلى مساعد: CALL وCALL_KW = 4، CALL_FUNCTION_EX = 1،
  RESUME/RESUME_CHECK = 1، ومجموعة الاستثناءات الثمانية = 1 — كلها مطابقة
  للمرجع.

أي أن الحجم الخاطئ الذي وقعت فيه الليلة كان في ذراع كتبتها أنا (`DICT_UPDATE`
بوحدتين)، لا في جدول قائم. هذا مهم: الجدول سليم، والخطر في الأذرع الجديدة.

## `count_run`

61 سطرًا، وصول حقل واحد، وصفر جسور: المقطع والبنية مقلَّدان، والمقارنة مؤشر دالة
في البنية. أضفت في رست `slice_advance` و`slice_reverse` و`reverse_ptr_slice` —
ثلاث دوال ++C ساكنة تعمل على البنية المقلَّدة نفسها؛ تبقى نسخة ++C لحين نقل
بقية الآلة لأن `merge_lo`/`merge_hi` ما زالتا تناديها. الازدواج مؤقت ومقصود.

ترجمة الماكرو حرفيًا: `IFLT(x, y)` = «قارن؛ سالب فشل، وغير الصفري صحيح»، و
`REVERSE_LAST_NEQ` تعكس ذيل المتساويات قبل الخروج.

الدليل — وأول تخريب كان **غير مميِّز** وأقولها: جعلت `count_run` تعيد 1 دائمًا
(أي «لا مقطع طبيعي»)، فبقيت اختبارات الفرز خضراء، لأن القيمة تؤثر في الكفاءة لا
في الصحة. التخريب الثاني — إسقاط `slice_reverse(slo, n_)` أي ترك المقطع الهابط
معكوسًا — أسقط `109_sort_key` و`110_sort_reverse` معًا. فالدليل: الدالة حيّة،
وإسقاط عكسها يغيّر الخرج.

ملاحظة عن التغطية: اختبارات الفرز موجودة الآن (`tests/conformance/109..112`)،
فما كتبته سابقًا («لا اختبار يفرز قائمة») صار قديمًا — الحارة أضافتها.

## شرط الازدواج المؤقت

`slice_advance` و`slice_reverse` و`reverse_ptr_slice` موجودتان في رست وفي ++C معًا.
السبب أن `merge_lo` و`merge_hi` لم تُنقلا بعد، وهما تناديان نسخة ++C. **الشرط:**
تُحذف نسخة ++C في التغيير الذي ينقل `merge_lo` و`merge_hi`. وقبل ذلك، النسخة
الحيّة لهذين المستدعيين هي ++C، ونسخة رست حيّة لدوال رست فقط. نسختان لدالة واحدة
هي الشكل الذي يصير لاحقًا انحرافًا لا يلاحظه أحد.

## تصحيح قائم لا يُحذف

قلت في تقرير سابق: «لا اختبار واحد في المجموعة يفرز قائمة». كانت الجملة صحيحة
حين كُتبت (2026-12-30 صباحًا) وباطلة بعدها بقليل، حين أضافت حارة المدونة
`tests/conformance/109_sort_key` و`110_sort_reverse` و`111_sort_key_raises`
و`112_sort_incomparable`. تبقى الجملة هنا مع تاريخ بطلانها وسببه، ولا تُحذف.

## `gallop_left` و`gallop_right` و`merge_lo`

ثلاث دوال، **جسر واحد** بينها وبين ++C (`alifRustC_listMergeGetMem`، لأن
`merge_getMem` تخصّص ذاكرة). الباقي حساب فهارس على البنية المقلَّدة: أضفت في رست
`slice_copy` و`slice_copy_incr` و`slice_memcpy` و`slice_memmove` بجانب
`slice_advance` و`slice_reverse`، وهي كلها عمليات مؤشرات على `SortSlice`.

`merge_lo` فيها ثلاثة `goto` (Succeed/CopyB/Fail) صارت حالة صريحة (`flow`)
وقفزة واحدة مسمّاة، لأن رست لا يقفز بين التسميات.

**الدليل، وكيف وصلنا إليه — هذا أهم من الشريحة:**

1. برنامج المجموعة `objlist43_gallop_runs` (مقطع 0..2047 ثم 5000..7047) **لا يصل
   إلى أي شيء**: صفر نداء لـ`merge_lo` أو أي قفز. السبب أن التتالي تصاعدي
   كليًا (2047 < 5000)، فـ`count_run` يعدّ القائمة كلها مقطعًا واحدًا ولا دمج
   أصلًا. البرنامج صحيح الشكل الذي قصده كاتبه، خاطئ الشكل الذي يحتاجه القفز.
2. الشكل الذي يصل: المقطع الأعلى أولًا ثم الأدنى (5000..7047 ثم 0..2047). سجّلت
   النداءات: `merge_lo(na=2048, nb=2048)`، و`gallop_left` مرتين، و`gallop_right`
   مرتين. البرنامج محفوظ في `/workspace/objlist43_fixed_shape.alif`.
3. التخريب الأول كان **غير مميِّز مرة أخرى**: إعادة 0 من `gallop_right` لا تغيّر
   الخرج، لأن 0 هو الجواب الصحيح لهذا الشكل (مقطع B كله أصغر من A). التخريب
   المميِّز: إعادة `n/2`.
   - `gallop_right → n/2` أعطى `4096 5000 511 7047` بدل `4096 0 2047 7047`.
   - `gallop_left → n/2` أعطى `4096 0 6023 2047`.
   فالدالتان حيّتان ومؤثرتان، والفرق بين 0 وn/2 هو الفرق بين تخريب يوهم وتخريب يثبت.

البوابة بعد الإرجاع: 777 ناجحًا، 0 فاشل، 5 انهيارات معروفة.

## قاعدة التخريب الثالثة

التخريب الذي يعيد قيمة معقولة قد يوافق الجواب الصحيح على البيانات المختارة، فيمرّ
بلا أثر ويُقرأ خطأً على أنه «الكود لم يُنفَّذ». `gallop_right` تُعيد 0 لأي نداء كان،
والخرج بقي صحيحًا لأن 0 هو جواب هذا الشكل فعلًا. القيمة المشوّهة عمدًا هي التي
تفصل: `n/2` أعطت `4096 5000 511 7047` بدل `4096 0 2047 7047`، ومثلها في
`gallop_left` أعطت `4096 0 6023 2047`.

## شكل الاختبار الذي يبدو مقطعين وهو مقطع واحد

`objlist43_gallop_runs` جمع 0..2047 ثم 5000..7047 وسمّاهما مقطعين؛ `count_run`
يراهما مقطعًا صاعدًا واحدًا، فلا دمج ولا قفز — والبرنامج يمر. الشكل الذي يصل:
هابط ثم صاعد (5000..7047 ثم 0..2047). نفس درس مغلّف الفرز في صورة اختبار.

## `merge_hi`

117 سطرًا، صفر جسور إضافية (`merge_getMem` المشترك)، وأضفت `slice_copy_decr`.

الوصول: الشكل ذو المقطعين المتساويين ينتهي إلى `merge_lo`، لا `merge_hi`. الذي
يصل إليها مقطعان غير متساويين (5000..7047 ثم 0..511): سجّل النداء `merge_hi`
ونفّذ. البرنامج في `/workspace/merge_hi_reach.alif` ويطبع `2560 0 6535 7047`.

الدليل: تخريب `merge_hi` بإرجاع -1 من أولها أسقط البرنامج بخطأ نظام
«قام بالإرجاع بدون ضبط خطأ»، بينما بقي `g44` (المتساويان) سليمًا — أي أن الدالة
حيّة، وأن الشكلين يفصلان بين `merge_lo` و`merge_hi`. أنبّه أن هذا دليل حياة
بالإسقاط لا بالقيمة: تخريب `n/2` في القفزتين هو ما أعطى دليل القيمة.

## برنامج المجموعة المصحَّح

`objlist43_gallop_runs` عند `6961b6af` (الأعلى أولًا) يصل فعلًا: سجل النداءات
`merge_lo(na=2048, nb=2048)` ثم `merge_lo(na=1024, nb=1024)`، مع
`gallop_right`/`gallop_left` في كل منهما، والخرج مطابق للمتوقّع.

## القيد: الموقع الظاهر ليس الموقع الحيّ

ثلاثة أدلة في ليلة واحدة على أن ما يبدو موقعًا للميزة ليس الموقع الذي يعمل فعلًا:

1. **خانة فارغة.** `contains` في جدول نوع النص صفر (`UStrObject.cpp:6492`)، ومع ذلك عضوية النص
   تعمل - لكن بمقارنة المحرف لا بالبحث عن نص فرعي (objstr19_text_membership). فالخانة ليست
   التنفيذ؛ التنفيذ مسار آخر يهبط إلى التكرار.
2. **جسر ميت.** جسر من الخارج لا يبلغ إلا الدوال غير الساكنة، والمُعيد يضع مساراته الساخنة في
   دوال `static inline` وفي مسارات سريعة لا تراها خانة النوع. فجسر يبدو موصولًا لا ينادي شيئًا.
3. **تخريب يمرّ.** تخريب `list_contains` في ++C لا يغيّر `4 في [1, 2, 3]` في برنامج قائم، بينما
   يغيّر `1 في []` في برنامج آخر. العضوية لقائمة حرفية تأخذ مسارًا غير الخانة (objabs03,
   objops01_matrix).

القاعدة: قبل أن تسمّي موقعًا، أثبت أنه الحيّ - بتخريب يُسقط البرنامج المقصود ويُبقي الشهود، لا
بقراءة الكود. والخانة الفارغة ليست دليل غياب، ولا الجسر الموجود دليل اتصال.

## ما لا يمكن تخريبه على مستوى الأمر: قائمة تُزاد لا تُكتشف من جديد

الإقلاع نفسه يستخدم أوامر اللغة قبل السطر الأول من أي برنامج، فتخريبها يُسقط كل برنامج ولا يُبقي
شاهدًا - أي أنه يقع قبل القياس. المقيس حتى الآن، بثلاث دورات بناء:

| الأمر | المسار | ما يحدث عند تخريبه |
|---|---|---|
| عضوية `في` / `ليس في` | `CONTAINS_OP` | كل برنامج يموت عند `Importlib._bootstrap` السطر 323 |
| `من ... استورد` | `IMPORT_FROM` | كل برنامج ينهار (SIGSEGV) قبل أن يطبع |
| اسم دالة في وحدة مشتركة | جدول دوال `codecs_def.cpp` | كل برنامج يموت عند الإقلاع (الترميزات) |
| أي تعديل في `library/*.aliflib` | حزمة المكتبة | `Fatal Alif error: فشل استيراد مكتبة الترميزات` |

الطريقة نفسها تُجرَّب على أي أمر مشتبه: خرّبه، ابنِ، شغّل سبعة برامج؛ إن ماتت كلها عند الإقلاع فهو
من هذه القائمة، وإن مات المقصود وحده فهو موقع حيّ. أضف السطر إلى الجدول بدل أن تعيد الاكتشاف.

وموديول المستخدم يُستورد من مجلد البرنامج وحده (انظر documents/surface-gaps.md)، والمجلدات الفرعية
ليست على المسار. وهذا يعطي موقع تخريب ضيّقًا وحيدًا في هذا الباب: ملف وحدة داخل `tests/conformance/`
نفسه - تغيير اسم دالة فيه يُسقط objmod17_own_module ويُبقي الشهود (objmod15, objmod14, objops01,
objdict06) تمرّ.

الدرس: هذا الإقلاع يحمّل المكتبة القياسية كلها قبل السطر الأول، فأي سطح مشترك ليس موقعًا للتخريب. الموقع
الوحيد الضيّق المتاح لبرامج الوحدات هو وحدة يكتبها البرنامج نفسه في `/tmp` ثم يستوردها، فتقع في نطاق
القياس وحده.

## كلفة الإقلاع: المكتبة القياسية تُحمَّل لكل برنامج

قياس على هذه الآلة، سبعة تشغيلات، الوسيط:

| القياس | المشحون (57781a7c) | المُعيد (164af019) |
|---|---|---|
| `--version` (بلا تحميل برنامج) | 4.3 ms | 4.6 ms |
| برنامج فارغ (إقلاع + تحميل المكتبة) | 10.9 ms | 8.0 ms |
| `اطبع("مرحبا")` كاملًا | 16.4 ms | 7.7 ms |

أي أن تحميل المفسّر والمكتبة يكلّف نحو 6.6 ms في المشحون مقابل 3.4 ms في المُعيد، وهو ثمن ثابت يدفعه
كل برنامج. الرقم صغير بالمعنى المطلق وكبير نسبيًا (نحو ضعف)، وقياسه مرة واحدة يكفي: لا يُعاد قياسه في
كل جلسة، ويُعاد فقط إذا تغيّر مسار تحميل المكتبة.
## خطة long_toDecimalStringInternal (القصّة التالية)

الموضع: `LongObject.cpp` 1528، 170 سطراً، ومناديها `_alifLong_format` (الأساس
10) و`_alifLong_formatWriter`. لا تنسخ حساب الطول عن ظهر قلب: البنية كما هي.

1. حارس أول: إن كان `sizeA >= 10*ALIF_LONG_MAX_STR_DIGITS_THRESHOLD/(3*SHIFT)+2`
   يُقرأ `maxStrDigits` من حالة المفسّر ويُرفع `خطأ_قيمة` بالعربية. يحتاج جسراً
   لقراءة `maxStrDigits` (أو يُترك الحارس في ++C).
2. `#if WITH_ALIFLONG_MODULE` و`sizeA > 1000`: تُسلَّم إلى
   `alifLong_intToDecimalString`، وهي دالة أخرى كاملة. اسأل قبل أن تلمسها؛ قد
   تكون مؤجَّلة مثل `alifOS_doubleToString`.
3. تحويل الأرقام الثنائية إلى شرائح عشرية: `scratch = _alifLong_new(size)` ثم
   حلقة `z = pOut[j] << SHIFT | hi`، والقسمة على `ALIFLONG_DECIMAL_BASE`
   (10^9). يحتاج جسرين جديدين: إنشاء عدد صحيح فارغ، والقراءة/الكتابة في
   مصفوفة أرقامه.
4. `strLen = negative + 1 + (size-1)*ALIFLONG_DECIMAL_SHIFT` ثم تُزاد بعدد
   أرقام الشريحة العليا (حلقة `tenPow`).
5. حارس ثانٍ على `strLen` مقابل `maxStrDigits`.
6. تحضير الكاتب `ALIFUSTRWRITER_PREPARE(strLen, '9')` أو نص بحد أقصى '9'،
   وهما جسران موجودان (`fmtWriterPrepare`، `fmtUStrFromBytes`).
7. الكتابة: كل شريحة غير العليا تسعة أرقام بالضبط (بأصفار بادئة)، والعليا بلا
   أصفار، ثم '-' في المقدمة. نفس نمط الكتابة من الخلف إلى الأمام الذي في
   `long_formatBinary`، ونفس ترتيب الإشارة قبل كل شيء.
8. ثلاثة مسارات إخراج: الكاتب، والبايتات (بلا منادٍ في اللغة)، والنص.

الاختبارات قبل النقل: `.expected` من المرجع `164af019` لكل حدّ: صفر، 9، 10،
999999999، 10^9، 10^9-1، 2^63، 2^64، 10^40، وعدد يتجاوز عتبة `sizeA > 1000`
(حوالي 3000 رقم) لمعرفة أي مسار يسلك، ثم `{x:d}` مع عرض وإشارة وتجميع.

## التأجيلات المسمّاة

كل تأجيل يُكتب هنا باسمه وسببه وحدّه، لا في ذيل ملاحظة. القاعدة: ما دام في
هذه القائمة فله جسر في ++C وبند في `documents/port-gaps.md`.

- **`alifOS_doubleToString` و`dtoa/`**: كود C كبير، قابل للاختبار منفصلاً،
  ونقله مشروع قائم بذاته. يبقى خلف جسر.
- **تخطيط كائنات النص في رست (مشروع ب، مؤجَّل بقياسه):** كل ما فوق طبقة
  التخزين يُنقل الآن (خطة أ)، ويبقى الحجز ووصول الحقول في ++C خلف جسور. لكن
  `UStrObject` لا يكون منقولاً فعلاً حتى يُنمذج `AlifASCIIObject` و
  `AlifCompactUStrObject` في رست: أطوال الحقول، وحقول البتات (interned، kind،
  compact، ascii، staticallyAllocated)، وحشو المحاذاة، ومؤشر البيانات المحسوب
  بإضافة `structSize` إلى عنوان الكائن. حتى ذلك الحين يبقى وصف ذاكرة النص في
  ++C، وأي تقرير يقول إن الملف منقول يجب أن يقول ذلك صراحة.
  **الانضباط المطلوب حين يبدأ:** ثوابت رست تُولَّد إلى رأس مولَّد، وتأكيد واحد
  لكل إزاحة حقل، على المنصتين، ثم فحص `layoutcheck` وقت التشغيل كخط ثانٍ.
  وكائنات النص أسوأ من `PreConfig`: حقول بتات، وحجمان يُختاران بالنوع، ومؤشر
  بيانات يعتمد على الحجم - فتأكيداتها أكثر لا أقل، ولحزم البتات فحصه الخاص
  لأنه الموضع الذي يرجّح أن يختلف فيه المترجم.
- **`alifLong_intToDecimalString`**: فرع `WITH_ALIFLONG_MODULE` في
  `long_toDecimalStringInternal`، يُسلَّم إليه العدد حين يتجاوز عدد أرقامه
  الداخلية 1000 (نحو 9031 رقماً عشرياً). خوارزمية مستقلة باختباراتها.
  **تصحيح:** الفرع غير موجود في هذا البناء أصلاً - `WITH_ALIFLONG_MODULE`
  غير معرّف، و`alifLong_intToDecimalString` غير مصرَّح بها في أي رأس. فلا جسر
  ولا فرع مؤجَّل في المنفذ؛ البند هنا للسجل لا للكود.
  **الحدّ:** عند `maxStrDigits` الافتراضي 4300 يرفع الحارس الثاني
  `خطأ_قيمة` عند 4301 رقماً، فلا يصل برنامج إلى هذا الفرع أصلاً. مقيس في
  `tests/conf195_decimal_str_digits`: 4300 رقماً تُطبع، و4301 ترفع. فالتأجيل
  هنا لا يحرم اللغة من سلوك كان يعمل؛ يحرمها من فرع لا يُبلغ.
  **العيب المترتب:** عدد صحيح كبير يبقى معتمداً على ++C في هذا الفرع وحده،
  وهو اليوم غير قابل للوصول.


## تكلفة النقل بالتوقيت: عائلة عائلة، في الملف المشحون (2026-12-30)

الطلب (عبر main): تجاوزنا الثلاثة في المئة في الملف الافتراضي، فوقف الإضافة وطُلب
تسعير التكلفة عائلةً عائلة. هذا الجدول هو التسعير. **الملف هنا هو المشحون**:
`scripts/build-release.sh` بمفاتيحه الثمانية و PGO، لا `make release` العاري.

الطريقة: `benchmarks/attribution.py`، أربعة ثنائيات في عملية واحدة، ثلاث جولات،
كل جولة تدير ترتيب الثنائيات، الوسيط لكل برنامج، والخرج (المجاميع) متطابق على
البرامج السبعة في الثنائيات الأربعة - أي أن أحدًا لم يعمل عملًا مختلفًا.

| program | ref ++C | المشحون | RUNTIME=0 | OBJECTS=0 |
|---|---|---|---|---|
| b1_nested | 1095 | 994 | 933 | 984 |
| b2_sort | 1989 | 1585 | 1556 | 1664 |
| b3_queens | 1009 | 1123 | 1026 | 1095 |
| b4_graph | 1046 | 1311 | 1239 | 1290 |
| b5_hash | 1153 | 1556 | 1457 | 1426 |
| b6_matmul | 1302 | 1082 | 998 | 1043 |
| b11_attr | 180 | 228 | 208 | 211 |

النسبة إلى المرجع ++C (المدى بين الجولات):

| الثنائي | md5 | النسبة |
|---|---|---|
| المرجع (أرشيف d4d5688c) | 164af019 | 1.000 |
| المشحون، كل العائلات في رست | a1b1b5a0 | **1.014** (0.988-1.032) |
| نفسه، USE_RUST_RUNTIME=0 | 34ea0acf | 0.954 (0.943-0.960) |
| نفسه، USE_RUST_OBJECTS=0 | 35c3ea1e | 0.992 (0.978-0.997) |

**القراءة**: في الملف المشحون النقل يكلّف 1.4% لا سبعة. عائلة وقت التشغيل تساوي
نحو ست نقاط (1.014 إلى 0.954)، وعائلة الكائنات نحو نقطتين (1.014 إلى 0.992).
والسبعة التي أُعلنت قبل هذا الجدول كانت **الملف الافتراضي** (وحدات C++، بلا PGO)،
وفيه قيس 1.056 بنفس الطريقة، و1.071 بجولة ثنائية منفصلة - والنسبة نفسها تتحرك
نحو 1.5 نقطة بين تشغيلين على صندوق بنواة واحدة، فلا رقم بعد الفاصلة ثابت.

**عائلتان لا تُسعَّران بمفتاح في هذه الشجرة، وهذا مكتوب هنا حتى لا يبحث عنه أحد**:
- `eval`: حلقة ++C حُذفت في 3e369395، والبناء يرفض بدون `USE_RUST_EVAL=1`
  (`switch_prep(eval): no symbols to rename`)، فلا حالة إيقاف ولا A/B.
- `ustr`: `USE_RUST_USTR=0` خطأ ترجمة مقصود (`#error` في UStrObject.cpp)، ولا جسم
  ++C للمنسّق يبقى إلا FormatterUStr تحت `ALIF_RUST_RUNTIME` - أي داخل عائلة وقت
  التشغيل المسعَّرة أعلاه.

**بند أداء مسمّى، لمسار لاحق لا لهذه الشريحة** (قرار المالك عبر main: أنهِ النقل
ولا تُحسّن الآن): **بحث القواميس ووصول الصفات هما التكلفة الباقية؛ يُبحَثان
مباشرةً لا عبر مفاتيح العائلات.** السند جدولا هذا الملف معًا: قبل الدمج كانت
عائلة وقت التشغيل تكلّف نحو ست نقاط، وبعده صار إيقافها يُبطئ البناء - فالتكلفة
ليست حدًّا بين عائلات. أما الشكل فثابت في الجدولين: b5_hash 1.18 وb11_attr 1.26
وb4_graph 1.19 مقابل b2_sort 0.79 وb6_matmul 0.82 وb1_nested 0.87. ولا يُحذف
الجدول القديم: هو الدليل على أن الجواب تغيّر، ومن يقرأ لاحقًا يحتاج أن يعرف لماذا.


## `_alifUStrWriter_writeSubString`: يُبلَغ ولا يُقاس، فأُعيد ولم يُشحَن (2026-12-30)

نُقلت `_alifUStrWriter_writeSubString` (نسخ المقطع) إلى رست، والغلاف الفاحص
`alifUStrWriter_writeSubString` بقي في ++C برسائله. ثم أُبطلت النسخة المنقولة
(تُرجع 0 ولا تكتب شيئًا، ومَعها علامة تُطبع في نفس البناء) وأُعيد البناء:

- العلامة **طُبعت مرتين** في كل تشغيل، فالمسار يُبلَغ فعلًا.
- والخرج **لم يتغيّر**: برنامج بصفة خاصة واحدة طبع `5` قبل الإبطال وبعده، وبرنامج
  بصنفين لهما الاسم الخاص نفسه (`__س`) طبع `5 9` قبل الإبطال وبعده - أي لا
  تصادم بين الاسمين المشوَّهين حين لا يُكتب المقطع أصلًا.

السبب: `_alifClass_getPrivateName` (SymTable.cpp:2120) يعيد الاسم كما هو إذا كان
فيه نقطة (`alifUStr_findChar(_ident, '.', ...) != -1`)، والمنادي يمرّر
`ص.__س`، فلا تشويه لوصول الصفات في هذه اللغة أصلًا. فالعلامة جاءت من مسار آخر
(الاستيراد عند الإقلاع)، لا من الصفات.

**القاعدة**: نقلٌ يُبلَغ ولا يغيّر شيئًا يُبلَّغ ولا يُشحَن. أُعيد النقل إلى HEAD،
والبناء بعد الإعادة طابق بايتًا ببايت البناء الذي قبله (d39cf48c) - وهذا نفسه
دليل أن الإعادة نظيفة. من ينقل هذه الدالة لاحقًا يعرف أنها لا تُقاس، وأن بناءً
أخضر عليها ليس دليلًا على أنها تعمل.


## التسعير بعد الدمج على main: انقلب الاتجاه (2026-12-30)

الجدول أعلاه كان صحيحًا عن شجرته. بعد الدمج على main 0066db85 أُعيد القياس بالطريقة
نفسها (أربعة ثنائيات، عملية واحدة، ثلاث جولات، الوسيط، والمجاميع متطابقة على
البرامج السبعة)، والملف هو المشحون:

| الثنائي | md5 | النسبة إلى المرجع ++C |
|---|---|---|
| المشحون، كل العائلات في رست | d39cf48c | **0.970** (0.971-0.975) |
| نفسه، USE_RUST_RUNTIME=0 | faf84f7e | 0.998 (0.999-1.001) |
| نفسه، USE_RUST_OBJECTS=0 | 8b0e0181 | 0.979 (0.978-0.982) |

**القراءة**: قبل الدمج كانت عائلة وقت التشغيل تكلّف نحو ست نقاط والكائنات نحو
اثنتين. بعدهما صار إيقاف كل منهما **يُبطئ** البناء: وقت التشغيل بنحو 2.8 نقطة
(0.970 إلى 0.998)، والكائنات بنحو 0.9 (0.970 إلى 0.979). أي أن العائلتين في رست
أسرع من نظيرتيهما في ++C على هذه البرامج الآن، لا أبطأ.

فالجدولان ليسا متناقضين: الأول كان عن شجرة قبل إصلاحات الحلقة في main، وهذا عن
شجرة بعده. ولا يُصحَّح القديم، بل يبقى بجانبه بسنده - من يقارن رقمًا برقم يعرف
أي شجرة يقرأ.


## تأجيل مسمّى: `_alifUStrWriter_finish` لا تُنقل بأربعة جسور (2026-12-30)

بقية الكاتب في `UStrObject.cpp` هي `_alifUStrWriter_finish`، وهي ساخنة فعلًا: 17
موضع نداء (تسطيح الحرفيات، وتمثيل القائمة والقواميس والمجموعة، و`%`، والوحدة).
فحُسبت قبل الشروع:

- تحتاج `resize_compact` (عملية جراحية على الكائن نفسه: إعادة حجز، وطول، وذاكرة
  UTF-8، وعدّاد مراجع) - لا تُنمذج في رست قبل مشروع تخطيط كائنات النص المؤجَّل.
- وتحتاج `uStr_result`، وهي بدورها تحتاج `uStr_getEmpty` و`LATIN1` (مخزن المحارف
  الأحادية).
- وتحتاج مسح المخزن.

أي أربعة جسور لدالة من خمسة وعشرين سطرًا، على مسار يمرّ به كل نص يُبنى. وهذا هو
الشكل نفسه الذي كلّف 1.4% في نداء المحرف الواحد: كل عبور جسر في مسار ساخن ثمنه
أكبر من الشيفرة التي يحذفها. فلا تُنقل الآن، ولا تُترك بلا اسم: هي مؤجَّلة حتى
مشروع تخطيط كائنات النص، وحينه تُنقل `resize_compact` و`uStr_result` معها في رست.

المقيس بدلًا من الظن: `alifUStrWriter_finish` تعمل لكل نص، والبرامج السبعة تبني
نصوصًا قليلة، أما b7_create فيبني 2.16 مليون - فهو المقياس الذي يحكم على هذه
الشريحة حين تبدأ.


## حذف جسور الكاتب من formatspec: أسرع في المسار، وأبطأ في الثنائي كله (2026-12-30)

المحاولة: قراءة إزاحات الكاتب مرة واحدة في حزمة runtime (`alifRustC_ustrWriterLayout`)
ثم الحشو والنسخ والقراءة والكتابة دوالَّ رست، وحذف الجسور الستة
(`fmtFillAt`، `fmtCopyAt`، `fmtWriteAt`، `fmtReadAt`، `fmtWriterPos`،
`fmtSetWriterPos`). الاختبارات خضراء، ومسارات التنسيق سليمة، والقياس على الملف
المشحون (build-release.sh) مقابل ثنائي الشجرة نفسها قبل التغيير:

| program | نسبة الجديد/القديم |
|---|---|
| b7_create (الأكثر تنسيقًا) | **0.985** |
| b11_attr | **0.954** |
| b1_nested (لا تنسيق فيه إطلاقًا) | **1.056** |
| b3_queens | 1.044 |
| b6_matmul | 1.037 |
| b2_sort | 1.009 |
| b4_graph | 1.016 |
| b5_hash | 1.012 |
| **المجموع** | **1.022** |

**القراءة**: المسار الذي نُقل صار أسرع فعلًا (b7 وb11)، لكن الثنائي كله صار أبطأ
2.2%، والبرنامج الذي لا ينسّق شيئًا (b1_nested) خسر 5.6%. أي أن الأثر ليس في
الشيفرة المنقولة بل في الثنائي: إزالة ست دوال ++C وإضافة 130 سطرًا إلى رست تغيّر
تخطيط الشيفرة، وملف PGO الملتزَم دُرِّب على الشكل القديم.

**القاعدة المستخلصة**: عبور الجسر ليس وحده ما يُقاس. حذف جسر قد يُبطئ الثنائي من
حيث لا يُتوقَّع، والبرنامج الذي لا يمسّ المسار المنقول هو المقياس الذي يكشف ذلك -
وهو نفس الدليل الذي كشف بناءً بلا PGO قبل ساعتين (تغيّر 1.9% في كل البرامج).

**الحالة**: أُعيد التغيير، والبناء بعد الإعادة طابق بايتًا ببايت ما قبله
(dfa1124b). لا يُعاد إلا مع إعادة تدريب PGO أو بعد مشروع التخطيط، وحينها يُقاس
بالطريقة نفسها: b7 وb11 للكسب، وb1 للثمن.


## تحذير على جدولي التسعير: ملف PGO ثابت والتخطيط يتغيّر (2026-12-30)

الجدولان أعلاه (وقت التشغيل ست نقاط والكائنات اثنتان، ثم انقلاب الاتجاه بعد الدمج)
يقيسان عائلةً بمفتاح بناء، والمفتاح يغيّر **تخطيط الثنائي**، وملف PGO الملتزَم
دُرِّب على شكل واحد لا على كل شكل. فما يقيسه الجدولان ليس تكلفة العائلة وحدها، بل
تكلفة العائلة **زائد بُعد الثنائي عن الشكل الذي دُرِّب عليه الملف**.

السند مقيس من الشريحة نفسها: حذف ستة جسور وإضافة 130 سطرًا إلى رست جعلا
b1_nested - وهو لا ينسّق شيئًا - أبطأ 5.6%، أي أن 130 سطرًا كافية لتحريك الثنائي
بهذا المقدار. وتحويل عائلة كاملة بين رست و++C يحرّك التخطيط أكبر من ذلك بكثير.

الأثر على القراءة:
- اتجاه الانقلاب بعد الدمج قد يكون تغيّر الشكل الذي يناسبه الملف، لا تغيّر تكلفة
  العائلة. لا يُحذف الجدولان، ويُقرآن مع هذا التحذير.
- الطريقة الصحيحة لتسعير عائلة: ملف PGO مُعاد تدريبه لكل ثنائي، أي بناءان لكل نقطة
  بيانات بدل بناء واحد.
- ورقم `writerWriteBytesAt` (0.970 على b7_create) يُعاد قياسه بعد إعادة تدريب
  الملف قبل أن يُقال إنه ثلاثة في المئة، فقد يكون أكثر أو أقل.


## `parse_number` في ++C ميت في البناء المشحون: لا يُبلَغ أصلًا (2026-12-30)

المحاولة: نقل `parse_number` (FormatterUStr.cpp:355، خمسة عشر سطرًا) إلى رست
(`alifRustFormat_parseNumber`) وربط الغلاف ++C به. المدخل ASCII دائمًا
(`_alifUStr_fromASCII` على مخزن dtoa)، فاختبار الرقم `'0'..='9'` مطابق لـ
`ALIF_ISDIGIT` على هذا المدخل بالضبط - وهذا مُثبَّت في التعليق.

الإبطال مع علامة في نفس البناء، على برنامج يمرّ بخمس حالات عائمة (دقة `.2`،
وعائم صحيح `2.0`، ومحاذاة `>8.2ف`، ونسبة `%`، و`.3`): **العلامة لم تُطبع ولا مرة،
والخرج لم يتغيّر حرفًا**. أي أن الدالة لا تُبلَغ في البناء المشحون: مسار العائم في
رست يحسب الباقي بنفسه، و`format_floatInternal` ++C لا يصل إليها من أي برنامج.

**الحالة**: أُعيد النقل، والبناء طابق بايتًا ببايت ما قبله (dfa1124b). تُسجَّل هنا
بدل أن تُترك لمن يعدّ ما بقي في الملف ويظنّها عملًا متاحًا.

**الدرس المتكرر الرابع في ليلة واحدة**: «موجودة في ++C» ليست «حية». الترتيب
الصحيح دائمًا: إبطال بعلامة أولًا، ثم نقل. ثلاث شرائح أُعيدت الليلة لهذا السبب أو
لما يشبهه، وكلها كانت ستُشحن كـ«منقولة» لو لم يُجرَّب الإبطال.


## خريطة ما بقي في منطقة الكاتب والمنسّق (2026-12-30)

جدول خشن، بندًا لكل دالة باقية في **منطقة هذه الشريحة** (الكاتب في UStrObject.cpp
والمنسّق في FormatterUStr.cpp)، مع سبب من سطر واحد. الحالة `ميت` لا تُقال إلا
بإبطال بعلامة؛ وما لم يُختبر بعد يُكتب «غير معروف، يحتاج علامة» ولا يُخمَّن.
بقية UStrObject.cpp (الترميز والفكّ والضمّ والمقارنة والتقسيم، نحو 150 دالة) لم
تُمسح بعد.

| الدالة | الحالة | السبب |
|---|---|---|
| `alifUStrWriter_writeCharInline` | منقولة | تُنادي `alifRustUStr_writerWriteChar`؛ صارت دالة حقيقية بدل static inline |
| `_alifUStrWriter_writeStr` | منقولة | `alifRustUStr_writerWriteStr`، النص كله بعبور واحد |
| `alifUStrWriter_writeString` | منقولة | `alifRustUStr_writerWriteString` |
| `alifUStrWriter_writeRepr` | منقولة (المسار) | `alifRustUStr_writerWriteReprStr`؛ حالة AlifLong في ++C لأن كاتبها في حزمة runtime |
| `alifUStrWriter_writeStr` (نسخة الكائن) | منقولة (المسار) | `alifRustUStr_writerWriteObjStr`، والسبب نفسه |
| `alifUStrWriter_writeSubString` | غلاف فاحص في ++C | الفحص والرسائل هنا؛ النسخ في الداخل |
| `_alifUStrWriter_writeSubString` | ميت | إبطال بعلامة: العلامة تُطبع من مسار الاستيراد، والخرج لا يتغيّر حتى بصنفين بالاسم الخاص نفسه. السبب: التشويه لا يُستدعى لوصول الصفات (الاسم فيه نقطة) |
| `_alifUStrWriter_finish` | مؤجَّلة بالاسم | أربعة جسور (resize_compact، uStr_result، uStr_getEmpty، LATIN1) لخمسة وعشرين سطرًا في مسار ساخن |
| `alifUStrWriter_writeASCIIString` | ميت | لا منادي في المسار الحقيقي؛ نداء ASCII معلَّق في UStrObject.cpp:2083، والمنسّق ينادي writeString |
| `alifUStrWriter_writeWideChar` | غير معروف، يحتاج علامة | لا يُعرف من اللغة اليوم |
| `parse_number` | ميت | إبطال بعلامة على خمس حالات عائمة: لا علامة ولا تغيّر في الخرج |
| `format_floatInternal` (++C) | ميت في المشحون | مسار العائم في رست يمرّ به؟ لا: إبطال `parse_number` داخله لم يُبلَغ، فالجسم لا يُنفَّذ |
| `fill_padding` | مشتركة عن قصد | يستعملها مسار النص والمسارات العددية، وبقيت في ++C ويُنادَى إليها بجسر |
| `get_localeInfo` / `free_localeInfo` | تقرأ حالة المفسّر | إعدادات اللغة من الحالة، لا تُنقل قبل نقل تلك الحالة |
| `format_obj` | قشرة توزيع | تنادي مداخل رست |
| `_alifUStr_formatAdvancedWriter` (++C) | غير معروف، يحتاج علامة | يُظنّ أنها للمرجع؛ يُثبَت بعلامة قبل أي نقل |
| `alifRustC_fmtFloatInternalFromObj` | **ميت - لا مستعمل** | علامة في الجسر: صفر إصابة على 839 برنامجًا. رست تعلنه في `formatspec.rs:389` ولا تناديه. والسبب أعمق: محلّل النسق يرفض أنواع العائم أصلًا (`رمز تنسيق غير معروف 'f' لكائن من النوع 'عشري'` في conf430، والمرجع نفسه) فمسار العائم في ++C غير قابل للوصول من أي برنامج |
| `calc_padding`، `calc_numberWidths`، `fill_number` | منقولة | في `formatspec.rs` |

**الخلاصة العملية**: ما تبقى الحي في هذه المنطقة قليل، وما تبقى كثيرًا ميت أو مشترك
عن قصد. من يقرأ الملف ويعدّ الدوال يظنّ أمامه عملًا كبيرًا؛ هذا الجدول هو الجواب.


## مسح DictObject.cpp: المنطقة ساخنة لكنها مربوطة بالتخطيط لا بالدوال (2026-12-30)

المكلَّف بها الآن هذه الشريحة (بقرار main)، و`BytesObject.cpp` و`LongObject.cpp`
لشريحة نموذج الكائنات - لا تُلمس.

الحال: 3594 سطرًا، 145 دالة، **ولا حارس `ALIF_RUST_*` واحد** في الملف: القاموس
كله ++C اليوم، ما عدا جدول التجزئة الذي نُقل في حزمة runtime.

سلسلة المسار الساخن، كما هي في الملف:
`ALIF_TYPE(key)->hash` ثم `_alifDict_getItemWithError` ثم
`_alifDict_getItemKnownHash` ثم `alifDict_lookupThreadSafe` (736)، ومنها إلى
`uStrKeys_lookupUStrThreadSafe` أو `dictKeysGeneric_lookupThreadSafe`، ثم قراءة
القيمة من `dk_uStrEntries(dk_)[ix_].value` أو `dk_entries(dk_)[ix_].value` مع
إعادة التحقق من `_mp->keys`/`_mp->values` الذرّيين.

**لماذا لا تُنقل دالة منه وحدها**: كل خطوة تقرأ حقول `DictKeysObject`، وهي
(`AlifCore_Dict.h:83`): `refCnt`، `log2Size`، `log2IndexBytes`، `kind`،
`AlifMutex mutex`، `version`، `usable`، `nentries`، `indices[8]` - أي أن رست لا
يعرف إزاحة حقل واحد منها، ولا حجم `AlifMutex`. ونقل دالة تقرأ هذه الحقول بلا
مرآة تخطيط هو تخمين لا نقل.

**الشريحة الأولى الصحيحة إذن هي المرآة لا الدالة**: تمثيل `DictKeysObject` في رست،
وتأكيد واحد لكل إزاحة وحجم (كما فُرض في مشروع تخطيط كائنات النص)، ثم `layoutcheck`
وقت التشغيل كخط ثانٍ، على المنصتين. بعدها تصير `find_emptySlot` (886، حلقة
الفحص عند الإدراج) و`dictKeysGeneric_lookupThreadSafe` (حلقة الفحص عند البحث)
حسابَ فهارس خالصًا يمكن نقله.

**القياس الذي يحكم**: b9_dict_lookup للبحث، وb8_dict_insert للإدراج، وb5 للاثنين،
مع المجاميع - وهي اليوم 1.18-1.35 مقابل ++C، أي أغلى ما في المنفذ.

**الخطر المعلوم**: `AlifMutex` داخل البنية يجعل التخطيط معتمدًا على المنصة، وهذا
بالضبط ما يجعل التأكيدات شرطًا لا زينة.


## القاموس: الجسر يعمل، لكن الرابط لا يحمله إلى freezemodule (2026-12-30)

جرّبت الطريق الذي طلبه main: وصول (accessors) بدل مرآة تخطيط، وحلقة الفحص
`find_emptySlot` في رست «بجوار ++C» - ++C يحسب، ورست يحسب، والفرق يُعلَن.

- الجسر نفسه سليم: `alifRustC_objects_dkMask` و`alifRustC_objects_dkIndex`
  يعطيان رست ما تحتاجه بلا كشف إزاحة حقل واحد، و`dictKeys_getIndex` و`DK_SIZE`
  ساكنتان في `DictObject.cpp`، فأُضيف لهما غلافان غير ساكنين هناك
  (`alifDict_dkIndexAt`، `alifDict_dkMask`). هذه هي القاعدة المعروفة: الجسر لا
  يصل إلى السواكن.
- **والرابط يرفض**: `DictObject.o` يدخل في `build/freezemodule` أيضًا، و`freezemodule`
  لا يحمل أرشيف حزمة objects (`OBJECTS_LIBS` على سطر ربط البرنامج وحده). فنداء
  رست من `DictObject.cpp` بلا حارس يعطي:
  `undefined reference to alifRustObjects_findEmptySlot` عند ربط freezemodule.

**فالعائق ليس الشيفرة بل البناء**: نقل أي دالة في `DictObject.cpp` يحتاج قرارًا في
البناء - إمّا إضافة أرشيف objects إلى سطر ربط freezemodule، وإمّا مفتاح
`USE_RUST_DICT` بحارسه (وهو ملف البناء، لا هذا الملف). وأي حل آخر (رمز ضعيف، أو
تعريف ماكرو في بناء خاص) يخفي المشكلة بدل أن يحلها.

**الحالة**: أُعيد كل شيء، والبناء طابق بايتًا ببايت ما قبله (dfa1124b). الجدول
السابق (المرآة أولًا) لا يزال غير صحيح أيضًا: الطريق الصحيح هو وصول + مفتاح بناء،
والقرار عند من يملك `Makefile.in`.


## القاموس بالوصول لا بالمرآة: مقيس، والوصول أغلى (2026-12-30)

نُفِّذ الطريق الذي طلبه main: حلقة الفحص `findEmptySlot` في رست، تقرأ قناع الجدول
وفتحةً بمُعرِّفها من جسرين، بلا كشف تخطيط `DictKeysObject`.

**إثبات الحياة**: الإبطال (ترجع 0 دائمًا، بعلامة في نفس البناء) أسقط الإقلاع
نفسه: `Fatal Alif error: alifCore_builtinsInit`. فالمسار على مسار حرج، لا زاوية.

**القياس** (الملف المشحون، مقابل ثنائي الشجرة نفسها قبل العمل، dfa1124b، ثلاث
جولات متبادلة، الوسيط):

| program | نسبة الجديد/القديم |
|---|---|
| b8_dict_insert | 1.084 |
| b9_dict_lookup | 1.036 |
| b5_hash | 1.046 |
| b10_dict_func | 1.004 |
| b1_nested (لا قاموس فيه) | 1.099 |
| b2_sort | 1.049 |
| b11_attr | 1.119 |
| **المجموع** | **1.052** |

**القراءة**: عبوران لكل خطوة فحص أغلى من حلقة ++C المضمَّنة. وb1_nested - ولا قاموس
فيه - تحرّك 9.9%، فالجزء الأكبر من الـ5.2% تخطيط لا حساب، كما في محاولة الجسور
الستة. لا يفصل الرقمان هنا بين الأثرين، وهذا مقصود أن يُقال.

**القرار**: أُعيد الطريق كله (DictObject.cpp وحزمة objects)، وبقي من العمل مفتاح
`USE_RUST_DICT` في Makefile.in (افتراضه 0) مع `DICT_LIBS` على سطر ربط freezemodule -
وهو أساس جاهز للخطوة التالية. والبناء بعد الإعادة أعطى `ed5ab7c6` لا `dfa1124b`:
الشيفرة نفسها والأعلام نفسها، والفرق في البناء لا في الشجرة، ولم يُبحَث فيه.

**الخطوة التالية صارت مسنودة بالقياس**: المرآة. الوصول جرّبناه وسعّره، والمرآة صارت
مُبرَّرة برقم لا بمبدأ - بشرط تأكيد لكل إزاحة، والانتباه إلى `AlifMutex` داخل
`DictKeysObject` لأنه يجعل التخطيط معتمدًا على المنصة.


## «البصمة نفسها» ليست دليلًا إلا على شجرة مستقرّة (2026-12-30)

الاختبار الذي طلبه main، مقيسًا على هذه الشجرة:

- بناءان متتاليان بلا أي تعديل بينهما: `8cd95331` ثم `8cd95331` - متطابقان.
- لكن البناء **الأول بعد إعادة** (git checkout لعشرات الملفات + تعديل Makefile.in +
  `./configure`) أعطى `ed5ab7c6`، والبناء التالي بلا تعديل أعطى `8cd95331`.

**السبب** هو الدورة المجمَّدة نفسها: `make release` يربط الثنائي **ثم** يشغّل
`freezemodule` ثلاث مرات فيعيد توليد `Importlib._bootstrap.h` و
`Importlib._bootstrap_external.h` (وهما مولَّدان وغير متتبَّعين). فالبناء الذي يأتي
بعد تغيير يربط كائنات صُرفت من الرأس **السابق**، والبناء التالي يصرفها من الجديد -
فالثنائيان يختلفان بلا أن يتغيّر مصدر واحد. وهذا هو المنشور في AGENTS: «تغييرٌ يصل
إلى الثنائي بعد بناء واحد».

**الأثر على كل دليل في هذه الليلة**: عبارات مثل «أعدت البناء فطابق بايتًا ببايت»
صحيحة فقط إذا كانت الشجرة مستقرّة (أي أن بناءين متتاليين يتفقان). بعد إعادة أو
تعديل، البناء الواحد قد يقيس الرأس القديم. **فالدليل الصحيح على إعادة نظيفة هو
بوابة، أو بناءان متتاليان يتفقان** - لا بصمة واحدة.

## حارس الجوار في `DictObject.cpp` مطفأ افتراضيًا (2026-12-30)

كان نداء `alifRustObjects_findEmptySlot` في `find_emptySlot` **غير محروس**: يكلّف
نداءً ومقارنة على كل إدراج في المشحون، ويستدعي رمزًا من رست قد لا يكون في الثنائي.
صار خلف `ALIF_RUST_DICT_ALONGSIDE` (يُشغَّل بـ `-DALIF_RUST_DICT_ALONGSIDE`)،
والإعلان معه.

البوابة بعد التغيير: 839 برنامجًا، 0 فشل جديد (أربعة إخفاقات كلها شرائح استيراد
دائري تنقسم بين الشرائح وتنجح في الشجرة)، و«التوكيدات السلبية نظيفة».
والانهيار الوحيد الجديد في العدّ (`210_dict_comprehension`, rc=134) قديم: الثنائي
قبل الحارس يفعل الشيء نفسه، والمرجع ++C ينهار فيه أيضًا (rc=139) وهو مدرج في
`known_crashes.txt`.

## سجل: منقول لكن غير قابل للوصول - لا يُحسب تغطية (2026-12-30)

| البند | الحالة | الدليل |
|---|---|---|
| `format_floatInternal` (++C) | **حيّ في بناء ++C، لا في المشحون** | حيّ: المرجع ينسّق `م"{3.14159:.2}"`. وغير مشحون لأن `ALIF_RUST_RUNTIME` يفوّض إلى رست. الجسر المحذوف كان ميتًا فعلًا (لا مستدعٍ في رست)، لكن الجسم ليس ميتًا |
| `alifRustFormat_formatFloatInternal` (رست) | **حيّ - تصحيح 2026-12-30** | القوالب `م"{...}"` تبلغ أنواع العائم: `م"{3.14159:.2}"` ← 3.14، و`م"{0.25:%}"` ← 25.000000%، مطابقة في الثنائيين |
| جسر `alifRustC_fmtFloatInternalFromObj` | **حُذف** | لا مستدعٍ في رست (إعلان فقط)، ولا إصابة لعلامته |

**قاعدة**: كود عائم منقول لا يُحسب تغطية حتى يُثبت أن برنامجًا يبلغه. هذا الكود
**موروث ميت**، ليس انحدارًا في المنقول - السلوك مطابق للمرجع.

**لماذا بقي جسم `format_floatInternal` في ++C**: بناء `USE_RUST_RUNTIME=0` (بناء
المقارنة المدعوم صراحةً في Makefile) يصرّف `FormatterUStr.cpp` بلا الماكرو ويستدعي
الجسم من موضعين (1303 و1436). حذفه يعني تفكيك مسار التنسيق غير الرست، وهو كود
المقارنة لا كود المنقول. حُذف الجسر وحده، وتحقّقتُ أن التصرّف بلا الماكرو نظيف:
`c++ -fsyntax-only` بلا `-DALIF_RUST_RUNTIME` → 0 أخطاء.

## مرآة `DictKeysObject`: التوكيدات أولًا، والقياس من ++C نفسه (2026-12-30)

المرآة في `rust-port/objects/src/lib.rs` بتخطيط `#[repr(C)]`، والتوكيد ليس تخمينًا:
`alifRustC_objects_dkOffsets` في `DictObject.cpp` يكتب إزاحات `offsetof` لكل حقل
و`sizeof`، و`alifRustObjects_checkDictLayout` يقارنها بـ`offset_of!` حقلًا بحقل،
ويُجهض عند أي فرق. يُنادى مرة واحدة عند أول إنشاء مفاتيح (`new_keysObject`).

القياس الفعلي على هذه المنصّة: `cpp=[0,8,9,10,11,12,16,24,32,40]`.

**PLATFORM-DIVERGENT**: `mutex` بايت واحد اليوم (‏`class AlifMutex { uint8_t bits; }`)،
فـ`version` عند 12 وما بعده متصل به. لا يُفترض رقمها: تُقاس. الإجهاض عند الفرق
مقصود - قراءة حقل في إزاحة خاطئة أسوأ من التوقف.

**إثبات أن التوكيد يعمل (تشويه في نفس البناء)**: غيّرت `mutex` في رست إلى `u16`
وحده. النتيجة أثناء البناء نفسه:
`cpp=[0,8,9,10,11,12,16,24,32,40] rust=[0,8,9,10,12,16,24,32,40,48]`
`[DICT-LAYOUT] mutex cpp=11 rust=12` ثم `Aborted`. ثم أُعيد الحقل إلى `u8`.
الدرس: التوكيد يكشف بايتًا واحدًا، لا الحقول كلها دفعة.

**البوابة بعد المرآة**: 839 برنامجًا، 0 فشل جديد (أربعة إخفاقات استيراد دائري).
الثنائي `64a57e9c`.

## `find_emptySlot` منقول: رست تقرأ المرآة، والجسران حُذفا (2026-12-30)

`find_emptySlot` في ++C صار تحت `ALIF_RUST_RUNTIME` نداءً إلى
`alifRustObjects_findEmptySlot`، والمسار القديم باقٍ في `#else` لبناء المقارنة.
ورست تقرأ `log2Size` و`indices` من مرآتها مباشرة - بلا جسرين:
`alifRustC_objects_dkMask` و`alifRustC_objects_dkIndex` حُذفا مع مساعدَي ++C
(`alifDict_dkMask`, `alifDict_dkIndexAt`) لأنهما لم يبقَ لهما مستدعٍ.

عرض الفتحة يتبع `log2Size` كما في `dictKeys_getIndex`: 8/16/32/64 بتًا، والقاعدة
مؤشّر `indices` (الجداول تمتد بعد البنية في نفس التخصيص).

البوابة: 839 برنامجًا، 0 فشل جديد (أربعة إخفاقات استيراد دائري). الثنائي `40f61cca`.

### قياس بعد نقل `find_emptySlot` (المشحون: build-release.sh، 5 جولات)

| البرنامج | الجديد | المرجع | النسبة |
|---|---|---|---|
| b1_nested | 1034 | 1113 | 0.929 |
| b2_sort | 1617 | 2028 | 0.797 |
| b3_queens | 1165 | 1016 | 1.147 |
| b4_graph | 1267 | 1058 | 1.198 |
| b5_hash | 1398 | 1178 | 1.186 |
| b6_matmul | 1143 | 1320 | 0.866 |
| b11_attr | 223 | 197 | 1.130 |
| **TOTAL** | **7846** | **7911** | **0.992** |

انتشار 0.974-1.006. الثنائي `40f61cca`، والمرجع `alif_cpp` md5
`164af019a7da7f60fb72d0c2d63d8c30`. خمس جولات لا عشر، فالمدى أوسع من الجدول
السابق (0.970-0.998) - الرقم داخل المدى، أي أن نقل القاموس لم يكلّف شيئًا ظاهرًا.

### نقل `find_emptySlot` لم يكلّف: مقارنة قبل/بعد لا مقابل المرجع (2026-12-30)

الفرق بين «مقابل المرجع» و«قبل/بعد» هو كل الفرق هنا:

| البرنامج | بعد النقل | قبل النقل | النسبة |
|---|---|---|---|
| b8_dict_insert | 544 | 561 | 0.970 |
| b9_dict_lookup | 798 | 803 | 0.993 |
| b10_dict_func | 1004 | 999 | 1.005 |
| b5_hash | 1386 | 1405 | 0.987 |
| b1_nested | 1012 | 1019 | 0.993 |
| **TOTAL** | **4744** | **4787** | **0.991** |

مقابل المرجع تظهر b8 ‏1.165 وb9 ‏1.217، لكن **قبل النقل نفسهما كانا كذلك**:
الفجوة أمام ++C قديمة وليست من هذا النقل. النقل نفسه أسرع قليلًا (0.991).

**بيانات التكرار**: بناء الشجرة عند `0156a045` أعاد `64a57e9c` بالضبط، مطابقًا
لبناء سابق لها في جلسة أخرى - دليل إضافي أن البصمة تتكرر حين تستقر الشجرة.

## `dictKeys_setIndex` منقول إلى رست عبر المرآة (2026-12-30)

`dictKeys_setIndex` في ++C صار تحت `ALIF_RUST_RUNTIME` نداءً إلى
`alifRustObjects_dkSetIndex`، والمسار ++C باقٍ في `#else`. الكتابة من رست بمخزن
ذرّي مرتخٍ (`AtomicI8/16/32/64`) كما في `STORE_INDEX`، والعرض يتبع `log2Size`.
المحاذاة مضمونة: `indices` عند إزاحة 8، ومضاعفات 1/2/4/8 تُبقيها محاذاة.

**إثبات الحساسية (تشويه في نفس البناء)**: أضفت `i + 1` في رست وحده. النتيجة:
البناء نفسه فشل عند التجميد - `Fatal Alif error: alifSys_create: failed to create
a module object`، `freeze failed: GetPath`. أي أن مسار الكتابة حامل للحمل: خطأ
بفتحة واحدة يمنع المفسّر من بناء وحداته المجمّدة. ثم أُزيل التشويه.

**البوابة**: 839 برنامجًا، 0 فشل جديد (أربعة إخفاقات استيراد دائري).

### قبل/بعد (لا مقابل المرجع)

| البرنامج | بعد | قبل | النسبة |
|---|---|---|---|
| b8_dict_insert | 525 | 551 | 0.953 |
| b9_dict_lookup | 805 | 794 | 1.014 |
| b10_dict_func | 993 | 1002 | 0.991 |
| b5_hash | 1381 | 1384 | 0.998 |
| b1_nested | 957 | 1014 | 0.944 |
| **TOTAL** | **4662** | **4745** | **0.982** |

### فخّ بناء يستحق التسجيل
البناء الذي فشل في التشويه تَرَك `build/freezemodule` مبنيًا من الشيفرة المشوَّهة،
ففشل البناء التالي **بعد إزالة التشويه** بالخطأ نفسه، بينما `build/alif` كان
سليمًا (اختبار القاموس يمرّ). الحل: `rm -f build/freezemodule` وإعادة البناء.
الدرس: فشل بناء قد يترك أداة بناء قديمة تُفشل البناء التالي لسبب لا علاقة له
بالمصدر - افحص الثنائي نفسه قبل أن تظنّ أن الإصلاح لم ينجح.

## `dictKeys_getIndex` منقول إلى رست عبر المرآة (2026-12-30)

`dictKeys_getIndex` في ++C صار تحت `ALIF_RUST_RUNTIME` نداءً إلى
`alifRustObjects_dkGetIndex`، والمسار ++C في `#else`. القراءة تستعمل `dk_index`
نفسها التي يستعملها `findEmptySlot`: عرض واحد يحكم القراءة والكتابة فلا ينحرفان.
ونُقلت إعلانات رموز رست إلى أعلى الملف، بعد أن أوقعت الموضعَ المتأخر أخطاء
«not declared in this scope» مرتين.

**البوابة**: 839 برنامجًا، 0 فشل جديد (أربعة إخفاقات استيراد دائري).

### قبل/بعد

| البرنامج | بعد | قبل | النسبة |
|---|---|---|---|
| b8_dict_insert | 539 | 545 | 0.988 |
| b9_dict_lookup | 809 | 804 | 1.006 |
| b10_dict_func | 999 | 993 | 1.006 |
| b5_hash | 1408 | 1383 | 1.019 |
| b1_nested | 1005 | 957 | 1.050 |
| **TOTAL** | **4761** | **4682** | **1.017** |

**قراءة الرقم بصدق**: المسار الذي يمسّه التغيير هو b9_dict_lookup = **1.006**، أي
نصف بالمئة. أما b1_nested ‏1.050 فهو برنامج لا يقوم ببحث قاموسي يُذكر - تحرّك لأن
التخطيط/القياس تحرّك، لا لأن الكود يمسّه. فـ1.017 ليست انحدارًا حقيقيًا، لكنها
ليست صفرًا أيضًا: نداء عبر اللغة في كل قراءة فتحة له ثمن صغير يتراكم. يُترك
للتحسين لاحقًا بقرار main (إتمام النقل أولًا).

## `build_indicesGeneric` منقول، وتخطيط `AlifDictKeyEntry` مؤكَّد (2026-12-30)

`build_indicesGeneric` صار تحت `ALIF_RUST_RUNTIME` نداءً إلى
`alifRustObjects_buildIndicesGeneric`، ويستعمل `dk_index`/`dk_setIndex` نفسيهما
التي يستعملها `findEmptySlot` و`getIndex` - قاعدة عرض واحدة في المواضع الثلاثة.

التوكيد توسّع: `alifRustC_objects_dkOffsets` صار يُرجع 14 قيمة، آخرها
`offsetof/sizeof` لـ`AlifDictKeyEntry` (‏`hash` أولًا)، ورست تقارنها بمرآة
`DictKeyEntry`. أي انحراف في حجم المدخل يُجهض عند أول مفاتيح، لا يقرأ هاشًا من
منتصف مؤشّر.

### قبل/بعد

| البرنامج | بعد | قبل | النسبة |
|---|---|---|---|
| b8_dict_insert | 550 | 543 | 1.014 |
| b9_dict_lookup | 809 | 814 | 0.994 |
| b10_dict_func | 987 | 991 | 0.996 |
| b5_hash | 1412 | 1400 | 1.008 |
| b1_nested | 1003 | 1008 | 0.995 |
| **TOTAL** | **4761** | **4755** | **1.001** |

**البوابة**: 839 برنامجًا، 0 فشل جديد. الثنائي `0c6a3b73`.

### قرار main على كلفة النقل (مسجَّل)
«اقبل الكلفة. نصف بالمئة على المعيار الذي يقوم بالعمل فعلًا هو ثمن نداء بدل
inline، وهو المقايضة التي يقوم بها كل نقل لدالة ساخنة.» وطلبتُ تسجيل قراءة
1.017 كما هي: b9 ‏1.006، وb1 تحرّك للتخطيط، والإجمالي ليس انحدارًا حقيقيًا
وليس صفرًا. **لا يُعاد فتح التحسين؛ إتمام النقل أولًا.**

### خطة التشويه لمسار resize (قبل لمسه)
`dict_resize` يخصّص وينسخ، فخطأ في الطول أو في حدّ النسخ **صامت** حتى يقرأ أحد
الجدول الفاسد. الخطة:
1. توكيد الطول أولًا: كل مسار نسخ يُقارن عدد المدخلات المنقولة بـ`_mp->used`
   وبـ`nentries` للجدول الجديد، وأي فرق يُجهض (لا تحذير).
2. تشويه 1: `log2NewSize + 1` في رست وحده - يجب أن يفشل التجميد أو تظهر مفاتيح
   مفقودة في اختبارات القاموس.
3. تشويه 2: نسخ `n-1` مدخلًا بدل `n` - يجب أن يفقد قاموس كبير مفتاحًا (اختبار
   `180_huge_dict` و`198_dict_rebuild` هما الحرّاس).
4. تشويه 3: إعادة ترتيب الفهرس عن المدخلات - يجب أن يفشل b9_dict_lookup.
كل تشويه في بناء كامل عبر `scripts/build-release.sh`، ثم إزالة وبناء نظيف
و**حذف `build/freezemodule`** (فخّ مسجَّل أعلاه).

### إثبات حساسية `build_indicesGeneric` (تشويه في نفس البناء)
حذف مدخل واحد من إعادة البناء (`n-1` في رست وحده) أفشل التجميد:
`خطأ_مفتاح: مدخل جدول اسماء غير صحيح` ثم `freeze failed: GetPath`. أي أن خطأ
حدّ نسخ واحد يُفسد جدول أسماء الوحدة - وهو أسوأ أنواع الخطأ لأنه صامت حتى يُقرأ.

### فخّ ثانٍ: `touch` لا يُحدّث البصمة هنا، فكارغو لا يعيد البناء
بعد إزالة التشويه فشل البناء مرتين بالخطأ نفسه، مع أن `build/alif` سليم
(‏`180_huge_dict` يمرّ). السبب: `touch` لم يغيّر وقت تعديل `lib.rs`، فكارغو
اعتبر الأرشيف حديثًا ولم يعد بناءه، فبقي **الأرشيف المشوَّه** يُربط في
`freezemodule`. الحل: إعادة كتابة الملف (لا `touch`)، ثم `rm -f
build/freezemodule`، ثم بناء - فأعاد `0c6a3b73` نفسه بالضبط.

**قاعدة**: بعد إزالة تشويه، تحقّق أن وقت تعديل المصدر **تحرّك فعلًا** وأن وقت
أرشيف كارغو تحرّك معه. وإلا فأنت تختبر التشويه وأنت تظن أنك تختبر الإصلاح.

## `build_indicesUStr` منقول (2026-12-30)

`build_indicesUStr` صار تحت `ALIF_RUST_RUNTIME` نداءً إلى
`alifRustObjects_buildIndicesUStr`. الهاش يأتي من الكائن نفسه، فبقي جسر ضيق واحد
`alifRustC_dictUStrHash` بدل نسخ تخطيط `AlifASCIIObject` كاملًا إلى رست - والجسر
يُنادى عند إعادة الحجم فقط، وهي نادرة.

التوكيد صار 17 قيمة تشمل `AlifDictUStrEntry` (مفتاح، قيمة، حجم).

### قبل/بعد

| البرنامج | بعد | قبل | النسبة |
|---|---|---|---|
| b8_dict_insert | 524 | 556 | 0.943 |
| b9_dict_lookup | 801 | 812 | 0.986 |
| b10_dict_func | 1003 | 993 | 1.010 |
| b5_hash | 1386 | 1417 | 0.978 |
| b1_nested | 1004 | 998 | 1.006 |
| **TOTAL** | **4718** | **4776** | **0.988** |

**البوابة**: 839 برنامجًا، 0 فشل جديد. الثنائي `8a2c46c0`.

## `dict_resize`: لماذا لا يُنقل الآن (تحليل قبل اللمس، 2026-12-30)

قُرئت الدالة كاملة (~150 سطرًا). ما تحتاجه لتصير رست:

| الحاجة | الطريق | الحكم |
|---|---|---|
| `new_keysObject` / `free_keysObject` | تخصيص وتحرير | جسر لكلٍّ، أو نقل المخصِّص - شريحة أكبر |
| `set_keys`, `STORE_KEYS_USABLE/NENTRIES` | حقول في `AlifDictObject` | تحتاج مرآة الكائن، لا مرآة المفاتيح |
| `LOCK_KEYS` / `UNLOCK` | `AlifMutex` | جسر ذرّي |
| `dk_entries` / `dk_uStrEntries` | حساب مؤشّر من `indices` | ممكن من المرآة (الحجم صار مؤكَّدًا) |
| `_mp->used` / `_mp->values` | حقول الكائن | تحتاج مرآة الكائن |
| أربعة مسارات نسخ | منطق | يُنقل مباشرة |

أي أن نقلها الآن يعني **ستة أو سبعة جسور حول مسار نادر** (إعادة الحجم)، وهو
بالضبط النمط الذي كلّف +5.2% في مسار الوصول وقُرّر تركه. **الترتيب الصحيح**:
مرآة `AlifDictObject` و`AlifDictValues` أولًا (بتوكيدات إزاحة مثل مرآة المفاتيح)،
ثم `dict_resize` بلا جسور تقريبًا. والنسخ نفسه بسيط؛ الصعوبة كلها في الملكية
والتخصيص، وهي لشريحة المخصِّص/العدّ المرجعي لا لشريحة الفهرس.

**الخلاصة**: مسارات الفهرس الساخنة (findEmptySlot, getIndex, setIndex,
build_indicesGeneric/UStr) منقولة ومُثبتة. `dict_resize` ينتظر مرآة الكائن.

### معطيات مرآة الكائن (جُمعت قبل الشريحة القادمة)
`AlifDictObject` في `Include/Main/DictObject.h:70`:
`ALIFOBJECT_HEAD` (يُحسب من `AlifObject`، لا يُفترض)، ثم `used` (AlifSizeT)،
`watcherTag` (uint64_t)، `keys` (مؤشّر)، `values` (مؤشّر).
`DictValues` (لا `AlifDictValues`) في `Include/Core/AlifCore_Dict.h:102`:
`capacity/size/embedded/valid` (أربعة uint8_t)، ثم `values[1]` (مرن فعليًا).

**الطريق**: توكيد إزاحات `used`/`watcherTag`/`keys`/`values` عبر `offsetof` كما
فُعل مع المفاتيح، و`ALIFOBJECT_HEAD` يُقاس لا يُنسخ. و`DictValues.values` مؤشّر
مرن: الطول الحقيقي في `capacity`، والقاعدة بعد البايتات الأربعة.

## معقود إزاحات `AlifDictObject` و`DictValues` (2026-12-30)

`alifRustC_objects_dictOffsets` يُرجع 11 قيمة، ورست تثبّتها كثوابت وتقارنها عند
أول إنشاء مفاتيح، وتُجهض عند أي فرق.

المقيس على هذه المنصّة: `cpp=[32, 40, 48, 56, 64, 0, 1, 2, 3, 8, 16]`
أي: `used` 32، `watcherTag` 40، `keys` 48، `values` 56، حجم الكائن 64؛
و`DictValues`: ‏`capacity/size/embedded/valid` عند 0/1/2/3، و`values` عند 8،
والحجم 16.

**لماذا معقود أرقام لا نسخة تخطيط**: `ALIFOBJECT_HEAD` يملكه نموذج الكائن (شريحة
أخرى)، ونسخه إلى رست يعني صيانة نسختين. تثبيت الأرقام + توكيد وقت التشغيل يعطي
نفس الحماية من الانزياح بلا نسخة ثانية.

**إثبات الحساسية**: `DICT_OFF_USED = 33` في رست وحده → أثناء البناء
`[DICT-OBJ] used cpp=32 rust=33` ثم إجهاض، وفشل البناء. ثم أُعيد إلى 32،
وحُذف `build/freezemodule`، فأعاد البناء `22f03099` نفسه بالضبط.

**البوابة**: 839 برنامجًا، 0 فشل جديد. الثنائي `22f03099`.

## منافذ نموذج الكائن الثلاثة: تشخيص ولماذا أُعيد (2026-12-30)

`check-port-symbols.sh` يقول الحقيقة: `clear_slots_port`, `type_repr_port`,
`inherit_special_port` غير حيّة في الثنائي. ثلاثة أعطال متراكبة:

1. **التعريف غير موجود**: `ALIF_RUST_TYPES` لا يظهر في `Makefile` إطلاقًا، فـ
   `types_switch.cpp` يُترجم فارغًا (5 رموز ++C). أُضيفت قاعدة كائن خاصة تحمل
   التعريف كما تحمله `UStrObject.o`، فصار الكائن 8 رموز قوية تنادي الحزمة -
   **هذا الإصلاح يعمل ومُتحقَّق على مستوى الكائن**.
2. **لا إعادة ربط**: `types_switch.o` كان في `TYPES_LIBS` لا في `TYPES_DEPS`،
   فتغيُّره لا يُعيد الربط. تغيّر الكائن والثنائي بقي كما هو في بناء كامل. بعد
   إضافته إلى `TYPES_DEPS` تحرّك الثنائي إلى `6e0ad33c`.
3. **المقدّمة الضعيفة تفوز**: مع كائن قوي وربط جديد، الرموز في الثنائي **ما زالت
   ضعيفة (W)**. إما أن `TYPES_FILTER` لا يُزيل `TypeObject.o` من `$^` (اختلاف
   بادئة مسار يكفي)، أو أن المقدّمة الضعيفة تأتي من كائن أسبق في قائمة المتطلبات.

**لم يُلتزم شيء**: أُعيد `Makefile.in`، وأُعيد `./configure`، فأعاد البناء
`22f03099` نفسه. الإصلاح يحتاج نافذة عائلة الأنواع وقراءة سطر الربط الفعلي.

**الدرس**: لا تُسكِت الفحص بحذف الأسماء الثلاثة من `ported.txt` - الفحص صادق
والادعاء هو الخطأ.

## `_alifDict_next` منقول إلى رست عبر معقود إزاحات الكائن (2026-12-30)

فحص النوع (`ALIFDICT_CHECK`) بقي في ++C، والمرور على القاموس في رست:
`alifRustObjects_dictNext`. يقرأ `used`/`keys`/`values` من معقود الإزاحات
(32/48/56)، والمدخلات من قاعدة `indices + (1 << log2IndexBytes)`، والقاموس
المشطور عبر مصفوفة ترتيب الإدراج بعد `capacity` مؤشّرًا.

**البوابة**: 839 برنامجًا، 0 فشل جديد. الثنائي `791159e6`.

### قبل/بعد - والقراءة الصادقة

| البرنامج | بعد | قبل | النسبة |
|---|---|---|---|
| b8_dict_insert | 370 | 370 | 1.002 |
| b9_dict_lookup | 591 | 566 | 1.044 |
| b10_dict_func | 697 | 699 | 0.998 |
| b5_hash | 1041 | 1017 | 1.024 |
| b1_nested | 701 | 662 | 1.059 |
| **TOTAL** | **3400** | **3313** | **1.026** |

جولتان متتاليتان أعطتا 1.026 نفسها، فليست ضوضاء قياس عابرة. **لكن** b1_nested
حلقات حسابية محضة بلا أي قاموس (قُرئ الملف: `مدى` وضرب وجمع فقط)، وb9 البحث لا
يمرّ بـ`_alifDict_next`. فتحرّكهما 5.5% و4.4% لا يُنسَب إلى التغيير: هذا أثر
تخطيط/محاذاة في الثنائي الجديد. المسار الذي يمسّه التغيير فعلًا هو b10 (0.998)
وb8 (1.002) - أي لا كلفة ظاهرة.

**الخلاصة**: النقل يبقى؛ والرقم لا يُقرأ ككلفة ولا كمكسب. هذا هو الفرق بين قياس
صادق وقياس يبدو صادقًا.

### إثبات حساسية `_alifDict_next` - وثغرة تغطية في المجموعة

التشويه: حذف حلقة تخطّي الفتحات الفارغة في فرع `AlifDictKeyEntry` (المفاتيح غير
النصية) فقط.

- **المجموعة كلها (839 برنامجًا) لم تسقط**: 0 فشل جديد. أي أن المجموعة **لا تغطي**
  قاموسًا بمفاتيح غير نصية بعد حذف مفتاح منه.
- برنامج صغير كتبته للحظة (`{1:"أ", 2:"ب", 3:"ج", 4:"د"}` ثم `احذف د[2]` ثم
  المرور عليه) **انهار (segfault rc=139)** على الثنائي المشوَّه، وطبع الصحيح على
  السليم.

**الخلاصة**: مسار تخطّي الفتحات الفارغة حامل للحمل (انهيار، لا خطأ صامت)، لكن
المجموعة لا تبلغه. يحتاج الأمر اختبارًا دائمًا في corpus: قاموس بمفاتيح غير
نصية + حذف + مرور. (ملف الاختبارات ملك مسار corpus، فلا يُضاف من هنا.)

بعد الإزالة: أُعيدت كتابة الملف، حُذف `build/freezemodule`، وأعاد البناء
`791159e6` نفسه.

### فرع القاموس المشطور في `_alifDict_next`: تشويه لم يُثبت شيئًا (مسجَّل بصدق)

التشويه: تجاهل مصفوفة ترتيب الإدراج (`index = i`) في الفرع المشطور.
النتيجة: **839 برنامجًا تمر، وb11_attr يعمل**. لكن هذا **لا يُثبت أن الفرع ميت**:
حين لا يُحذف مفتاح، ترتيب الإدراج يساوي الفهرس، فالتشويه لا يغيّر سلوكًا. أي أن
التشويه كان **بلا أثر**، لا أن المسار غير حامل للحمل.

ما يلزم لإثباته: قاموس مشطور فيه حذف - أي كائن حُذف أحد حقوله ثم `متغيرات()`
عليه. لم أُوفَّق في بناء مثاله في هذه النافذة (محاولتي لصنف بلا `__بداية__`
ترجع None فشلت في الثنائين معًا، فلا تُميّز شيئًا). يبقى هذا الفرع **غير
مُثبت بالتشويه**، ويُقال كذلك بدل أن يُدَّعى.

بعد الإزالة: أُعيدت الكتابة، حُذف `build/freezemodule`، وعاد البناء `791159e6`.

### فرع القاموس المشطور: غير مُثبت، وغير مُختبَر، وغير قابل للوصول من اللغة

ثلاث نتائج متتالية، وكلها تُقال كما هي:

1. **تشويه `index = i` بلا أثر**: حين لا يُحذف مفتاح، ترتيب الإدراج = الفهرس،
   فالتشويه يقارن شيئين متساويين لا يختبر وجود شيء.
2. **تشويه `return 0` في الفرع المشطور كله**: 839 برنامجًا تمر، 0 فشل. أي أن
   الفرع **لا يُنفَّذ من أي برنامج في الشجرة**.
3. **لا مدخل لغوي**: `متغيرات` (vars) غير معرّفة في اللغة
   (`خطأ_اسم: الاسم 'متغيرات' غير معرف`)، و`احذف ش.عمر` يصطدم بـ
   `DELETE_ATTR` (opcode 59) غير المنقول في eval. فلا طريقة من برنامج ألف
   لبناء قاموس مشطور فيه حذف ثم المرور عليه.

**الحكم**: الفرع المشطور في `_alifDict_next` **كود غير قابل للوصول اليوم**. نُقل
لأن الدالة كاملة، لكنه لا يُحسب تغطية ولا يُدَّعى أنه مُثبت. إن صار للكائنات
قاموس مشطور قابل للمرور لاحقًا، فهذا الفرع يحتاج اختبارًا وتشويهًا من جديد.

**للإبلاغ**: `DELETE_ATTR` غير منقول في eval - عمل مسار eval لا هذا المسار.

## فحص تفاضلي دائم للقاموس: `rust-port/checks/dict-stress.sh` (2026-12-30)

`bash rust-port/checks/dict-stress.sh linuxBuild/build/alif linuxBuild/build/alif_cpp`
يشغّل `checks/dict_stress.alif` على الثنائيين ويقارن المخرَج **والرمز**، ويفشل عند
أي فرق. البرنامج يغطي: نمو إلى 3000 مفتاح، حذف 1000، إعادة إدراج، مرور وجمع،
مفاتيح نصية، مفاتيح مختلطة (أعداد + نصوص) مع حذف، قاموس داخل قاموس مع حذف،
و**قاموس صغير بمفاتيح أعداد فقط مع حذف ثم مرور** - الحالة التي تبلغ فرع
`AlifDictKeyEntry` بفتحة فارغة.

**إثبات أن الفحص يرى الفرق**: على ثنائي مشوَّه (بلا تخطّي الفتحات الفارغة) أعطى
`DIFF: exit rust=139 ref=0` - انهيار مقابل نجاح - وأعاد 1. وعلى السليم:
`identical (exit 0, 23 lines)`.

**درس**: أول نسخة من الفحص لم تكشف التشويه. الحالة التي تكشفه ليست «قاموس كبير
بمفاتيح أعداد» بل **قاموس صغير حرفي** بمفاتيح أعداد ثم حذف: القاموس الكبير
المبنى بالإسناد لم يُظهر الفرق. فحص بلا حالة تُسقطه ليس فحصًا.

### تصحيح شكل الحالة في ثغرة التغطية
الثغرة تُثبتها **قاموس حرفي بأربعة مفاتيح أعداد وحذف مفتاح واحد**، لا قاموس كبير
بمفاتيح أعداد مبنى بالإسناد (ذلك لم يُظهر الفرق). سُجّل في AGENTS.md مع قاعدة
«الفحص يُثبت فشله» كي لا يُعاد اشتقاق الثغرة من الحالة الكبيرة فيظنّها أحدهم مغلقة.

### قيود لغة وُوجهت أثناء الفحص (مطابقة في الثنائيين، ليست من النقل)
- `قاموس(قاموس)` → `خطأ_نظام: <صنف 'فهرس'> قام بالإرجاع بدون ضبط خطأ`.
- `طول(د.مفاتيح())` → `ليس للكائن من النوع 'مفاتيح_فهرس' طول`.
- `د.انسخ()` غير موجودة؛ `متغيرات()` غير معرّفة.
كلها في المرجع ++C كذلك، فهي قيود اللغة الحالية لا انحدارات من المنقول.

## `dict_resize`: القطعة ++C الأخيرة في العائلة - موثَّقة لا منسيّة (2026-12-30)

بقيت `dict_resize` وحدها ++C في عائلة القاموس. تعتمد على `new_keysObject` و
`free_keysObject`، أي على شريحة **المخصِّص/العدّ المرجعي** التي يملكها مسار نموذج
الكائن. لا تُنقل من هنا: وجود مسارين في المخصِّص في وقت واحد هو أصل مشكلة تبعيات
الرؤوس.

**ما يجب أن يبقى كما هو عند نقلها**: `rust-port/checks/dict-stress.sh` على المرجع -
30 سطرًا متطابقة تغطي ست دورات نمو/حذف وخمسين ألف مفتاح مع حذف كل سابع. أي نقل
يغيّر سطرًا واحدًا منها فقد غيّر السلوك.

## عودة المسار إلى التنسيق وUStrObject
بقرار main: شريحة المخصِّص لنموذج الكائن، وهذا المسار يعود إلى التنسيق وUStrObject.

## `_alifUStrWriter_finish` منقول إلى رست (2026-12-30)

كان مؤجَّلًا بالاسم لأنه يحتاج `resize_compact` و`uStr_result` و`uStr_getEmpty`
وطول النص. الحل: أربعة جسور في `UStrObject.cpp` نفسه (الدوال ساكنة هناك، فالمغلِّف
يجب أن يكون في الملف)، ورست تُنجز الحالات كلها: موضع صفر ← نص فارغ مع تحرير
المخزن؛ قراءة فقط ← المخزن كما هو؛ نص أطول من الموضع ← `resize_compact`؛ ثم
`uStr_result`. المخزن والموضع والقراءة-فقط تُقرأ من إزاحات ++C التي يتحقق منها
الكاتب قبل أول استعمال.

**البوابة**: 839 برنامجًا، 0 فشل جديد. وفحص القاموس التفاضلي: 30 سطرًا متطابقة.

### قبل/بعد

| البرنامج | بعد | قبل | النسبة |
|---|---|---|---|
| b8_dict_insert | 380 | 375 | 1.015 |
| b9_dict_lookup | 608 | 594 | 1.023 |
| b10_dict_func | 719 | 705 | 1.020 |
| b5_hash | 1039 | 1015 | 1.023 |
| b1_nested | 704 | 707 | 0.996 |
| **TOTAL** | **3450** | **3395** | **1.016** |

الكاناري (b1_nested، بلا نصوص) **لم يتحرك (0.996)**، فهذه المرة الحركة في
البرامج التي تبني نصوصًا: نداء واحد إضافي لكل عملية إنهاء كاتب. الكلفة صغيرة
وحقيقية (~1.6%)، ولا تُسمّى ضوضاء.

## `alifUStrWriter_create` منقول (2026-12-30)

جسران فقط: `alifRustC_ustrDataAlloc` و`alifRustC_ustrWriterBadLength` (ورسالة
الطول السالب في ++C لأنها تحتاج كائن الاستثناء)، مع `Discard` لمسار الفشل.
رست تُصفّر البنية، وتضع `minChar = 127`، وتحضّر، ثم `overAllocate = 1`.

**البوابة**: 839 برنامجًا، 0 فشل جديد، وفحص القاموس 30 سطرًا متطابقة.

قبل/بعد: TOTAL 1.002 (b8 1.000، b9 1.000، b5 1.000، b10 1.007، b1 1.001) -
أي بلا كلفة قابلة للقياس، بخلاف `finish` التي كلّفت 1.016.

### تقليم `finish`: قراءة الطول من الحقل، وطيّ `uStr_result` في الحالة الشائعة

بدل عبور جسر لقراءة الطول، تُقرأ الإزاحة مباشرة (`directLen`, متحقَّق منها في
`ensure_layout`)، و`uStr_result` لا تُنادى إلا لطول 0 أو 1 لأنها تعيد النص نفسه
لطول > 1. فالمسار الشائع لا يعبر الجسر إلا عند الحاجة إلى قصّ.

**القياس**: قبل التقليم `29d7a1fe` ← بعده `59a197c7`: TOTAL **1.004**
(b8 1.009، b9 0.996، b10 1.028، b5 0.990، b1 1.005). أي أن التقليم **لم يسترجع**
الـ1.016 المسجَّلة عند نقل `finish` - فالقراءة الصحيحة أن ذلك الرقم كان أغلبه
تخطيطًا لا عبورًا، ويجب أن يُقرأ مع تحفّظ الكاناري لا كمكسب أو خسارة مؤكدة.

**سبب الكلفة، بسطر واحد كما طُلب**: `finish` يعبر الجسر لأن `uStr_result` تقوم
بطيّ النص الفارغ وحرف لاتيني واحد مع decref، و`resize_compact` تخصّص وتنسخ - وأي
منهما في رست يعني ملكية تخصيص كائن النص، أي شريحة المخصِّص. هذا الدين يُسدَّد حين
تصل شريحة المخصِّص في مسار نموذج الكائن.

## خريطة ما بقي في مسار التنسيق، ومن يعوقه (2026-12-30)

قُرئت الدوال الباقية وصُنّفت بحسب ما تحتاجه، لا بحجمها:

| الدالة | ما تحتاجه | الحكم |
|---|---|---|
| `alifUStrWriter_prepareInternal` | `alifUStr_new`, `alifUStr_new`, `_alifUStr_fastCopyCharacters`, `ALIF_DECREF` | **مقيَّدة بالمخصِّص**: تُنشئ كائنات نص وتنسخ وتحرّر |
| `alifUStrWriter_update` | قراءة حقول المخزن فقط | قابلة للنقل، لكنها تُنادى من prepare وهي ++C فلا مكسب قبل نقلها |
| `fill_padding` | `_alifUStr_fastFill` (جسر واحد) + `writer->pos` | **قابلة للنقل الآن** |
| `format_longInternal` وأخواتها | دوال الكاتب (كلها رست الآن) | **قابلة للنقل** |
| مسار العائم | لا شيء - غير قابل للوصول | موثَّق: لا يُنقل |

**الخلاصة**: ما بقي في هذا المسار قسمان: ما يُنقل الآن (الحشو والتنسيق الرقمي،
لأنها تكتب عبر الكاتب الذي صار رست)، وما هو مقيَّد بشريحة المخصِّص (prepare
وما يتبعه). لا يُخلط القسمان في شريحة واحدة.

### تطبيع مخرَج الفحص التفاضلي (بناءً على ملاحظة مسار corpus)
كان `dict-stress.sh` يقارن المخرَج الخام، فأول أثر تتبّع يحمل عنوانًا كان سيُنتج
«فرقًا» غير موجود. صار يطبّع كالبوابة: مسار الشجرة ← `<repo>`، وكل `0x` ست عشري
بطول 6+ ← `<addr>`.

**إثبات أن التطبيع لا يخفي فرقًا حقيقيًا**: ملفان يختلفان في العنوان فقط →
متطابقان بعد التطبيع؛ وملفان يختلفان في كلمة → الفرق ظاهر. فالتطبيع يزيل الضجيج
لا الإشارة.

## `fill_padding` منقول، وخريطة الدين بعمودين مرتبين (2026-12-30)

`fill_padding` في رست: المواضع والعدّ في رست، والكتابة عبر جسر واحد
`alifRustC_ustrFastFill`. البوابة: 839 برنامجًا، 0 فشل جديد، وفحص القاموس 30
سطرًا متطابقة، واختبارات النسق الثلاثة مطابقة للمرجع.

### القياس - يُقرأ بقاعدة الكاناري الجديدة
TOTAL **0.973**، لكن الكاناري `b1_nested` تحرّك **0.946**، أي أكثر من الإجمالي.
فبالقاعدة: **غير قابل للقياس**، لا مكسب 2.7%. يُسجَّل كذلك.

### عمودا الدين، بترتيب شريحة المخصِّص (repr/str ← مرآة الذاكرة ← المخصِّص ← الصفات ← التحليل)

| البند | يحتاج | متى يصير قابلًا |
|---|---|---|
| `alifUStrWriter_update` | **عدّادات وحقول فقط** (لا تخصيص) | قد يصير قابلًا **قبل** المخصِّص، بعد مرآة الذاكرة |
| `alifUStrWriter_prepareInternal` | **التخصيص نفسه**: `alifUStr_new`، نسخ، `ALIF_DECREF` | بعد المخصِّص |
| قصّ `finish` (`resize_compact`) | **التخصيص نفسه**: كائن نص جديد ونسخ | بعد المخصِّص |
| `dict_resize` (عائلة القاموس) | **التخصيص نفسه**: `new_keysObject`/`free_keysObject` | بعد المخصِّص |

العمود الأول (قابل الآن): `format_longInternal` وأخواتها من المنسِّقات الرقمية -
تكتب عبر الكاتب الذي صار رست.

## حارة نموذج الكائنات: الفرع، والدفع، وعدّ البوابة (٣٠ ديسمبر)

الفرع `eval/s4-bytes`، وهو فرع هذه الحارة وحدها. في بداية كل نافذة: `git fetch` ثم
`git rebase origin/main`، لأن main يتحرك باستمرار وبوابةٌ على شجرة قديمة رواية لا قياس.
وبعد إعادة الأساس يصبح الدفع قسرًا بالضرورة، فالقاعدة:

    git push --force-with-lease origin HEAD:refs/heads/eval/s4-bytes

`--force-with-lease` مسموح على فرع أنشأته الحارة ولا يدفع إليه غيرها، ولا يُسمح على main
أبدًا ولا على فرع قد يدفع إليه أحد آخر. وإن فشل الـlease فذلك يعني أن شيئًا آخر دُفع إلى
الفرع: توقّف وأبلغ، ولا تستخدم `--force`. السبب أن الـlease هو ما يجعل القسر آمنًا:
يرفض إن تغيّر الطرف البعيد، فيصير الحادث رسالة لا فقدان عمل.

ودفعٌ يعمل يحتاج سكربت askpass، وهو أربعة أسطر: اسم المستخدم حرفي
(`x-access-token`) وكلمة السر تُقرأ من ملف الخزنة. وتفصيلان كلّفا نافذتين: الخزنة تكتب
**كلمة السر وحدها** ولا تكتب ملف اسم مستخدم، فسكربتٌ يقرأ الاثنين يفشل عند أول سطر؛
ومجلد `/home/sandbox/.vault/<item>/` لا يظهر إلا في الصندوق الذي نُفِّذ فيه
`tools vault write-file`، وبعد إعادة تشغيل الصندوق يختفي حتى تُعاد الكتابة. أعد كتابة
الملف ثم ادفع في النافذة نفسها.

## عدّ البوابة: المجموع لا الناجح

بوابة run-tests.sh تطبع الناجح وحده، والرقم الذي يُقارن يجب أن يكون المجموع:
٨٦٣ برنامجًا = ٨٥١ ناجحًا + ١١ انهيارًا معروفًا + ١ فرقًا معروفًا. فحين يُقال «البوابة
٨٥١» على شجرة وهذه الحارة، فالمقصود أن الشجرة تحمل ٨٦٣ ملف برنامج، وأن ٢٧ منها
(262-288) أضافتها هذه الحارة وليست على main. ورقم main وحده يُقاس ببناء main، لا
بالطرح: الفرق بين رقمين من شجرتين مختلفتين ليس فرقًا في النقل.

## تصحيح: useSmallBuffer يُرفع، useByteArray لا

`_alifBytesWriter_alloc` يضبط `useSmallBuffer = 1` وهذا هو المسار العادي لكل كاتب.
الفرع الذي لا يُبلَغ هو `useByteArray`: لا موضع في الشجرة يضبطه، ففروع bytearray في
الكاتب موجودة بأمانة وغير قابلة للتنفيذ اليوم. القائمة في
`benchmarks/eval/object-model-coverage-v2.md`.

## أربعة ادّعاءات خاطئة صُدّقت وتكرّرت قبل أن تُقاس

هذه ليست تفاصيل، بل ادّعاءات كُتبت في وثيقة، وتكرّرت في تقارير، ثم بطلت عند القياس. تُحفظ هنا
مجتمعة كي لا تُعاد:

| الادّعاء | القياس |
| --- | --- |
| «لا `اواذا` (elif)» | تعمل؛ ولم يكن لها برنامج واحد حتى objctl10 |
| «لا `نهاية` (finally)» | تعمل؛ برنامج حاول/خلل/نهاية يطبع سطره |
| «لا تفكيك مترابطات» | يعمل في الإسناد وفي `لكل`؛ الادّعاء جاء من مسبار صياغته خاطئة |
| «لا معاملات افتراضية ولا بالاسم» | الثلاثة تعمل، ومنها ما بعد `*` |

وأثنان منها بلغا التقرير فعلًا: «لا finally» في ٢٩ ديسمبر (ثلاث رسائل)، و«لا تفكيك» في الرسالة نفسها
من صباح ذلك اليوم. فالتصحيح مستحقّ لمن قرأها، لا مجرّد تصحيح ملف.

## سجل تصحيح وثيقة سطح اللغة (2026-12-30)

`documents/surface-gaps.md` أُعيد كتابته بالعربية في مرور واحد، والقراءات المصحَّحة استُبدلت فيه لا
أُثبتت بجانبها، كي يقرأه القارئ مرة واحدة. وسجل ما تغيّر هنا:

- «لا `اواذا`» كانت خطأ: البنية تعمل، ولم يكن لها برنامج واحد حتى objctl10.
- «لا `نهاية` (finally)» كانت خطأ: تعمل.
- «لا تفكيك مترابطات» كانت خطأ: يعمل في الإسناد وفي `لكل`.
- «لا معاملات افتراضية ولا بالاسم» كانت خطأ: الثلاثة تعمل، ومنها ما بعد `*`.
- «لا شيء في طبقة الضمنيات يرسل إلى dunder المستخدم» كانت أوسع من القياس: البناء والصفات
  والمعاملات الحسابية و`__عرض__` و`__معكوس__` و`__ثمانيات__` و`__قرب__` و`__تنسيق__` ومدير السياق
  كلها تعمل؛ الذي لا يوجد هو التكرار والفهرسة و`__abs__` و`__str__` والتزامن.
- `__نسق__` ليس بروتوكول التنسيق؛ `__تنسيق__` هو، وعيب ٣٠ عن كائن بلا `__تنسيق__`.
- `__اجمع_ع__` هو `__radd__` لا معاملًا في المكان.
- `__كل__` هو `__all__` لا بروتوكول التكرار.

المرجع في كل ذلك خريطة الأسماء في `AlifCore_GlobalString.h`، وقد صار في الوثيقة جدولًا.

## وصل وحدة posix: الترشيح والنسب

`source/Modules/PosixModule.cpp` و`rust-port/modules/posix_def.cpp` كلاهما يعرّف
`alifInit_posix`، والرابط يأخذ الأول (كائنات الشجرة قبل `MODULES_LIBS`). فحتى
إضافة `$(OBJ_DIR)/Modules/PosixModule.o` إلى `MODULES_FILTER` — نفس نمط
`TypeObject.o` — كانت نسخة رست ميتة.

الدليل قبل/بعد، بتخريب `alifRustPosix_cpuCount`:
- بلا ترشيح: `mod06_posix` يمرّ (نسخة ++C تعمل، رست ميتة).
- مع الترشيح: `mod06_posix` يتغيّر (رست هي العاملة).

وصل الترشيح كشف فرقًا في النسب: نوع `نتيجة_الحالة` كان يُعرض
`واجهة_نظام_يونكس.نتيجة_الحالة` والمرجع `نظام_التشغيل.نتيجة_الحالة`. صُحّح النص
في `posix_def.cpp`، و`objmod14_os_calls` يطابق المرجع الآن.

## العدّاد الأعمى: العناوين في جداول الدوال

عدّاد نداءات الرموز يرى `call` فقط. عائلات الوحدات تسجّل دوالها **عناوين** في
`AlifMethodDef` و`AlifModuleDefSlot`، فلا نداء لها في الثنائي أبدًا — ومع ذلك
تُنفَّذ عند كل استدعاء من البرنامج. الدليل: تخريب دالة واحدة في Random وTime
وCodecs غيّر خرج `mod02`/`mod03`/`mod04`، وهي «صفر نداء» في العدّاد.
المقاس الصحيح: نداء، أو عنوان مأخوذ في قسم بيانات.

## `merge_at` — والبرنامج الذي كُتب لإثباتها لم يثبتها

`merge_at` (33 سطرًا) صارت في رست: تقليم المقطعين بـ`gallop_right`/`gallop_left`
ثم تفويض إلى `merge_lo` أو `merge_hi`. صفر جسور.

**`objlist45_merge_at_runs` لا يثبتها، ويجب أن يُقال.** الملف يصل: سجّلت نداءً
واحدًا لـ`merge_at` عند تشغيله. لكن كل تخريب جرّبته لم يغيّر خرجه:
`k/2` (لأن k = 0)، `k-1` (لأن k = 0)، `pending[i].len_ += 1`، وحتى **إسقاط
الدمج كله** (`return 0` قبل نداء merge_lo) — بقي الخرج صحيحًا. السبب أن النداء
الوحيد يخرج من الباب المبكر `if (na == 0) return 0` بعد التقليم، فالدمج لا يحدث
أصلًا لهذا الشكل.

**ما يثبتها فعلًا:** إسقاط الدمج نفسه غيّر `objlist43_gallop_runs` (المصحَّح) و
`/workspace/objlist43_fixed_shape.alif`: الأول توقّف عن مطابقة المتوقّع، والثاني
أعطى `4096 5000 7047 2047` بدل `4096 0 2047 7047`. أي أن الدالة حيّة، والمسار
الذي يثبتها هو برنامج القفز لا برنامج أربعة المقاطع.

الدرس: برنامج كُتب لهدف («أربعة مقاطع») قد يصل إلى الدالة ويخرج منها قبل أن
يعمل شيء منها. النداء وحده ليس دليلًا؛ الذي يثبت هو تغيّر الخرج.

## `found_newRun` و`merge_forceCollapse` — ودالتان مختلفتان في الدليل

كلتاهما صارت في رست، صفر جسور، مع `powerLoop` كدالة داخلية.

`merge_forceCollapse` تُثبت بالخرج: تخريبها (`while n_ > 2` بدل `> 1`، أي إيقاف
الدمج قبل الأخير) غيّر `objlist45` و`objlist43` المصحَّح معًا.

`found_newRun` لا تُثبت بالخرج، وهذا حكم لا نقص: تخريبها (إسقاط الدمج المبكر
كله) لم يغيّر أي برنامج، لأن قرارها هو **ترتيب** الدمج لا نتيجته — `merge_forceCollapse`
تُنجز ما تبقّى في النهاية، والدمج لمقاطع متجاورة يعطي الترتيب نفسه بأي تسلسل.
فهي من صنف «عقدها الكفاءة»، والقاعدة المكتوبة في `AGENTS.md` تنطبق عليها حرفيًا:
تُوثق بالمراجعة لا بالبوابة. ما يُقاس فيها هو عدد النداءات لا الخرج.

`merge_computeMinRun` بقيت في ++C لأن `list_sortImpl` وحدها تناديها؛ تُنقل معها.

## `list_sortImpl`: ما تحتاجه قبل أن تُنقل

223 سطرًا، لكن العقبة ليست الحجم: الجسم يملك **ذاكرة كائن القائمة** نفسها
(`ALIF_SET_SIZE`, `_self->item` بمخزن ذري, `_self->allocated = -1` كعلامة,
`free_listItems`, `ALIFOBJECT_GC_IS_SHARED`). أي أن نقلها يحتاج ~12 جسرًا لحقول
القائمة، واختيار المقارن يقرأ أنواعًا (`_alifTupleType_`, `_alifLongType_`,
`_alifFloatType_`, `keyType->richCompare`, `alifLong_isCompact`, `ALIFUSTR_KIND`)
وعناوين المقارنات `unsafe_*`. نافذة كاملة، ولها رقعة جسور معروفة مسبقًا.

## list_sortImpl — النقل والحجّة

نُقل `list_sortImpl` كاملًا: الذاكرة (size، item، `allocated = -1`، `free_listItems`) تبقى في
C++، وحلقة الدمج كلها في Rust (`alifRustRun_listSortRuns`). أُضيفت ~15 واجهة `alifRustC_ls*`
(عناوين المقارنات، نوع/صنف النوع، طول/عنصر الـtuple، compact الطويل، نوع ustr، richcompare،
callOneArg، decref، merge_free_mem). `merge_compute_minrun` صار دالة Rust.

خطآن وقعا أثناء النقل وأُصلحا:
1. علم `keyed`: يجب تمرير `keys != nullptr` من C++ لا استنتاجه داخل Rust — الاشتقاق الخاطئ
   سبّب segfault في كل فرز بمفاتيح.
2. مسار العكس: `keys` إمّا مصفوفة المفاتيح أو العناصر، فالانعكاس يطبَّق على `keys` دائمًا
   وعلى `values` فقط إن لم تكن null — الخطأ سبّب segfault في `110_sort_reverse`.

**الحجّة (والحدّ الذي يجب قوله):** التخريب في `slice_advance(lo, n + 1)` (تقدّم متداخل)
يُسقط `g43new` بـsegfault بينما تبقى `109`/`110`/`objlist44`/`objlist45` سليمة. أي أن
`list_sortImpl` حيّ ومؤثّر، والدليل هو مسار القوائم الكبيرة/غير المرتّبة.

`objlist44_sort_impl_reach` **يصل** إلى الدالة (74 نداءً، مُثبت بعلامة مؤقتة) لكنه **لا
يفرّق**: تخريب حلقة الجولات لا يظهر عليه، لأن قوائمه الداخلية (مفاتيح الكلمات المفتاحية)
قصيرة ومرتّبة أصلًا فتنتج جولة واحدة، والتقدّم المتداخل لا أثر له مع جولة واحدة. إذًا:
objlist44 يُثبت الوصول لا الصحّة. من يثبت `list_sortImpl` هو `g43new`/`110`، ومَن يريد
إثباتًا عبر الكلمات المفتاحية يحتاج تخريبًا في اختيار المقارن أو ترتيب المفاتيح نفسها،
لا في حلقة الجولات.

## التلف في نسخة العمل لا في المستودع (٣٠ ديسمبر)

`git add` في نسخة العمل القديمة أخرج `pack-...pack is not a GIT packfile`، والكومِت
والدفع نجحا رغم ذلك. استنساخ نضيف (`git clone --branch io/readline`) نجح بلا أي خطأ
pack على نفس الشبكة ونفس الاعتماد، و`HEAD` هو `87c23083`. إذًا التلف محلي في كائنات
نسخة العمل، لا في المستودع البعيد: من يرى الخطأ مرة أخرى يبدأ من استنساخ جديد، ولا
يستنتج أن المستودع باظ.

## أول دالة على مرآة `AlifListObject`: `listRepeat_lockHeld`

المرآة نفسها صغيرة عن قصد: `head` بعدد بايتات ثابت (٤٠ = إزاحة `item`) ثم `item`
ثم `allocated`، والتحقق `alifRustC_listLayout` يعطي ++C ثلاثة أرقام
(`sizeof`, `offsetof(item)`, `offsetof(allocated)`) ويقارنها رست عند أول استعمال
ويُجهض عند الاختلاف. **إزاحات رأس `AlifObject` ليست في هذا التصدير**: رقمها عند
مسار نموذج الكائنات (`alifRustC_objectLayout`) ولا يُصدَّر هنا رقم ثانٍ لنفس الحقل.

الرقم الأول الذي كتبته كان خطأً (٤٨) والتحقق أمسكه قبل أي اختبار:
`تخطيط AlifListObject مختلف عند 0: ++C 56 ورست 64`. بعد التصحيح إلى ٤٠ مرّ.
هذا هو الغرض من التحقق: خطأ إزاحة واحد يُقرأ كبيانات صحيحة ويُنتج قائمة تالفة
بلا رسالة.

`listRepeat_lockHeld` (٣٨ سطرًا) منقولة كاملة: فرع العنصر الواحد (إضافة مرجع
واحدة ثم تكرار المؤشر)، وفرع المتعدد (إضافة مرجع `n` لكل عنصر ثم `alif_memoryRepeat`)،
و`ALIF_SET_SIZE` في النهاية. الذاكرة تبقى في ++C عبر `lsSizeGet/Set` و`lsNew0` و
`lsNewPrealloc` و`lsRefcntAddN` و`lsMemRepeat` — أي ٥ جسور مقابل ٣٨ سطرًا بعد أن
دُفعت المرآة، مقابل ٧ جسور لو نُقلت على طريقة الفرز.

**الدليل:** تخريب `output_size = input_size * n - 1` (قيمة لا يُنتجها البرنامج)
غيّر الخرج: `[1, 2, 3, 1, 2]` بدل ستة عناصر، و`[1, 2]` بدل ثلاثة، و`[9, 9]` بدل
ثلاثة. البرنامج: `أ = [1,2,3]; اطبع(أ * 2); اطبع(أ * 0); اطبع(أ * 1); ب=[9];
اطبع(ب * 3); ج=[]; اطبع(ج * 4)`. البوابة على الشجرة: 882 ناجح / 0 فاشل / 0 متجاوَز
/ 11 انهيار معروف، الملف الشخصي `scripts/build-release.sh`.

**مكان المرآة:** `rust-port/runtime/src/layout.rs`، وحدة واحدة لكل المرايا في
المستودع (اصطلاح واحد: ++C يصدّر `alifRustC_<lane><Struct>Layout`، رست تعرّف
`#[repr(C)]` وتقارن في `ensure_*_layout()`). أُضيف سطر `pub mod layout;` في
`lib.rs` بموافقة المالك، لأن مرآة هنا ومرآة هناك على نفس البنية أسوأ من لا مرآة.

**القاعدة المستخلصة (حادثة الإزاحة ٤٨):** الإزاحة الخاطئة لا تُنتج خطأً، تُنتج
بنية تُقرأ كأنها حقول صحيحة فتُنتج قائمة تالفة بلا رسالة. ولهذا كل مرآة تحمل
`ensure_*_layout()` يقارن أرقام ++C بأرقام رست ويُجهض عند أول اختلاف، وتُنادى في
أول سطر من أول دالة تلمس البنية — لا في تهيئة عامة. الحادثة نفسها: كتبت ٤٨،
فأجهض التشغيل الأول (`++C 56 ورست 64`) قبل أي اختبار وظيفي.

## `listAssSlice_lockHeld` — ٨٨ سطرًا مقابل ٧ جسور

أفضل نسبة حتى الآن: ١٢.٦ سطرًا لكل جسر. المنطق كله في رست، والجسور سبعة:
`lsSequenceFast`، `lsFastSize`، `lsFastItems`، `lsListResize`، `lsListClear`،
`lsDataAlloc/Free`، و`lsDecRef` الموجود أصلًا. `memcpy`/`memmove` صارا
`ptr::copy_nonoverlapping`/`ptr::copy` بلا جسر.

`goto Error` تُحاكى بحلقة تُنفَّذ مرة واحدة: `break` هي `goto`، والتنظيف بعدها
واحد. قراءة `item` تُعاد بعد كل `list_resize`، لأن المصفوفة تتحرك.

**خطآن وقعا أثناء النقل، وكلاهما كان سيُقرأ كصحّة:**
1. `ALIF_XDECREF` (آمن مع null) نقلتها `lsDecRef` وهو `ALIF_DECREF` غير الآمن.
   المسار الشائع — الحذف بـ`v = nullptr` — كان سيُلمس فيه مؤشر فارغ. أُصلح بحرس
   `is_null` في المواضع الثلاثة.
2. `offset` يأخذ `isize` لا `i64`، فسقط البناء.

**الدليل:** التخريب `d_ = n_ - norig + 1` أسقط **البناء** نفسه:
`freeze failed: GetPath`. أي أن الدالة تعمل في كل بناء (GetPath يبني قوائمه
بإسناد المقاطع)، لا في اختبار عابر. البوابة بعد الإرجاع: ٨٨٢ ناجح / ٠ فاشل /
٠ متجاوَز / ١١ انهيار معروف، الملف الشخصي `scripts/build-release.sh`.

**حدّ التغطية:** لا صياغة `أ[١:٣] = ...` في اللغة (تُرفض: «مؤشر التكرار يجب أن
يكون عدد صحيح»)، فالمجموعة لا تصل إلى هذه الدالة من برنامج ألف. الطريق الوحيد
إليها ++C: `alifList_setSlice` من `AlifEval.cpp` و`AlifObject.cpp` و`BltinModule.cpp`
و`FlowGraph.cpp`، وكلها مسار إقلاع/بناء. لذلك دليلها بناءٌ لا بوابة.

## قاعدة الـmacro: `X` ليست تفصيلة

`ALIF_XDECREF` آمنة مع `nullptr`، و`ALIF_DECREF` ليست كذلك، والفرق بينهما حرف
واحد لا يظهر في قراءة سريعة للسطر. أثناء نقل `listAssSlice_lockHeld` كتبت
`ALIF_DECREF` مكان `ALIF_XDECREF`، وكان المسار الشائع (الحذف بـ`v = nullptr`)
سيلمس مؤشرًا فارغًا؛ أمسكه البناء بانهيار تجزئة في `freeze`.

**القاعدة:** قبل نقل أي دالة، انظر إلى نسخة الـmacro في السطر الأصلي حرفًا
بحرف — `X`، و`SETREF` مقابل `NEWREF`، و`DECREF` مقابل `XDECREF`. هذا النوع من
الفرق يمشي في البوابة سنين ويسقط أول مرة يُستعمل الحدّ الأقصى.

## سالب مقفول: `أ[١:٣] = ...` غير موجودة في اللغة

جرّبتها فرُفضت: «خطأ_نوع: مؤشر التكرار يجب أن يكون عدد صحيح، وليس 'قطع'». أي أن
إسناد المقطع ليس صياغة في ألف أصلًا، لا أن البرامج لم تستعمله. النتيجة:
`listAssSlice_lockHeld` تُنقل (٨٨ سطرًا محذوفة) لكن **لا برنامج ألف يصل إليها**؛
الطريق الوحيد إليها ++C (`alifList_setSlice` من `AlifEval.cpp`, `AlifObject.cpp`,
`BltinModule.cpp`, `FlowGraph.cpp`)، وكلها مسار إقلاع وبناء. دليلها بناءٌ لا
بوابة، وهذا حدّ في اللغة لا في التغطية.

## `list_extendFast` — ٢٧ سطرًا مقابل جسرين

جسران جديدان فقط (`lsPreallocateExact`، `lsAtomicStoreNewRef`) لأن المرآة موجودة
و`lsSizeGet/Set` و`lsFastSize/Items` و`lsListResize` من الشرائح السابقة. المخزن
الذري نفسه يبقى في ++C: `alifAtomic_storePtrRelaxed(&slot, ALIF_NEWREF(o))` في
جسر واحد، لأن بروتوكول GC لا يُعاد كتابته في رست.

الطريق إليها: `_list_extend` ← `listExtend_lockHeld`، ومنها `list_inplaceConcat`
أي `أ += ب`. برنامج الاختبار:
`أ=[1,2]; ب=[3,4]; أ+=ب; اطبع(أ)` ← `[1, 2, 3, 4]`، و`ج=[9]; ج+=(5,6)` ←
`[9, 5, 6]`، و`هـ=[]; هـ+=[7,8,9]` ← `[7, 8, 9]`.

**دليلان، وكلاهما من البناء لا من البوابة:**
1. تخريب `while i < n_ - 1` (إسقاط العنصر الأخير) → انهيار تجزئة عند التشغيل.
2. تخريب `lsSizeSet(self_, n_ - 1)` في فرع القائمة الفارغة → البرنامج لا يقلع
   أصلًا: `فشل استيراد مكتبة الترميزات`، لأن `GetPath` يبني قوائمه بامتداد قوائم
   فارغة. هذا أقوى من دليل بوابة: الدالة على مسار الإقلاع.

البوابة بعد الإرجاع: ٨٨٢ ناجح / ٠ فاشل / ٠ متجاوَز / ١١ انهيار معروف.

## `ins1` — ٢٤ سطرًا بصفر جسور جديدة

المرآة و`lsSizeGet`/`lsListResize`/`lsRefcntAddN` كانت كلها موجودة، فالدالة لم
تحتج جسرًا واحدًا. الطريق إليها `ادرج` (وهو مُغطّى في `tests/conf453_surface.alif`،
بما فيه الموضع السالب والموضع الأبعد من الطول).

**الدليل على البوابة نفسها:** تخريب `where_ = n` (قصّ الموضع الأبعد) إلى
`where_ = 0` غيّر سطرًا في `conf453`:
`ادرج-بعيد: [7, 9, 3, 1, 2, 8, 4]` بدل `[9, 3, 1, 2, 8, 4, 7]`. البوابة ٨٨٢/٠/٠/١١.

## الشرائح: تعمل على هذا الفرع، وتُتحقَّق قبل الاعتماد

`run-tests.sh --shard s --shards 9` على `io/readline` يعطي أعدادًا مختلفة لكل
شريحة (١٠٠، ٩٨، ٩٨، ٩٦، ٩٨، ٩٧، ٩٨، ٩٨، ٩٩) مجموعها ٨٨٢ = مجموع التشغيل
الواحد، فالعلم فعّال هنا. على فرع آخر أعطت كل شريحة العدد الكامل، فالعلم غير
مطبَّق هناك.
**القاعدة:** شغّل شريحتين وقارن الأعداد قبل الاعتماد على التوازي؛ إن تطابقت
فالعلم لا يعمل. الزمن يختلف بين الصناديق (١٦–٣٨ ثانية هنا)، فلا يُنقل رقم زمني
من صندوق آخر.

## كيف يُكتب رقم البوابة

الرقم وحده لا يكفي: «٨٨٦ من شريحة» و«٨٨٦ من الكوربس كله» رقمان متساويان
ومعنيان مختلفان. فكل رقم بوابة يُكتب معه:
- **نسخة السكربت**: `sha256sum scripts/run-tests.sh` (اليوم `cb4ab6d045b9daa1`)، أو «الأساس».
- **التقسيم**: «تشغيل واحد كامل» أو «شريحة N من M».
- **الشجرة والملف الشخصي**: الفرع والكومِت، و`scripts/build-release.sh`.

والبوابة الكاملة تُشغَّل قبل كل دفع، لا شريحة. الشرائح للعمل السريع أثناء
التطوير فقط، وعلى هذا الفرع تعمل: أعدادها مختلفة ومجموعها يساوي التشغيل الواحد
(١٠٠+٩٨+٩٨+٩٦+٩٨+٩٧+٩٨+٩٨+٩٩ = ٨٨٢).

الأرقام الزمنية لا تُقارن بين الصناديق ولا داخل الصندوق على مدى ساعة؛ الأعداد
وحدها هي التي تُقال.

## دروس الدمج التي تخصّ أي باتش

1. **كل كتلة `extern "C"` تُقفل بقوسها الصريح** ولا تتّكل على قوس نهاية الملف
   المشترك (`bridges.cpp`). أول كتلة تُضاف بعد كتلة مفتوحة تبتلع القوس وتترك
   السابقة مفتوحة، فينهار البناء عند أول محاولة.
2. **بعد `git am` فاشل: `git commit`، وممنوع `--amend`** — `--amend` يدمج باتشين
   في كومِت واحد.
3. **قبل أي باتش**: استنساخ نضيف للأساس، `git am` عليه، بناء، بوابة. باتش لا يبني
   وحده على قاعدته ليس جاهزًا.

## `listInplaceRepeat_lockHeld` — ٢٧ سطرًا بصفر جسور جديدة

`أ *= ن`. كل ما تحتاجه موجود: `lsSizeGet`، `lsListClear`، `lsListResize`،
`lsRefcntAddN`، `lsMemRepeat`. حُرّاس الأصل محفوظة: `n == 1` و`inputSize == 0`
عائدان صفرًا، `n < 1` يفرّغ، و`inputSize > i64::MAX / n` يمنع الفائض.

**الدليل:** تخريب `output_size = input_size * n - 1` غيّر الخرج:
`[1, 2, 1, 2, 1]` بدل `[1, 2, 1, 2, 1, 2]`، و`[9, 9, 9]` بدل `[9, 9, 9, 9]`.
البوابة: ٨٨٢ ناجح / ٠ فاشل / ٠ متجاوَز / ١١ انهيار معروف — تشغيل واحد كامل،
سكربت `cb4ab6d045b9daa1`، الملف الشخصي `scripts/build-release.sh`.

## `list_sliceLockHeld` و`listConcat_lockHeld` — ٤٦ سطرًا بصفر جسور

`أ[لو:عالي]` قراءةً و`أ + ب`. كل الجسور اللازمة موجودة (`lsNew0`، `lsNewPrealloc`،
`lsSizeGet/Set`، `lsRefcntAddN`، ومرآة `item`).

**ملاحظة عن اللغة:** قراءة المقطع تعمل (`أ[0:2]` ← `[1, 2]`)، وإسناده لا (سالب
مقفول أعلاه). الفرق في المولّد لا في الدالة.

**دليلان مختلفان، وكلاهما يجب أن يُقال بحدّه:**
1. `list_sliceLockHeld`: تخريب `lsSizeSet(np, len_ - 1)` قصّر الخرج — `أ[0:2]`
   صار `[1]` و`أ[1:3]` صار `[2]`. **دليل خرج**.
2. `listConcat_lockHeld`: تخريب `size = sa` منع الإقلاع أصلًا
   (`فشل استيراد مكتبة الترميزات`). **دليل مسار إقلاع**، لا دليل خرج: البرنامج
   لم يصل إلى سطر الطباعة.

**درس صغير:** تخريب دالتين في بناء واحد أعطى «فشل الإقلاع» فقط، وهو نتيجة لا
تفرّق بين الدالتين. التخريب يجب أن يكون **دالة واحدة في كل بناء** إن أردنا
معرفة أيّهما تحرّك.

البوابة: ٨٨٢ ناجح / ٠ فاشل / ٠ متجاوَز / ١١ انهيار معروف — تشغيل واحد كامل،
سكربت `cb4ab6d045b9daa1`، الملف الشخصي `scripts/build-release.sh`.

## `reverse_slice` — ٩ أسطر بصفر جسور، ودليلها من البوابة

قلب مقطع في مكانه. تُستدعى من `list_reverse` ومن `sortSlice_reverse` (مسار
الفرز المعكوس)، فدليلها اختبار قائم: `tests/conformance/110_sort_reverse.alif`.

**الدليل:** تخريب إزاحة النهاية (حذف `hi = hi.sub(1)` من الحلقة) غيّر الخرج:
`[3, 1, 2]` بدل `[3, 2, 1]`. دليل خرج على البوابة، لا دليل بناء.

البوابة: ٨٨٢ ناجح / ٠ فاشل / ٠ متجاوَز / ١١ انهيار معروف — تشغيل واحد كامل،
سكربت `cb4ab6d045b9daa1`، الملف الشخصي `scripts/build-release.sh`.

## `listExtendIter_lockHeld` — ٧٤ سطرًا مقابل ٨ جسور

مدّ القائمة من مكرّر. الجسور: `lsGetIter`، `lsIterNextFn`، `lsLengthHint`،
`lsAtomicStoreTakeRef`، `lsAppendTakeRef`، `lsErrOccurred`،
`lsErrMatchesStopIteration`، `lsErrClear` (الثمانية مع `lsDecRef` و`lsListResize`
و`lsSizeGet/Set` و`lsPreallocateExact` الموجودة).

**خطأ تعلّمي:** `alifErr_occurred()` ترجع `AlifObject*` لا `AlifIntT` — كتبت
`return alifErr_occurred();` فرفض المترجم. الصواب `!= nullptr ? 1 : 0`. نفس عائلة
درس الـmacro: التوقيع يُقرأ لا يُخمَّن.

**الدليل:** تخريب `lsSizeSet(self_, size + 1)` إلى `size` منع الإقلاع
(`فشل استيراد مكتبة الترميزات`): كل استيراد وحدة يبني قوائمه بمدّ من مكرّر،
فالدالة على مسار الإقلاع. **دليل مسار لا دليل خرج** — وأي تخريب يصيب هذه الدالة
سيصيب الإقلاع، فلا دليل خرج ممكن لها على هذا الفرع.

## جدول نسب المجموعة الثالثة — قرار النقل

| الدالة | أسطر | جسور | سطر/جسر | القرار |
| --- | --- | --- | --- | --- |
| `listAssSlice_lockHeld` | 88 | 7 | 12.6 | نُقلت |
| `listExtendIter_lockHeld` | 74 | 8 | 9.3 | نُقلت |
| `list_extendFast` | 27 | 2 | 13.5 | نُقلت |
| `listRepeat_lockHeld` | 38 | 5 | 7.6 | نُقلت |
| `listInplaceRepeat_lockHeld` | 27 | 0 | — | نُقلت |
| `ins1` | 24 | 0 | — | نُقلت |
| `list_sliceLockHeld` | 17 | 0 | — | نُقلت |
| `listConcat_lockHeld` | 29 | 0 | — | نُقلت |
| `reverse_slice` | 9 | 0 | — | نُقلت |
| `list_reprImpl` | 40 | 7 | 5.7 | تُترك: غلاف حول كاتب UStr |
| `list_clearImpl` | 14 | 3 | 4.7 | تُترك: بروتوكول تحرير وGC |
| `list_resize` | 42 | — | <4 | تُترك: إدارة ذاكرة صرفة |
| `list_popImpl` | 43 | — | — | **كود ميت**: لا نداء لها في المستودع كله |

**العتبة الحاكمة:** ٨ أسطر لكل جسر. فوقها نقل، تحتها غلاف يتقنّع في شكل تقدّم.
والحجم ليس حاكمًا: `listAssSlice` (٨٨ سطرًا) نُقلت، و`list_reprImpl` (٤٠) تُركت.

## سالب مقفول: `list_popImpl` كود ميت

`grep` على المستودع كله: التعريف فقط في `ListObject.cpp:1141`، وصفر نداءات. لا
برنامج يصل إليها ولا مسار إقلاع. تُترك كما هي، ولا تُنقل، ولا تُحسب في الرصيد.

## درس الـtimeout الداخلي

نداء جمع بناءً (`timeout 95`) وبوابة (`timeout 100`) فبلغ حد النداء ١٢٠ ثانية
وقُتل. القتل لا يُلغي الخطوة فقط: **يرجّع الصندوق إلى حالة محفوظة سابقة** —
الشجرة، ومجلد البناء، و`/tmp`. العلامة: «Your sandbox started again from its
saved files».

القاعدة: **`timeout` داخلي أقصر من حد النداء، وخطوة طويلة واحدة في النداء.**
البناء وحده، والبوابة وحدها. وأن أي بناء أو بوابة تتجاوز ٩٠ ثانية تُقسَّم.

## حساب النسبة: جسور الشريحة لا جسور البنية التحتية

النسبة (سطر/جسر) تُحسب على **الجسور الخاصة بالشريحة** وحدها. الجسور المشتركة
(كاتب UStr، `reprEnter`/`reprLeave`، `uStr_fromString`/`subString`/`length`،
`alloc`/`track`/`type`) يدفعها أول من يحتاجها، ومن بعده يمشي من الباب المفتوح.
فالحكم على العائلة لا على الدالة، والدالة التي تبدو ٥.٧ قد تصير ٤٠ بعد أن يدفع
غيرها تمن الباب.

**جرد البنية التحتية في هذه الشجرة (بالفحص لا بالتقدير):**

| الجسر | موجود؟ | أين |
| --- | --- | --- |
| `alifRustC_ustrWriterDiscard` | نعم | `UStrObject.cpp:6046` |
| `alifRustC_ustrWriterBadLength` | نعم | `UStrObject.cpp:6041` |
| `alifRustC_fmtWriter*` (٦ واجهات فورمة) | نعم | `FormatterUStr.cpp` — تخص الفورمة لا كاتب UStr |
| `alifUStrWriter_create` / `writeChar` / `writeRepr` / `finish` | **لا** | غير موجودة على أي فرع مرئي |
| `reprEnter` / `reprLeave` | **لا** | غير موجودة |
| `uStr_fromString` / `subString` / `length` | **لا** | غير موجودة |

فمن حسب `list_reprImpl` اليوم: ٤٠ سطرًا مقابل ٧ جسور جديدة (٥.٠). ومن يراها ٤٠
سطرًا/جسر واحد فذلك بعد دمج شريحة `tuple_repr`/`set_repr` التي لم تُدفع في هذه
الشجرة بعد.

## عائلة الوحدات: السطح منقول، والأجسام ++C غير مربوطة

`Modules/*.cpp` تُترجم (`build/obj/Modules/MathModule.o` موجود) لكن **لا رمز
منها في الثنائي المشحون**؛ جداول الوحدات فيه `_alifRustMathMethods_`،
`_alifRustTimeMethods_`، `_alifRustRandomMethods_`… أي أن السطح رست.

القياس بالرمز: أخذت أسماء دوال كل ملف وفتّشت عنها في `nm -C` للثنائي:

| الملف | أسماء مفحوصة | موجودة في الثنائي |
| --- | --- | --- |
| `MathModule.cpp` | 23 | 0 |
| `TimeModule.cpp` | 17 | 0 |
| `_RandomModule.cpp` | 13 | 0 |
| `_CodecsModule.cpp` | 2 | 0 |
| `SignalModule.cpp` | 4 | 2 (`_alifOS_isMainThread`، `_alifSignal_init` — من ملفات أخرى) |
| `PosixModule.cpp` | 40 | 1 (`alifOS_fsPath` — من `AlifOS` لا من الوحدة) |

**الحكم:** لا جسم ++C حيّ داخل أي وحدة. الأربعة والخمسون سطرًا التي تبدو «باقية»
في الإحصاءات السابقة كانت أسماءً متطابقة في ملفات أخرى، لا أجسامًا لوحدات.
فالعائلة **مغلقة بالنقل**، وما بقي فيها مرجع لا تنفيذ.
## Two build traps that cost a window (2026-12-30)

1. **`cargo build --release` missed a `sed` edit to `rust-port/objects/src/lib.rs`.** The
   source on disk said `refLocal = 2` while the static library kept the `= 1` build: the
   edit did not invalidate cargo's fingerprint, so the object stayed as it was and the
   final binary kept its old hash. After editing Rust source, `touch` the file and confirm
   `Compiling alif-objects` appears in the output before believing any measurement.
2. **A sabotaged `linuxBuild/build/freezemodule` survives the restore.** The `frozen` target
   only relinks it when it is missing (`test -x`), so a freezemodule built from sabotaged
   Rust keeps crashing the freeze step long after the source is clean, and `make release`
   fails with `freeze failed: GetPath` while `build/alif` still looks correct because the
   link never ran. Delete `linuxBuild/build/freezemodule` after any sabotaged build, and
   treat a build that ends in `Error 2` as "the binary you are about to measure is the
   previous one", not as a green build.

Both have the same shape as the header rule: the build system does not notice everything
that changed, so prove the artifact moved (hash) rather than trusting that the build ran.

## الموزِّع: مؤجَّل لا ملغى (2026-12-30)

التخصيص يبقى في ++C عبر جسر، والسبب رقمي لا تفضيلي: `alifMem_objAlloc` يُستدعى 598,219
مرة عبر 853 برنامجًا في الحصر، أي **نداء تخصيص واحد لكل كائن جديد**، والسلسلة القائمة
اليوم (`alifObject_new` ← `alifMem_objAlloc`) نداء حقيقي في ++C أصلًا. فنقل الموزِّع لا
يوفر عبورًا، بل يضيف عبورًا مكان عبور. ونقلُه حاول مرتين وسقط بـ69 انهيارًا، والعزل أثبت
أن `alif_allocSeg` بريء (نفس الـ69 مع إبقائه في ++C). من يعود إليه يبدأ من مقارنة حالة
بعد كل تخصيص بين البناءين، لا من قراءة الكود.

## نوع جديد بالنقل: الطريقة (نُقلت مع أول نوع، BoolObject)

1. **الاختيار من الحصر لا من الحجم.** أصغر ملف ليست دلالته صفرًا في جدول التغطية. نوع
   كل دواله صفر يذهب إلى جدول التغطية بسبب، لا إلى شريحة.
2. **اقرأ الملف كله واكتب قائمتين:** الدوال، وكائنات البيانات الساكنة (كائن النوع
   والمفردات). الثانية تبقى في ++C دائمًا؛ لا تُنقل بيانات، تُنقل دوال.
3. **لكل دالة ثلاثة أسئلة:** أي حقول تقرأ (تُقرأ عبر المرآة، لا جسر)، أي شيء تنادي خارج
   الملف (جسر واحد لكل نداء)، وهل تحجز (إن حجزت فالشريحة تحتاج الموزِّع، وهنا لا).
4. **في رست:** `extern "C"` للجسور، ودوال `#[no_mangle]` باسم `alifRust<Type>_<fn>`.
   لا تُنسخ عناوين المفردات والنوع في رست؛ تُقرأ بجسر، وإلا صار لعنوان واحد رقمان.
5. **في ++C:** الدالة العامة تصبح موجِّهًا سطرًا واحدًا يحمل الاسم القديم (فلا يتغير
   مستدعٍ)، والدالة الساكنة تُحذف ويُوجَّه حقلها في المُهيّئ إلى رمز رست
   (`.repr = alifRustBool_repr`، `.and_ = alifRustBool_and`).
6. **ابنِ:** `touch` لمصدر رست قبل cargo (وإلا قست بصمة قديمة)، واحذف
   `linuxBuild/build/freezemodule` بعد أي بناء مخرب، وتأكد أن بصمة الثنائي تحركت.
7. **البوابة.**
8. **التخريب:** اكسر دلالة (لا انهيارًا) — هنا `fromLong` يُعيد «صح» دائمًا — وأعد البناء
   وأرِ البوابة تتحرك، ثم أعد الملف وتأكد أن البصمة عادت إلى قيمة النظيف بالضبط قبل أن
   تصدّق الأخضر.
9. **سجّل المؤجَّل بالاسم وبالسبب:** هنا `bool_vectorCall`، لأنه تحليل وسائط
   (`_ALIFARG_*` و`ALIFVECTORCALL_NARGS`) لا دلالة نوع، ومكانه مع مساعدات الوسائط.

نتيجة BoolObject: 884 ناجح / 0 فاشل / 0 متجاوز، 11 انهيارًا معروفًا، بلا سطر فروق؛
والتخريب أعطى 0 ناجح / 891 فاشلًا، فالنوع محمول في كل برنامج.

## الدمج: كيف يُدمج فرع لين في eval/s4-bytes

`eval/s4-bytes` هي القاعدة، لا `main`. كل لين يعمل على فرعه، وأنا أدمج.

1. `git fetch origin`، ثم `git log --oneline origin/<الفرع> -3` للتأكد أن ما وصل هو ما قيل.
2. `git rebase origin/<الفرع>` على القاعدة — أو `git merge --no-ff` إن كان الفرع قد بنى على
   القاعدة نفسها وتريد أثرًا واضحًا. التاريخ الخطي مفضل: rebase.
3. **المراجعة قبل البناء:** كل بنية `#[repr(C)]` جديدة يجب أن تكون في `layout.rs` الخاص
   بحزمتها **وأن تكون داخل فحص الإقلاع**. مرآة بلا فحص مرفوضة، حتى لو البوابة خضراء.
   والترتيب: لا إعادة ترتيب لبنية قائمة، الإضافة في آخر الملف فقط.
4. `touch` لكل مصدر رست عُدّل (cargo لا يرى التعديل دائمًا)، ثم بناء نظيف، ثم البوابة.
5. **الحكم هو البوابة، لا البناء.** إن سقطت: `git reset --hard <قبل الدمج>` فورًا، وتقرير
   للـmain باسم الفرع والبصمة والاختبارات الساقطة. لا إصلاح في فرع الغير.
6. بعد دمج ناجح: ادفع القاعدة `--force-with-lease` على `eval/s4-bytes`، وأبلغ الـmain
   بالبصمة وعدد الناجح/الفاشل/الانهيارات.

**فخّان تكررا في أول ثلاثة دمجات:**

- **قوس مشترك.** باتش يضيف كتلة `extern "C"` في ذيل `bridges.cpp` يعتمد على قوس الملف
  الأخير، فيقفل كتلته وحدها ويترك كتلة من قبله مفتوحة. بعد كل تطبيق: عُدّ الأقواس
  (`open == close`) قبل البناء، وأضف القوس الناقص عند حدّ الكتلتين.
- **`git commit --amend` بعد `git am` فاشل.** الـam الفاشل لا ينشئ كوميتًا، فالتعديل
  يُدمج في الكوميت السابق. الصواب بعد حلّ تعارض: `git add -A && git commit` (لا amend)،
  ثم تحقّق أن لكل باتش كوميتًا واحدًا باسمه. وإن حدث: `git reset --soft <الكوميت السابق>`
  ثم أعد الكوميت بالرسالة الصحيحة، وقارن الشجرة (`git diff <المطوي> HEAD` يجب أن يكون فارغًا).
## الخطوة العاشرة: كود التزامن لا يُنقل بجسور (2026-12-30)

أُضيفت بعد قياس `DictObject`، والسبب في الأداة لا في الأسلوب: **أداة إثباتنا فرقُ مخرج
على البوابة، والسباق لا يظهر فيها.** فشريحةٌ فيها قفل أو ذرّة قد تمرّ والبوابة خضراء
والعطل موجود، وهذا أسوأ من عدم النقل.

القاعدة: قبل أي نقل، اسأل هل الدالة تأخذ قفلًا أو تتعامل مع ذرّات (`alifAtomic_*`،
`alif_tryIncRefCompare`، `LOCK_KEYS`، `ALIF_BEGIN_CRITICAL_SECTION`، أو إعادة قراءة
`version` بعد مقارنة). إن كان الجواب نعم، ارفض النقل وسجّل السبب - إلا إذا كان القفل
نفسه هو المنقول معها.

**قياس `DictObject` (75 دالة، 3637 سطرًا) على هذه القاعدة:**

| الجزء | السطور | الحكم |
|---|---|---|
| `alifDict_lookupThreadSafe`، `_alifDict_lookupThreadSafeStackRef`، `compare*_threadSafe`، `ensureShared_*` | ~330 | **مرفوض**: تزامن (أقفال مفاتيح، `tryIncRefCompare`، تحقّق `version`) |
| `alifDict_lookup` و`compare_generic`/`compare_uStrUStr` (المسار غير المتزامن) | ~140 | **مؤجَّل**: نقي، لكنه مسار احتياطي لا يمرّ به برنامج في البوابة اليوم |
| `dict_resize`، `insert_*`، `new_keysObject`، `dictKeys_decRef`، `_alifDict_pop`، `dict_merge` | ~1200 | **مؤجَّل**: تخصيص، والمخصِّص موقوف بالتصميم |
| `dictIter_iterNextThreadSafe` و`dictIter_iterNextItemLockHeld` | ~440 | **مرفوض**: تزامن |
| `dict_equal` + `dict_richCompare` | ~55 | **قابل للنقل**: صفر أقفال، صفر تخصيص، و`alifDict_next` منقول أصلًا |
| `alifDict_size` + `_alifDict_keysSize` | ~15 | **قابل للنقل**: قراءة حقل من المرآة |
| `alifDict_contains*` | ~40 | **رقيق**: كل واحدة غلاف حول `lookupThreadSafe`، فجسر واحد مقابل 12 سطرًا - لا يُنقل |

**الخلاصة المسجَّلة:** مسار قراءة القاموس ليس مادة نقل؛ قلبه تزامن، وكتابه تخصيص.
المتبقي النقي فيه صغير (`dict_equal`/`dict_richCompare`/`size`)، ويُنقل كشريحة صغيرة
مُثبتة لا كإنجاز كبير. البديل الأكبر هو `Abstract.cpp` (39 دالة، 1729 سطرًا، صفر تخصيص).

## شريحة القاموس: المقارنة (`dict_equal` و`dict_richCompare`) - 2026-12-30

**ما نُقل:** `dict_equal` و`dict_richCompare` من `DictObject.cpp` إلى
`rust-port/objects/src/dict.rs` (وحدة مستقلة، وسطر `mod dict;` واحد في `lib.rs` حتى لا
تتعارض الإضافات). حُذف من ++C نحو **54 سطرًا**، وبقيت دالة `dict_equal` الساكنة محذوفة
تمامًا وحقل النوع `.richCompare` يشير إلى `alifRustDict_richCompare`.

**الجسور: خمسة جديدة** (`dict_isDict`، `dict_size`، `dict_next`، `dict_getItemWithError`،
`notImplementedBorrowed`) مقابل 54 سطرًا - نحو 11 سطرًا لكل جسر، قريب من معيار 12.6.
`richCompareBool` و`errOccurred` كانا موجودين فاستُعملا بلا إضافة.

**لماذا هذه الشريحة وليست البحث:** `alifDict_lookupThreadSafe` كله أقفال مفاتيح وفحص
`version`، فطبّقتُ الخطوة العاشرة: البحث يبقى في ++C خلف جسر واحد، والمنقول منطق
المقارنة وحده. و`alifDict_size` فيها `alifAtomic_loadSizeRelaxed` - حمل ذرّي واحد بلا
قفل؛ **سؤال مفتوح** لا قاعدة مطبَّقة: هل الحمل الذرّي المريح استثناء مشروع (لأنه يتكرر
في رست بنفس الترتيب حرفيًا)، أم يبقى في ++C كبقية الذرّات؟ لم أطبّق استثناءً بلا قرار.

**البوابة:** 887 ناجح / 0 فاشل / 0 متجاوز / 11 انهيارًا معروفًا (الأساس 886، والزائد
هو `objdict11_equal_compare` الجديد). البصمة `2f3cc6c7`.

**التخريب:** `alifRustDict_equal` ترجع 1 دائمًا → **البوابة تتحرك**: 883 ناجح / 4 فاشل
(`70_dict_eq`، `eq01_container_equality`، `objdict11_equal_compare`، `t5_equality`).
وبعد الإرجاع: البصمة عادت إلى `2f3cc6c7` بالضبط، والبوابة 887/0.

**حقيقة خط أنابيب تستحق التسجيل:** الثنائي المرجعي المحفوظ في الشجرة (`alif-cpp-current`)
**متقادم في مقارنة القواميس**. `{1: 2} == {1: 2}` يطبع `خطأ` فيه، ويطبع `صح` في بناء
الشجرة عند `a852b64` نفسه. فأي `.expected` لمقارنة قواميس يجب أن يُولَّد من بناء الشجرة،
لا من ذلك الثنائي - نفس عائلة قاعدة "عمود الإصدار" المسجَّلة فوق: الثنائي المنشور يسبق
إصلاحًا في المصدر، والفرق يُقرأ خطأً على أنه عطل في النقل.

## حارة العائلة الرقمية: RangeObject، نصف الطول بلا تخصيص (٣٠ ديسمبر)

**ما نُقل:** `get_lenOfRange` و`compute_rangeLengthLong` إلى `rust-port/objects/src/range.rs`
(وحدة مستقلة، وسطر `mod range;` واحد في `lib.rs` - لتقليل التعارض مع اللينات الثلاث الأخرى
التي تكتب في الملف نفسه). الدالتان في ++C صارتا موجِّزين سطرًا واحدًا يحملان الاسمين القديمين.

**لماذا هما بالتحديد:** الحصر في `RangeObject.cpp` (٥٠٩ أسطر) يعطي اثنتي عشرة دالة، منها عشر
تُنشئ كائنات (`alifObject_new`، `alifLong_fromLong`، `alifNumber_*`) فتحتاج شريحة المخصِّص
المؤجَّلة، وأربعة كائنات نوع (بيانات، تبقى ++C). الباقي دالتان لا تحجزان شيئًا: حساب الطول
وحده. وهما على مسار كل `لكل ع في مدى(...)`، فأي حلقة في الكوربس تمرّ بهما.

**الجسور:** جسران للقراءة فقط، في نهاية `bridges.cpp`:
`alifRustC_objects_longAsLongAndOverflow` (يضبط الخطأ بنفسه في ++C) و`alifRustC_objects_errOccurred`.
لا يبنيان كائنًا ولا يغيّران عدّ مراجع.

**القياس (نفس الصندوق، قبل/بعد):**
- الأساس `2fede43f`: البوابة **886 ناجح / 0 فاشل / 11 انهيار معروف**.
- بعد النقل `595bbc7e`: نفس الرقم بالحرف.
- التخريب (`alifRustRange_lenOfRange` تُعيد 0 دائمًا) `3e8c1719`: **829 ناجح / 58 فاشلًا** -
  ف٥٨ برنامجًا يعتمد على طول المدى. والانهيارات المعروفة صارت ١٠، لأن برنامجًا كان ينهار
  بعد الحلقة لم يصل إليها.
- بعد الإرجاع: البصمة عادت إلى `595bbc7e` بالحرف، والبوابة 886/0/11.

**المؤجَّل بالاسم والسبب:** `make_rangeObject`، `range_fromArray`، `compute_rangeLength`،
`range_iter`، `range_reverse`، `fast_rangeIter`، `rangeIter_next`، `longRangeIter_next`،
`validate_step` - كلها تنشئ كائنات، فمكانها بعد شريحة المخصِّص. وكائنات النوع الأربعة
(`_alifRangeType_`، `_alifRangeIterType_`، `_alifLongRangeIterType_`) بيانات.

**سالب مقفول:** `ComplexObject.cpp` (٩٦ سطرًا) **ميّت باللغة**: صفر ذكر لـ`عدد_مركب` في
`tests/` و`examples/` و`library/`، ودالته العامة الوحيدة `alifComplex_asCComplex`، ودالته
الساكنة كل جسمها معلَّق وترجع nullptr. مكانه جدول التغطية بسبب، لا شريحة.

**ملاحظة قياس للبوابة على صندوق بنواة واحدة:** `--shard/--shards` لم تقسم شيئًا عندي -
أربع شرائح متوازية أعطت كل واحدة نفس المجموع ونفس آخر اختبار، فالتقسيم لا يعمل كما هو متوقَّع
على هذه الشجرة. الزمن الفعلي للبوابة الكاملة عندي ٤٢-١٢٠ ثانية حسب حمل الصندوق.

## `list_reprImpl` — ٤٠ سطرًا بصفر جسور خاصة

بعد دمج `main` في `io/readline` وصلت جسور الكاتب المشتركة في
`rust-port/objects/bridges.cpp` (`uStrWriterCreate/WriteChar/WriteRepr/Finish/Discard`،
`reprEnter`/`reprLeave`، `uStrFromString`). فالدالة لم تحتج جسرًا خاصًّا واحدًا:
الباب دُفع مرة في شريحة `tuple_repr`/`set_repr`.

الحساب قبل الدمج كان ٤٠ سطرًا / ٧ جسور (٥.٠) — أي «تُترك». وبعد الدمج:
**٤٠ سطرًا / ٠ جسر خاص.** العبرة أن حساب النسبة يُعاد بعد كل دمج، لا يُترك على
رقم قديم.

**الدليل:** تخريب الفاصل `' '` إلى `'_'` غيّر الخرج:
`[1,_2,_3]` بدل `[1, 2, 3]`. والبرنامج يغطي أيضًا حارس العودية:
`أ = [1]; أ.اضف(أ); اطبع(أ)` ← `[1, [...]]`.

البوابة بعد الدمج والنقل: ٨٨٨ ناجح / ٠ فاشل / ٠ متجاوَز / ١١ انهيار معروف —
تشغيل واحد كامل، الملف الشخصي `scripts/build-release.sh`.

## `list_resize` — ٤٠ سطرًا مقابل ٤ جسور (١٠ سطر/جسر)

أكثر دالة مركزية في القائمة، ونقلت لأن النسبة فوق العتبة لا لأنها مهمة:
`lsAllocateArray`، `lsFreeItems`، `lsGcIsShared`، `lsAtomicStoreItem`. النسخ
والتصفير بـ`ptr::copy_nonoverlapping`/`write_bytes` بلا جسور.

تفاصيل تُحفظ بالحرف: `AlifListArray` فيه `allocated` أولًا ثم `item[0]`، فمصفوفة
العناصر عند `array + 8`؛ و`allocated` في `AlifListObject` عند `item + 8` (كلاهما
من المرآة لا من التقدير).

**الدليل:** تخريب نسخ العناصر إلى نصف الحجم (`target_bytes / 2`) أسقط **البناء**
(`freeze failed: GetPath`) — الدالة على مسار الإقلاع، وأي خطأ فيها يظهر قبل أي
اختبار. البوابة بعد الإرجاع: ٨٨٨ ناجح / ٠ فاشل / ٠ متجاوَز / ١١ انهيار معروف.
## قاعدتان من يوم واحد، وكل واحدة كلّفت انهيارًا وشيكًا

### `X` في اسم الماكرو معناها «آمن مع null»

`ALIF_DECREF` تفكّ null وتسقط، و`ALIF_XDECREF` تتخطاه. `ALIF_NEWREF` تفكّ null وتسقط،
و`ALIF_XNEWREF` آمنة. قبل نقل أي سطر فيه `NEWREF` أو `DECREF`، انظر الحرف الذي قبله: إن
كانت `X` في ++C وجب أن تبقى في رست. الخطأ لا يظهر في التصريف ولا في البوابة، بل انهيارًا
في الحالة الحدّية - والحالة الحدّية هنا (حقل لم يُربط بعد = null) هي أول تشغيل لأي برنامج
فيه إغلاق بمتغير حر.

### عتبة النقل: ٨ أسطر ++C محذوفة لكل جسر **خاص بالشريحة**

الجسور قسمان، والخلط بينهما يجعل الحساب كاذبًا في الاتجاهين:

- **جسور بنية تحتية مشتركة** تخدم كل نوع لاحق: `alloc`، `track`، `type`، كاتب UStr،
  `reprEnter`/`reprLeave`، `uStr_fromString`/`subString`/`length`. أول شريحة في العائلة
  تدفع تمن الباب، والباقي يمشي منه. **تُسجَّل هنا بالاسم**، وأي لينة بعدها تحسب على
  الجسور التي ليست في هذه القائمة.
- **جسور خاصة بالشريحة** هي وحدها ما يدخل القسمة: `سطور ++C المحذوفة ÷ عددها ≥ 8`.

الحكم على العائلة لا على الدالة: `list_reprImpl` كانت ٥.٧ وحدها، وبعد أن دفع غيرها تمن
جسور الكاتب صارت ٤٠. والحجم ليس حاكمًا: ٨٨ سطرًا نُقلت و٤٠ تُركت. وتحت العتبة، إن كان
للنقل سبب خاص (مسار إقلاع، أو باب وحيد لشيء أكبر)، يُذكر السبب صراحةً - العتبة دليل لا
قانون. **وتُذكر النسبة في تقرير كل شريحة**، لا الحجم ولا الانطباع.
## حارة العائلة الرقمية: `alifLong_asLongAndOverflow` إلى رست (٣٠ ديسمبر)

**ما نُقل:** `alifLong_asLongAndOverflow` (٧١ سطرًا، باب التحويل الوحيد من كائن ألف إلى
`long` في C++) إلى `rust-port/objects/src/long.rs`، وموجِّز سطر واحد في ++C بالاسم القديم.
`alifLong_asLong` و`alifLong_asInt` و`alifLong_asSizeT` بقيت في ++C: تنادي الموجِّز، ومحتواها
فحص تجاوز ورسالة خطأ، لا منطق تحويل.

**الحصر الذي حكم الاختيار:** `LongObject.cpp` ٤٧٦٨ سطرًا، ١٢٥ دالة، **٣٨ حاجزة** و٨٧ غير
حاجزة. الحاجزة (كل البنّاءات والحساب: `_alifLong_new`، `fromLong`، `fromString`، `x_add`،
`long_pow`، `long_trueDivide`…) تنتظر شريحة المخصِّص. من غير الحاجزة اخترت الباب الذي يمرّ
به كل تحويل إلى C++، لا أصغر دالة.

**الجسور:** ستة قارئات في نهاية `bridges.cpp` (قارئات لا بنّاؤون): `numberIndex`،
`longIsCompact`، `longCompactValue`، `longDigitCount`، `longNonCompactSign`، `longDigit`.
والوسم الذي يحزم الإشارة وعدد الأرقام في كلمة واحدة يبقى في `LongIntRepr.h` - لم أبنِ نسخة
ثانية منه في رست، لأن نسختين من الثابت نفسه تفترقان بصمت.

**سالب مقفول داخل الشريحة:** `ALIFLONG_SHIFT` ثابت ٣٠ مكتوب في رست، ومصدره `LongIntRepr.h`.
لا فحص إقلاع له (لا مرآة). مكتوب هنا كدَين: لو تغيّر في ++C، تبقى رست صامتة. التخريب بالثابت
(٣٠←٢٩) كان أول ما جرّبته، ولم يحرّك البوابة في المدى الذي أكمله، فسجّلته كسالب لا كإثبات.

**القياس (نفس الصندوق، قبل/بعد، والسكربت من هذه الشجرة):**
- الأساس `2fede43f`، بوابة كاملة: **886 ناجح / 0 فاشل / 11 انهيار معروف**.
- بعد النقل `aca0a6a5`: نفس الرقم بالحرف.
- التخريب (قيمة مضغوطة أكبر من ١٠٠٠ تُرجَع ناقصة واحدًا): **0 ناجح / 893 فاشلًا** - أي أن
  الباب محمول في كل برنامج، والإقلاع نفسه يمرّ به (الاستيراد فشل قبل أول اختبار).
- بعد الإرجاع: البصمة عادت إلى `aca0a6a5` بالحرف، والبوابة 886/0/11.

**المؤجَّل بالاسم:** البنّاءات والحساب (٣٨ دالة حاجزة) - شريحة المخصِّص؛ و`alifLong_asSizeT`
و`alifLong_asUnsignedLong*` (غير حاجزة، لكنها تحتاج جسور قراءة الأرقام نفسها فتُنقل مع
الشريحة التالية)؛ و`_alifLong_frexp`/`alifLong_asDouble` (تحتاج مسار dtoa).

**سالب مقفول (سابق):** `FloatObject.cpp` منقول بالكامل على هذا الأساس - ١٨ موجِّزًا إلى
`alifRustObjects_float*`، فلا شريحة فيه.

## حارة العائلة الرقمية: asSizeT وقناعا unsigned long، وفحص ثابت الإزاحة (٣٠ ديسمبر)

**ما نُقل:** `alifLong_asSizeT`، `_alifLong_asUnsignedLongMask`، `alifLong_asUnsignedLongMask` إلى
`rust-port/objects/src/long.rs`، بموجِّزات سطر واحد في ++C. والثلاثة تعيد استخدام قارئات الأرقام
الستة التي بُنيت للشريحة السابقة، فجسورها الخاصة **ثلاثة** فقط: `errSetString`،
`overflowError`، `typeError` (والأخيران كائنا استثناء، لا منطق). النسبة: ١٢٨ سطر ++C محذوفة
على ٣ جسور خاصة = **٤٣ سطرًا لكل جسر**، أي فوق العتبة بفارق كبير حتى بعد فصل البنية التحتية.

**الدَين اللي اتقفل:** `ALIFLONG_SHIFT` كان ثابتًا مكرَّرًا بلا فحص. صار يُصدَّر من ++C
(`alifRustC_objects_longShift`) ويُقارن في `alifRustObjects_memoryLayoutCheck` عند الإقلاع،
والفشل يخرج بـ1 ويطبع **الخانة ١٩**. الإثبات: تخريب الثابت في رست إلى ٢٩ أوقف بناء الإصدار
نفسه عند خطوة التجميد برسالة «أول خانة مختلفة رقم 19» - أي أن الفحص يعمل قبل أن يعمل أي برنامج.

**القياس على الأساس `7d762cb`:**
- البوابة **887 ناجح / 0 فاشل / 11 انهيار معروف** (تشغيل كامل، بلا شرائح؛ نسخة السكربت التي
  في هذه الشجرة لا تقسّم بـ`--shard` - أربع شرائح طبع كل منها المجموع كاملًا).
- تخريب `asSizeT` (ترجع 0): البناء سقط عند التجميد بـSIGSEGV - الدالة على مسار الإقلاع.
- تخريب `alifLong_asUnsignedLongMask` (ترجع 0): البوابة **887/0/11 كما هي** - سالب مقفول:
  لا برنامج في الكوربس يبلغ هذا القناع من رست، فالشريحة لا تُثبت به.

## حارة العائلة الرقمية: asUnsignedLong وnumBits (٣٠ ديسمبر)

**ما نُقل:** `alifLong_asUnsignedLong` (٤٨ سطرًا) و`_alifLong_numBits` (١٥ سطرًا) إلى
`rust-port/objects/src/long.rs`. جسور خاصة جديدة: **ثلاثة** (`longIsNonNegativeCompact`،
`longIsNegative`، `bitLength`)؛ رسالتا الخطأ تستخدمان جسرَي الاستثناء القائمين.
النسبة: ٦٣ سطر ++C محذوفة / ٣ جسور خاصة = **٢١ سطرًا لكل جسر**.

**التخريب، والنتيجة مختلفة عن الشرائح السابقة:**
- تخريب `asUnsignedLong` (ترجع 1 دائمًا): البوابة **887/0/11 كما هي** - سالب مقفول:
  لا برنامج في الكوربس يبلغها.
- تخريب `numBits` (إسقاط بتات الرقم الأعلى): البوابة **883 ناجح / 4 فاشل** - فهي على
  مسار أربعة برامج على الأقل (`طول_البتات`).

فالشريحة نصفها مُثبت بالبوابة ونصفها منقول بلا غطاء. يُسجَّل كذلك: النقل نفسه يبقى صحيحًا
(البوابة خضرا والناتج مطابق للمرجع في الحالتين)، لكن «حذف ++C» وحده ليس دليلًا على أن
الجانب المنقول يعمل - الدليل هو التخريب، وهو هنا اشتغل لدالة واحدة فقط.

**تصحيح لصيغة القياس:** كل الأرقام من تشغيل بوابة كامل بلا شرائح، ونسخة `scripts/run-tests.sh`
في هذه الشجرة لا تقسّم بـ`--shard` (أربع شرائح طبعت كل واحدة المجموع كاملًا و٨٨٧ برنامجًا).
## أرضية ضجيج الأداة، وقرار مكتوب (2026-12-30)

`rust-port/checks/ab-bench.py` يقيس A/B بوسيط ونطاق (أدنى-أعلى) بدل تشغيل واحد،
ويقيس **A/A أولًا**: الثنائي نفسه في الموضعين. الفرق في A/A هو ضجيج الأداة.

**A/A، سبع جولات، ثلاثة برامج** (‏b1_nested الكاناري، b5_hash، b10_dict_func):
TOTAL فرق **0.4%** بين الثنائي ونفسه؛ ووسيط كل برنامج فرق حتى **0.7%**؛ والنطاقات
(أدنى-أعلى) بلغت **14.7%** بسبب شواذّ متفرقة. بجولات خمس ظهر فرق TOTAL ‏0.9%
وفرق برنامج واحد 2.9%.

**القرار (مكتوب مرة واحدة)**: أرضية الضجيج على وسيط TOTAL هي **~1%**، وعلى وسيط
برنامج واحد **~3%**. لذلك:
- فروق TOTAL أصغر من 1% **لا تُبلَّغ** ولا تُنسب إلى تغيير.
- فروق برنامج واحد أصغر من 3% **لا تُقرأ** كأثر.
- ما فوق ذلك يُبلَّغ مع نطاقه، والكاناري بجانبه.
- إثباتات التخريب تبقى **ثنائية** (انهيار/نجاح) ولا تحتاج هذه الأرضية.

هذا يُنهي سلسلة نافذات ذهبت في فروق 1-3% لا يمكن للأداة أن تحكم فيها.

**وأرضية الضجيج لا تنطبق على إثباتات التخريب.** التخريب يُقاس **ثنائيًا**: انهيار
مقابل نجاح، أو فشل بوابة مقابل نجاحها، أو خروج برنامج مقابل مروره. لا وسيط ولا
نطاق ولا نسبة، فلا أرضية ضجيج تُسأل عنها. من يقرأ «ما تحت 1% لا يُبلَّغ» ثم يشكّ
في تخريبه: تخريبك ليس قياسًا، حكمه نعم/لا. (وهذا هو سبب أن التخريبات هي دليل
هذه الليلة، لا الأرقام.)

## تصحيح خريطة مسار التنسيق: العمود «القابل الآن» كان قديمًا (2026-12-30)

الخريطة السابقة قالت إن المنسِّقات الرقمية «قابلة للنقل الآن». هذا **خطأ**:
`format_longInternal` في `FormatterUStr.cpp:1090` هو **تفويض إلى رست** أصلًا
(`alifRustFormat_longInternal`)، وكذلك `formatspec.rs` تحمل: `parseSpec`,
`stringWriter`, `longWriter`, `getLocaleInfo`, `calcNumberWidths`,
`insertGrouping`, `fillNumber`, `longInternal`, `longFormatBinary`,
`longToDecimalString`, `formatFloatInternal`. أي أن طبقة النسق نُقلت قبل عودة
هذا المسار إليها، ولم يكن في العمود الأول ما نُقل.

### ما بقي ++C فعلًا في المشحون (خارج `#ifndef ALIF_RUST_RUNTIME`)
- `format_obj` - تُنشئ نصًا بـ`alifObject_str` ثم تكتبه. نقلها يستبدل جسرًا بجسر،
  فلا مكسب.
- `get_localeInfo` / `free_localeInfo` - حالة اللغة، مملوكة لـ++C.
- `is_alignmentToken` / `is_signElement` - مساعدات المحلّل ++C (غير المشحون)،
  تختفي بـinline.
- الجسور الرقيقة (`alifRustC_fmt*`، `alifRustC_ustrFastFill`).

**الخلاصة**: مسار التنسيق وUStrObject **منتهٍ عمليًا**: كل ما يبلغه برنامج رست أو
جسر رقيق. ما يتبقّى مقيَّد بالمخصِّص (`prepare`, `update`, قصّ `finish`) أو مملوك
لـ++C بالتصميم (اللغة).


## تصحيح مهم: مسار العائم ليس ميتًا (2026-12-30)

سجّلتُ سابقًا أن مسار العائم «منقول لكن غير قابل للوصول» واستندتُ إلى أن محلّل
النسق يرفض `'f'`. **هذا خطأ**، والتصحيح:

- `م"{3.14159:.2}"` ← `3.14`، و`م"{0.25:%}"` ← `25.000000%`، و`م"{1234.5678:.3}"`
  ← `1234.568`. كلها تعمل ومطابقة بين الثنائيين.
- الذي يرفضه المحلّل هو **رمز النوع** `'f'` في صيغة `.تنسيق()`، لا العائم نفسه؛
  والقوالب `م"{...}"` تمرّ بأنواع أخرى (`''`, `'%'`, `'g'`) فتبلغ مسار العائم.
- والدليل القاطع: بعد **حذف** جسر ++C للعائم، ما زالت الصيغ تعمل - أي أن
  `alifRustFormat_formatFloatInternal` هو الذي يعمل في المشحون.

**ما بقي صحيحًا**: الجسر `alifRustC_fmtFloatInternalFromObj` كان ميتًا (لا مستدعٍ
في رست)، وحذفه سليم. **وما كان خطأً**: تعميم «المسار كله غير قابل للوصول» على
الجسم وعلى نظيره في رست. درس: علامة على **جسر** لا تُثبت شيئًا عن **الجسم** الذي
يقع خلفه في بناء آخر.

## حارة نموذج الكائنات: الفرع، والدفع، وعدّ البوابة (٣٠ ديسمبر)

الفرع `eval/s4-bytes`، وهو فرع هذه الحارة وحدها. في بداية كل نافذة: `git fetch` ثم
`git rebase origin/main`، لأن main يتحرك باستمرار وبوابةٌ على شجرة قديمة رواية لا قياس.
وبعد إعادة الأساس يصبح الدفع قسرًا بالضرورة، فالقاعدة:

    git push --force-with-lease origin HEAD:refs/heads/eval/s4-bytes

`--force-with-lease` مسموح على فرع أنشأته الحارة ولا يدفع إليه غيرها، ولا يُسمح على main
أبدًا ولا على فرع قد يدفع إليه أحد آخر. وإن فشل الـlease فذلك يعني أن شيئًا آخر دُفع إلى
الفرع: توقّف وأبلغ، ولا تستخدم `--force`. السبب أن الـlease هو ما يجعل القسر آمنًا:
يرفض إن تغيّر الطرف البعيد، فيصير الحادث رسالة لا فقدان عمل.

ودفعٌ يعمل يحتاج سكربت askpass، وهو أربعة أسطر: اسم المستخدم حرفي
(`x-access-token`) وكلمة السر تُقرأ من ملف الخزنة. وتفصيلان كلّفا نافذتين: الخزنة تكتب
**كلمة السر وحدها** ولا تكتب ملف اسم مستخدم، فسكربتٌ يقرأ الاثنين يفشل عند أول سطر؛
ومجلد `/home/sandbox/.vault/<item>/` لا يظهر إلا في الصندوق الذي نُفِّذ فيه
`tools vault write-file`، وبعد إعادة تشغيل الصندوق يختفي حتى تُعاد الكتابة. أعد كتابة
الملف ثم ادفع في النافذة نفسها.

## عدّ البوابة: المجموع لا الناجح

بوابة run-tests.sh تطبع الناجح وحده، والرقم الذي يُقارن يجب أن يكون المجموع:
٨٦٣ برنامجًا = ٨٥١ ناجحًا + ١١ انهيارًا معروفًا + ١ فرقًا معروفًا. فحين يُقال «البوابة
٨٥١» على شجرة وهذه الحارة، فالمقصود أن الشجرة تحمل ٨٦٣ ملف برنامج، وأن ٢٧ منها
(262-288) أضافتها هذه الحارة وليست على main. ورقم main وحده يُقاس ببناء main، لا
بالطرح: الفرق بين رقمين من شجرتين مختلفتين ليس فرقًا في النقل.

## تصحيح: useSmallBuffer يُرفع، useByteArray لا

`_alifBytesWriter_alloc` يضبط `useSmallBuffer = 1` وهذا هو المسار العادي لكل كاتب.
الفرع الذي لا يُبلَغ هو `useByteArray`: لا موضع في الشجرة يضبطه، ففروع bytearray في
الكاتب موجودة بأمانة وغير قابلة للتنفيذ اليوم. القائمة في
`benchmarks/eval/object-model-coverage-v2.md`.
## درسان من دمج الليلة (2026-12-30)

**١. الدمج بدل إعادة الأساس حين تكون السلسلة طويلة.** `dict/checks` كان 68
التزامًا، وmain تحرّك 1031 التزامًا. `git rebase` أعاد لعب التعارضات التزامًا
التزامًا ووصل إلى تعارض NOTES في الالتزام 9 من 68 داخل نداء واحد. `git merge`
حلّ الملفات الأربعة نفسها مرة واحدة، والمحتوى الذي يحتاجه مسار البناء واحد.
الشكل التاريخي مختلف، ويُقال ذلك بدل أن يُقرأ كحادث.

**٢. إعادة أساس مقتولة تترك `.git/index.lock` وشجرة مليئة بالحذف.** النداء
انتهى عند 120 ثانية في منتصف `git rebase`، فبقي `index.lock` و1874 ملفًا
«محذوفًا». الاستعادة: `rm -f .git/index.lock && git reset --hard HEAD` على
التزام مدفوع. و`git rebase --abort` لم ينجح (`could not read head-name`) لأن
حالة إعادة الأساس كانت ناقصة أصلًا. و**سحب فرع كامل قد يستهلك نداءً كاملًا**
على هذا الصندوق، فلا يُدمج سحبُ الفرع مع أي عمل آخر في نداء واحد.
## اختبارات بلا ملف متوقَّع (17 ملفًا، 2026-12-30)

القائمة مقيسة: كل ملف `.alif` تحته `.expected` مفقود. صنّفها:

- `NEEDS-EXPECTATION` — `tests/conformance/modules/وحدة_اثر.alif`
- `NEEDS-EXPECTATION` — `tests/conformance/modules/وحدة_خطا.alif`
- `NEEDS-EXPECTATION` — `tests/conformance/modules/وحدة_خطا2.alif`
- `NEEDS-EXPECTATION` — `tests/conformance/modules/وحدة_مهارة.alif`
- `fixture` — `tests/cli_fixtures/err.alif`
- `fixture` — `tests/cli_fixtures/ok.alif`
- `known-crash` — `tests/conformance/195_exception_group_star.alif`
- `known-crash` — `tests/conformance/210_dict_comprehension.alif`
- `known-crash` — `tests/conformance/objio29_attr_write_on_reader.alif`
- `known-crash` — `tests/conformance/objjson01_open_file_object.alif`
- `known-crash` — `tests/conformance/objlist02_concat_type.alif`
- `known-crash` — `tests/conformance/objnum13_float_div_zero.alif`
- `known-crash` — `tests/conformance/objnum14_float_mod_zero.alif`
- `known-crash` — `tests/conformance/objnum15_float_floordiv_zero.alif`
- `known-crash` — `tests/conformance/objnum16_float_pow_negative.alif`
- `known-crash` — `tests/conformance/objnum17_float_pow_overflow.alif`
- `known-crash` — `tests/conformance/objscope01_free_write.alif`

**لماذا يهم**: البرنامج بلا ملف متوقَّع يُتخطّى، والبوابة تمرّ فوقه. فالعدد
«877 نجاحًا» يعني 877 من 894، لا 894. ومن هذه القائمة ما هو مُدرَج في
`known_crashes.txt` (انهيار معروف في المرجع كذلك)، ومنها ما هو عيّنة CLI لا
اختبار. والباقي يحتاج توقّعًا مشتقًّا من **المرجع المؤرشف** لا مكتوبًا بالظن.

## dtoa حيّ: إثبات بالتخريب قبل النقل (2026-12-30)

القاعدة: لا نقل قبل إثبات أن الموضع يُبلغ. التخريب: `if (s00) return 0.0;` في أول
`_alif_dgStrToDouble` (`DoubleToASCII.cpp:910`).

**التخريب وصل**: البصمة **b1c84fb7 ← 66036ddb** (قبل التفسير، لا بعده).

**البوابة تحت التخريب**: الشريحة 1 من 4: **21 فشلًا**؛ الشريحة 2: **30 فشلًا**؛
الشريحتان 0 و3 لم تكتمل في النافذة. أي **51 برنامجًا على الأقل** يبلغ
`_alif_dgStrToDouble`، ومنها `63_float_parse`، `conv02_float_parse`،
`numbug02_leading_zero_two_digits`، `numedges02_trailing_dot`، `51_float_repr`،
`conf190_float_exponent`، `11_fstring`، `59_bigint_float_mix`،
`270_float_alloc_loop`، `lib01_math_probe`، `ctrl03_truthiness`،
و`examples/PrimeNumbers.alif`.

**الاستعادة**: المصدر أُعيد، والبناء أعطى **b1c84fb7** نفسه (بصمة مطابقة، فلا حاجة
لإعادة البوابة: نفس الثنائي). الشجرة نظيفة.

**الخلاصة**: `_alif_dgStrToDouble` ليس كودًا ميتًا - تحليل النصوص العشرية يمر به،
وأي نقل له يُقاس بالبوابة مباشرة. أما `_alif_dgDoubletoASCII` فلم يُخترب بعد؛
إثباته منفصل.

### الاتجاه الثاني: `_alif_dgDoubletoASCII` حيّ أيضًا (2026-12-30)

التخريب: في أول الدالة إرجاع نص ثابت `"1"` مع `*decpt = 1, *sign = 0`.

**البصمة تحركت**: **b1c84fb7 ← 81804736** قبل تفسير أي نتيجة. ثم البوابة:
الشريحة 1: **12 فشلًا**، الشريحة 2: **28 فشلًا** (الشريحتان 0 و3 لم تكتملا في النافذة).

**البرامج التي سقطت**: `conf190_float_exponent`، `11_fstring`، `130_math_abs`،
`134_math_trig`، `205_arith_edges`، `233_random_seed`، `243_exception_flow`،
`270_float_alloc_loop`، `51_float_repr`، `55_int_to_float` - أي أن طباعة أي عائم
تمر به، لا تحليله فقط.

**الاستعادة**: المصدر أُعيد، والبناء أعاد **b1c84fb7** نفسه. الشجرة نظيفة.

**الخلاصة للاتجاهين**: كلاهما حيّ ومقاس بالبوابة، فالنقل يُقاس مباشرة، ولا حاجة
لأي «مسار غير قابل للوصول» في هذه العائلة - عكس ما قيل عن مسار العائم سابقًا.

### حاملُ اتجاه الطباعة: `51_float_repr` و`objfmt18` (2026-12-30)

**الحامل المسجَّل**: `tests/conformance/51_float_repr.alif`. السبب: يطبع
`0.1 + 0.2` ويتوقع `0.30000000000000004`، و`1.23456789012345678` ويتوقع
`1.2345678901234567`، و`-0.0` و`0.0` - أي أقصر تمثيل يعيد نفس العدد، وهو ما
ينتجه `dtoa()` لا أي مسار آخر.

**تحت التخريب** (إرجاع `"1"` من `_alif_dgDoubletoASCII`): سقط بـ
`free(): invalid pointer` وrc 134. أي أنه **ينادي الدالة ويحرّر ناتجها**، فالحامل
حامل. (والتفصيل الذي يجب قوله: الانهيار يثبت النداء، ولا يثبت وحده أن الأرقام
المطبوعة منه - لأن `float_repr` في رست قد يطبع أيضًا. الحامل الأدقّ هو التالي.)

**الحامل الأدقّ `objfmt18_double_to_string`** (على `origin/conformance/corpus`،
التزام `9049acc2`، وليس على فرعي): يمرّ بمسارَي `م"{س:.2ف}"` و`قرب(س, n)` -
وهما لا يمرّان بـ`float_repr`. قياس اليوم:
- على البناء السليم **b1c84fb7**: مطابق لملفه المتوقَّع، **فرق صفر**.
- على البناء المخروب **81804736**: **سقط** (rc 134، لا خرج).

فهو حامل ثانٍ وأدقّ، ويُضاف إلى المجموعة عند الدمج.

**البرامج الأخرى التي سقطت** (أثر جانبي، لا حوامل): `conf190_float_exponent`،
`11_fstring`، `55_int_to_float`، `130_math_abs`، `134_math_trig`،
`205_arith_edges`، `233_random_seed`، `243_exception_flow`،
`270_float_alloc_loop`.

## سطح الترميز في FileUtils: موزِّع لا منطق (2026-12-30)

قبل نقل «سطح اللغة» في `FileUtils.cpp` قُرئ مساره: `alif_decodeLocale`
→ `alif_decodeLocaleEx`، وهذه **تفوّض** في كل فرع تقريبًا:

- `ALIF_FORCE_UTF8_LOCALE` ← `alif_decodeUTF8Ex`
- `ALIF_FORCE_UTF8_FS_ENCODING` ← `alif_decodeUTF8Ex`
- `utf8Mode >= 1` ← `alif_decodeUTF8Ex`
- والباقي (فرع ويندوز، و`FORCE_ASCII`) ينتهي أيضًا إلى `alif_decodeUTF8Ex`

أي أن **المنطق الحقيقي في مُرمِّز UTF-8 لا هنا**، وما في FileUtils توزيع
و`surrogateescape` وحدود. وهذا يغيّر خطة النقل: نقل `FileUtils` وحده ينقل
الموزِّع ويترك العمل الفعلي في مكانه، فلا مكسب في الأسطر ولا في المخاطرة.

**الخطوة الصحيحة**: إحصاء `alif_decodeUTF8Ex`/`encode` أولًا (أين تعيش، كم سطرًا،
ومن يبلغها)، ثم قرار: تُنقل مع الموزِّع معًا، أو يُترك الاثنان حتى تأتي عائلة
الترميز. نقل الموزِّع وحده جسر جديد بلا فائدة - وهو عكس درس جسر العائم.

## مُرمِّز UTF-8: في الحزمة نصفُه، والنصف الآخر هو المطلوب (2026-12-30)

`alif_decodeUTF8Ex` (`UStrObject.cpp:3227`) ينتج **`wchar_t*`** مع
`AlifErrorHandler_` (صارم / surrogateescape / surrogatepass) - وهو ما يبلغه
`alif_decodeLocale` من FileUtils.

**ما في `rust-port/ustr` اليوم**: `alifRustUStr_decodeUTF8`، وينقل **مسار
النجاح الصارم فقط** (`errors == nullptr`)، وأي حالة أخرى يعيدها إلى ++C عبر
`alifRustC_decodeUTF8Ref`. أي أن الحزمة تعرف UTF-8 → UStr، ولا تعرف
UTF-8 → `wchar_t` ولا أنماط معالجة الخطأ.

**فالنقل التالي** إضافة `decodeUTF8Ex` إلى حزمة ustr: نفس المفكّك، بمخرج
`Vec<u32>` (كودات) بدل UStr، وثلاثة أنماط خطأ. المكسب: `alif_decodeLocaleEx`
يصبح موزِّعًا إلى رست بدل موزِّع إلى ++C، ويختفي فرع `decode_currentLocale`
الذي يعتمد على `mbstowcs` وحالة اللغة المحلية.

**لم يُنقل بعد**، ولم يُقس؛ أول ما يُقاس: هل البوابة تبلغ `alif_decodeUTF8Ex`
أصلًا (تخريب، والبصمة تتحرك أولًا)، وكم مستدعيًا له خارج FileUtils.

### تخريب `alif_decodeUTF8Ex`: يكسر البناء نفسه (2026-12-30)

`if (_s) return -1;` في أول `alif_decodeUTF8Ex` (`UStrObject.cpp:3227`) لم ينتج
ثنائيًا: **فشل البناء عند خطوة التجميد** (`freeze failed: GetPath`)، والبصمة بقيت
**67c4fb8b** كما هي - فلم تُقرأ نتيجة، وهذا هو الغرض من فحص البصمة أولًا.

**ما يقوله ذلك**: الدالة **حيّة في زمن البناء**، لأن خطوة freeze تفكّ ترميز مسارات
عند التجميد. لكن السؤال الذي يهم (هل تبلغها برامج المجموعة في زمن التشغيل) لم
يُجب: تخريب الدالة كلها يقتل البناء قبل أن يُقاس شيء.

**التخريب التالي يجب أن يكون أضيق**: تعطيل فرع `surrogateescape` وحده (أو مسار
`wchar_t` بعد التحقق)، فيبقى البناء سليمًا وتُقاس البوابة. هذا يُثبت أن «التخريب
الأول» ليس دليلًا على عدم الحياة، بل على أن الموضع أعمق من أن يُخرب كاملًا.

### محاولة ربط decodeUTF8Ex: فشلت عند التجميد (2026-12-30)

الجسر أُضيف: `alifRustUStr_decodeUTF8Ex` في الحزمة (مرور أول للعدّ بلا تخصيص،
ثم مرور يملأ مخزونًا يحجزه ++C بـ`alifMem_dataAlloc`، ومُقيَّد بـ
`#if SIZEOF_WCHAR_T == 4` حتى يبقى جسم ويندوز الأصلي كما هو)، و
`alif_decodeUTF8Ex` في `UStrObject.cpp` يفوّض إليه.

**النتيجة: فشل البناء عند التجميد، والعملية قُتلت (`Killed`، أي OOM)**، والبصمة
بقيت **67c4fb8b**. فلم تُقرأ بوابة، ولم يُنتج ثنائي.

**السبب المرجَّح** (لم يُثبت بعد): `decode_step` يعيد `Ok((0, i + pos))` عند فشل
المفكّك بعد موضع > 0، أي محرفًا صفريًّا مع تقدّم - وهذا خطأ في القيمة لا في
التقدّم. ومعه يمكن أن يخرج العدّاد برقم أكبر من الحقيقي، فيُحجز مخزون ضخم
ويُقتل التجميد. الإصلاح: أن تفكّ `decode_step` محرفًا واحدًا فكًّا كاملًا بدل
الاعتماد على استدعاء المفكّك الكامل على البقية.

**الاستعادة**: المصدر أُعيد، والبناء أعاد **67c4fb8b** نفسه. الشجرة نظيفة عدا
إضافة الحزمة.

## Import.cpp: السجل حيّ، والبحث بالاسم ميت في القياس (2026-12-30)

تخريبان على نفس البناء، والبصمة تُفحص قبل قراءة أي نتيجة:

**١. `alifImport_getModule` يعيد nullptr دائمًا** (`Import.cpp:100`).
البصمة **e32bbe70 ← ee36566e**، ثم البوابة: **882 نجاحًا، 0 فشل** - لا شيء تغيّر.
أي أن **البحث عن وحدة بالاسم في زمن التشغيل لا يبلغه أي برنامج في المجموعة**.

**٢. `alifImport_addModuleRef` يعيد nullptr** (`Import.cpp:144`).
البصمة **e32bbe70 ← bcab38fe**، ثم البوابة: **0 نجاح، 889 فشل** - كل برنامج يسقط.

**الخلاصة**: ما يبلغه كل برنامج هو **تسجيل الوحدات** (addModuleRef وما حولها)، لا
البحث عنها بالاسم. وهذا يحدّد ما يمكن نقله بأمان: تسجيل الوحدات عمل حيّ ومقاس،
وآلة الامتدادات (`dlopen`، `ExtensionsCacheValue`، سياق الحزمة) لا يبلغها شيء في
هذه المجموعة - تمامًا كمسار فتح الملفات في FileUtils.

**الاستعادة**: المصدر أُعيد، والبناء أعاد **e32bbe70** نفسه. الشجرة نظيفة.

## سطح ويندوز في PosixModule: فروع داخل دوال مشتركة، لا وحدة منفصلة (2026-12-30)

قبل نقل «النصف الويندوزي» (738 سطرًا) قيس شكله: كتل `#ifdef _WINDOWS` هناك
**ليست دوالًا مستقلة** بل فروع داخل دوال تعمل على المنصتين - مثل معالجة
`FILE_ATTRIBUTE_DIRECTORY` و`FILE_TYPE_PIPE` داخل دالة stat واحدة.

**الأثر على النقل**: لا يمكن «نقل النصف الويندوزي» وحده؛ نقل الدالة ينقل
الفرعين معًا. فأي تقدير يقول «738 سطرًا ويندوزية قابلة للنقل» يخفي أن العمل
الحقيقي هو الدالة كاملة، وأن الفرع اللينكسي منها هو ما تُثبته البوابة والفرع
الويندوزي هو ما لا يُثبت إلا ببناء ويندوز.

**الترتيب الصحيح**: تُنقل الدالة كاملة حين تُنقل، مع الحفاظ على الفرعين، ويُقال
أي فرع أثبتته أي بوابة. وأي دالة لا يبلغها شيء في المجموعة (كما في
`alifImport_getModule`) لا تُنقل أصلًا - تُسجَّل.

## أنواع التخريب: أي نوع يعطي رقمًا وأي نوع يعطي مسارًا مُثبتًا (٣٠ ديسمبر)

**اختيار التخريب نفسه قرار قياس.** التخريب الذي يكسر الإقلاع يثبت المسار ويمنع
الرقم؛ والتخريب الذي يلمس مسارًا مغطّى في المجموعة وغير حرج للإقلاع يعطي الرقم.
فالتخريب يُختار على «أقرب مسار مغطّى في المجموعة»، لا على «أوضح كسر».

الأنواع الثلاثة، وكل تخريب في هذه الحارة مسجَّل بأحدها:

| النوع | الشكل | ماذا يُقاس به | دليل من هذه الحارة |
|---|---|---|---|
| **١: دالة تُرجع قيمة** | تُرجِع **قيمة غلط محدّدة** — لا ثابت، لا `عدم` | رقم: برامج بالاسم تسقط | `alifRustBuf_read1` قراءة قصيرة ببايت: **٥٧٣/٢**، والاثنان في `examples/`; `_textIOWrapper_readline`: **٥٠١/٧٨** والمجموعة تُقلع; `initAlifConfig` وضع العزل: **٠/٢٣٩** مقابل ٢٣٩/٠ |
| **٢: دالة حارسة** | تُرجِع **العكس** — تُفوّت ما يجب منعه | رقم، أو كشف ثقب تغطية بصمتها | `alifRustGIL_init` يتخطّى التهيئة ثم يفحص: `Aborted` ورمز ١٣٤ و«GIL INVARIANT: after init»; وتخريب مسار الإنهاء **لم يُطلق الفحص**، أي أن `alifEval_finiGIL` لا يُنفَّذ في تشغيل عادي — الثقب ظهر بغياب الصرخة لا بحضورها |
| **٣: دالة على مسار الإقلاع** | لا تُخرَّب | مسار مُثبت، بلا رقم | `_bufferedReader_readAll` تخريب كامل: **٠/٥٧٥** (كل بدء يسقط)، و`initAlifValues` يرجّع ٠: كل بدء يفشل بـ`Fatal Alif error: error evaluating initial values` ورمز ١. الحكم «حيّة ومنقولة» يبقى صحيحًا، لكن دليله المسار لا العدد |

**حالتان رابعتان لا تُعطيان رقمًا ولا مسارًا، وتُسجَّلان كإبطال لا كنتيجة:**

- **مسار غير مُبلَغ:** تخريب من النوع ١ لا يحرّك شيئًا. `readFast` بقراءة قصيرة
  بقيت **٥٧٤/٠**. الحكم «غير قابلة للبلوغ»، والسبب وُجد في المرجع لا في المدونة
  (`readGeneric` معلَّقة). الصمت هنا ليس نجاحًا.
- **بناء لم يُعِد الربط أو ملفّ خاطئ:** تخريب `_alifErr_printEx` أعطى «لم يتغيّر
  شيء» مرتين، والسبب أن البناء لم يُعِد الربط؛ وبتخريب خمس دوال `_io` إلى
  `nullptr` في البناء الافتراضي لم يتغيّر شيء لأن أجساد ++C كانت لا تزال مربوطة.
  **كل تخريب يُلحق به علامة في البناء نفسه** (متغيّر بيئة، أو `SABOTAGE_<name>`
  يُتحقَّق منه بـ`nm` في الأرشيف)، وإلا فـ«لم يتغيّر السلوك» و«لم يصل التغيير»
  لا يُفرَّق بينهما.

## درس تنسيق: `opcode-emission` اتصلح مرتين في يوم واحد (٣٠ ديسمبر)

الوظيفة كانت حمراء، واتشخصت واتصلحت مرتين بالتوازي: **حارة البناء** وحارة الـformatter
وصلتا لنفس السبب ونفس الإصلاح بلا أن تعرف إحداهما بالأخرى. التشخيص كان صحيحًا في
الحالتين - وهذا بالضبط ما يجعل التكرار خطيرًا: **الخطأ لا يظهر في النتيجة، بل في
الوقت**، ويظهر كتضارب دمج بعد ساعات.

التشخيص المشترك (مسجَّل هنا لأن الأولوية لمن يملك الملف):
- `[drift]`: المترجم يصدر `DELETE_GLOBAL (62)` و`UNPACK_EX (113)` وليسا في
  `benchmarks/eval/opcode-emission.txt`. **لكل منهما ذراع رستي** (`evalLoop.rs:1430`
  و`:2222`)، فليسا ثقب نقل: المجموعة كبرت وخط الأساس لم يُحدَّث.
- `[stale exception]`: `MAP_ADD` صار له ذراع (`evalLoop.rs:2264`)، فاستثناؤه في
  `EXCEPTIONS` يكذب. **استثناء يعيش أطول من سببه أسوأ من لا استثناء**، لأنه يحجب
  الثقب القادم خلف أخضر.

**القاعدة المستفادة:** قبل أن تأخذ مهمة CI مشتركة، **اسأل من يملك الملف**؛ وملكية
`scripts/` و`.github/` للين البناء لا لمن يمرّ بها. الفرع `ci/opcode-emission` أُغلق
لصالح `a8ff5b31` على `main`.

## تعارض أسماء الجسور: القائمة الكاملة والنمط (٣٠ ديسمبر)

المولِّد صار يطبع **الترويسة** التي يعيش فيها كل اسم متعارض، لأن «هذان يتعارضان»
بلا ملف تُرسل القارئ إلى بحث يدوي في `Include/`. والجرد الكامل:

| الاسم العام (`Main/`) | النظير الذي يأخذ الخيط (`Core/`) |
|---|---|
| `alifDict_getItemWithError(AlifObject*, AlifObject*)` | `_alifDict_getItemWithError(AlifThread*, AlifObject*)` |
| `alifDict_next(…, 4 وسائط)` | `_alifDict_next(…, 5 وسائط، AlifHashT*)` |
| `alifErr_clear()` | `_alifErr_clear(AlifThread*)` |
| `alifErr_exceptionMatches(AlifObject*)` | `_alifErr_exceptionMatches(AlifThread*, …)` |
| `alifErr_format(…)` | `_alifErr_format(AlifThread*, …)` |
| `alifErr_getRaisedException()` | `_alifErr_getRaisedException(AlifThread*)` |
| `alifErr_print()` | `_alifErr_print(AlifThread*)` |
| `alifUStr_asUTF8String(…)` | `_alifUStr_asUTF8String(…)` |

**النمط ليس صدفة:** كل تعارض هو **واجهة عامة في `Main/` ونظيرها الذي يأخذ الخيط
في `Core/`**. فالتسمية الصحيحة تفصل الطبقتين لا الأسماء: بادئة من مسار الترويسة
(`Main_` / `Core_`) تحلّ الثمانية بقاعدة واحدة، بدل ثمانية قرارات يدوية. وهذا هو
الإصلاح المطلوب قبل أن يصير الوضع الصارم افتراضيًا وتنزل سقّاطة
`scripts/bridges_regen_baseline.txt` من ٨ إلى ٠.

## مسح سطح مُعامل الخطأ في `UStrObject.cpp`: التخريب لم يحرّك البوابة (٣٠ ديسمبر)

**السؤال:** هل يمرّ أي برنامج في المجموعة باسم مُعامل خطأ إلى `انكوّد`/`فكّ_الترميز`؟
الجواب يُقاس لا يُقدَّر، لأن `alif_getErrorHandler` هي باب كل تلك المسارات.

**التخريب (نوع ١: قيمة غلط محددة، لا ثابت ولا `عدم`):** في البناء المُشحون،
`strcmp(_errors, "ignore")` ترجع `Alif_Error_Replace` بدل `Alif_Error_Ignore` -
أي أن كل برنامج يطلب «تجاهل» يحصل على «استبدال»، وهو فرق مخرَج لا اختلاف سرعة.

**التحقق من وصول التخريب قبل قراءة النتيجة:** بصمة الثنائي تحرّكت
`bec55890` ← `0fc20333`. فالقياس على ثنائي فيه التخريب فعلًا.

**النتيجة: البوابة لم تتحرك. ٩١٥ ناجحًا / ٠ فاشل، الشظايا ٢٣٠/٢٢٩/٢٢٧/٢٢٩ - نفس
الرقم قبل التخريب بالحرف.**

**الحكم: السطح غير مُبلَغ، لا أن الدالة ميتة.** الفرق مهم: `alif_getErrorHandler`
تُنادى من أربعة مواضع في الملف (`:2665`، `:3061`، `:4628`، `:4803`)، لكن كلها
تصل إليها بمُعامل فارغ (الافتراضي `strict`) أو لا تصل: **لا برنامج في المجموعة
يمرّر اسم مُعامل خطأ.** ونقل دالة لا يبلغها شيء يضيف صيانة بلا اختبار - وهو
القرار الذي اتُّخذ قبل الآن في `readFast` و`readImpl`.

**الخطوة التي تفتح الشريحة:** برنامج واحد تحت `examples/` ينادي `انكوّد` بمُعامل
خطأ، ويُتحقق أن التخريب يغيّر مخرَجه. ساعتها يصير للدالة دليل بلوغ، ويجوز نقلها.

## `uStr_repeat` مغطّاة لكن برنامجين فقط (٣٠ ديسمبر)

**التخريب قبل النقل، نوع ١ (قيمة غلط محددة):** في فرع تكرار حرف واحد،
`memset(to, fill_char, len - 1)` - أي أن `"ا" * ٣` يعطي حرفين.

**التحقق:** البصمة `74a3e8ae` ← `a3f1fb51` قبل قراءة النتيجة.

**النتيجة: ٩١٥ ناجحًا و٢ فاشلان** (١/٠/١/٠) من ٩١٧. وبعد الاسترجاع: البصمة عادت
`74a3e8ae` بالحرف.

**الحكم: مغطّاة، وتغطيتها رقيقة** - برنامجان فقط. وهذا فرق يُسجَّل: «مغطّاة» ليست
«مغطّاة جيدًا». تخريب يُسقط برنامجين يعني أن نقله مُبرهن، لكنه لا يعني أن أي عيب
آخر فيه سيُرى؛ وفرع `_alifBytes_repeat` (النص الأطول من حرف) لم يُقس بعد ويلزمه
تخريب مستقل.

**ترتيب الشريحة القادمة يبقى:** `uStr_subScript` (مساران مقيسان: ٦ و١٦) ثم
`alifUStr_new` (١٨ مستدعيًا) - وكلاهما أكبر من نافذة واحدة.

## شريحة النص العامة نُقلت إلى رست، والتخريب أعطى نفس العدد (٣٠ ديسمبر)

**المنقول:** الحالة العامة لـ`uStr_subScript` (خطوة ≠ ١) إلى `alifRustUStr_sliceStep`:
حساب أكبر محرف (الذي يحدّد نوع تمثيل الناتج)، ثم بناء الناتج، ثم الكتابة بموضعها.
**والباقي في C بدائيتان فقط**: `alifRustC_ustrReadChar` و`alifRustC_ustrWriteChar` -
قراءة خانة وكتابتها، تمثيل لا منطق.

**قبل النقل (في ++C):** تخريب `cur += step` ← `cur += 1` أسقط **١٦ برنامجًا** على
مقام ٩١٥، والبصمة `90be9c82` ← `b7f88e03`.

**بعد النقل:** البوابة ٩١٧/٠ والبصمة `4b375179`. ثم نفس التخريب **في جسم رست**
أسقط **١٦ برنامجًا** أيضًا (٥/٢/٣/٦)، والبصمة `4b375179` ← `89c8c207`. وبعد
الاسترجاع: البصمة عادت `4b375179` بالحرف.

**دقة لازمة في التقرير:** توزيع الفشل على الشظايا اختلف (٣/١/٦/٦ قبل، ٥/٢/٣/٦ بعد)
لأن المجموعة كبرت من ٩١٥ إلى ٩١٧ بين القياسين، فتوزيع البرامج على الشظايا تغيّر.
**المجموع هو ما يُقارن، لا التوزيع** - ومقارنة أسماء البرامج بين أساسين مختلفين
لا تصح.

**وبهذا صار لـ`uStr_subScript` مساران من ثلاثة منقولين ومُبرهنين**، والثالث
(خطوة = ١) تفويض إلى `alifUStr_subString` فيُقاس معها.

## سدّ الرموز كشف أن `time_def.cpp` لا يُصرَّف على ويندوز (٣٠ ديسمبر)

بعد أن أضافت لين البناء `modules/time_def.cpp` إلى `AlifCore` و`FreezeModule` (وهو
الصح لسدّ الرموز)، صار المشروع يصرّفه - **وسقط التصريف**:

```
time_def.cpp(94,6):   error C3861: '_alifTime_asTimeSpec': identifier not found
time_def.cpp(109,24): error C2065: 'CLOCK_MONOTONIC': undeclared identifier
time_def.cpp(109,41): error C2065: 'TIMER_ABSTIME': undeclared identifier
time_def.cpp(109,8):  error C3861: 'clock_nanosleep': identifier not found
time_def.cpp(242,19): error C3861: 'timegm': identifier not found
time_def.cpp(255,34): error C2039: 'tm_zone': is not a member of 'tm'
time_def.cpp(276,21): error C2039: 'tm_gmtoff': is not a member of 'tm'
```

**وهذا يوضح حدّ الحارس على مستوى الرمز:** الحارس يثبت أن الملف موجود في القائمة،
ولا يثبت أن الملف يُصرَّف على المنصة. **الاثنان لازمان ولا يُغني أحدهما عن الآخر.**

**ولم أكتب الفروع الويندوزية عمياء.** التصحيح يحتاج بدائل: `timegm` ← `_mkgmtime`
(واحد لواحد)، و`clock_nanosleep` ← مؤقّت انتظار (ليست واحدًا لواحد: الفرق بين
مهلة مطلقة ومهلة نسبية يُخطئ فيه المرء بسهولة)، و`tm_zone`/`tm_gmtoff` تحت
`HAVE_STRUCT_TM_TM_ZONE`. **الثلاثة تُتحقَّق ببناء ويندوز فقط، ولا يوجد MSVC هنا** -
فكتابة كود يُصرَّف ويؤجّل خطأً بصمت أسوأ من بناء أحمر يقوله.

**الطريق الآمن:** المرآة من المرجع - `source/Modules/TimeModule.cpp:209` تعرّف
`timegm` بنفسها، فهي الجواب لسؤال «كيف يفعلها المرجع على هذه المنصة».

## `alifUStr_new`: المسار مغطّى لكنه حرج للإقلاع - تخريبان من النوع ٢ (٣٠ ديسمبر)

**خط الأساس بعد الدمج على `bd0e541a`:** ثنائي `57a40ff6`، البوابة **917/0**
(شرائح ٢٣٠/٢٣٠/٢٢٩/٢٢٨ من ٩٢٧ برنامجًا - المجموعة كبرت من ٩١٧ إلى ٩٢٧ بالدمج).

**التخريب ١ (نوع ٢):** `ALIFUSTR_STATE(unicode).ascii = isAscii` ← `= 0` دائمًا.
البناء سقط في مرحلة freeze:
```
Fatal Alif error: alifCore_builtinsInit: فشل في إضافة الأخطاء إلى فهرس الضمنيات
freeze failed: GetPath
```
**التخريب ٢ (نوع ٢):** بايت النهاية في مسار ASCII `((char*)data)[_size] = 0` ← `'#'`.
**نفس السقوط، نفس الموضع بالحرف.**

**الحكم على هذا المسار: مُثبتة بالإقلاع، بلا رقم.** (لا «مُثبتة» وحدها، ولا «غير مثبتة».)

**القراءة:** فرع ASCII في `alifUStr_new` يُنفَّذ أثناء تهيئة الضمنيات، وبايت النهاية
يُقرأ **بعد الطول** في ذلك المسار (وإلا ما كان `'#'` غيّر شيئًا). **فالمسار مُثبَت
الحياة، والرقم غير متاح - وهذا هو تعريف النوع ٢ بالضبط، لا فشل في القياس.**

**وفي هذا درسٌ عن التخريب نفسه:** التخريب الأول مرّ ببناء «ناجح» بلا أن يتحرك
بصميم الثنائي (`57a40ff6` قبل وبعد). السبب: `sed -i` هنا لا يحدّث زمن التعديل،
فـ`make` رأى الكائن أحدث من المصدر وتخطّاه. **لولا قاعدة «البصمة لازم تتحرك قبل
تفسير النتيجة» لكان هذا رقمًا كاذبًا.** بعد `touch` صار البناء يسقط فعلًا.
**قاعدة عملية: بعد أي تعديل يدوي، `touch` الملف قبل البناء.**

**وأثر ذلك على النقل:** لا يوجد عدد لهذا المسار. **الإثبات البديل هو تطابق الفشل:**
نفس التخريب يجب أن يُسقط البناء في **نفس الموضع** قبل النقل وبعده. لو صار أخضر
بعد النقل فالجسم المنقول غير موصول أو هناك نسخة أخرى حيّة.

## نقل `alifUStr_new` إلى رست - إثبات تطابق الفشل (٣٠ ديسمبر)

**ما انتقل:** اختيار النوع وحجم الرأس من `_maxChar`، وفحص الطول السالب، وفحص الفائض
`size > (SIZET_MAX - structSize) / charSize - 1`، وكتابة بايت النهاية.
**ما بقي في ++C:** تخطيط الكائن وحده - `alifRustC_ustrAllocCompact` (تخصيص +
`alifObject_init` بالـ`_alifUStrType_`)، `alifRustC_ustrSetState` (الطول والبصمة
والحالة وutf8)، و`alifRustC_ustrWriteChar` لخانة واحدة. و`alifRustC_ustrMaxUnicode`
بجوار `#define MAX_UNICODE` نفسه، فلا ثابتان يفترقان.

**الإثبات (تطابق الفشل، لأن المسار حرج للإقلاع):**
| | قبل النقل (جسم ++C) | بعد النقل (جسم رست) |
|---|---|---|
| التخريب | `((char*)data)[_size] = '#'` | `alifRustC_ustrWriteChar(obj, size, b'#')` |
| النتيجة | `alifCore_builtinsInit: فشل في إضافة الأخطاء إلى فهرس الضمنيات` ← `freeze failed: GetPath` | **نفس الرسالتين، نفس الموضع** |

**الحكم: مُثبتة بالإقلاع، بلا رقم.** الجسم المنفَّذ بعد النقل هو المنقول - لأن تخريبًا
في رست أسقط البناء حيث أسقطه تخريب ++C بالحرف.

**البوابة بعد النقل:** **ناجح ٩٢٠، فاشل ٠، المقام ٩٣٠** (شرائح ٢٣١/٢٣١/٢٢٩/٢٢٩)،
ثنائي `36e327e7`. **مطابقة لما قبل النقل بالحرف: لا انحدار.**

**وتصريف:** ماكروات `ALIFUSTR_LENGTH/HASH/STATE` معرَّفة داخل `UStrObject.cpp` لا في
الترويسة، فاستعمالها من `rust-port/ustr/bridges.cpp` لا يُصرَّف - الجسر يكتب
`u->base.length` وحقول الحالة مباشرة.

## نقل `uStr_repr` إلى رست - تغطية ١٠٠ برنامج (٣٠ ديسمبر)

**التخريب (نوع ١):** موضع علامة الإغلاق `osize - 1` ← `osize - 2` في فرع «بلا هروب».

| | قبل النقل (جسم ++C) | بعد النقل (جسم رست) |
|---|---|---|
| البصمة | `36e327e7` ← `d7c8abe1` | `8fc1b977` ← `911800db` |
| الساقط | **١٠٠** (شرائح ٢٣/٢٩/٢٥/٢٣) | **١٠٠** (شرائح ٢٣/٢٩/٢٥/٢٣) |

**التوزيع على الشرائح مطابق بالحرف، لا المجموع وحده - وهذا أقوى من تساوي العدد:**
لو كان الجسم المنفَّذ غير المنقول لتغيّر التوزيع مع تغيّر الترتيب داخل الشرائح.

**ما انتقل:** عدّ الإخراج، واختيار `maxch`، وقرار `quote` و`changed`، وفحص الفائض.
**ما بقي في ++C:** `ucs1Lib_repr`/`ucs2Lib_repr`/`ucs4Lib_repr` (كتابة الهروب)،
و`_alifUStr_fastCopyCharacters` - عبر جسرين.

**ودرس الجسور:** `alifRustC_ustrIsPrintable` و`alifRustC_ustrReprEscape` **كتبتهما
في `UStrObject.cpp` لا في `bridges.cpp`**، لأن `ucs1/2/4Lib_repr` معرَّفة هناك ولا
تُرى من ملف آخر. **مكان الجسر يحدده مكان الرمز الذي يلفّه، لا العكس.**

**البوابة بعد النقل:** **ناجح ٩٢٠، فاشل ٠، المقام ٩٣٠** (٢٣١/٢٣١/٢٢٩/٢٢٩)،
ثنائي `8fc1b977` - لا انحدار.

## `uStr_compareCpp`: دود ميت في كل ملفات البناء في الشجرة (٣٠ ديسمبر)

**لم يُنقل، لأنه لا يُصرَّف.** والأدلة أربعة، كلها مقيسة:

1. **مستدعٍ واحد فقط**: `uStr_compare` في فرع `#else` من `#if defined(ALIF_RUST_USTR)`.
2. **العلم مفروض لا اختياري**: `linuxBuild/Makefile:182` → `USTR_DEF = -DALIF_RUST_USTR=1`،
   وتعليق السطر ٤١٦ يقول إن مخرج `USE_RUST_USTR=0` كان ميتًا.
   و`scripts/build-reference.sh:15`: «`USE_RUST_USTR=1` إجباري، وليس اختيارًا».
3. **الرمز غير موجود في الكائن أصلًا**: `nm linuxBuild/build/obj/.../UStrObject.o | grep compareCpp`
   → لا شيء. **الدالة `static` بلا مستدعٍ، فلا يصدرها المصرّف** - فهي ميتة عند
   التصريف لا عند الربط فقط.
4. **تخريبها لا يحرّك شيئًا**: `return 1;` في أول جسمها + `touch` + إعادة بناء كاملة
   → الكائن `563515c7` **بنفس البصمة**، والثنائي `8fc1b977` **بنفس البصمة**.
   (وقبل تفسير ذلك تحققت أن الكائن أُعيد تصريفه فعلًا: زمن تعديله ٢٢:٠٢.)

**الحكم: دود ميت - ١١١ سطرًا لا تدخل أي بناء في الشجرة، وليست عمل نقل.**
**وقرار حذفها ليس لي:** حذفها يخصّ مالك `UStrObject.cpp`، و`main` تقرر.
**ولا تُحذف بلا هذا القياس**، لأن «لا مستدعي» في نص المصدر ليست دليلًا (راجع
`_alifUStr_transformDecimalAndSpaceToASCII`).

**والسلوك نفسه منقول أصلًا**: `alifRustUStr_compare` في `rust-port/ustr/src/lib.rs:275`
هو المسار الحيّ.

## حذف `uStr_compareCpp` (١١١ سطرًا) - ٣٠ ديسمبر

**قرار main، مبنيًّا على القياس الأربعة أعلاه لا على «لا مستدعٍ في النص».**

**الدليل الحاسم:** `nm` على `UStrObject.o` لا يجد الرمز **قبل الحذف ولا بعده** -
`static` بلا مستدعٍ لا يصدره المصرّف، فالدالة كانت ميتة عند التصريف لا عند الربط.

**والبصمة لم تتحرك بعد الحذف: `8fc1b977` قبل الحذف وبعده.** أي أن الحذف لم يمسّ
سلوكًا، لأن السلوك لم يكن في الثنائي أصلًا. والبوابة **٩٢٠/٠ من ٩٣٠** بنفس التوزيع
(٢٣١/٢٣١/٢٢٩/٢٢٩).

**الأسطر المحذوفة من ++C: ٢٠٦ ← ٣١٧.**

**والفرق بين هذا الحذف وحذف `_alifUStr_transformDecimalAndSpaceToASCII`:**
ذاك بدا صفر الاستعمال في ملف واحد وهو حيّ يُنادى من `FloatObject.cpp` و
`LongObject.cpp`؛ وهذا مقيس بالكائن والثنائي. **الحذف بالقراءة ممنوع، وبالقياس مسموح.**

## `uStr_splitImpl` ليست شريحة: لا باب لها من اللغة (٣٠ ديسمبر)

**قياس ببرنامج ألف واحد على المرجع وعلى ثنائينا:**

| العملية | المرجع `alif_cpp` | ثنائينا |
|---|---|---|
| `"ابج ابج".استبدل("ا", "X")` | `Xبج Xبج` (٠) | `Xبج Xبج` (٠) |
| `"ا,ب,ج".انقسم(",")` | **`خطأ_صفة: الكائن 'نص' لا يملك هذه الصفة 'انقسم'`** | نفس الخطأ |

**`انقسم` غير موجودة في اللغة أصلًا - المرجع نفسه يرفضها.** فـ`uStr_splitImpl` لا
باب لها من برنامج ألف، ونقلها مكسبه صفر. **وكنت قلت «مساره مغطّى» وهذا كان خطأً
مني: التغطية تُقاس ببرنامج لا بالاسم في الملف.**

**التالي: `استبدل` - وهي شغالة فعلًا. لكن `uStr_replace` ليست في `UStrObject.cpp`؛
تنفيذ الاستبدال في ملف آخر، ويُحدَّد قبل النقل.**

## `--redefine-sym` والنداءات الداخلية: الفرضية سقطت بالقياس (٣٠ ديسمبر)

**الفرضية التي خطرت وأنا أفحص `alifUStr_replace_cpp`:** لو `objcopy --redefine-sym`
يعيد تسمية **التعريف والاستدعاءات جوّه نفس الكائن**، فالنداءات الداخلية تبقى على
جسم ++C، ويصير «منقول» منقولًا جزئيًّا حسب مَن ينادي.

**القياس على `linuxBuild/build/UStrObject_rustc.o` (الكائن بعد إعادة التسمية):**

1. **النداء داخل `unicode_replace`** (المكان `1b66`) يستهدف
   `_Z16alifUStr_replaceP10AlifObjectS0_S0_l` - **الاسم المجرّد، لا `_cpp`**.
   فيُحلّ عند الربط إلى `switch.cpp:90` ← **رست**.
2. **لا يوجد ولا ارتساب واحد يستهدف رمزًا لاحقته `Cpp`** في الكائن كله.
3. خمسة تعريفات `_cpp` موجودة (أصل ++C بعد إعادة التسمية)، **ولا نداء داخلي يصلها**.

**النتيجة: الفرضية خاطئة. `--redefine-sym` يعيد تسمية التعريف وحده، والنداءات
الداخلية تبقى على الاسم المجرّد، فتصل إلى المفتاح ثم إلى رست. فالنقل كامل لا جزئي.**

**والباقي الصغير:** تعريفات `_cpp` تبقى في الثنائي بلا مستدعٍ - وزن ميت مرشَّح
للتنظيف لاحقًا، لا فجوة في النقل.

**والدرس:** فرضية بدت خطيرة (صنف كامل من «المنقول» غير منقول) سقطت بأمر واحد على
كائن. **القياس قبل التصعيد، ولو الفرضية كانت مقنعة.**

## 2026-12-31: `alifUStr_copyCharacters` دود ميت - حُذف بالقياس

**الحذف:** ٤٩ سطرًا من `UStrObject.cpp` وسطران من `UStrObject.h` (الإعلان). صفر مراجع
للاسم في `source/` و`rust-port/` كليهما، لا نداء ولا عنوان دالة ولا سلسلة `dlsym`.
**القياس:** البصمة **`99a98b59`** والحجم **٩٬١٤٠٬٢٩٦ بايت** قبل الحذف وبعده بالضبط -
أي أن الحذف لا يحرّك الثنائي المُشحون. والرمز غير موجود في الثنائي أصلًا، ولا في كائن
`UStrObject.o` بعد تصريف كامل نظيف. **البوابة على ثنائي الحذف: ٢٣١/٢٣١/٢٢٩/٢٢٩ = ٩٢٠/٠.**

**لماذا لم يكفِ `nm` وحده:** الرمز كان يظهر `T` في كائن قديم، و`T` لا يعني حياة لدالة
عمومية (خلافًا لـ`static`). الحكم جاء من المراجع ثم من تطابق الثنائي، لا من `nm`.

## 2026-12-31: تحذير - نصف رست من `richCompare` لم يكن مدفوعًا، و`cd2137ad` لا يربط

`alifUStr_richCompare` في ++C صار **غلافًا بثلاثة أسطر** ينادي `alifRustUStr_richCompare`،
والمنطق كله في `rust-port/ustr/src/lib.rs`. **لكن أسطر رست (١٠٦) كانت في الشجرة غير
مُودَعة**، فالالتزام المدفوع `cd2137ad` **لا يربط**: البناء يسقط بـ
`undefined reference to alifRustUStr_richCompare` عند `build/freezemodule`.
أُودِعت الآن في التزام مستقل، والبناء والبوابة خضراوان بعدها.

**الدرس:** شريحة تُقاس على شجرة عمل ثم تُودَع نصفها = شجرة مدفوعة لا تُبنى. كل قياس
بوابة يُنسب إلى التزام يبني، لا إلى شجرة عمل.

**ولم يُنفَّذ بعد:** تثبيت الأعلام وبناء مجلدين و`cmp`. **الخطوة القادمة، وهي رخيصة:**
`strip = "debuginfo"` في `[profile.release]` لكل crate، ثم بناء، ثم مقارنة الحجم
و`cmp` بين مجلدين.

## `alifUStr_findChar`: التخريب علّق البوابة، والمسار حيّ لكنه ليس أداة عدّ (٣٠ ديسمبر)

**التخريب (نوع ١):** `return _start + result;` ← `_start + result + 1` (إزاحة بمقدار واحد).

**ما حدث:**
- **البصمة تحرّكت**: `e213794d` ← `e346859f`، والبناء نجح (الإقلاع سليم).
- **والبوابة لم تكمل**: شريحة واحدة (٢٣٢ برنامجًا) تجاوزت ١١٥ ثانية، في حين أن
  الشريحة نفسها تنتهي في **~٨ ثوانٍ** على الثنائي السليم. **الفرق ×١٤ ليس بطئًا،
  بل برامج بتلفّ في حلقة بلا نهاية** (البوابة لها مهلة لكل برنامج، فكل برنامج
  عالق يستهلك مهلته).

**الحكم على المسار: حيّ ومغطّى، لكن التخريب لا يعطي عددًا في نافذة قياس.**
`alifUStr_findChar` على مسار ساخن (البحث عن محرف يستخدمه المحلّل والتقسيم و`في`)،
وإزاحته بواحد تُدخل حلقات لا تنتهي.

**ولهذا أُعيد التخريب، ورجع الثنائي `e213794d` بنفس البصمة.**

**الدرس:** **التخريب الجيد يعطي عددًا في نافذة قياس، لا تعليقًا.** التخريب على مسار
ساخن يُفسد أداة القياس نفسها. **المرشَّح التالي: دالة على مسار أضيق، أو تخريب في
فرع واحد فقط (الاتجاه العكسي مثلًا) بدل تعديل القيمة المشتركة.**

## `alifUStr_richCompare`: تخريب فرع واحد أعطى عددًا - ٧ برامج (٣١ ديسمبر)

**التخريب (نوع ١، فرع واحد فقط):** في حالة `_left == _right`، `ALIF_RETURN_FALSE`
تحت `ALIF_NE/ALIF_LT/ALIF_GT` ← `ALIF_RETURN_TRUE`. **المسار الساخن (مقارنة نصين
مختلفين) بقي سليمًا، والمتغيّر حالة نادرة: نص يُقارن بنفسه.**

**النتيجة: البصمة تحركت `e213794d` ← `aec4692b`، والبناء نجح، والبوابة أكملت:**

| الشريحة | ناجح | فاشل |
|---|---|---|
| ٠ | ٢٣٠ | ١ |
| ١ | ٢٢٨ | ٣ |
| ٢ | ٢٢٧ | ٢ |
| ٣ | ٢٢٨ | ١ |
| **المجموع** | **٩١٣** | **٧** |

**سبعة برامج ساقطة من ٩٣٠، والتوزيع ١/٣/٢/١.** والبرامج الساقطة بالاسم:
`109_sort_key`، `198_dict_rebuild`، `objdict08_holes` (انهيار ١٣٩)، `212_dict_order`،
`dict03_remove_workaround`، `ustr03_compare` - **كلها مقارنة/ترتيب، كما يُتوقع من
مقارنة النص بنفسه.**

**وهذا يثبت القاعدة التي سجّلناها أمس:** التخريب في **فرع واحد** يعطي عددًا، والتخريب
على القيمة المشتركة في مسار ساخن يعطي تعليقًا. **الفرق بين التجربتين ليس الحظ بل
موضع التخريب.**

**الحالة: التخريب أُعيد، والثنائي رجع `e213794d`. الشريحة جاهزة للنقل بعددها.**

## نقل `alifUStr_richCompare` - تخريب واحد، ٧ برامج، ونفس التوزيع قبل وبعد (٣١ ديسمبر)

**ما انتقل:** حالة «النص يساوي نفسه»، و`==`/`!=` عبر `uStr_eq`، وتحويل نتيجة
`uStr_compare` إلى `ALIF_LT..ALIF_GE`.
**ما بقي في ++C:** جسور رقيقة فقط - `alifRustC_ustrTrue/False`،
`alifRustC_ustrEq`، `alifRustC_ustrCompare`، `alifRustC_ustrRichCompareOps`،
`alifRustC_boolFromLong`. **ثوابت العمليات تُقرأ من الجسر لا تُنسخ في رست.**

**الإثبات المزدوج:**

| | قبل النقل (جسم ++C) | بعد النقل (جسم رست) |
|---|---|---|
| التخريب | `ALIF_RETURN_FALSE` ← `TRUE` في حالة التساوي الذاتي | نفس التغيير في جسم رست |
| البصمة | `e213794d` ← `aec4692b` | `364b5313` ← `8a3d7f24` |
| الساقط | **٧** (١/٣/٢/١) | **٧** (١/٣/٢/١) |
| الناجح | ٩١٣ من ٩٣٠ | ٩١٣ من ٩٣٠ |

**والأسماء نفسها في الاثنين:** `109_sort_key`، `198_dict_rebuild`،
`objdict08_holes` (انهيار ١٣٩)، `212_dict_order`، `dict03_remove_workaround`،
`ustr03_compare` - وواحد في الشريحة ٠ (`objlist41_sort` بعد النقل).

**البوابة بعد النقل بلا تخريب:** **٩٢٠/٠ من ٩٣٠** (٢٣١/٢٣١/٢٢٩/٢٢٩)، ثنائي `364b5313`.
**والاسترجاع رجّع نفس البصمة `364b5313`.**

**وعقبتان في التصريف تستحقان التسجيل:**
1. `uStr_eq` **ماكرو** لا دالة عند بناء `ALIF_RUST_USTR` (يوجَّه إلى
   `alifRustUStr_eq`)، فتصريح مسبق له يفشل بـ«redeclared as different kind of entity».
2. `alifRustC_boolFromLong` كان مصرَّحًا مسبقًا في `lib.rs`، فإضافة تصريح ثانٍ تفشل
   بـ`E0428`.

## مسح الثوابت: كل رقم في رست يُقارن بترويسته

الثابت الرقمي المنقول بالنسخ اليدوي من ترويسة ++C خطر صامت: لا انهيار، ولا اختبار يمسكه، وسلوك يتبدّل. حدث مرتين في يوم واحد: `DEF_IMPORT` كُتب ٦٤ وهو ١٢٨، و`DEF_ANNOT` كُتب ١٢٨ وهو ٢٥٦ - والثاني كان حيًّا في `main` من يوم نقل `visitStmt` (أي `عام` مع اسم مستورد كان يرفع خطأ نسق في المكان الخطأ) والكوربس لم يكشفه.

**المسح (٣١ ديسمبر، `b21f0347`):** كل ثابت في `rust-port/compiler/src/symtable.rs` و`lib.rs` قُرئ نظيره من الترويسة وقُورن:

| العائلة | العدد | المصدر | النتيجة |
| --- | --- | --- | --- |
| `ExprK_` | ٢٤ مستعملًا | `AlifCore_AST.h` (BoolOpK=1 … SliceK=27) | مطابق |
| `StmtK_` | ١٨ | `AlifCore_AST.h` (ClassDefK=1 … NonlocalK=25) | مطابق |
| `BlockType_` | ٤ (Function=0، Class=1، Module=2، TypeAlias=4) | `AlifCore_SymTable.h` | مطابق |
| `ExprContext_` | ١ (Load=1) | `AlifCore_AST.h` | مطابق |
| `DEF_*` / `USE` | ٧ | `AlifCore_SymTable.h:123-133` | **اثنان كانا غلط واتصلحا** |
| `ModK_` | ٣ | `AlifCore_AST.h` | مطابق |
| `LOCAL`/`GLOBAL_EXPLICIT`/`GLOBAL_IMPLICIT` | ٣ | `AlifCore_SymTable.h:140-144` | مطابق |
| `CO_HAS_DOCSTRING` | ١ | `Main/Code.h:137` | مطابق |
| `ALIFCF_MASK` | ١ | `Main/AlifCompile.h:16` + `Code.h:125` | مطابق (0x1FE0000) |

**القاعدة:** كل ثابت جديد يُقرأ من الترويسة في نفس الالتزام، لا من الذاكرة. والعلاج الدائم المقترح: ملف ثوابت مولَّد من الترويسات مع حارس يقارن، مثل مرآة الشجرة.

## زوّار منقولون بجسور حقول: مؤقت، في انتظار دفعة المرآة

`visitWithItem` (`8e5a410d`) و`visitAlias` (`b21f0347`) منقولان إلى رست، **لكن حقولهما تُقرأ عبر جسور** لأن `WithItemTy` و`AliasTy` غير ممثَّلتين في `ast_mirror_gen.rs`:

- `WithItem`: `alifRustC_withItemContext` و`alifRustC_withItemVars`.
- `Alias`: `alifRustC_aliasStoreName` (اختيار الاسم وقصّ ما قبل النقطة وكشف `*` في ++C) و`alifRustC_aliasLocation`.

**الحكم:** القرار في رست، والوصول في ++C. **هذا مؤقت**: عند إضافة الأنواع الناقصة إلى المرآة (`Arg`، `WithItem`، `Alias`) في دفعة واحدة مع حارس الإزاحات، تُستبدل هذه الجسور بحقول المرآة وتُحذف.

**من غير هذا السطر، بعد شهر يُحسب الزائران منقولين بالكامل، والجسور تبقى بلا سبب معروف.** `Arg` هو الأولوية: هو الذي يحجب `visitParams` و`visitArguments` معًا.

## دفعة المرآة لـ`Arg`: ما يلزم بالضبط

`Arg` ليست عقدة بمجموعة `union` مثل الخمس المولَّدة (`Expr`, `Stmt`, `Module`, `Excepthandler`, `TypeParam`)، بل **بنية مسطّحة** في `AlifCore_AST.h:550`:

```
class Arg { Identifier arg; ExprTy annotation; String typeComment;
            AlifIntT lineNo, colOffset, endLineNo, endColOffset; };
```

**فالمولّد يحتاج مسار إخراج ثانٍ** (`emit_flat`) بجانب `emit_union`: بنية `ArgMirror` بحقول (`arg`, `annotation`, `typeComment`, والأربعة)، ودالة `arg_offsets()` بالترتيب نفسه، وأسطر `offsetof` في `AlifASTLayout.inc`. **والحارس موجود أصلًا**: `alifRustC_astLayout` يقارن كل إزاحة عند الإقلاع، فأي انحراف يسقط في التشغيل لا في المراجعة.

**الخطوات:** إضافة المسار إلى `scripts/ast_mirror_gen.py`، ثم `python3 scripts/ast_mirror_gen.py` (لا `--check`)، ثم بناء كامل (المولَّد يدخل التصريف)، ثم `--check` يجب أن يقول «current»، ثم نقل `visitParams` و`visitArguments` في نفس الشريحة.

**حالة اليوم (٣١ ديسمبر):** `--check` نظيف على `fe178e46` - الخمسة المولَّدة مطابقة لترويساتها (Expr ٩٢ إزاحة، Stmt ٩٣، Module ١٢، Excepthandler ١١، TypeParam ١٧).

## قبل أي جسر إلى ++C: ابحث في `rust-port/` أولًا

نصف المشروع صار رست، والدالة التي تُجسرها قد تكون انتقلت من أسبوع. **القاعدة:** قبل كتابة جسر، ابحث عن الدالة في `rust-port/`؛ فإن وُجدت، نادِها مباشرة ولا تكتب جسرًا.

**تطبيق على `Alias` (٣١ ديسمبر):** الجسر الوحيد الباقي `alifRustC_aliasStoreName` يعتمد `alifUStr_findChar` و`alifUStr_subString` و`_alifUStr_equalToASCIIString`. **فحص `rust-port/ustr/`:** فيه `find_char` داخلية عامة على `Kind` في `fastsearch.rs`، لكن **لا رمز خارجي `alifUStr_findChar`**؛ و`alifUStr_findChar` نفسها ما زالت معرَّفة في `source/AlifCore/Objects/UStrObject.cpp:5144` بمنطقها الكامل. **فالجسر محتاج فعلًا، ويبقى موثقًا** - ولو انتقلت هذه الدوال إلى رست لاحقًا، يُستبدل الجسر بنداء مباشر ويُحذف.

**وحالة الدفعة:** `Keyword` أُضيف إلى المولّد (٦ حقول، ٧ إزاحات؛ المجموع ٢٥٠) و`--check` نظيف، **لكن `visitKeyword` لم تُنقل ولم يُبنَ بعد** - البناء والبوابة في التشغيل التالي.

## حذف دالة من ++C: بمرساة كاملة، لا بـregex على أول سطر

تكرر مرتين في يوم واحد (`visitArguments`، `visitKeyword`): حذف جسر بـregex يمسك سطر التوقيع ويترك جسمه وقوس إغلاقه، فيصير `symtable_bridges.cpp` غير قابل للتصريف (`expected declaration before '}' token`).

**القاعدة:** الحذف بمرساة كاملة - من سطر التوقيع إلى آخر قوس إغلاق، بالنص كما هو. **و`cargo check` لا يمسك هذه الحالة لأن الملف ++C؛ الذي يمسكها التصريف، فالبناء الجزئي (`make` على الكائن) إلزامي بعد أي حذف، لا البناء الكامل فقط.**

## تدقيق ثوابت الزوار المنقولين (مقابل الترويسات، نفس الالتزام)

كل رقم في `symtable.rs` قُرئ من ترويسته هنا، لا من الذاكرة.

| ثابت رست | القيمة | المصدر | تطابق |
|---|---|---|---|
| `FUNCTION_BLOCK` | 0 | `AlifCore_SymTable.h:6` `Function_Block` | ✔ |
| `CLASS_BLOCK` | 1 | نفسها `Class_Block` | ✔ |
| `TYPE_ALIAS_BLOCK` | 4 | نفسها `Type_Alias_Block` | ✔ |
| `DEF_GLOBAL` | 1 | `AlifCore_SymTable.h:123` | ✔ |
| `DEF_LOCAL` | 2 | `:124` | ✔ |
| `DEF_PARAM` | 4 | `:125` `(2<<1)` | ✔ |
| `DEF_NONLOCAL` | 8 | `:126` `(2<<2)` | ✔ |
| `USE` | 16 | `:127` `(2<<3)` | ✔ |
| `DEF_IMPORT` | 128 | `:129` `(2<<6)` | ✔ |
| `DEF_ANNOT` | 256 | `:130` `(2<<7)` | ✔ |
| `CTX_LOAD` | 1 | `AlifCore_AST.h:15` `Load = 1` | ✔ |

`StmtK_` (`AlifCore_AST.h:142`): ١٨ ثابتًا في رست، كلها مطابقة
(ClassDef 1, FunctionDef 2, Return 4, Delete 5, Assign 6, TypeAlias 7, AugAssign 8,
For 9, While 11, If 12, With 13, Raise 15, Try 16, TryStar 17, Import 18,
ImportFrom 19, Expr 20, Global 24, Nonlocal 25).

`ExprK_` (`AlifCore_AST.h:312`): ٢٤ ثابتًا، كلها مطابقة
(BoolOp 1 … Slice 27، بلا فجوة ولا إزاحة).

**القاعدة العملية:** الأرقام الثلاثة التي كانت خاطئة في `main` (`DEF_IMPORT`, `DEF_ANNOT`)
لم تُكشف ببوابة ولا بانهيار. أي ثابت جديد يُقرأ من ترويسته في نفس الالتزام،
والجدول أعلاه هو مرجع المقارنة لا مصدره.

## visitAnnotations: آخر زائر في جدول الرموز

جسم ++C كان كله معلَّقًا؛ الحيّ فيه: قراءة `canSeeClassScope` و`type`، فتح بلوك
`Annotation_Block` بمفتاح `a`، ثم `__classDict__` إن كنا داخل صنف، ثم الإغلاق.
المنقول في رست ٦ أسطر، والغلاف في ++C سطر واحد.

**الانهيار السابق في التجميد كان رقم البلوك.** `Annotation_Block` = ٣ حسب
`AlifCore_SymTable.h:6`؛ الدخول بنوع خاطئ يجعل الكومبايلر يقرأ مفتاح البلوك
`(void*)a` كأنه `Module*`، فينهار التجميد وحده بينما المرحلتان ١ و٢ تنجحان -
وهو بالضبط ما حدث. القاعدة: رقم نوع البلوك يُقرأ من الترويسة قبل الكتابة، لا يُخمَّن.

## 2026-12-31: `alifUStr_fromObject` منقولة - ١٨ شاهدًا مسمّى، ونفس الـ١٨ بعد النقل

**الاختيار:** الدالة بلا نداء في ++C، ونداءاتها الوحيدة من رست في
`alifRustC_ustrConcat` (`lib.rs:230,233`) على مسار الطرف الفارغ، فبرنامج `"" + نص`
يصلها. ثلاثة فروع: النص التام (مرجع جديد) · النص الفرعي (نسخة) · وإلا `عدم` بلا
استثناء (العيب d19).

**قبل النقل (++C):** تخريب فرع النص التام إلى `عدم` **أسقط ١٨ برنامجًا** من ٩٣٠،
بتوزيع **٣/٦/٥/٤**، والبصمة تحركت `99a98b59` ← `0296cdf4`.

**بعد النقل (رست):** نفس التخريب بالحرف في `alifRustUStr_fromObject` أسقط **نفس الـ١٨
بنفس الأسماء ونفس التوزيع ٣/٦/٥/٤**، والبصمة `c80646bb` ← `a37c1b23`. تساوي العددين
والأسماء = الجسم المنفَّذ هو المنقول.

**البوابة بعد النقل:** ٩٢٠/٠ من ٩٣٠ (٢٣١/٢٣١/٢٢٩/٢٢٩)، البصمة **`c80646bb`**
(٩٬١٤٠٬٤٣٢ بايت)، وصندوق هادئ. الرجوع أعاد `c80646bb` بالضبط.

**الشهود (١٨):** `conf170_strip`, `conf174_find_count`, `conf175_find_handoff`,
`conf176_lower`, `conf177_strip_arg`, `conf198_ustr_growth`, `ustr01_strings`,
`ustr02_hash`, `ustr04_utf8`, `ustr05_literals`, `objio16_zero_count`,
`objio20_binary_write`, `objio24_unflushed`, `objio27_readline_edges`,
`objio30_update_mode`, `objmem01_realloc_grow`, `objsize04_long_string`,
`objstr01_strip`.

**الجسور:** اثنان جديدان (`alifRustC_ustrNewRef`، `alifRustC_ustrCopy`) مقابل ~٦
أسطر صافية من ++C - أعلى من معيار ١٢.٦ سطرًا لكل جسر، فالشريحة صغيرة والمكسب
منطقي لا حجمي: القرار (أي فرع) صار في رست.

**d19 مؤكَّد ميدانيًا:** الـ١٨ شاهدًا كلهم انهاروا `rc=139` لأن `+` لا يفحص `عدم` بعد
`alifUStr_fromObject` - سلوك يصل للمستخدم، لا تفصيل داخلي.

**تصحيح على d19 (مقيس على الثنائي `c80646bb`):** `"" + "مرحبا"` **تطبع وتنجح `rc=0`**،
و`"" + 5` و`5 + ""` **ترفع `خطأ_نوع` برسالة نظيفة وتخرج `rc=1`** بلا انهيار. أي أن
`fromObject` لا تُردّ `عدم` من مسار برنامجي في الثنائي المُشحون: فحص النوع في `+` يسبقها.
**الانهيارات الـ١٨ تظهر فقط تحت تخريب فرع النص التام**، فهي تكشف أن المسار **غير محروس
داخل `+`**، لا عيبًا حيًّا للمستخدم.

## 2026-12-31: `alifUStr_decodeLocale` - قُرِّرت ولم تُنقل

**السبب:** الجسم ٤ أسطر (`strlen` + `alif_getErrorHandler` + نداء `uStr_decodeLocale`)،
**والقرار في دالة ثابتة** أكثر فروعها معلَّق. نقلها = ٤ جسور مقابل صفر قرار، ومسارها
البرنامجي رفيع (رسالة خطأ نظام ملفات، و`tm_zone`) ونصّه ASCII في العادة.
**تُركت في ++C بقرار، لا سهوًا** - فلا يُعاد فتحها بلا سبب جديد.

**تصحيح من الأب (٣١ ديسمبر): بصمة الثنائي ليست هوية مستقرة** - إعادة بناء نفس المصدر
قد تعطي بصمة مختلفة (برامج تطبع عناوين كائنات، ASLR). **الشرط الحقيقي في الإثبات
المزدوج هو نفس مجموعة الشهود ونفس التوزيع؛ رجوع البصمة دليل إضافي لا شرط.**

## 2026-12-31: `alifUStr_fsConverter` منقولة - الإثبات المزدوج نصفه الأول فقط

**لماذا الشريحة:** كل `فتح(مسار)` يمرّ بها (`FileUtils.cpp:1009`، `_io/FileIO.cpp:222`)،
وفيها قراران حقيقيان: رفض المحوّل الفارغ، ورفض بايت الصفر المضمَّن.

**خط الأساس النظيف (شاهدَا `fsconv0*` داخل المجموع):** **٩٢٢ ناجح / ٠ فاشل**،
توزيع **٢٣١/٢٣٠/٢٣٠/٢٣١**، البصمة `c80646bb`. (الرقم القديم ٩٣٠ كان ٩٢٠ ناجحًا +
١٠ انهيارات معروفة؛ الشاهدان رفعا الناجح إلى ٩٢٢.)

**تخريب ++C** (فرع `!output` يمرّر النجاح): **أسقط `fsconv01_null_path` بالاسم** في
الشريحة ٣ وحدها - توزيع **٠/٠/٠/١**، واحد فقط. `fsconv02_wrong_type` **لم يسقط**،
لأن مسار النوع الغلط يفشل داخل `uStr_encodeLocale` قبل هذا الفرع، والرسالة النهائية
نفسها في الحالتين.

**النقل:** القرار في رست (`alifRustUStr_fsConverter`)، و++C غلاف. ثلاثة جسور جديدة
(`ustrEncodeFSDefault`، `bytesSize`، `bytesData`). **البوابة بعد النقل: ٩٢٢/٠**،
توزيع ٢٣١/٢٣٠/٢٣٠/٢٣١، البصمة `5e016db2`.

**الحالة الصادقة: نصف الإثبات فقط.** جانب ++C أعطى شاهدًا مسمّى، **وجانب رست لم يُعَد
عليه التخريب بعد** (توقّف لأولوية عيب التنسيق). **لا تُعدّ صنف أ حتى يُعاد التخريب في
رست ويعطي نفس الشاهد `fsconv01_null_path` في نفس الشريحة.**

**إتمام الإثبات المزدوج لـ`fsConverter` (نفس اليوم):** نفس التخريب داخل
`alifRustUStr_fsConverter` في رست أسقط **نفس الشاهد `fsconv01_null_path` في نفس الشريحة
٣ وحدها** (٢٣٠ ناجح / ١ فاشل)، بعد إزالة التخريب رجعت البوابة ٩٢٢/٠ والبصمة `5e016db2`.
**المجموعة والتوزيع متطابقان ⇒ الجسم المنفَّذ هو المنقول. الشريحة الآن صنف أ.**

## 2026-12-31: قاعدة النمط - slot يرجع كائنًا بلا خطأ مضبوط

**أي slot يرجع كائنًا (`__تنسيق__`، `__نص__`، `__تمثيل__`، أو أي دالة مضمَّنة) بلا ضبط
استثناء: المفسّر يخترع `خطأ_نظام: <...> قام بالإرجاع بدون ضبط خطأ`.**
**البورت لازم يطابق الرسالة والتنسيق حرفًا** - التكافؤ هو الهدف، لا إصلاح عيوب المرجع في
الطريق. والاختبارات التي توثّق هذا مسماة `DEFECT-PIN` في الكوربس.

## 2026-12-31: نطاق المرجع المجمَّد - يثبت ما يدعمه ولا ينفي ما لا يدعمه

مسح مباشر على ٥٠٠ اختبار (بورت × مجمَّد `c6b7d52a`): **فرقان، والبورت أكمل في الاثنين.**

| الاختبار | المجمَّد | البورت |
| --- | --- | --- |
| `210_dict_comprehension` | لا يطبع شيئًا | `{0: 0, 1: 2, 2: 4}` |
| `261_slice_variable_step` | `خطأ_نوع: 'عدم' كائن ليس من نوع نص جزئي` | `[1, 3, 5]` / `[2, 4]` / `[5, 4, 3, 2, 1]` |

**فالمجمَّد لقطة أقدم من الميزتين، لا مرجع شامل.** القاعدة: **يثبت ما يدعمه، ولا ينفي ما
لا يدعمه**؛ وكل شاهد يُسجَّل معه بصمة الثنائي الذي قيس عليه.

## 2026-12-31: `_alifUStr_transformDecimalAndSpaceToASCII` - مسار غير ASCII غير مُشاهد

**النداءات:** `FloatObject.cpp:108` و`LongObject.cpp:2217` (تحليل الأعداد). **تخريبان،
كلاهما صفر إسقاط في ٩٢٢:**
1. فرع غير الرقم (`decimal < 0`) يكتب `'0'` بدل `'?'` → **٠**.
2. تحويل الرقم نفسه (`out[i] = '0' + decimal`) يكتب `'1'` → **٠**.

**الاستنتاج:** **لا برنامج في المنهج يمرّر أرقامًا غير ASCII** (هندية/عربية) إلى التحليل؛
كلها تمرّ من الفرع السريع `ALIFUSTR_IS_ASCII`. **فالدالة وصولها مُثبت والمسار الفرعي
غير مُشاهد - صنف ب، مثل `asUTF8AndSize`.** تُترك في ++C بلا نقل حتى يوجد برنامج يمرّر
أرقامًا غير ASCII.

## 2026-12-31: درس عملية - الرجوع عن تخريب يُثبت بالفرق لا بالبصمة

رجعت تخريبين من `transformDecimal` فطلعت البصمة **مختلفة** عن الأصل (`dccfc60b` بدل
`5e016db2`). السبب: **سطر واحد لم يُعَد** (`out[i + 1] = '\0';`) لأن التخريب الأول
استبدل أربعة أسطر بثلاثة. **الفحص المباشر: `diff` الملف على النسخة المودَعة** - لا
البصمة، ولا «البناء نجح». بعد إعادة السطر رجعت البصمة `5e016db2` والملف مطابق حرفًا.

## 2026-12-31: قاعدة اختيار الملف - العدّاد قبل الشريحة

قبل أي شريحة في ملف جديد:
```
git log --since='3 days ago' --name-only --pretty=format: -- source/AlifCore/Objects/ | sort | uniq -c | sort -nr
```
**الملف بعدّاد عالٍ (٨+) ملك حارة تانية، يُترك. العدّاد ٠-١ هو المرشّح، ويُبدأ بالأكبر
منطقًا لا بالأسهل.** وإشارة ثانية: وجود `<Name>_rustc.o` في `build/obj` يعني الملف منقول
جزئيًا أصلًا.

**العدّاد يوم ٣١ ديسمبر:** UStrObject ١٦ · FormatterUStr ١٥ · DictObject ١٥ · AlifRun ١٠ ·
LongObject ٩ · AlifObject ٩ · Abstract ٨ · AlifMemory ٧ · AlifEval ٧ · ListObject ٦ ·
FloatObject ٦ · SetObject ٥ · BytesObject ٥ · **RangeObject ١ · IterObject ١ ·
CellObject ١ · DescrObject ١ · MethodObject ١ · TypeObject ١**.

**الملف الذي أخذته: `RangeObject.cpp` (٤٨٥ سطرًا، عدّاد ١، بلا `RangeObject_rustc.o`).**
مأخوذ من تاريخ ٣١ ديسمبر - أي حارة تانية تشوفه بعد كده تعرف إنه مش متاح.

## 2026-12-31: مسح `source/AlifCore/` - أين يقف ++C من رست

**١٤٥ ملفًا · ١٣١٬٨٨٩ سطرًا · ١٬١٨٦ إشارة `alifRust`.**

| إشارات `alifRust` | ملفات | أسطر |
| --- | --- | --- |
| ٠ | ١١١ | ٦٨٬٢٣٦ |
| ١-١٠ | ٧ | ١٠٬٧٤٧ |
| ١١-٥٠ | ١٧ | ٣٢٬٤١٣ |
| فوق ٥٠ | ١٠ | ٢٠٬٤٩٣ |

**أكبر ملفات الصفر:** `AlifAST` ٩٦٣٢ · `Codegen` ٦١٨٦ · `FlowGraph` ٢٤٦٢ · `Import` ٢٤٣٦ ·
`dtoa/DoubleToASCII` ٢٢٧٧ · `GetArgs` ٢٢١١ · `SymTable` ٢١٤٣ · `BltinModule` ٢٠١١.

**قيد لازم يُذكر مع الرقم:** `alifRust` يقيس **«++C ينادي رست»**، لا «كم سطرًا انتقل».
ملف بـ٦٠ إشارة قد يبقى فيه آلاف الأسطر (`UStrObject`: ٦٩٦١ سطرًا، ١٠٨ إشارات)، وملف
بصفر إشارة قد لا يكون فيه ما يُنقل (`dtoa` رياضي بحت). **فالـ٦٨ ألف سطر سقف أعلى للعمل
المتبقي، لا قياسه.**

## 2026-12-31: `MethodObject.cpp` - فُحص، و`meth_get_qualname__` قُرِّرت ولم تُنقل

**المتنقل أصلًا:** `alifCPPMethod_new` (السطر ٤١ ينادي `alifRustMethod_new` - القرار في
رست)، وكتب الجسور في ٢٧٢-٣١٠ (`meth_gcNew`, `meth_vectorCall`, `meth_systemError`,
`meth_layout`) لنداءات رست إلى ++C. **لم تُمَس.**

**المرشّح `meth_get_qualname__` (٣٣ سطرًا):** قرار حقيقي (دالة وحدها باسمها، وصفة مرتبطة
بـ`<النوع>.<الاسم>`)، ومسار برنامجي مُثبت: `[].اضف.__اسم_مميز__` يطبع `مصفوفة.اضف`،
و`اطبع.__اسم_مميز__` يطبع `اطبع`.

**الشاهد الجديد `tests/conformance/meth01_qualname.alif`** (خرج المرجع المجمَّد
`c6b7d52a`): تخريب بناء الاسم إلى الاسم وحده **أسقطه بالاسم في الشريحة ٠** (٢٣١ ناجح /
١ فاشل). **خط الأساس بعد إضافته: ٩٢٣/٠ بتوزيع ٢٣٢/٢٣١/٢٢٩/٢٣١.**

**لماذا لم تُنقل:** تحتاج **٦-٧ جسور** (`self`، `ml_->name`، `ALIF_TYPE`،
`ALIF_STR(__qualname__)`، `alifObject_getAttr`، `alifUStr_fromString`، و
`alifUStr_fromFormat` وهي **متغيّرة الوسائط** فلا تُجسر مباشرة). **فوق حد الجسرين بفارق
كبير، والقرار سطران.** **تُركت في ++C بقرار، لا سهوًا.**

## 2026-12-31: `DescrObject.cpp` - الفرز الأولي (بداية الشريحة القادمة)

**المتنقل أصلًا:** بناء الوصفات في رست (`alifRustDescr_name`، `alifRustDescr_new`،
`alifRustDescr_newMethod` - تُنادى من `descr_name`/`descr_new`/`alifDescr_newMethod`)،
وكتب الجسور ٧٦٧-٨١٤ لنداءات رست إلى ++C. **لا تُمَس.**

**الجزء غير المنقول (منطق حقيقي):**
| الدالة | السطور | المسار |
| --- | --- | --- |
| `descr_check` | ٣٣-٤٥ | خطأ «الوصف يتطلب كائنًا من نوع…» - رسالة مستخدم |
| `classMethod_get` | ٤٦-٨٦ | ربط `classmethod` |
| `method_get` | ٨٧-١١٢ | ربط الدالة كصفة |
| `member_get` / `member_set` | ١١٣-١٧٤ | عضو من نوع C: `س.عضو` |
| `getset_get` / `getset_set` | ١٣٣-١٩١ | getset من نوع C |
| `method_checkArgs` + ٧ `method_vectorCall*` | ١٩٢-٤٠٠ | نداء صفة مرتبطة |

**المرشّح الأول: `descr_check`** - أقصرها، ورسالتها تصل للمستخدم، وشاهدها ممكن:
وصول عضو/صفة على كائن من نوع غلط. **يُفحص الوصول أولًا ببرنامج صغير على الثنائي الحالي
قبل أي تخريب.**

## 2026-12-31: `DescrObject` - `method_get` مسار ساخن، وشاهد جديد يثبّت فرعيه

**الشاهد `tests/conformance/descr01_method_get.alif`** (خرج المجمَّد `c6b7d52a`):
```
اطبع(مصفوفة.اضف)   →  <كائن معرف_وظيفة في <addr>>      (فرع obj == nullptr)
اطبع([].اضف)        →  <كائن دالة_او_صفة_مضمنة في <addr>> (فرع الربط)
```

**التخريب:** فرع `obj == nullptr` يُرجع `عدم` بدل الوصف → **سقطت كل البرامج (٢٣٠/٢٣٠ في
الشريحة ٠)**. **أي أن فرع الوصف على النوع يمرّ عليه كل برنامج أثناء الإقلاع والاستيراد -
مسار ساخن، والإثبات المتاح وصول فقط لا شهود بالأسماء.** **`method_get` تبقى في ++C.**

**خط الأساس بعد إضافة الشاهد: ٩٢٤/٠ بتوزيع ٢٣٢/٢٣٢/٢٣٠/٢٣٠**، والبصمة `5e016db2`،
والملف مطابق للمودَع بالـ`diff`.

## 2026-12-31: «صفر `alifRust`» لا تعني «ميت» ولا «متبقي»

**قاعدة قراءة معتمدة:** عدّاد `alifRust` يقيس **«++C ينادي رست»** فقط. **صفر = لا ينادي
رست.** وهو بالضبط حال **الملفات التي رست ينادي عليها** - أي التنفيذ الحيّ الذي تعتمد عليه
الحارة المنقولة.

**الدليل:** `alifCodegen_body`/`alifCodegen_expression`/`alifCodegen_addReturnAtEnd` تُنادى
من `rust-port/compiler/src/rules.rs` عبر `bridges_extra_gen.cpp`، و`alifAST_module`/
`interactive`/`expression` من `rust-port/parser/bridges.cpp`. **المحلّل والمولّد في رست
يبنيان شجرة ++C ويولّدان بالكود ++C.**

**جدول الحيوية (كل الأوبجكتات مسحوبة - بلا `--gc-sections`):**

| الملف | أسطر | مربوط | مين بينادي (عيّنة حتى ١٢ رمزًا) | الحكم |
| --- | --- | --- | --- | --- |
| `AlifAST.cpp` | ٩٦٣٢ | نعم ٧٤/٧٤ | **رست ١٢/١٢ و++C ١٢/١٢** | حيّ - أولوية نقل عالية |
| `Codegen.cpp` | ٦١٨٦ | نعم ٧/٧ | رست ٥/٧ و++C ٧/٧ | حيّ |
| `Import.cpp` | ٢٤٣٦ | نعم ٢٧/٢٧ | ++C فقط ١٢/١٢ | حيّ |
| `GetArgs.cpp` | ٢٢١١ | نعم ٩/٩ | رست ٦/٩ و++C ٥/٩ | حيّ |
| `dtoa/DoubleToASCII.cpp` | ٢٢٧٧ | نعم ٤/٤ | رست ٤/٤ و++C ٤/٤ | حيّ |
| `BltinModule.cpp` | ٢٠١١ | نعم ٤/٤ | ++C ١/٤ (الباقي في جداول الملف نفسه) | حيّ - جدول دوال |

**لا ملف ميت بين الستة.** **العدّاد لا يحكم على الحياة؛ النداء يحكم.**

## 2026-12-31: مسبار `AlifAST` - قرار معماري لا شريحة

**المداخل التلاتة التي تناديها رست:** `alifAST_module` (٨ أسطر)، `alifAST_interactive`
(٨)، `alifAST_expression` (١٤، وفيه فحص `عدم` برسالة «المجال 'الجسم' مطلوب للتعبير»).
**كلها تخصص عقدة `Module` وتضبط نوعها وجسمها - نوع عقدة واحد، و٢-٣ جسور.**

**لكن الملف كله بنية بيانات:** **٦٧ بانيًا `alifAST_*`** (٦٧ نوع عقدة)، **٦٥ نداءً
لـ`alifASTMem_`**، **١٤ نوع ASDL**، و**٦٨ جسرًا** موجودًا في
`rust-port/parser/bridges.cpp` - أي أن رست تبني الشجرة الآن بنداء جسر لكل باني.

**نقل المداخل وحدها بلا قيمة:** تسعة أسطر لا تحرّك قرارًا، وتبقي ٦٧ جسرًا.

**الخيارات:** (أ) الشجرة تبقى ++C - البورت يسلّم قلب المترجم. (ب) نقل نوع عقدة نوع عقدة -
٦٧ شريحة، كل واحدة بشاهد طبيعي. (ج) مسار كامل لـ`AlifAST` - جولة أو أكثر وتجميد الملف على
الحارات الأخرى. **القرار للأب؛ التوصية (ب).**

**درس مصاحب:** `BltinModule` رموزه في **جداول دوال داخل الملف** - `grep` لا يمسك مرجع
الجدول، فالعدّاد لا يحكم على الموت. نفس درس «صفر `alifRust` ≠ ميت».

## 2026-12-31: قرار `AlifAST` - نوع عقدة نوع عقدة، بالعائلة

**القرار (من الأب):** الشجرة تتنقل **عائلة عائلة**، لا ٦٧ شريحة منفصلة. السبب: (أ) يترك قلب
المترجم في ++C فلا ينتهي المشروع، و(ج) يجمّد الملف على حارة واحدة لأسابيع.

**العائلات بالترتيب:**
1. **الأوراق** - `Constant`, `Name`, `Num`, `Str` (بلا أبناء، وأكثر ما يتكرر في كل برنامج).
2. **العمليات الثنائية** - `BinOp`, `UnaryOp`, `Compare`, `BoolOp` (معامل، معامل، عامل).
3. **العبارات** - التي تحتوي أبناء.

**شكل العائلة الواحدة:** نقل الباني + الشجرة، وإثبات ببرنامج يستعمل ذلك البناء.
**عيّنة قياس (ليست شريحة):** `alifAST_constant` ٢٠ سطرًا (وفيه فحص `عدم` برسالة «الحقل
'value' مطلوب لـ Constant»)، `alifAST_name` ١٥ سطرًا (تخصيص + `NameK` + `ctx` + موضع).
**جسور العائلة المتوقعة: ٣-٥** (`alifASTMem_malloc`، إزاحات العقدة، ثوابت النوع و`ctx`).

## 2026-12-31: عائلة الأوراق في `AlifAST` - `lineNo` غير مُشاهد

**التخريب:** `alifAST_constant` يضبط `p->lineNo = 0` بدل السطر الحقيقي.
**النتيجة: صفر إسقاط في ٩٢٤ كلهم** (٢٣٢/٢٣٢/٢٣٠/٢٣٠). **أي أن رقم سطر عقدة الثابت لا يظهر
في أي مخرج يفحصه المنهج** - التتبّع يطبع سطر العبارة لا سطر الثابت.

**الاستنتاج للعائلة:** بناؤها **مسار ساخن** (كل برنامج فيه ثوابت)، وأي تخريب على حقل
قيمتها **يُسقط كل البرامج** (وصول فقط)، وحقول الموضع **غير مُشاهدة**. **فالإثبات المتاح
للعائلة وصول فقط، لا شاهد بالاسم** - أي أن نقلها يبقى صنف ب.

**ما يجعل الحكم قاطعًا:** `alifAST_constant` و`alifAST_name` بيناءان يُنفَّذان في كل برنامج،
لكن **لا يوجد برنامج يميّز حقول الموضع**، فلا شاهد ممكن بلا برنامج جديد يُظهر العمود/السطر
في مخرج مطبوع.

## 2026-12-31: `alifAST_binOp` - عامل التشغيل مُشاهد، والعائلة قابلة لصنف أ

**السؤال قبل النقل (شرط الأب): هل تخريب العامل يغيّر مخرج برنامج؟**
**الجواب: نعم، وله شاهد بالاسم.**

**تخريبان:**
1. **كل العوامل تصير `Add`** → **البناء نفسه يسقط**: `فشل استيراد مكتبة الترميزات` (الإقلاع
   يستعمل الطرح والضرب). **وصول فقط، لا يُستعمل كإثبات.**
2. **`Pow` (٦) وحده يصير `Add`** → **٣٧ برنامجًا سقطت بالاسم، بتوزيع ١٣/٩/١٥/١٢**، منها
   `01_arith`، `03_int_edges`، `205_arith_edges`، `214_big_numbers`، `231_modulo_negatives`،
   `49_mod_floor`، `161_huge_power`، `examples/Statements`.

**الحكم:** **حقل العامل في عقدة `BinOp` مُشاهد** - تخريب عامل واحد يغيّر مخرجات برامج
بعينها. **فعائلة العمليات الثنائية تستطيع صنف أ بتخريب عامل واحد، لا بتخريب العقدة.**

**والتخريب الشامل لا يصلح:** يكسر الإقلاع قبل أن يصل لبرنامج، فلا يميّز شيئًا.

## 2026-12-31: `alifAST_binOp` منقولة - إثبات مزدوج كامل (٣٧ شاهدًا، ١٣/٩/١٥/١٢)

**النقل:** القرارات (الحقول المطلوبة الثلاثة) في رست (`alifRustAST_binOp` في
`rust-port/parser/src/lib.rs`)، والتخطيط (تخصيص عقدة `BinOp` وكتابة حقولها) في ++C عبر
جسر واحد جديد `alifRustC_astNewBinOp` في `rust-port/parser/bridges.cpp`. و`alifAST_binOp`
في ++C صار غلافًا ينادي رست.

**الإثبات المزدوج:**
- **قبل النقل (++C):** تخريب `Pow` → `Add` أسقط **٣٧ برنامجًا** بتوزيع **١٣/٩/١٥/١٢**.
- **بعد النقل (رست):** نفس التخريب بالحرف أسقط **٣٧ برنامجًا بتوزيع ١٣/٩/١٥/١٢**،
  والأسماء متطابقة (`01_arith`، `03_int_edges`، `49_mod_floor`، `161_huge_power`،
  `214_big_numbers`، `231_modulo_negatives`، `examples/Statements` …).
- **الرجوع:** إزالة التخريب رجّعت البوابة **٩٢٤/٠** (٢٣٢/٢٣٢/٢٣٠/٢٣٠) والبصمة `4d28b75d`،
  والملفات مطابقة للمودَعة بالـ`diff`.

**الدرس:** تخريب **عامل واحد** يميّز؛ تخريب **كل العوامل** يكسر الإقلاع فلا يميّز شيئًا.

## 2026-12-31: `alifAST_unaryOp` منقولة - إثبات مزدوج (١٥٥ شاهدًا)

**النقل بنفس نمط `binOp`:** القرارات في رست (`alifRustAST_unaryOp`)، والتخطيط في جسر واحد
`alifRustC_astNewUnaryOp`، و`alifAST_unaryOp` غلاف.

**الإثبات:**
- **قبل (++C):** تخريب `USub` (٤) → `UAdd` (٣) أسقط **١٥٥ برنامجًا** بتوزيع
  **٤٤/٣٠/٣٥/٤٦**.
- **بعد (رست):** نفس التخريب أسقط **٤٤/٣٠/–/٤٦** في الشرائح المقيسة (٠، ١، ٣) - مطابقة تامة.
- **الرجوع:** البوابة ٩٢٤/٠ في الشريحة ٠ والبصمة `5edc878b`.

**ملاحظة:** عائلة العوامل تتكرر بنفس الشكل، فالنمط صار قالبًا: **جسر تخطيط واحد + القرارات
في رست + تخريب قيمة تعداد واحدة.**

## اختبار تخريب visitAnnotations: النتيجة الأولى (لا شهادة بعد)

نُفِّذ تخريبان على `2df6c6a1`، كل واحد ببناء كامل من المرحلة ١ إلى ٣:

1. `ANNOT_BLOCK` ٣ → ٢ (Module_Block): برنامج بدالة وتعليق طباعة أخرج `5` كما في السليم،
   والحجم 8,408,184 بايت، والبصمة اختلفت (`4ed357e9…`). **نوع البلوك غير مرئي في المخرج.**
2. تجاوز الزائر كله (عودة فورية بلا فتح بلوك): نفس البرنامج أخرج `5` أيضًا.

**الحكم: لم أجد تخريبًا يغيّر مخرج برنامج.** أي أن الشريحة حيّة (تُنادى لكل تعريف دالة)
لكن أثرها غير مقيس على مستوى البرنامج. **قياس البوابة على البناء المخرب لم يكتمل**
(انقطعت الشردات بمهلة الأداة)، فلا رقم أنسبه له.

**الإرجاع:** `git checkout` ثم بناء كامل؛ البصمة عادت **`1ba07bf807dbf83fc688fa47ebd6837c`**
بالبايت - أي أن البناء قابل لإعادة الإنتاج على نفس الشجرة.

**التالي:** مسبار على مستوى الصنف - صنف بدالة، ومقارنة مخرج السليم بالمخرب، لأن
`__classDict__` هو الأثر الوحيد غير المعلَّق في الزائر.

## الحكم النهائي على visitAnnotations: صنف ج - غير قابل للوصول من اللغة

الأدلة، ثلاثة مستقلة:
1. `AlifParser.cpp:9578` و`:13127`: كل `Arg` يُبنى بـ`annotation = nullptr`. لا موضع واحد
   في المحلّل يبني تعليقًا.
2. `alifAST_functionDef` (`AlifCore_AST.h:617`) تُنادى في `AlifParser.cpp:14036` بـ
   `decoratorList=nullptr` و**`returns=nullptr`** (وكذلك `asyncFunctionDef` في `:14081`).
   أي أن `returns` لا يكون تعبيرًا أبدًا.
3. بناء المرجع (`/workspace/refbuild`، md5 `c6b7d52a…`) يرفض ثلاث صيغ للتعليق بخطأ_نسق
   عند العمود نفسه: `f(أ: صحيح)`، `f(أ:صحيح)`، `f(أ) -> صحيح`.

**النتيجة:** الزائر يُنادى لكل تعريف دالة لكن بلا تعليقات أبدًا، ولا شيء في الشيفرة يفحص
`Annotation_Block`. لذلك أُعيد إلى ++C كما كان، مثل `visitTypeParam`. **لا شهادة تخريب
ممكنة لزائر لا تصل إليه اللغة، ولا يُدمج بلا شهادة.**

إعادة الإرجاع: الملفات الثلاثة إلى `2df6c6a1^`. والبناء بعدها يجب أن يعطي بصمة
`97477823bbb9db1071803ba488d9b256` وحجم 8,407,968 بايت - أي ثنائي بوابة `4a045a37` نفسه.

**قرار نهائي، ليس بندًا مفتوحًا:** التعليقات غير موصولة من اللغة في هذا المحلّل (كل `Arg` بـ`annotation=nullptr`، و`returns=nullptr` في `functionDef`/`asyncFunctionDef`). لا يُعاد نقل `visitAnnotations` إلى رست قبل أن يصبح للمحلّل إنتاجٌ للتعليقات.

## 2026-12-31: `alifAST_boolOp` و`alifAST_compare` - لا شاهد بالاسم

**`alifAST_boolOp`:** تخريب `Or` (٢) → `And` (١) **أسقط كل البرامج (٢٣٠/٢٣٠ في الشريحة ٠)**
- الإقلاع نفسه يستعمل `أو`. **مسار ساخن، والإثبات المتاح وصول فقط ⇒ تبقى ++C (صنف ب).**

**`alifAST_compare`:** لا يحمل عاملًا واحدًا بل **تسلسل عوامل** (`ASDLIntSeq* _ops`)، فالتخريب
على «قيمة تعداد واحدة» لا ينطبق مباشرة؛ يحتاج تعديل عنصر داخل التسلسل، أي معرفة تخطيط ASDL.
**مؤجلة حتى تُعرَف بنية `ASDLIntSeq` أو يوجد برنامج يميّز عنصرًا واحدًا في سلسلة مقارنة.**

**الحصيلة للعائلة:** `binOp` (٣٧ شاهدًا) و`unaryOp` (١٥٥) صنف أ؛ `boolOp` ساخن، `compare`
يحتاج تسلسلًا. **فالعائلة تُنقل بترتيب: ما له عامل مفرد نادر أولًا.**

## 2026-12-31: `alifAST_compare` - العنصر داخل التسلسل قابل للتخريب، والشواهد بالأسماء

**البنية (من الهيدر لا تخمينًا):** `ASDLIntSeq` = `ASDL_SEQ_HEAD` (`AlifSizeT size; void** elements;`)
+ `AlifIntT typedElements[1]` - أي مصفوفة أعداد صحيحة.

**التخريب:** كل `LessThan` (٣) داخل تسلسل العوامل يصير `GreaterThan` (٥).
**النتيجة: ١٥ برنامجًا سقطوا بالاسم في الشريحة ٠** (٢١٧ ناجح / ١٥ فاشل) - **فالعقدة قابلة
لصنف أ**، والنقل ينتظر جولة كاملة (القرارات في رست + جسر تخطيط واحد).

## 2026-12-31: `.expected` يستخدم `<repo>` لا مسار الجهاز

**الخطأ:** شاهدا `fsconv0*` كُتب فيهما المسار المطلق `/workspace/alif-clean/...`، والبوابة
تطبّع جذر الشجرة إلى `<repo>`، فاختلفا عند أي شجرة أخرى (التقطه مسار الدمج).
**صُحّح السطران إلى `<repo>`، والباب ٢٣٠/٠ في الشريحة ٣.**
**القاعدة: أي `.expected` جديد يُكتب بـ`<repo>` من أول مرة، والتحقق بـ`diff` بلا تطبيع من
جانبي - التطبيع على الجانبين يخفي الفرق.**

## قياس الحياة على الثنائي: عدّ النداءات لا وجود الرمز

الثنائي المقيس: `97477823bbb9db1071803ba488d9b256` (الالتزام `5b7b7de3`، البوابة ٩٤٧/٩٥٩).
الطريقة: تفكيك الثنائي كله (`objdump -d`)، بناء حواف النداء (٢١,٠٠٤ حافة)، ثم لكل كائن ++C
عدّ النداءات القادمة من خارجه، ثم لكل كائن بلا نداءات بحثٌ عن عنوان رمزه داخل بايتات الملف.

- ١١٢ من ١٣٢ كائنًا لها نداءات خارجية مباشرة.
- ٢٠ بلا نداءات مباشرة (٥,٩٤٣ سطرًا): ١٦ منها عنوان تهيئتها في جداول `alifInit_*` (حيّة عبر جدول)،
  و٤ رموزها بيانات (أنواع/جداول استيراد) موجودة في الملف.
- **صفر كائن يُثبت أنه ميت.** `RangeObject` مَثَل: لا نداء مباشر على دالة فيه، ونوعه مسجَّل في جدول الأنواع.

**القاعدة:** عدّ النداءات يُثبت الحياة ولا يُثبت الموت؛ الإرسال غير المباشر (فتحات الأنواع،
جداول الطرق، مؤشرات محسوبة) غير مرئي فيه. و**الرمز `T` في كائن ليس دليل حياة، ولا غياب
النداء دليل موت** - القرار يحتاج الاثنين معًا: نداء أو عنوان في جدول.

**المحلّل ++C حيّ ومقيس:** `rust-port/runtime/src/run.rs` → `alifRustC_runParseAstFromFile`
→ `alifParser_astFromFile` → `alifParserEngine_runParser` → `alifParserEngine_parse`.
`_alifParserEngine_runParserFromString` بلا متصلين (ميت لكن مربوط).

**اختيار شريحة النقل بحرارة النداء لا بحجم الملف:** `AlifObject.o` ٣,٩٦٢، `Errors.o` ١,١٥٤،
`AlifCompile.o` ٦٣٩، `AlifMemory.o` ٥٧١، `UStrObject.o` ٤٤٠.

## نقل alif_decRefSharedDebug إلى رست (٢٨ سطرًا → ٠)

أعلى دالة حرارةً في `AlifObject.o`: ١,٧٦٤ نداء خارجيًا. الجسم كله حلقة CAS على `refShared`،
فنُقلت إلى `rust-port/objects/src/lib.rs` بترتيبات الذاكرة نفسها المقروءة من `AlifAtomicGCC.h`:
تحميل `Relaxed` (سطر ٢٥٢)، و`compare_exchange` بـ**SeqCst على النجاح والفشل** (سطر ٩١).
الثوابت من `RefCount.h`: `SHARED_SHIFT=2` (٢:١٦)، `MAYBE_WEAKREF=0x1`، `QUEUED=0x2`، `MERGED=0x3`.

`alif_decRefShared` (٣ أسطر) بقيت في ++C وتنادي `alif_decRefSharedDebug` كما هي - **لم تُنقل
وحدها لأنها غلاف بلا جسم**. والوصول إلى الحقل عبر `offset_of!(AlifObjectMirror, refShared)`
المُثبَّت في حارس الإزاحات.

جسران جديدان في `rust-port/objects/bridges.cpp` (`alifRustObjects_dealloc`،
`alifRustObjects_queueObject`) لأن الاسمين في ++C مُشوَّهان ولا يصلحان لتصريح `extern "C"`.

**القياس:** بوابة ١٦ شردة على ٩٥٩: **٩٤٧ ناجح / ٠ فاشل / ١١ انهيار معروف / ١ معلَّق معروف**،
ثنائي ٨,٤٠٣,٩٧٦ بايت، md5 `5b605f9e3a6209b14722e672c12d11ed`. **لا انهيار جديد ولا انحدار.**

## 2026-12-31: `alifAST_compare` منقولة - والنصف الثاني من الإثبات غير قابل للتكرار

**النقل:** القرارات في رست (`alifRustAST_compare`: فحص `left` فقط)، والتخطيط في جسر واحد
`alifRustC_astNewCompare`، و`alifAST_compare` غلاف.

**الشاهد على جانب ++C:** تخريب تسلسل العوامل (`LessThan`→`GreaterThan`) أسقط **١٥ برنامجًا
كلهم صنف أ (مخرج مختلف) وصفر انهيار** - أقوى نوع شاهد في العائلة.

**لكن التخريب نفسه لا يتكرر على جانب رست:** **تسلسل العوامل بيانات تمرّ من رست إلى الجسر
بلا أن تلمسها رست**، فلا يوجد في الجسم المنقول ما يُخرَّب ليعطي نفس الشاهد. **أي أن الجسم
المنقول يثبت بالوصول (البوابة ٩٢٤/٠ والبصمة `6ed3bf09`) لا بالشاهد.**

**الحكم: منقولة، وتغطيتها على الجانب المنقول غير مُثبتة - بخلاف `binOp` و`unaryOp` حيث
العامل قرارٌ في رست.**

**والبوابة بعد النقل: ٩٢٤/٠ (٢٣٢/٢٣٢/٢٣٠/٢٣٠).**

## 2026-12-31: رمز مكرر `alifRustC_tupleSize` - الكائن كان قديمًا لا الشيفرة

**الفحص:** التعريف الوحيد في `rust-port/ustr/bridges.cpp:320`، و`rust-port/modules/bridges.cpp:190`
**تصريح `extern` فقط** (مع تعليق يشرح إزالة التعريف المكرر). و`python3 scripts/check-bridge-duplicates.py`
يقول: **«no symbol is defined in more than one bridge file»**.
**السبب: `modules/bridges.o` قديم** من بناء سابق؛ بعد إعادة التصريف لا يعرّفه إلا
`ustr/bridges.o` (تحقق بـ`nm` على كل `bridges.o`).
**الدرس: فحص التكرار على الكائنات يحتاج إعادة تصريف أولًا، وإلا يقيس بناءً سابقًا.**

## 2026-12-31: `alifAST_compare` - رُجِعَ عنها: منقولة بلا منطق، بيانات تمرّ

**القرار (الأب):** **لا دمج بلا دليل.** تسلسل العوامل (`ASDLIntSeq`) يمرّ من رست إلى الجسر
بلا أن تلمسه رست، **فلا توجد خانة في الجسم المنقول تُخرَّب وتحرّك شاهدًا**. الشاهد الوحيد
(١٥ صنف أ) يقيس ++C لا رست.

**النتيجة: رُجِعَ عن النقل**، وعادت `alifAST_compare` كاملة في ++C، والجسر
`alifRustAST_compare` كما كان، وحُذف `alifRustAST_compare` من `parser/src/lib.rs`.
**البصمة رجعت `5edc878b`** - وهي حالة ما قبل النقل المقيسة.

**التصنيف الجديد في الحصيلة: «منقولة بلا منطق - بيانات تمرّ»**، للتفريق عن
«منقولة بلا إثبات مزدوج» (حيث يوجد قرار في رست لكن لا شاهد).

## نقل alif_mergeZeroLocalRefcount إلى رست (٢١ سطرًا → ٠)

الدالة الثانية في الحرارة (١,٧٦٨ نداء خارجيًا). الجسم: تحميل `Acquire` لـ`refShared`،
تصفير `threadID` بـ`Relaxed` (سطر ٣٢١ في `AlifAtomicGCC.h`)، ثم دمج العدّ المحلي مع المشترك
بـ`(shared & ~0x3) | ALIF_REF_MERGED` داخل CAS بـSeqCst، ثم تحرير إن كان الناتج `MERGED`.

الثوابت من `RefCount.h`: `ALIFREF_SHARED_FLAG_MASK=0x3` (:17)، `ALIF_REF_MERGED=0x3` (:22).
الحقلان يُقرآن عبر `offset_of!` من المرآة المُثبَّتة (`threadID` و`refShared`).

**القياس:** بوابة ١٦ شردة على ٩٥٩: **٩٤٧ ناجح / ٠ فاشل / ١١ انهيار معروف / ١ معلَّق معروف**،
ثنائي ٨,٤٠٤,٠٤٠ بايت، md5 `367d34407357fe7a811cf1218209422c`. **لا انحدار.**

**حرارة `AlifObject.o` بعد الشريحتين:** ٣,٩٦٢ نداء، منها ٣,٥٣٢ كانا في الدالتين - وكلتاهما
صارتا غلافين في ++C. المتبقي الأسخن: `alifObject_setAttr` (١٩١).

## 2027-01-01: خلاصة المسار بعد الـrebase على main (271e28f0)

**ملاحظة على هذا الـrebase:** كوميتاتي كانت تُلحق بنودًا في NOTES/CENSUS، وتعارضت مع نسخة main.
حُلَّت كلها بأخذ **نسخة main** للوثائق، فالبنود المفصّلة لكل شريحة **غير موجودة في الشجرة بعد الـrebase** -
هذه الخلاصة تلخّصها. (السجل الكامل موجود في كوميتات الفرع قبل الـrebase: 9bec579b..d7cd0b01.)

**منقول بإثبات مزدوج (١٤):** uStr_char · uStr_sliceStep · uStr_repeat · uStr_repr · alifUStr_richCompare ·
_alifUStr_findMaxChar · alifUStr_fromObject · alifUStr_fsConverter · alifAST_binOp · alifAST_unaryOp ·
alifAST_augAssign · format_floatShort (قرارات التنسيق) · alifOS_doubleToString (قرارات الصيغة) ·
_alif_dgStrToDouble إشارة الأسّ.

**مسارات ساخنة تبقى في ++C (٥):** alifAST_call · alifAST_attribute · alifAST_subScript ·
_alif_dgStrToDouble تعديل nd0 · format_floatInternal (يُصرَّف ولا يُنفَّذ: تخريب في .o جديد وربط مؤكَّد بلا أثر).

**بلا شواهد:** convert_simple رمز p · DoubleToASCII تجميع k · alifImport_resolveNameWithPackageContext · builtin_chr clamp.

**أين يقع الرفض فعلًا (تصحيح):** «تركيب عشري غير صحيح» يُصدره **المحلّل في رست**:
`rust-port/abiport/src/lib.rs` → `verify_end_of_number` (سطر ٤٠٩، والنداء في ~٨٦٢)، **لا** في
`alifOS_stringToDouble`. ولذلك تخريب شرط `!*failPos != '\0'` هناك لا يسقط شاهدًا.
التغطية القائمة لهذه الحالة: `tests/conformance/02_float.alif` (لترال `1.5e300` → خطأ نسقي).

**قواعد مثبتة بالقياس في هذا المسار:**
1. «صرّفته وربطته ثم لم يتغيّر شيء» إثبات أن الجسم غير منفَّذ؛ قراءة الشروط والأعلام ليست إثباتًا في أي اتجاه.
2. أي بصمة تُقرأ بعد بناء لازم يكون في اللوج سطر ربط (`guard - binary`)، لا «resuming an existing build».
3. المُفوِّد المتبقي بعد نقل دالة **دورة** (غلاف ++C ← رست ← غلاف)، لا تكرار: بعد كل نقل `grep -c` للمُفوِّد = صفر و`nm` = ١.
4. قبل الحكم بأن شرطًا مسؤول عن رفض: خرّبه وتأكد أن شاهدًا **قائمًا** يسقط.
5. أي نمط بحث في الكوربس يُكتب بـ`-F` أو `-E`؛ grep بلا `-F` أعطى صفرًا مضلِّلًا وأوقف شريحة.

**حالة الشاهد الجديد:** `tests/conformance/291_float_str_errors.alif` + `.expected` (من المرجع بمسار `<repo>`)
مضافان على هذا الأساس.

## 2027-01-01: `chr clamp` - الشاهد أُضيف، والشرط **غير مرئي في المخرج**

**التغطية كانت صفرًا:** `حرف(` (chr) لم يكن في أي ملف اختبار. أُضيف
`tests/conformance/292_chr_bounds.alif` (حرف(65) · حرف(0x1F600) · حرف(عدد ضخم) → خطأ)،
و`.expected` من المرجع بمسار `<repo>`، والثنائي يطابقه.

**القياس:** تخريب اتجاه clamp (`overflow < 0 ? INT_MIN : INT_MAX` → معكوس) **حرّك البصمة**
(`23fe5b89` → `59db22d6`) **ولم يُغيّر الشاهد**: رسالة الخطأ `معامل chr() ليس في مدى(0x110000)`
لا تحمل القيمة، فالاتجاهان يعطيان نفس النص. **الخلاصة: الشرط غير مرئي في المخرج** - لا أن الجسم
غير منفَّذ ولا أن الحالة غير ممثَّلة. لا نقل: لا يوجد شاهد يمكن أن يسقط.

**ملاحظة على حارس switch-bypass في شجرتي (ليست مساري):** بعد بناء كامل وإعادة توليد
`TypeObject_rustc.o` (03:14:02، أحدث من `TypeObject.o` 03:03:51) والحارس أخضر، البوابة تفشل:
٥ نداءات داخلية إلى `_cpp` غير مسموحة - `TypeObject_rustc.o:_alifType_lookupRef_cpp` و`alifType_isSubType_cpp`.
`nm` على `TypeObject.o` يُظهر أن الاثنين **معرَّفان** فيه، و`rust-port/types/ported.txt` يسرد
`alifType_isSubType` (سطر ٦) و`_alifType_lookupRef` (سطر ١٦) كنقل عادي لا `override:` - فيُعاد تسميتهما.
**هذا في مسار TypeObject لا في مساري**؛ الخطوة القادمة عندي بناء `--clean` لتحديد إن كان السبب
كائنات موروثة من شجرة ما قبل الـrebase.

## pkgcontext — `alifImport_resolveNameWithPackageContext` (Import.cpp:217)

- الشرط تحت الاختبار: `strcmp(name, p + 1) == 0` (سطر 221) جوه `if (PKGCONTEXT != nullptr)`.
- التخريب: `... == 0 and 0` → الفرع مايتاخدش أبدًا. بناء مستأنف، سطر الحارس ظهر (`guard - binary 8449344 bytes`)، البصمة اتحركت **04d1ec6b → 23eb694a**.
- البوابة الكاملة على الثنائي المخروب، 8 شرائح: 131/131/129/129/128/127/128/128 = **1031 ناجح، 0 فاشل** — نفس نتيجة الثنائي النضيف بالحرف.
- **الحكم: غير ممثَّل.** مفيش شاهد في البوابة بيعدّي على الشرط ده، فأي بورت للدالة دلوقتي هيكون بلا إثبات.
- الأساس: main `d8b903d`. الثنائي رجع بعد الرجوع عن التخريب إلى `04d1ec6b`.

## دود ميت في `FormatterUStr.cpp`: `get_integer` / `is_alignmentToken` / `is_signElement`

- الدوال الثلاث (سطور 27-73 قبل التعديل) تُستدعى فقط من جسم C++ للمحلّل `parseInternal_renderFormatSpec`، وهذا الجسم محجوب بـ`#ifndef ALIF_RUST_RUNTIME` (المحلّل نفسه في `rust-port/runtime/src/formatspec.rs`).
- الإثبات: تخريب `get_integer` (`*result = accumulator + 1`) مع بناء مستأنف وربط مؤكَّد (`FormatterUStr.o` 04:09:59، الثنائي 04:10:05) **ما حرّكش البصمة**: 04d1ec6b قبل وبعد.
- الإجراء: حُجبت الثلاثة تحت `#ifndef ALIF_RUST_RUNTIME` (النسخة غير الرستية تبقى كما هي)، وأُعيد البناء: البصمة **04d1ec6b** نفسها بالبايت، والبوابة الكاملة 8 شرائح: 131/131/129/129/128/127/128/128 = **1031 ناجح، 0 فاشل**.
- الأساس: main `d8b903d`.

## `format_stringInternal` و`_alifLong_formatAdvancedWriter`: ميتان في بناء رست

- `format_stringInternal` (`FormatterUStr.cpp:677`، 96 سطرًا): مستدعاه الوحيد سطر ~1279 جوّه `#ifndef ALIF_RUST_RUNTIME`، والمنطق الحيّ في `rust-port/runtime/src/formatspec.rs:289` (`format_string_internal`) يُستدعى من التوزيع سطر 370. حُجب تحت `#ifndef ALIF_RUST_RUNTIME`، والبصمة **قبل = بعد = `87e1b28a`** (8455304 بايت) ⇒ الـ96 سطرًا لم تكن في الثنائي.
- `_alifLong_formatAdvancedWriter`: جسم ++C سطر 1373 **محجوب أصلاً** بـ`#ifndef ALIF_RUST_RUNTIME` (1372-1470)؛ النسخة الحيّة سطر 1526 في فرع رست تنادي `alifRustFormat_longWriter`، والمنطق في `formatspec.rs` (~391). **لا يحتاج أي تعديل** — التنسيق الفعلي هناك، لا في الـ150 سطرًا.
- الأساس: main `5a57bd37`. البوابة الكاملة بعد الحجب: 8 شرائح، 129/129/130/129/130/131/130/130 = **1038 ناجح، 0 فاشل**.

## `parse_format` (GetArgs.cpp:1343): غير ممثَّل

- تخريب ١: `min = INT_MAX` → `0` (سطر 1359). البناء: سطر الحارس ظهر، البصمة **87e1b28a → bb5ce81d**. البوابة الكاملة 8 شرائح (129/129/130/129/130/131/130/129) = **1038 ناجح، 0 فاشل** ⇒ صفر شواهد.
- تخريب ٢ (أقوى، يقطع الدالة من أولها): `return -1;` كأول سطر في الجسم (سطر 1346). البصمة **→ f7fc2687**. الشرائح 0 و3 و5: 129/129/131 ناجح، 0 فاشل ⇒ صفر شواهد حتى مع قطع الدالة.
- **الحكم: غير ممثَّل** — الكوربس ما بيمرّرش معاملات بالكلمة المفتاحية لدوال مبنية بتمرّ على `_parser_init`، فالدالة مش داخلة في أي قياس. أي بورت لها الآن بلا إثبات.
- بعد الرجوع: البصمة رجعت **87e1b28a**، صفر تخريب، الشجرة مطابقة لـHEAD.

## قائمة «غير ممثَّل» (اتفحصت بتخريب، وصفر شواهد)

| الدالة | الملف:السطر | التخريب | البصمة | النتيجة |
| --- | --- | --- | --- | --- |
| `alifImport_resolveNameWithPackageContext` | Import.cpp:217 (`strcmp(name, p+1)==0` سطر 221) | `and 0` (الفرع مايتاخدش) | 04d1ec6b → 23eb694a | بوابة كاملة 1031/0 ⇒ غير ممثَّل |
| `parse_format` | GetArgs.cpp:1343 | (١) `min = INT_MAX → 0` سطر 1359 (٢) `return -1;` كأول سطر في الجسم — **قطع الدالة من أولها** | 87e1b28a → bb5ce81d ثم → f7fc2687 | بوابة كاملة 1038/0 في (١)، والشرائح 0/3/5 = 129/129/131 في (٢) ⇒ غير ممثَّل |

- التخريب (٢) هو أقوى دليل ممكن: أي مسار كان بيوصل `parse_format` كان هيسقط، والبوابة ما سقطش فيها ولا شاهد.

## قائمة «ميت/محجوب في بناء رست» (الجسم مش في الثنائي)

| الدالة | الملف:السطر | الدليل |
| --- | --- | --- |
| `get_integer` · `is_alignmentToken` · `is_signElement` | FormatterUStr.cpp:27-73 | حُجبت، البصمة 04d1ec6b قبل/بعد |
| `format_stringInternal` (96 سطرًا) | FormatterUStr.cpp:677 | حُجب، البصمة 87e1b28a قبل/بعد |
| `_alifLong_formatAdvancedWriter` جسم ++C (150 سطرًا) | FormatterUStr.cpp:1373-1469 | محجوب أصلاً بـ`#ifndef ALIF_RUST_RUNTIME`؛ الحيّ سطر 1526 → `alifRustFormat_longWriter` → `formatspec.rs` |

## `_alifArg_checkPositional` (GetArgs.cpp:2087) — منقولة إلى رست

- **فحص التمثيل**: تخريب `alifArg_unpackTuple` (سطر 2144) بـ`return 0;` كأول سطر في الجسم — قطع الدالة من أولها. البصمة **87e1b28a → e9d4e59c**، والشرائح 3 و5: **129/129 و128/128 ساقطة، صفر ناجح** ⇒ كل الكوربس بيمرّ من هنا. أقوى إثبات تمثيل في الحارة.
- **البورت**: حلقة `va_arg` في `unpack_stack` **تبقى في ++C** (رست مايقراش `va_list`)، والقرار فقط انتقل: `alifRustArgs_checkPositional` في `rust-port/runtime/src/args.rs`، والجسم ++C بقى استدعاء جسر (5 أسطر).
- **بعد البورت**: سطر الحارس `guard - binary 8455360 bytes`، البصمة `f3b255ad` (عن 87e1b28a). البوابة: الشرائح 3/5/1/2/4/6/7 = 129/131/129/130/130/130/130، **0 فاشل**.

### شواهد `_alifArg_checkPositional` (من الشواهد القائمة، بلا ملف جديد)

سقطت كلها في فحص التمثيل وعدّت بعد البورت: `examples/Statements.alif`، `tests/conf155_div_by_zero.alif`، `tests/conf166_ascii_compare.alif`، `tests/conf174_find_count.alif`، `tests/conf181_longformat.alif`، `tests/conf188_fillnumber.alif` … وإجمالًا **129/129 في الشريحة 3 و128/128 في الشريحة 5**. البورت على `f3b255ad`: البوابة 1038/0 (8 شرائح).

## قاعدتان إلزاميتان في كل شريحة

1. **`va_list` لا يُقرأ من رست**: أي دالة فيها `va_arg` — القرار ينتقل إلى رست، والقراءة (`va_arg`) والكتابة تبقى في ++C، والجسر يأخذ القيم المفكوكة أو يعيد القرار. (`_alifArg_checkPositional` مثال: القرار في `args.rs`، الحلقة في `unpack_stack`.)
2. **أي ملف `.rs` جديد يُعمل له commit قبل تشغيل البوابة**: حارس `orphan-modules` يرفض الملفات غير المتتبَّعة في git **قبل** تشغيل أي اختبار، فالنتيجة تكون «بوابة حمراء بلا قياس» لا فشل اختبار. خطوة صريحة في قائمة الشريحة: اكتب الملف ← `git add` ← commit ← بعدها البناء والبوابة.

## `scan_keywords` (GetArgs.cpp:1325) — منقولة إلى رست

- **التمثيل (معزول)**: تخريب `scan_keywords` وحده (`*_ptotal = 0; *_pposonly = 0; return 0;`) — البصمة **f3b255ad → 06326ba3**، والشريحة 5: **128/128 ساقطة، صفر ناجح**. (جرّبت `find_keyword` معها في تخريب واحد فسقط كل شيء أيضًا؛ العزل أعلاه يخصّ `scan_keywords` وحدها.)
- **البورت**: العدّ والفصل في `alifRustArgs_scanKeywords` (`rust-port/runtime/src/args.rs`)؛ رفع الخطأ (`اسم كلمة مفتاحية فارغة`) باقٍ في ++C، وجسم ++C 9 أسطر.
- **بعد البورت**: سطر الحارس `guard - binary 8455408 bytes`، البصمة `d29f16d8`.

## `find_keyword` (GetArgs.cpp:1515) — ممثَّلة، والبورت جاي

- **تمثيل معزول**: تخريبها وحدها (`return nullptr;` كأول سطر) — البصمة **d29f16d8 → f150b267**، والشريحتان 3 و5: **129/129 و128/128 ساقطة، صفر ناجح**.
- **ليست غلافًا**: قرار حقيقي — بحث بالهوية (مؤشر) ثم بحث بمساواة نصية (`_alifUStr_equal`)، وإرجاع مرجع جديد (`ALIF_NEWREF`). فتُحسب بورتًا لا غلافًا.
- رُجع التخريب: البصمة عادت `d29f16d8` (بناء تزايدي)، الشجرة نضيفة.

### `find_keyword` — البورت (بعد إثبات التمثيل)

- **النقل**: البحث (هوية ثم مساواة نصية) في `alifRustArgs_findKeyword` (`rust-port/runtime/src/args.rs`) ويعيد **الفهرس** أو -1؛ `ALIF_NEWREF` في ++C (ملكية). جسم ++C: 2 أسطر عمل.
- **جسر جديد**: `alifRustC_argsUStrEqual` في `rust-port/runtime/bridges.cpp` — لأن `_alifUStr_equal` لها ربط ++C (مُشوَّه: `_Z15_alifUStr_equal…`) فما تنادى من رست مباشرة. تعريف واحد (حارس التكرار ما اشتكاش منه).
- **تخريب البورت في رست** (`return -1`): البصمة 1fa55b1b → 4a28b672، والشريحة 5 **128/128 ساقطة** ⇒ البورت هو المسار المنفَّذ، لا بقايا ++C.
- **بعد الرجوع**: البصمة رجعت `1fa55b1b`، والبوابة الكاملة 8 شرائح: 129/129/130/129/130/131/130/130 = **1038 ناجح، 0 فاشل**.
- **ملاحظة تصادم**: لُمس `rust-port/runtime/src/lib.rs` (سطر `pub mod args;` واحد) و`rust-port/runtime/bridges.cpp` (جسر واحد).

## مكرِّر النص: `UStrIter_next` ممثَّلة، `uStr_asciiIterNext` غير ممثَّلة

- **`UStrIter_next` (UStrObject.cpp:6705)**: تخريب `it->itIndex++` → `+= 2` (البصمة 1fa55b1b → e029d462) لم يُسقط شيئًا في الشريحة 5، لكنه أسقط **شاهدًا واحدًا** في الشريحة 3: `tests/conformance/objgen03_arguments.alif` (خرج مختلف: `['اا', 'جج']` بدل `['اا', 'بب', 'جج']`). ⇒ **ممثَّلة بشاهد واحد**.
- **`uStr_asciiIterNext` (6725)**: بعد إرجاع العامة وتخريب الآسكي وحده (البصمة 12a210f2)، الشاهد `objgen03_arguments` **عدّى** (diff=0) ⇒ **غير ممثَّلة**: الكوربس يمرّ من المكرِّر العام لا من مسار الآسكي.
- الشريحة 5 ما فيهاش شاهد للمكرِّر، فحكمها لازم يكون بالشريحة 3 أو بالملف مباشرة — مش بالشريحة 5.
- رُجع التخريبان: البصمة عادت `1fa55b1b`.

### تصحيح: `uStr_asciiIterNext` غير ممثَّلة — بالكوربس كله هذه المرة

- التخريب السابق (ملف واحد فقط) ما كانش دليلًا. أُعيد على **الكوربس كامل**: `_it->itIndex++` → `+= 2`، بناء نظيف على `c3b39bfb`، البوابة 8 شرائح: 132/131/130/131/132/132/132/132 = **1052 ناجح، 0 فاشل** ⇒ صفر شواهد على الكوربس كله.
- **قاعدة جديدة**: تخريب ما أسقطش حاجة في شريحة واحدة **≠** غير ممثَّلة. الحكم من فرق الكوربس كله؛ الشريحة مؤشر سريع فقط.
- **الشاهد المرجعي لعائلة مكرّر النص**: `tests/conformance/objgen03_arguments.alif` — هو اللي أسقط مكرِّر النص العام، مش أي برنامج مكتوب باليد.

### `UStrIter_next` — البورت مكتمل بالأرقام

- الأساس **`b7a27264`** · البناء بالمراحل (`--clean --stage=1`، `--stage=2`، `--stage=3`): سطر الحارس `guard - binary 8478544 bytes`، البصمة **`914605e8`**.
- **تخريب البورت في رست** (`alifRustUStr_iterNext` ترجع -1) + `cargo build --release` في الكرْت + `--stage=3`: البصمة **914605e8 → 9f1d18c1**، والشاهد `tests/conformance/objgen03_arguments.alif` سقط **لوحده** (`[]` بدل `['اا', 'بب', 'جج']`).
- بعد الرجوع: البصمة رجعت `914605e8`.
- البوابة الكاملة، 8 شرائح: 133/133/133/133/132/131/130/131 = **1056 ناجح، 0 فاشل**.
- **درس البناء**: `--stage=2` بيحتاج إعادة نداء (بيقطع)؛ و`make release` لوحده مش دليل؛ وسطر `guard - binary` هو الإثبات. وأي إعادة بناء للكرْت بعد `freezemodule` بتخلّي البوابة ترفض («freezemodule أقدم من أرشيف رست») — لازم `--stage=2` بعدها.

## `uStr_resize` (UStrObject.cpp:994): مفيش شاهد في الكوربس — لكن مسار البناء بيوصلها

- تخريب ١ (قطع الدالة: `return -1` في أول الجسم): **البناء نفسه فشل** — `freeze failed: GetPath` في `--stage=3`. يعني أداة التجميد (frozen module) بتوصل `uStr_resize` وقت البناء.
- تخريب ٢ (إلغاء فرع الطول صفر: `if (_length == 0 and 0)`): البصمة **914605e8 → 46bc05d5**، والبوابة الكاملة 8 شرائح: 133/133/133/132/131/130/131/133 = **1056 ناجح، 0 فاشل** ⇒ **صفر شواهد في الكوربس**.
- الحكم: `uStr_resize` **بلا شاهد في الكوربس**، لكنها **مُثبتة الوصول وقت البناء** (تخريب القطع أسقط التجميد). أي بورت لها لازم يقاس بالبناء (freeze) لا بالكوربس، وده نوع دليل مختلف لازم يتقال صريح.
- `uStr_startsWithImpl` و`uStr_endsWithImpl`: **أغلفة بحتة** (3 أسطر تفويض لـ`_alifUStr_startsWith`/`endsWith` المنقولتين أصلًا) ⇒ تُسجَّل في `scripts/ported-bodies-wrappers.txt` ولا تُحسب بورتًا.

## `uStr_subScript` (UStrObject.cpp:6324) — منقولة: قرار الشريحة في رست

- **تمثيل معزول**: تخريب ضبط الفهرس السالب (`if (i < 0 and 0)`) — البصمة **914605e8 → 3461cfcc**، وأسقط `tests/conformance/74_unicode_slice.alif` (الشريحة 2). ⇒ ممثَّلة.
- **البورت**: `alifRustUStr_slicePlan(len, start, slicelength, step) -> i32` في `rust-port/ustr/src/lib.rs` يعيد 0 = فارغ، 1 = بلا تغيير، 2 = `subString`، 3 = الحالة العامة؛ و++C يوزّع على النتيجة (التنفيذ والكتابة عنده).
- **تخريب البورت في رست** (`return 0`): البصمة **d0237214 → 77fa0523**، والشريحة 2 سقطت بـ**4 شواهد**: `74_unicode_slice`، `objslic15_types`، `objslic23_concatenated` + واحد. بعد الرجوع: البصمة رجعت `d0237214`.
- **البوابة الكاملة**: 133/133/133/133/132/131/130/131 = **1056 ناجح، 0 فاشل**، سطر الحارس `guard - binary 8478592 bytes`، الأساس `b7a27264`.

## تصنيف ثالث للعدّاد: `ported-decisions.*.txt`

- **جسم ++C لسه موجود وبينفّذ** في كل ما نقلته حتى الآن: `uStr_subScript` (يوزّع على أربع حالات وينفّذ ويكتب)، `UStrIter_next` (`uStr_char` + `ALIF_DECREF`)، `_alifArg_checkPositional`/`scan_keywords`/`find_keyword` (غلاف تفويض + ملكية).
- فالعدّاد الصادق: **صفر بورتات** بهذا المعنى في حارتي حتى الآن؛ اللي اتنقل **قرار** فقط. الأسماء انتقلت من `ported.format.txt` إلى `ported-decisions.format.txt` في الكرْتتين.
- لاحظ: حارس `ported-bodies` ما التقطش ده، لأنه بيقيس آلية `switch_prep` (إعادة تسمية `_cpp`)، ونقل القرار بجسر لا يعيد تسمية. أي اسم في `ported*.txt` لازم يُراجع يدويًا حتى يتوسّع الحارس.

## `uStr_subScript` — بورت كامل، وجسم ++C اختفى (عدّاد +1)

- **الشكل**: التوزيع والحالات الأربع كلها في `alifRustUStr_subScript` (`rust-port/ustr/src/lib.rs`)؛ `_uStrAsMapping_` في `UStrObject.cpp` يشاور على رمز رست `extern "C"` مباشرة، **والدالة مسفوحة** من الملف (بقى فيه تعليق الجسور فقط).
- **مسار الفهرس أُعيد بناؤه في رست** بدل جسر إلى `uStr_getItem` (كانت `static`): حدّ + `IndexError` بنص «مؤشر النص خارج النطاق» + `alifRustUStr_char(readUnit(...))`.
- **الجسور** في `rust-port/ustr/bridges.cpp` (ملف واحد، لا في `UStrObject.cpp`): السبب أن `UStrObject.cpp` بيتصرّف مرتين (`UStrObject.o` و`UStrObject_rustc.o`) فأي `extern "C"` غير محجوب فيه بيتكرر — و`duplicate-symbols` رفضه فعلًا في أول محاولة.
- **الأرقام**: البصمة `be90dbbc`، سطر الحارس `guard - binary 8479032 bytes`، البوابة الكاملة 8 شرائح: 133/133/133/133/132/131/130/131 = **1056 ناجح، 0 فاشل**.
- **تخريب البورت في رست** (يرجّع النص الفارغ دائمًا): البصمة `8cf88390 → c90172bc`، والشواهد `74_unicode_slice` و`objslic15_types` سقطا. بعد الرجوع رجعت البصمة.

## `UStrIter_next` — بورت كامل، وجسم ++C اختفى (عدّاد +1)

- **الشكل**: المنطق كله (الحدّ، قراءة الحرف، زيادة الفهرس، تحرير المرجع عند النهاية) في `alifRustUStr_iterNext`؛ `_alifUStrIterType_.iterNext` يشاور على رمز رست، **والدالة مسفوحة** من `UStrObject.cpp`.
- **عقبة وحلّها**: حقول `UStrIterObject` كانت محلية في الملف، والجسور لازم تكون في `bridges.cpp` (لأن `UStrObject.cpp` بيتصرّف مرتين). فالتعريف انتقل إلى `source/AlifCore/Include/Core/AlifCore_UStrObject.h`، والوصول للحقول عبر جسور `alifRustC_ustrIterSeq/SetSeq/Index/SetIndex` + `alifRustC_ustrDecref`.
- **الأرقام**: البصمة `308e7ce4`، الحارس `guard - binary 8479208 bytes`، البوابة 8 شرائح: 133/133/133/133/132/131/130/131 = **1056 ناجح، 0 فاشل**.
- **تخريب البورت في رست**: البصمة `308e7ce4 → bc7a61ac`، والشاهد `objgen03_arguments` سقط. بعد الرجوع رجعت البصمة.

## `_alifArg_checkPositional` — بورت بلا غلاف عبر `#[export_name]` (عدّاد +1)

- الاسم المُشوَّه `_Z24_alifArg_checkPositionalPKclll` (من `nm` على `GetArgs.o`) يُصدَّر من رست:
  `#[export_name = "_Z24_alifArg_checkPositionalPKclll"] pub extern "C" fn alif_arg_check_positional(...)`.
  الوسائط كلها POD (`const char*`, `long`, `long`, `long`) فالـABI مطابق.
- **الجسم ++C مسفوح** من `GetArgs.cpp` (بقى فيه تصريح الهيدر فقط)، و`nm` على الثنائي يوري **`T`** واحد بالاسم المُشوَّه.
- **تخريب البورت في رست** (`return 0`): البصمة `f7f4ab2f → f1ac586c`، والشريحة 5 سقطت بالكامل (**131/131**). بعد الرجوع رجعت البصمة.
- **الأرقام**: البصمة `f7f4ab2f`، الحارس `guard - binary 8479152 bytes`، البوابة 8 شرائح: 133/133/133/133/132/131/130/131 = **1056 ناجح، 0 فاشل**.
- **شكل رابع للقواعد**: «اسم C++ مُشوَّه يتنقل بلا غلاف عبر `#[export_name]`، بشرط وسائط POD» — بيفتح كل الأسماء المغلّفة في `GetArgs.cpp`.

## `find_keyword` — بورت بلا غلاف عبر `#[export_name]` (عدّاد +1)

- الاسم المُشوَّه `_Z12find_keywordP10AlifObjectPKS0_S0_` (بعد رفع `static` عن التعريف) يُصدَّر من رست، **وزيادة المرجع (`ALIF_NEWREF`) اتنقلت إلى رست** عبر جسر `alifRustC_argsIncref` في `rust-port/runtime/bridges.cpp`.
- **الجسم ++C مسفوح** من `GetArgs.cpp`، و`nm` على الثنائي يوري `T` واحد بالاسم المُشوَّه.
- **تخريب البورت في رست** (`return null`): البصمة `ce50386b → c55882c4`، والشريحة 5 سقطت بالكامل (**131/131**). بعد الرجوع رجعت البصمة.
- **الأرقام**: البصمة `ce50386b`، الحارس `guard - binary 8479200 bytes`، البوابة 8 شرائح: 133/133/133/133/132/131/130/131 = **1056 ناجح، 0 فاشل**.
- `scan_keywords` **لسه قرارًا**: تعريفها `static` (رمز محلي `_ZL12scan_keywords…`)، فلازم رفع `static` أولًا قبل `export_name`.
