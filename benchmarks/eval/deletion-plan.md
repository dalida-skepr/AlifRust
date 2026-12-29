# S7: deleting the C++ evaluation loop

Written before anything is deleted. No file changes under this plan until main has read it.

## What the deletion removes

| what | size | where |
|---|---|---|
| `alifEval_evalFrameDefault` | 2,998 lines (AlifEval.cpp:278-3275): ~120 prologue and dispatch, 2,827 in 101 `TARGET` blocks, 73 in the shared tail (`error:`, `exception_unwind:`, `exit_unwind:`, `resume_with_error:`) | `source/AlifCore/Objects/AlifEval.cpp` |
| the switch machinery | `eval_switch.cpp` (20 lines), the `objcopy` rename step in `switch_prep.sh`, the `ALIF_CPP_EVAL` / `ALIF_RUST_LOOP` / `ALIF_RUST_HOOK` selection in `lib.rs` | `rust-port/eval/` |
| the gate's two-binary comparison | phases 1-6 of `benchmarks/eval/check.sh` each build both binaries and diff them | `benchmarks/eval/check.sh` |

What stays: `eval/bridges.cpp` (1,165 lines) and the frame accessors, because they are the loop's
interface to the object model, and the object model is a later stage.

## 1. Coverage before deletion

Every path the deletion removes needs a corpus program that reaches it, or the C++ for that path stays
and the deletion is partial.

`benchmarks/eval/opcode-reachability.md` is that ledger, one row per handler:

Re-measured after the evalFrame wiring fix (4bbfb8bd), with the baseline subtracted - the numbers this
plan was first written against counted the interpreter's own startup as coverage. Full table in
`opcode-reachability.md`, classes in `coverage-ledger.md`:

| class | handlers | what it means for S7 |
|---|---|---|
| A. dispatched, reached by a program | 13 | a program drives it and its output is pinned against the reference |
| B. dispatched only by the startup baseline | 72 | these execute on every single start, and every program in the suite compares output, so a wrong startup is already caught by all 475 of them - not a gap |
| C. dispatched by nothing | 53 | after deletion each has one implementation and no second opinion; the list is `class-c-untested.md` and it shrinks only by measurement |

Class B is not a coverage gap and needs no new work before deletion: those handlers run before every
test, and the suite compares the output of all 475 programs, so a startup-path regression fails the
suite immediately. That is why the deletion is authorised on this ledger rather than on 138/138
coverage.

The function still cannot be half-deleted: it is one symbol, one link unit, and the fallback
`ALIF_CPP_EVAL=1` needs it whole until the last handler is covered. The difference from the first
version of this plan is that the fallback is no longer what protects class C - the archived reference
binary is, because a binary can outlive the code and a dead arm cannot.

That splits S7 in two:

- **S7a, coverage.** Write corpus programs for the 55 uncovered handlers, in the same order and with
  the same method as every slice so far: program first against the reference, `.expected` from the
  reference binary, then confirm with `rust-port/eval/tools/opcodes-reached.sh` that the handler is
  actually reached. Some will turn out to need a construct the compiler cannot emit (the S1 finding:
  `JUMP_BACKWARD_NO_INTERRUPT` and `CACHE`); those go in the ledger as unreachable with the reason,
  and the owner decides whether an unreachable handler's C++ is deleted blind or kept.
- **S7b, the deletion.** Only after every reachable handler is covered or the owner has ruled on the
  unreachable ones.

## 2. The recording, and how it stays checkable

The gate currently compares two binaries built from the same tree. After deletion there is one binary,
so the comparison has to be against a record.

The record is generated from a **reference build of a named commit**, and the record file carries, in
its first lines: the commit, the build time, the reference binary's size and sha256, the corpus file
count, and the sha256 of the expectations file. A reader in six months can rebuild that commit and
check the record still describes it; without those five facts "the recorded reference" is a claim.

Format follows `benchmarks/eval/reference-6068083f.md`, which already exists for the eval baseline, and
`rust-port/eval/formatcases.sh`, which is the working precedent: its expectations were generated from
a C++ build at `CPP_REF_COMMIT=eb163a5b` and are never regenerated from the port.

