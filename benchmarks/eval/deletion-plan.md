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

| class | handlers | what it means for S7 |
|---|---|---|
| emitted and executed by the corpus | 45 | safe to delete: a program reaches it and its output is pinned |
| emitted, not reached by any program here | 55 | **not safe under this rule.** Deleting these removes behaviour nothing in the tree exercises |
| executed from frozen-module bytecode, no emitter in this tree | 1 (`INTERPRETER_EXIT`) | safe: the frozen modules reach it on every start |

So the honest position is that 55 of 101 paths are uncovered, and the function cannot be half-deleted:
it is one symbol, one link unit, and the fallback `ALIF_CPP_EVAL=1` needs it whole until the last
handler is covered.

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