## 3. Commit structure

1. **The recording commit**, before anything is deleted: the expectations, the five facts, and the
   gate changed to compare one binary against the record. Green on both profiles before it lands.
2. **The deletion commit, deletion only.** One revert undoes it. The gate must be green on both
   profiles in the commit immediately before it, and the deletion commit must show the same numbers.
3. **The documentation commit, after and separate:** `AGENTS.md`'s eval section, `README`, and
   `skills/alif` stop describing `ALIF_CPP_EVAL`, and `rust-port/NOTES.md` records that the fallback
   was removed deliberately and why.

## 4. What the gate stops being able to catch

This is the real cost, and it belongs in the record rather than in a footnote.

- **Uncovered behaviour.** Today 55 handlers have no corpus program. After deletion nothing can tell
  whether their Rust is right, because there is no second implementation to disagree with.
- **Shared bugs.** The record is generated from the reference, so a bug the reference has is baked
  into the expectation. A port that reproduces it passes. The double-close found in S2 would have been
  caught by the two-binary diff, not by a record.
- **Everything outside the corpus.** The corpus becomes the whole ground truth for eval. That is a
  change in what protects the code, not a detail of the change.

What replaces it: the corpus, the reachability ledger, and the fact that the C++ stays in git history
at a named commit, so a future disagreement can still be settled by building it.

## Open decisions for the owner

1. **Unreachable handlers** (2 today: `JUMP_BACKWARD_NO_INTERRUPT`, `CACHE`; plus anything S7a finds
   the compiler cannot emit): delete their C++ blind, or keep the function until a front end can emit
   them? Deleting blind is the only way to remove the function at all.
2. **Where the record lives and who regenerates it.** Regeneration must be a deliberate, reviewed act
   with a new commit and a new build time; if it is a script anyone runs after a red gate, the record
   becomes a rubber stamp.
3. **Whether the two-binary diff is kept in history as a tool** for the object-model stage, which will
   want to compare against a C++ build again. `scripts/build-reference.sh` builds one from any commit,
   so the answer may be "no tool needed, the script plus a commit is enough".

## S7a, measured: the 55 split by the file that emits them

The first pass of S7a produced a split that decides what each handler needs, and one negative result
worth recording: a program written with the obvious constructs (set, tuple, unary minus, tuple unpack,
keyword call, star call, class body) reached **none** of the 55. The constructs that emit them are not
the ones that look like they should, which is the S1 lesson again, so the ledger is built from the
emitter rather than from intuition.

| emitter | handlers | what a program needs |
|---|---|---|
| `Codegen.cpp` | 40 | an ordinary language construct; these are testable today |
| `Specialize.cpp` | 10 | a hot loop of the right operand types, because the adaptive counter has to fire before the specialised form is written. `BINARY_OP_ADD_INT` and its siblings are reachable only this way |
| `AlifAssemble.cpp` | 3 | `EXTENDED_ARG` needs an operand above 255 (three attempts failed to produce one: 300 integer constants, 300 string constants, a 300-statement if-body); `JUMP_BACKWARD_NO_INTERRUPT` needs a loop the assembler picks it for; `CACHE` is padding and is never dispatched, so it is unreachable by design and its handler is dead code in both builds |
| `FlowGraph.cpp` | 2 | `LOAD_FAST_CHECK` and `STORE_FAST_STORE_FAST` are peephole forms; the construct that produces them is in the flow graph, not in the parser |

So the work is 40 programs first, then 10 that need deliberate hot loops, then the 3 assembly forms and
2 peephole forms, of which `CACHE` is already established as unreachable.

The 40, by id: 4, 5, 6, 8, 9, 10, 13, 21, 22, 28, 30, 39, 40, 41, 45, 47, 48, 50, 51, 53, 57, 61, 63,
64, 69, 70, 71, 76, 90, 91, 92, 96, 99, 100, 102, 103, 104, 106, 110, 114.
