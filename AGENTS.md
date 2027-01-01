# AGENTS.md - guide for anyone working on this repo

## What this repo is
Alif 5.4.0: an Arabic programming language written in C++, with a lexer, a parser, an interpreter and a standard library.
Current direction: move parts of the language to **Rust**, and move whatever Alif can express into **Alif**, keeping C++ only as the reference to compare against.

## This file is the single source of truth
Every instruction the owner gives is appended here as a rule, in English, in his own meaning, and is followed before any work starts. If a later instruction contradicts an earlier rule, the rule is updated rather than both being left in place.

### Standing instructions from the owner (recorded as given)
- Port the language in order: parser, compiler/codegen, eval loop, object model, runtime services, modules, CLI. Work through the whole language until it is done and never idle waiting for a reply.
- Every stage is gated on equivalence (token stream, identical program output on all 14 programs, error messages included) and measured on the 6 benchmarks plus lexbench, with the delta reported per stage.
- Never break the C++ build. Keep the Rust path behind a flag (USE_RUST_LEXER and its successors) until its gate passes.
- The C++ side is the reference to compare against, never a place to write new code.
- `problems-لغة-ألف.md` lists every defect in the language itself, one or two lines each (symptom, file/function, status, repro). It stays in Arabic.
- **Rule: an exit code is not evidence.** Compare stdout and stderr with it, always.
  Three separate cases in one week where exit zero hid a wrong answer: four programs
  in `problems-لغة-ألف.md` print their defect and exit 0 (empty-pattern replace, عدم
  with a width, no base exception class, no separator in اطبع), the class-creation
  port returned success while doing nothing, and main recorded a defect that changed
  shape from a crash to silence with exit 0. A check that only reads the status is a
  check that passes when the program does nothing at all.
- **Rule: a number is not published until its artifact is committed.** A performance
  figure needs, in the tree, the input generator with its seed, one driver that runs in
  both configurations, the build command, and a checksum or token count proving both
  sides did the same work. Every number this repo lost - 28x on the lexer, 3.5x on the
  parser - was lost the same way: published without the thing that produces it being
  buildable from a clean clone. `benchmarks/lexbench/` is the shape to copy.
- **Rule: a defect both builds share is fixed in the reference first, and committed as a
  language fix - never inside a port slice.** Adding a missing arm in Rust first makes the
  port work on programs the reference dies on: a divergence in the direction that leaves
  nothing to compare against, and it hides a defect in the language behind a port that
  looks finished. The C++ fix is his language improving, and it is its own commit whether
  or not anyone is porting it. `documents/dict-comprehension-crash.md` is the worked
  example.
- **Rule: a killed git leaves a zero-byte `.git/index.lock`, and the next git command
  fails in a way that reads like something else entirely** - `git add` exits quietly with
  a sentence about another git process, `git status` still shows the files unstaged, and
  it is easy to conclude the paths were wrong or the tree was busy. When any git command
  fails or hangs for no visible reason, `ls -l .git/index.lock` first: a zero-byte lock
  with no live git process (check for `[git] <defunct>` entries in `ps`) is the leftover
  of an interrupted command, and removing it loses nothing. The same family as the
  corruption other lanes hit today, with a symptom that points at the wrong cause.
- **Rule: the conformance columns are three, and the release column has its own reasons.**
  The C++ reference, the Rust tree build and the published tarball are measured separately.
  A difference between the tarball and the tree is a pipeline fact - the published binary
  predates a fix on main - and it is never added to the port's count. Today the release
  column shows one diff the tree does not have (`ustr07_replace_empty`: the tarball still
  raises the empty-replacement MemoryError that 544eb52b fixed), so the published binary
  is behind the source. Anyone reading "3 differ" without that line will assume port work.
- **Rule: a benchmark comparison names the commit of both binaries.** One commit is half a
  provenance. Two binaries can be stale together, so identical checksums prove only that
  they agree with each other, not that either is the tree under test. `benchmarks/README.md`
  now says so where the table is, and the 2026-12-28 re-measurement at main `544eb52b`
  is there beside the old baseline so the gap is visible instead of guessed.
- **Rule: the release column can be red for reasons that are not the port, and that is now
  a pattern, not a one-off.** Two cases on 2026-12-28: `ustr07_replace_empty`, where the
  published tarball predates a fix on main, and the exception-unwind clobber
  (`236`/`237`), where the release carries the same bug the tree does. After the eval lane
  fixes the clobber the tree column goes green and the release column stays red until a
  new tarball is published - which looks exactly like a regression to anyone who does not
  know the pipeline. Say which column you mean, and say why it moved.
- Commit messages stay in Arabic.

## Never commit on a red build
Every commit goes through `scripts/commit-if-green.sh "message" <paths>`. It builds the C++ interpreter, runs every `tests/*.alif` against its `.expected`, and commits only if both pass; a red build or a failing test commits nothing. Use it instead of `git commit` so the check is not something anyone has to remember.

## Two rules that sit next to the governing rule

**1. Every finished part ships with a test.** A runnable program in `tests/` plus its `.expected` output, added in the same commit as the part itself. Nothing counts as done without one.

**2. Clean, short, no repetition.** One implementation per behaviour: shared helpers instead of copies, no duplicated rule living on both the C++ and the Rust side, and no dead or commented-out code left behind. His instruction: when Rust is done, the C++ is removed, not kept. While a part is being ported the C++ copy stands as the reference, and it is deleted in the same change that makes the Rust one pass its gate. The equivalence evidence - the token and AST dumps and the recorded numbers - is committed before the C++ side is removed, because after the removal that evidence is the only thing left to compare against. This applies to new code and to anything being touched.

## The governing rule
Write in Alif anything the language can express, even if it is slower today (it gets faster as the runtime improves).
What Alif cannot reach (libm, system calls, the lexer core, the object model, what the interpreter itself needs) is written in Rust.
C++ stays a reference for comparison only and is never chosen for new code.

## Decision: coverage before representation
Decided 26 Dec, by the owner through main, and not to be reopened by a later run.

The port moves through the stages in order - lexer, parser, codegen, eval loop, object model, runtime
services, modules, CLI - and the object model stage moves through its areas in the order in
`benchmarks/objectmodel-baseline.md`. Changing the object representation (so that objects stop being
allocated and refcounted C++ structs) is deliberately NOT part of that order.

Reason: a representation change is a real design step, and doing it mid-port would put the
identical-behaviour gate at risk while the port still covers only part of the language - a difference
that shows up then cannot be told apart from a porting bug. It becomes its own stage, after the port
covers the language, with its own baseline, and the owner decides on it when we get there.

What this means in practice: when a slice moves code without moving a number, say so plainly. A
correctness report that admits no speed was gained is worth more than an improvement story.

## Before blaming a port's logic, prove the switch is sound
Two questions that look like one, and are not:
- *Is the mechanism sound?* Prove it by running the port ALONGSIDE the C++ - the C++ call stays at
  the call site and the Rust body runs too, with a print to prove it is really entered. If that
  passes, the call site, the weak forwarder and the objcopy rename are all fine.
- *Can the program live without this function?* An empty body answers only this. For a function the
  program cannot live without, an empty body proves nothing about the mechanism - it proves the
  function is load-bearing, which is a different fact and a useless control.
Measured on `inherit_special`: four staged bodies (empty, sizes only, plus GC, full) all failed the
same way, and the alongside-the-C++ run passed with the full body. The body was never the variable.
Four builds went into proving that; the alongside run proves it in one.

When a port replaces the C++, write the C++ effects out as a checklist first - one line per field
set, per allocation, per reference count, per branch that can decline - and mark each line found,
missing or different against the Rust. Comparing two implementations by reading them side by side
finds wrong lines; only a checklist finds an absent one.

## Before pushing a change to a conditional block
Compile the file both ways, on this box, before the push:
`g++ -std=c++20 -fsyntax-only <the include flags the build uses> <file>` with and without the
macro that guards the block. A conditional that only one configuration ever compiles is how
seven functions in PreConfig.cpp stayed broken for a day: linux defined the macro, windows did
not, and nobody had asked a compiler to read the other branch. The check takes a second; a CI
round trip takes twenty minutes and, twice, did not fix it.

## Build

**A hash before/after is only meaningful if the binary is newer than the archives it links.** `make`
does relink when a Rust archive changes - `linuxBuild/Makefile:253` makes the archive a target of
`$(wildcard $(OBJECTS_DIR)/src/*.rs)` and line 233 puts it in `OBJECTS_DEPS` - so a stale binary means
an interrupted build, not a broken rule. Check with `stat` on `linuxBuild/build/alif` and every
`rust-port/*/target/release/*.a` before quoting a number; do not assume `make` was wrong.
`scripts/build-release.sh` now enforces exactly that and exits non-zero when any archive is newer than
the binary, so a build that was cut before the link cannot be measured. `rm -f linuxBuild/build/alif`
before a measurement remains a cheap extra guard.

- Rust toolchain: **1.83.0 is the pin** and the crates build clean on it. A fresh box has no
  toolchain provisioned, so install 1.83.0 rather than stable - stable builds too, but a difference
  between the two is then indistinguishable from a porting bug. `scripts/commit-if-green.sh` uses
  `/workspace/toolchain/cargo` when it exists and otherwise whatever `cargo` is on PATH, so put the
  pin on PATH before running it.
- C++ path: `cd linuxBuild && make release -j4` -> `build/alif`. **This is not a C++-only build.**
  `linuxBuild/Makefile` sets `USE_RUST_RUNTIME ?= 1`, so a plain `make release` compiles with
  `-DALIF_RUST_RUNTIME` and every C++ body behind `#ifndef ALIF_RUST_RUNTIME` is dropped: ten sources
  (FormatterUStr, HashTable, AlifState, AlifLifeCycle, AlifRun, InitConfig, PreConfig, PathConfig, GetPath,
  AlifEvalGIL) then run Rust in *both* builds. `nm build/alif | grep alifRustRuntime_initialize` proves it.
  A build that is a reference - i.e. every ported body compiled out - must pass `USE_RUST_RUNTIME=0
  USE_RUST_USTR=0`. Comparing a default build against the Rust build is one implementation agreeing with
  itself on those slices, and the agreement means nothing there.
- Switching a build's flags: `rm -f build/obj/*.o` does NOT touch the nested object directories, so a
  "clean" build reuses objects compiled with the other flag set and fails at link time - it looks like
  a broken tree and it is only a stale object. Delete them with `find build/obj -name '*.o' -delete`.
  This has now cost two sessions, so it goes here rather than in a note about a past mistake.
- Trace build: `scripts/build-debug.sh` -> `linuxBuild/build/alif` at `-O0 -g` with `-rdynamic` and the
  SIGSEGV/SIGBUS/SIGFPE/SIGILL/SIGABRT handler in `tools/crashtrace` (make variable `debugbuild=1`). It prints the
  C frame chain to stderr, which is the only way to see where a null-pointer death happens here: there is no gdb on
  the box. `ALIF_CRASH_TRACE=0` silences it. It deletes the object tree first because make does not track a change of
  CPPFLAGS, so rebuild the release binary with `scripts/build-release.sh` before any measurement.
- Rust-lexer path: `cd linuxBuild && rm -f build/alif && make USE_RUST_LEXER=1 -j4` -> `build/alif` (Rust lexer; the C++ one stays available as `alifTokenizer_get_cpp`)
- Rust lexer library: `/workspace/alif-port/abiport` (staticlib+cdylib); Rust parser: `/workspace/alif-port/parser`
- Rust-parser path: build the crate (`cargo build --release` in `/workspace/alif-port/parser`, then compile
  `bridges.cpp` to `parser/bridges.o`), then `cd linuxBuild && rm -f build/obj/AlifCore/Objects/AlifParser.o && make USE_RUST_PARSER=1 -j4`.
  Removing that object is required when switching the flag: make does not track it, and a stale object leaves the
  link either undefined or pointed at the wrong parser.
- If the numbers look 5-6x slower than they should: check `nm build/obj/Alif/Alif.o | grep mcount` (stale profiling objects left in the tree).
- Stale Rust staticlib: cargo can consider a crate fresh while `target/release/lib*.a` predates the merged
  source, and the link then fails with undefined references to symbols that are plainly in the `.rs` file.
  `scripts/check-link-symbols.sh` compares what the objects request against what the objects and archives
  define, over the whole build rather than one crate, and `scripts/check-link-closure.sh` checks the same
  closure per link target; both run inside `build-release.sh`, so a stale archive is caught without anyone
  having to remember to look.
- CLI path: `USE_RUST_CLI=1` makes the entry point in `source/Alif/alif.cpp` dispatch to the `alif-cli` crate
  (`rust-port/cli`), and `ALIF_CPP_CLI=1` selects the C++ entry, which stays compiled in the same object. Run
  `rust-port/build.sh` for the crate and its bridges, and `rust-port/cli/check.sh` for the gate. Remove
  `build/obj/Alif/alif.o` when switching the flag: make does not track a change of CPPFLAGS, and a stale object
  leaves the binary without the Rust entry (the gate checks `alifRustCli_main` and fails loudly).

## Gates (nothing counts as ported until it passes)
1. **Token dump**: `/workspace/tokdump/tokdump <file>` against `/tmp/rdump <file>` (the Rust lexer on the same input) - must match byte for byte.
2. **AST dump**: `/tmp/astdump <file>` (the C++ parser) - the reference for the Rust parser.
3. **Program output**: identical output from the C++ build and the Rust build, with memory addresses normalised (`0x[0-9a-f]*`), error messages included.
4. **Measurement**: `benchmarks/b1..b6`, three runs each, `/workspace/lexbench/lexbench.alif`, five runs
   (`ALIF_LEX_BENCH=1 ./alif-lex <file>` for Rust, `/workspace/tokdump/tokbench <file> 5` for C++), and the parse-only
   benchmark on the same file (`benchmarks/parsebench/`, `./parsebench <file> 5` from `linuxBuild/build`).


**Run the gate in a call of its own, and shard it when the box is loaded.** A full run over nine
hundred programs takes anywhere from one to ten minutes depending on what else is running on the
machine, and a call that gets killed loses the measurement. Twelve shards, four at a time with `&`
and `wait`, finishes in about a minute, and the number reported says how many shards it came from.
`--shard` and `--shards` are read in any position and an unknown flag fails loudly (since d952b388);
before that commit the flags had to come before the binary, and a misplaced one was ignored
silently - a shard that runs everything looks like a slow shard, not a missing one.

**The denominator is three directories.** `run-tests.sh` enumerates `tests/*.alif`, `examples/*.alif`
and `tests/conformance/*.alif` (line 104), so the program count is the sum of all three - not the
conformance corpus alone. On 2026-12-30 that was 925 programs (97 + 8 + 820), and a number quoted
without it invites the wrong comparison.

**A gate number carries its shape.** `run-tests.sh` can run sharded (`--shard N/M`), so "886 passed"
from one shard and "886 passed" from the whole corpus are the same digits with different meanings. A
number reported anywhere - a commit message, a handover, a review - names the script version (or says it
is the base script) and the sharding (N of M, or one full run). Run the full gate before a push, never a
shard alone: a shard is for a quick local look, not for a claim.

## Codegen stage gates (built before the port starts)
1. **Code dump**: `codedump <file>` (built like the tree dump, see `benchmarks/codegen/README.md`) prints the
   generated code in a normalized form - flags, stack size, consts and names, the bytecode as raw code units,
   the exception table - with no addresses. The C++ compiler and the Rust compiler must print identical output.
   The dump must also be deterministic and exit 0: two runs on the same file have to be byte-identical, and
   any pointer or address that reaches the output is a bug in the dump, not noise to tolerate.
2. **Program output**: the same 14-program comparison used for the parser.
3. **Measurement**: `codebench --compile <file>` (parse plus compile, no execution), C++ first, then Rust,
   reported as a delta per part.

## What is ported and what is not
- **Lexer: fully ported to Rust**, equivalent on 14 programs plus 4 error tests (identical token dumps, identical program output).
  Measured: lexbench 463,557 tokens - C++ 368.2 ms (best) against Rust 136.6 ms
  (best), about 2.7x. Same input, same driver, both built from this tree; the
  generator is `benchmarks/lexbench/gen.py` (SEED 20251225, 2,200 blocks, 48,400
  statements, 1,831,673 bytes) and the harness is `benchmarks/lexbench/cpplex.cpp`
  via `make -C linuxBuild lexbench-cpp`. See `benchmarks/lexbench/README.md`.
  **Retired: "596,201 tokens, C++ 502.7 ms against Rust 17.7 ms, 28x".** That input
  lived in one workspace and is gone, and the Rust figure came from
  `rust-port/lexer`'s standalone `alif-lex`, not from `rust-port/abiport`, the lexer
  the interpreter ships - so it was never the comparison it looked like.
- **Parser: ported to Rust and equivalent.** All 250 rule functions are translated by `parser/tools/cxx2rust.py`; the Rust parser
  produces a tree identical to the C++ one on every file in the repo, and the whole interpreter built with
  `USE_RUST_PARSER=1` prints identical output on all 14 programs. Measured on parsebench: see the numbers below.
- **Codegen: work in progress.** The gates exist (codedump and codebench above), the compiler's state structs are mirrored in
  Rust and verified 33/33 against the C++ layout, the 26 `_alifCompiler_*` accessors are bridged and compile, and the
  translator emits all 30 of AlifCompile.cpp's functions. 264 compiler errors remain in the generated code; nothing
  is swapped in yet, so the C++ compiler still produces all bytecode.
- **Standard library: work in progress in Alif.** The inventory is in `documents/مخزون_المكتبة_في_ألف.md`.
- **CLI: ported to Rust and equivalent.** `rust-port/cli` owns the entry point, running a file, running a command
  string (`-ص`) and the flags routing; the C++ entry is the reference behind `ALIF_CPP_CLI=1`. Gate:
  `rust-port/cli/check.sh` - identical transcripts for the `tests/cli*.sh` series, identical output and exit
  status on all 27 language programs, and identical behaviour on a pty. What the reference does, the port does:
  there is no REPL (stdin is never read, so `alif`, `alif -` and a piped program all exit 2) and the interactive
  path segfaults on a terminal - defect 12 in `عيوب-الـ-C++-الأصلية.md`, inherited on purpose, not fixed in a port.

## Measured numbers
- lexbench (463,557 tokens, generated by `benchmarks/lexbench/gen.py`): C++ 368.2 ms
  best, Rust 136.6 ms best - about 2.7x, on the same driver and the same input.
  The older pair (596,201 tokens, 502.7 ms against 17.7 ms) is retired: its input is
  gone, and its Rust half came from a standalone lexer crate that is not the one in
  the binary.
- parsebench, same generated file (1,831,673 bytes, 2,200 top-level statements,
  asthash 7933487963970602157 on both sides): C++ best 613.3 ms, Rust best 459.8 ms,
  about 1.3x in the port's favour. One driver, two configurations, identical AST
  checksum - the same method as the lexing pair. Build with
  `make -C linuxBuild parsebench` (and the same command with the Rust flags).
- **Retired, and these numbers cannot be rebuilt: parsebench 699.0 ms C++ against
  728.1 ms Rust.** They were taken on the old 3 MB lexbench file, and the committed
  `benchmarks/parsebench/parsebench.cpp` no longer builds the C++ side at all: its
  `main` calls `alifRustParser_parseFile` directly, so it will not link against C++
  objects. The "about 500 ms of the C++ total and about 18 ms of the Rust one" split
  inherits the retired lexer figure too. What is true today is the lexing pair above;
  a parse number needs the same treatment - one driver, both configurations, one
  statement count - before it can be quoted.
- The six benchmarks (ms, mean of 3 runs, Rust/C++): b1 742/773, b2 1481/1502, b3 782/805, b4 797/770, b5 902/883, b6 942/941.
- Cost of writing it in Alif: a sum loop 2.25x, a sort with slicing and calls 30x.

## The unboxed stack slot is a Rust-loop representation the C++ does not know about
The loop keeps small integers in the stack slot itself, tagged, instead of boxing
them. No C++ code knows this: it treats every slot as an object pointer or a tagged
immortal. So any handler that hands a slot to C++ must guard it first, and must say
in a comment at the call site which guard applies and why. Two bugs in one afternoon
came from this boundary and nothing else: the specialisation attempt segfaulted
because `_alifSpecialize_binaryOp` and the specialised guards dereferenced an unboxed
slot as an object, and the `ALIFSTACKREF` close paths had to learn the same thing
earlier. A new handler that skips the guard will look fine until a hot loop feeds it
an unboxed value.

## Attributing a cost before you remove it
A per-frame or per-instruction change is priced with a build-time switch, not an argument. The depth
guard is the worked example: `GUARD_ELIDED` in `rust-port/eval/src/evalLoop.rs` turns the loop's depth
bookkeeping off completely, so a ten-round A/B of that build against the normal one measures the guard
itself. Never commit it true, and never ship it true: the corpus recursion programs are what catch a
guard that stopped working. Any new per-frame check gets the same switch before it lands, and the A/B is
interleaved per program (both binaries inside every round), ten rounds, medians, ranges reported.

## Tests
`tests/` holds programs with expected output (`.expected`), and `defects/` holds a reproduction of each defect.
Run with: `./linuxBuild/build/alif tests/tN_*.alif` and compare against the expected file, or run the
whole set with `scripts/run-tests.sh linuxBuild/build/alif x` (pass `a` for the assert-boundary mode).
The CLI series is separate: `scripts/run-cli-tests.sh <binary> [label]` runs `tests/cli*.sh` against its
`.expected` (the scripts are shell, not Alif programs, so `run-tests.sh` skips them), and `--record`
rewrites the expectations from the binary given, which should be the C++ reference.

### Where a `.expected` comes from

A `.expected` file is the record of what the language does, and every gate compares against it, so its
source is not a detail. It is generated from **the frozen reference binary**
`/workspace/refd4d/linuxBuild/build/alif-reference`, md5 `164af019a7da7f60fb72d0c2d63d8c30`, built from
`d4d5688c`, run through the same `norm` the runner uses (repo root becomes `<repo>`, hex addresses become
`<addr>`). When that binary is absent, generate from a fresh C++ build of the current tree and say so in
the commit message.

**Never generate a `.expected` from a saved binary in the tree.** `alif-cpp-current` is a snapshot from
2026-12-28 and it answers `{1: 2} == {1: 2}` with `خطأ` while both the frozen reference and the tree build
answer `صح`. A `.expected` generated from it pins a behaviour the language no longer has, and no gate can
catch that: the gate compares our build against the expectation, never the expectation against the
reference.

The one exception is a **deliberate divergence**: a program whose `.expected` is the correct behaviour
while the reference is broken. It carries `deliberate` in the second column of
`scripts/conformance_known_diffs.txt`, a written reason, and the record that explains it. `scripts/check-expected-source.sh`
re-derives every `.expected` from the frozen reference and fails on any mismatch that is not recorded
that way. It is not part of the gate - it runs the reference over nine hundred programs - but it is
**mandatory for any commit that adds or edits an `.expected`**, and the commit message carries its
output. A mismatch it reports is a wrong pin, not a flaky test, and an unrecorded mismatch rejects the
commit.

`scripts/check-expected-manifest.sh` is the cheap half: `scripts/expected-manifest.sha256` records the
hash of every expectation, so a commit that changes one without re-deriving it fails in a second instead
of passing silently. After running the full check, record with
`bash scripts/check-expected-manifest.sh --record` in the same commit. Wiring that one-second check into
`scripts/run-tests.sh` belongs to whoever owns that file; until then it is a step in the workflow, not a
gate.

`عيوب-الـ-C++-الأصلية.md` is the record of defects in the original C++ implementation: **eleven
entries**, each with a minimal reproducer, the actual and expected result, the file and function at
fault, and why the fault is in C++ rather than in the port. Entries 6-11 came from the library
branch of another team and each names the commit that carries their fix; the fix is theirs and is
not adopted here. Do not edit that file to describe port bugs - those belong in
`problems-لغة-ألف.md` and `rust-port/NOTES.md`.

## Known problems
`problems-لغة-ألف.md` - every defect in the language itself and its status.

### No Android build exists
There is no Android build in this repo at all: no Android project files, no NDK configuration and no
CMake target for it. Adding one is new work, not a CI change.

- **Object model** - next stage after the eval loop. Baseline: `benchmarks/objectmodel-baseline.md`
  (101 bridges to 75 C++ functions, grouped by area). Start with the object protocol, then integers,
  then sequences/maps/sets, then strings and formatting, then errors, then the call machinery.

- **Eval loop (`USE_RUST_EVAL=1`)** - the interpreter loop is a separate switch, built on the same
  pattern as the compiler one: `rust-port/eval/switch_prep.sh` copies `AlifEval.o`, renames
  `alifEval_evalFrameDefault` to `alifEval_evalFrameDefault_cpp` with `objcopy`, and
  `rust-port/eval/eval_switch.cpp` owns the original name and forwards to the crate. The C++ loop
  stays in the binary behind `ALIF_CPP_EVAL=1`; without that variable the **Rust loop is the
  default in the release binary**, which is what ships today. The C++ path is still built into
  every binary and is the reference the gate compares against, so the fallback is one environment
  variable away and needs no rebuild. With `ALIF_RUST_LOOP=1` the ported loop runs every
  instruction (without it the entry point is a passthrough to the C++ loop, which keeps the wiring
  testable); it is at parity with C++ on all six benchmarks.
  Gate: `benchmarks/eval/check.sh` builds both and requires identical output on all 38 programs
  (6 benchmarks, 17 tests, 8 examples, and the rest reproducers) in **six phases**: the passthrough,
  the running Rust loop, the Rust object protocol, the Rust loop with `ALIF_RUST_HOOK=1` so every
  frame (nested calls and method calls included) is interpreted by Rust, the object protocol with
  the hook on, and the assert-boundary phase with `ALIF_RUST_ASSERT=1`, where every boxing
  boundary is checked against the boxed path. It also fails if
  `alifRustEval_alifEval_evalFrameDefault` or `alifEval_evalFrameDefault_cpp` is missing from the
  binary, so a silently inactive flag cannot pass. The gate refuses a stale build: a `.rs` change
  never reaches the binary on its own because `make` links `libalif_eval.a` rather than building
  it, so the check fails when the library or the C++ binary is older than the sources it claims to
  cover. The timing budget is in `benchmarks/eval-baseline.md` (190M opcodes/s, top 12 opcodes are
  88.5% of dispatches).

### What each platform ships, and what the remaining gaps cost
The published binary is whatever the last build step in the workflow leaves behind, so the step
order is the decision:

- **linux-x86_64** - `make release USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1`. Lexer,
  parser and compiler are all Rust. CI asserts this before publishing: `alifRustTokenizer_get`,
  `alifRustParser_parseFile` and `alifRustCompiler_compiler_mod` must all be in the binary, and at
  least 24 `alifRustCompiler_*` symbols must be present. A C++ build can no longer be published by
  accident.
- **android-arm64** - C++ only, built with the NDK (`aarch64-linux-android24-clang++`). Cost of the
  Rust path: add the `aarch64-linux-android` rustup target, point cargo at the NDK's clang as its
  linker (`CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER`), build the three crates for that target, then
  build the interpreter with the NDK compiler and the same `USE_RUST_*` flags. Half a day, most of it
  getting the bridges to compile against the Android sysroot.
- **windows-x86_64** - C++ only, built with MSBuild from `winBuild/Alif.vcxproj`; the Makefile is not
  used there at all. Cost of the Rust path: add the `x86_64-pc-windows-msvc` target, build the three
  crates, then wire `alif_lexer_abi.lib`, `alif_parser.lib` and `alif_compiler.lib` plus the bridge
  objects into `Alif.vcxproj` and mirror the `objcopy`-style switch (`switch_prep.sh` is shell and
  Linux-specific, so Windows needs its own equivalent or a per-source compile flag). A day.
- **macOS** - no asset. macOS runners are never allocated to this repository; `macos-probe.yml`
  exists to notice when that changes. The workflow no longer has a macOS job, because one that can
  never start turns the whole run red.

## The language reference is part of the change

`skills/alif/SKILL.md` is a living reference to the language, written so an assistant with nothing
but that file can write Alif correctly. It describes what this repository's binary does, not what
the C++ reference does, and it is part of the definition of done:

- **A change to what the language does updates it in the same commit.** A ported behaviour, a
  deliberate divergence, a fixed defect, a new capability - all of them. A slice that changes
  behaviour and leaves the reference stale is not finished.
- **It describes our shipped behaviour.** Where we differ from the C++ reference on purpose -
  because the reference crashes, or because we chose differently - it says what we do and notes
  that the reference differs. It is not a description of the C++ source.
- **Its examples are real programs, gated by the test runner.** A claim in the reference cannot
  drift from the language, because the example that makes the claim runs in the suite. When a
  change makes an example stop passing, the gate fails and the reference gets fixed with it.
- **It is written for a reader who has nothing but the file** - no repository, no source, no
  history. That is what makes it usable when it is sent to an assistant outside this project.

The object-model port is where this starts to bite: any slice that changes what a program can do
brings the reference with it.

## A script the workflow runs must work on a runner

Three failures in one night, all the same shape - a script written where its author could see
their own machine:

1. `ustr_switch_prep.sh` reached CI as mode 644 and the build died on `Permission denied` after it
   had already compiled.
2. A workflow step addressed `scripts/...` from the repository root while the job's default
   working directory is `linuxBuild`, so it read nothing and failed on an empty mode.
3. `ustrcheck.sh` pinned `RUSTUP_HOME=/workspace/toolchain/rustup`, a path that exists only in the
   development sandbox, so CI could not create the home directory.

So, for any script the pipeline invokes:

- **Invoke it explicitly** - `bash path/to/script` - and never rely on the executable bit. A mode is
  metadata: it survives some operations and not others, and an explicit interpreter does not care.
- **Assume nothing but `PATH`.** No absolute path that exists only in the sandbox. Where a sandbox
  path is genuinely useful, pin it only when it exists (`if [ -d /workspace/toolchain/rustup ]`),
  and let CI use the toolchain already on `PATH`.
- **Mind the working directory.** The workflow's jobs default to `linuxBuild`; a step that wants
  repository-root paths says `working-directory: .`.
- The workflow checks all of this before a build: modes from the git index, `bash -n` on each
  script, and a path scan that allows a sandbox path only inside that guard. It costs ten seconds
  and it stops the class rather than the instance.

## Practical notes
- `make` does not rebuild `rust-port/eval/bridges.cpp`. There is no rule and no prerequisite for
  `eval/bridges.o` in `linuxBuild/Makefile`; only `rust-port/build.sh` compiles it. Editing a bridge and
  running `make` silently links the old object, so a diagnostic added there appears to do nothing. Run
  `rust-port/build.sh` (or compile the one object by hand) before `make` whenever a bridge changes.
- **`-Wl,--wrap` matches the mangled name, not the source name.** `alifEval_initGIL` reaches
  the linker as `_Z16alifEval_initGILP10AlifThreadi`, so `--wrap=alifEval_initGIL` wraps nothing and
  the build dies on `undefined reference to alifEval_initGIL` - a failure that reads like "wrap does
  not work" rather than "you wrapped the wrong name". Take the name from `nm`, pass that to
  `--wrap`, and declare the wrapper and the real call with `__asm__` labels (`__wrap__Z16...`,
  `__real__Z16...`). `rust-port/runtime/gil-teardown.sh` is the working example.
- **A gate for a path nothing calls needs a driver that calls it, and a sabotage that turns it red.**
  `gil-teardown.sh` links the real binary with `--wrap` and calls `alifEval_finiGIL` after init,
  because the tree only calls it before init on a null gil; removing the clear from
  `alifRustGIL_fini` turns the gate red with `GIL INVARIANT: after fini`. A gate that only proves the
  program ran is not a gate.
- **A sabotage proves liveness only when the sabotaged behaviour is observable in the output.**
  `count_run` returns the length of a natural run; making it return 1 always makes the sort slower, not
  wrong, so every sort test stayed green and the "proof" proved nothing. Where the contract is
  efficiency, the proof is a call count or a counter you can read, or an explicit statement that the
  gate cannot prove this function and it is trusted by review alone. A non-discriminating sabotage
  reported as liveness is worse than no proof: it stops the next person looking.
- **A sabotage that returns a plausible value can coincide with the correct answer, and a green
  result then reads as "the code was never reached".** Forcing `gallop_right` to return 0 left every
  sort program green, including the one built to reach it - because 0 *is* the right answer for that
  data (the whole right run is below the left run). Returning `n/2` instead is what discriminates:
  it produced `4096 5000 511 7047` against the expected `4096 0 2047 7047`, and the same trick in
  `gallop_left` produced `4096 0 6023 2047`. Choose a value the data cannot produce, not the value
  that looks obviously broken.
- **A symbol with no call site can still be live: method tables hold addresses.** Random, Time and
  Codecs showed "5 symbols, 0 called" in a call-site census while sabotaging one Rust function in each
  changed `mod02`/`mod03`/`mod04` output. Their functions are registered by address in `AlifMethodDef`
  and `AlifModuleDefSlot`, so no `call` instruction ever targets them. A census that counts calls only
  must also count addresses taken in data, or it declares live families dead - and a family declared
  dead gets "fixed" twice.
- **A test shape can look like two runs and be one.** `objlist43_gallop_runs` concatenated 0..2047
  and 5000..7047 and called it two runs; to `count_run` that is a single ascending run, so no merge
  ever happens and instrumenting `merge_lo` recorded zero calls while the program passed. The shape
  that reaches the merge is descending-then-ascending (5000..7047 then 0..2047). Same lesson as the
  sort wrapper, in test form: name the property the algorithm needs, not the one the picture suggests.
- **A stale claim is superseded in the record, not deleted.** "Not one test sorts a list" was true when
  written and false an hour later, because the corpus lane added `tests/conformance/109..112`. The
  record keeps the sentence, names the date it stopped being true and why. A lane that quietly drops
  its own stale claims makes its other claims hard to trust.
- **The GIL is disabled in this tree, by a commented-out line, and nothing ever contends for it.**
  `init_ownGIL` has `_gil->enabled = ...` commented out (`AlifEvalGIL.cpp:336`) and nothing else
  writes `enabled`, so `take_gil` and `drop_gil` both return on their first check and no thread ever
  locks. No thread is created either: there is no `pthread_create`, `CreateThread` or `std::thread`
  anywhere in `source/` or `rust-port/`, and every thread allocation goes through `alloc_thread`
  during interpreter creation. Both facts belong in any claim that a GIL path is exercised.
- Do not edit `/memory`. Each stream works on its own branch and pushes there; the eval stream works on `main` itself, and the other three are `modules/rust-port`, `io/rust-port` and `cli/rust-port`. Whoever holds the merge merges into `main` after the gates, so nobody pushes over another stream's work. The owner asked for straight-to-`main` pushes when one worker did everything; with four streams on four branches that rule would collide in `linuxBuild/Makefile` and in the test series every hour, which is why it changed shape. The push credential lives in the vault item "GitHub - alif-port push token v2" (read it into a file, never print it, never put it in a URL).
- **`scripts/build-release.sh` calls `cargo` and does not export the toolchain PATH.** On a box where
  cargo is not on the default `PATH` it dies at `rust-port/build.sh: line 27: cargo: command not found`
  after printing two harmless lines. Export it first:
  `export PATH=$HOME/.cargo/bin:$PATH RUSTUP_HOME=/workspace/toolchain/rustup CARGO_HOME=/workspace/toolchain/cargo`.
  The script also deletes every object and runs a PGO pass, so a run that hits a wall-clock limit must be
  resumed with the plain `make release` and the same eight flags - it does not restart cleanly.
- **A number is only worth the binary it came from.** `linuxBuild/Makefile` has no default for
  `USE_RUST_EVAL`, so a plain `make release` silently builds the C++ eval loop - and the same is true of
  every other `USE_RUST_*` switch that is not on by default. Any figure quoted from a build names the
  binary path and its build time; for eval that means the Rust-loop binary, not `build/alif`. Two lanes
  have already produced counts from different binaries that looked comparable and were not.
- **Two ways an implementation gets selected, and a port is only real when you can say which one is
  running.** The lexer and eval loop use `switch_prep` + `objcopy` to rename the C++ symbol and keep
  *both* implementations in one binary. The runtime, types, strings and modules crates use a
  preprocessor guard instead (`#ifndef ALIF_RUST_<CRATE>`): the C++ body is compiled out and the call
  site is an `extern "C"` reference to a `#[no_mangle]` symbol in the crate's static library, so only
  one implementation is ever linked. That is why a bare `make release` silently runs the C++ `_io`
  and `BufferedIO` code - `ALIF_RUST_MODULES` is defined only under `USE_RUST_MODULES=1` - and why a
  sabotage aimed at a guarded function has to be run in the profile where its macro is on.
- `linuxBuild/Makefile` is generated: `configure` rewrites it from `linuxBuild/Makefile.in`, so a hand edit to `Makefile` alone disappears the next time anyone runs `./configure` (which the eval gate does). Add the change to `Makefile.in` and regenerate.
- Switching a `USE_RUST_*` flag that changes `CPPFLAGS` (today `USE_RUST_CLI`, which adds `-DALIF_RUST_CLI=1`) needs `rm -f build/obj/Alif/alif.o`, not just `rm -f build/alif`: `make` does not rebuild an object because a `CPPFLAGS` define changed. Turn it on without the rm and the link dies on `undefined reference to alifRustCli_main`; turn it off without the rm and the stale object silently ships the C++ CLI, which looks like it worked. The workflow does the rm; the Makefile does not.
- Latin-named methods cannot be written in Alif source at all, so a test for one can only reach it from inside the module; plan the test that way instead of assuming a spelling problem.
- **A C++ file with a `#ifdef`-guarded definition is never trusted to a plain rebuild, in either flag state.** When a file gains a guarded definition it must be added to that slice's forced-rebuild list in `linuxBuild/Makefile.in` - `RUSTLEX_PREP`, `RUSTC_PREP`, `RUSTE_PREP` today, `RUNTIME_PREP`/`RUNTIME_REBUILD` on the runtime branch - and a new guarded file without its forced rebuild is a bug in the change, not a surprise later. Two measured cases: after a flagged build, `AlifState.o`/`AlifLifeCycle.o` failed in `freezemodule`; after the reverse, `InitConfig.o` failed at link with `undefined reference to _alifWStringList_clear`. Both were fixed by adding to the list; the list is the mechanism.
- **The reference build is the C++ build.** A slice is not done until both flag states build from clean and the usage text diffs byte for byte against the reference after normalising `argv[0]`. Three slices have met that standard; it is the standard.
- The repo contains earlier modified files that are not our work: add only your own paths to git, never `git add -A`.
- Traps, measurements and working steps are kept in `rust-port/NOTES.md` (the Rust crates live in
  `rust-port/`; `rust-port/build.sh` builds the libraries the Rust make paths need).

## دالة محروسة في `BufferedIO.cpp` تعني ثلاثة مواضع إدراج، لا موضعًا

تخريب النقل في `_io` يمرّ بثلاث نقاط في الملف نفسه:

1. **الإعلانات** في كتلة `extern "C"` العليا (`alifRustBuf_*` و`alifRustC_*`).
2. **الجسور** التي تنادي دوالَّ ++C الباقية — وتوضع **بعد** تعريفات المقدَّمات
   التي تناديها، لا داخل كتلة `extern "C"` قائمة.
3. **الجسم**: `#ifndef ALIF_RUST_MODULES` حول الأصل، و`#else` مع مُحوِّل رست.

كتبتُ الثلاثة في تصحيح واحد في شريحة `read1Impl` فكلّفت نافذة: كتلة `extern "C"`
في غير موضعها تبتلع كل تعريف بعدها بروابط C، والخطأ يظهر بعيدًا عن سببه
(`conflicting declaration ... with 'C' linkage` في كل جدول clinic). الترتيب الذي
يعمل: الموضع أولًا ومعه تصريف الملف وحده، ثم الجسور، ثم الجسم.

وتفصيل ثانٍ من العائلة نفسها: `ENTER_BUFFERED` و`LEAVE_BUFFERED` يفكّان وسيطهما،
فـ`ENTER_BUFFERED((Buffered*)_self)` تصير `(Buffered*)(_self->lock)` على `void*`
ولا تُصرَّف. اربط `Buffered* self = (Buffered*)_self;` أولًا.

## A prerequisite is not a link input

`$(RUST_ALL_DEPS)` exists so a clean checkout builds every crate, but it was also
added to `$(TARGET_ALIF)`'s prerequisites, and that rule links `$^`. Every
prerequisite therefore entered the link list: the crates' `bridges.o`, `shim.o`
and `*_def.o` landed ahead of the `*_LIBS` variables that already carry them and
ahead of the switch objects that rename the C++ symbols. The binary still linked
and then spun forever on programs that had worked, so the damage showed up as a
runtime hang, not a build error.

Build ordering and link ordering are separate questions. A prerequisite that
must be built but must not be linked belongs in a filter-out of `$^` (the way
`$(RUSTE_FILTER)` removes the C++ objects) or in an order-only prerequisite;
what gets linked stays owned by the `*_LIBS` variables, which group each archive
after its users.

## The freeze recipe can crash on its own first pass

`make release` rebuilds `build/freezemodule`, runs it to freeze three Alif modules,
and moves the generated headers into `source/AlifCore/Include/Main/FrozenModules` -
the same headers the generator reads at startup. So the first run after a relink
can segfault and the very next run of the same binary on the same input can
succeed. The tell is exactly that: it crashes once and passes on retry. Do not
hunt a code bug on the strength of a single crash there; re-run the recipe first.

## When git says an object or pack is broken

"error: file .git/objects/pack/pack-XXXX.pack is not a GIT packfile" is usually a
fetch that was still writing the pack while another git command read it, not
damage. Diagnose in this order:

1. Re-fetch the branch (`git fetch origin main`). If the error clears, it was a
   race; carry on and say so in the report.
2. If it does not clear, check `git cat-file -e <commit>` for the object you need.
3. Only if the object is genuinely unreadable, clone fresh.

Expect the error to come back. It recurs across fetches (seen twice on the same
pack within an hour), and each time it clears on the plain re-fetch, so recurrence
is the normal behaviour of this race, not a sign that this time is different.

Do not run `git fsck --full`, `git repack` or `git gc` on a suspected race. Those
rewrite the pack the other command is reading, which is how a race becomes the
abandoned-clone situation that cost this project a working tree. A fresh clone
has its own cost too - a cold build does not fit in a run window - so it is the
last step, not the first.

## A configuration change must rebuild the objects

Objects carry the configuration in their compile flags. `AlifParser.o` compiled
with `-DALIF_RUST_PARSER` references `alifRustParser_parseFile`; the same file
compiled without it does not. Make cannot see a flag change, so a tree built in
one configuration and then built in another links a mixture, and it fails as an
undefined reference in whichever configuration needs the symbol the stale object
does not reference - `build/freezemodule: undefined reference to
alifRustParser_parseFile` is that signature, not a missing link input. Check the
freeze link line before believing it is missing anything: it already carries
`$(RUSTPARSE_LIBS)`.

The build now records `$(CPPFLAGS)` in `build/.config-stamp` and every object
depends on it. When the flags differ from the last build the stamp is touched and
all objects rebuild; when they match, nothing happens. Two things this does not
cover: a tree poisoned before the stamp existed, and a stamp written by hand.

## The all-rust configuration was never a supported build

This is a statement about the project's history, not a list of fixes. Counting
what a clean checkout could not build, found in one afternoon:

- every crate archive in rust-port (eight of them): the one pattern rule that was
  meant to build them did not match, and it went unnoticed because the archives
  were already present on every machine that had ever run `build.sh`;
- `abiport/shim.o` and `parser/shim.o`: no rule at all, only a rule for
  `bridges.o`;
- `compiler/bridges_extra.o` and `compiler/bridges_extra_gen.o`: gitignored
  objects, hand-built on each machine;
- the strings archive under a cross target: the dependency list named the host
  path while the rule keyed on `USTR_LIBDIR`, so the android build asked for an
  archive its own rule would never produce;
- the freeze and configcheck targets did not depend on the crates at all, so
  under all-rust they linked lexer objects nothing had built.

Eleven artifacts across five classes. The conclusion to draw is not that six
rules were wrong. It is that the all-rust configuration had never been a
supported build: it worked only on trees where a human had already built the
pieces, and every number ever quoted for it came from such a tree. Treat any
all-rust result older than this note as unverified.

## Green CI is a publish trigger, so main must never be green-but-known-buggy

The publish job runs whenever every build row passes. On 28 December the matrix
went green for the first time, and within the same run it replaced all four
assets of the `latest` prerelease with binaries built from that commit - which did
not contain a known double-close fix that was sitting unmerged on a branch. The
release is a prerelease and the rule about not releasing until the port beats C++
still holds, but the artifacts are downloadable, and they moved.

So "do not commit on red" is not the rule this repo needs. The rule is: main must
not be in a state that is green and known to be wrong, because green publishes.
When a fix exists on a branch, either merge it before main next goes green or keep
main red until it is merged - and when a green run publishes, say in the report
which commit the assets now come from.

## Check what MSVC does not have before pushing

Two Windows-only breaks cost a CI cycle each, and the second one came after we
already knew the class existed. `scripts/check-windows-lint.sh [ref]` reads the
lines added since `ref` (default `origin/main`) and flags the identifiers MSVC
does not have: `ssize_t`, `unistd.h`, `fork`, `dlopen`, `pthread.h`, `sched.h`,
`dirent.h`, `sys/mman.h` and the like. It skips lines inside an obvious
`#ifdef _WINDOWS` / `#else` guard, so code deliberately restricted to Linux is
not reported.

A full `-D_WINDOWS -fsyntax-only` pass is not possible here - it dies on
`winapifamily.h` from the Windows SDK - so this is a lint, not a compile. It is
cheap (a second), deterministic, and it catches the class that actually bit us.


## A build switch is only real if make sees it as an assignment

`USE_RUST_USTR=0` was documented and never worked. Its five assignments in
`linuxBuild/Makefile.in` are tab-indented and sit directly after the
`rust-port/types` archive rule, so make reads them as recipe lines of that rule
instead of variable assignments: `USTR_DEF` stayed `-DALIF_RUST_USTR=1` even with
the flag on the command line, and the only thing `USE_RUST_USTR=0` ever did was
put five lines into a recipe that would have run as shell commands if that rule
had fired. Any change to a `USE_RUST_*` block gets read back with `make -p`, not
trusted because the branch looks right.

There is also no C++ formatter left in the tree, so `USE_RUST_USTR=0` cannot
compile at all: `AlifFormatValue` is declared under `#if defined(ALIF_RUST_USTR)`
and `uStr_fromFormatArg` calls `alifRustUStr_formatTo`. The only reference this
tree can build is every `USE_RUST_*` at 0 except the string crate, and that
reference cannot see a formatting-only difference, because both binaries format
strings through the same Rust engine. `scripts/build-reference.sh` builds it and
will not finish silently: it prints the effective value of every switch, the Rust
archives on the link line, and the symbol families.

Symbol names do not tell you what a build is. `alifRustC_`, `alifRustP_`,
`alifRustAST_` and `alifRustParser_` are C++ bridge functions the Rust crates
call, so counting them made a reference build look hybrid while the only Rust
code in it was the string crate. Judge a build by the archives on its link line.

## A CI profile named "none" that has never been none

`.github/workflows/makebuild.yml` has a profile called `none` whose flags are
`USE_RUST_RUNTIME=0` and nothing else, so it has always been a hybrid: the
strings, parser, compiler, eval, cli, types and modules switches are left on
their defaults. Nobody reading the job list would guess that. A profile that
claims a configuration passes every switch explicitly, the way the reference
script does.

## The branch you push from is part of the change

A checkout left on another branch is invisible until the first rebase, and then
it is a mess: this working copy sat on `locale/gate` for a night while every push
was `HEAD:main`, so the content was right and the label was wrong. The day it
stops being harmless is the day a rebase runs in it. `scripts/push-main.sh`
refuses to push unless HEAD is `main`, the working tree is clean, `origin/main`
is an ancestor of HEAD (never force, never push over another lane's branch), and
the Windows lint passes. Push through it.

## A binary that only works from its build directory is a trap when you hand it to someone

The reference binary looks for its platform library relative to the build tree. Copied
to /workspace it prints "لم يتم العثور على مكتبة المنصة المنفصلة" and every run fails,
which the suite reads as 0/266 rather than as an error - a wrong number, not a crash.
`scripts/build-reference.sh` now runs the binary it just built on a one-line program
and refuses if that warning appears, and it says where the binary has to live. Any
binary handed to another lane travels with the directory it must run from.

## Three configurations, and which one is authoritative for what

`scripts/build-release.sh` is the shipped profile: nine `USE_RUST_*` switches on
plus PGO, and it is what a user gets. The regression gate records its
expectations against that build, because a regression gate measures what ships.

The reference profile is every `USE_RUST_*` at 0 except the string crate
(`scripts/build-reference.sh`). It is what the language does, and every divergence
the port is allowed to have is measured against it, not against the shipped build.

The default profile - plain `make release`, runtime and strings only - is neither
of those. It exists because make has a default, not because anyone chose it. A
green number from it says nothing about the other two, and that was true for a
whole evening: 266 tests were green on a configuration nobody ships.

Where the shipped build diverges from the reference, the expectation recorded is
the reference's, and the program is listed in `scripts/conformance_known_diffs.txt`
with the reason and the lane that owns it. That file is not a list of excuses; it
is the set of places where the port does not yet behave like the language, and it
empties as the port improves.

One limit the reference build cannot cross: within the string crate the %-style
formatter is Rust in every configuration. `uStr_fromFormatArg` lost its C++ body at
f74cf5fe and calls `alifRustUStr_formatTo` with no guard, so `USE_RUST_USTR=0` is a
compile error by design (`#error` in UStrObject.cpp says so in one sentence). The
`م"..."` path in FormatterUStr.cpp is the C++ one, and that is the formatter the
reference compares. A difference that only exists on the `%` path is invisible to
every reference measurement in this repo.

## The publish job runs on a tag, never on main

A green build is not a release. The owner's rule is that no release happens until
the total is faster than C++, and until 29 December the workflow disagreed with
it: `publish` was gated on `github.ref == 'refs/heads/main'`, so every green push
rewrote the `latest` release - four assets clobbered and a body naming that
commit - including commits nobody had measured against C++. The rule was not
broken by a person; it was overwritten by the pipeline, and nobody noticed
because the job succeeded.

It is now `startsWith(github.ref, 'refs/tags/')`. A tag cannot be pushed by
accident, and a push to main cannot publish. The skip shows as a skipped job in
the run, not as a failure and not as a silent success.

The `latest` tag is not moved by the pipeline any more, so anything that assumed
`latest` tracks main is now wrong. Nothing in the tree reads it except the
publish job itself, which is why this was safe to change.

## The freeze steps run after the link, so a failure is silent and a change lands one build late

`make release` links the binary first and only then runs `build/freezemodule`
three times - `GetPath`, `Importlib._bootstrap`, `Importlib._bootstrap_external` -
and moves each generated header into `source/AlifCore/Include/Main/FrozenModules`.
Two consequences, both measured on 29 December:

- The three steps go through `@$(shell)`, so a failure prints and is ignored. If
  the freeze dies, the `mv` that follows has nothing to move, no error stops the
  build, and the binary links against the header that was already in the tree.
- The link happens before the freeze, so the objects in that link were compiled
  from the previous header. A changed module source therefore reaches the binary
  one build later, not in the build that regenerated it. A build killed before the
  final stage never reaches the freeze at all, which is the shape in which a
  sliced or interrupted build looks like "the step did not run".

It was not stale on 29 December: all three frozen sources were unchanged since
28 December and the committed headers matched them. The test that answers it at
any time, without rebuilding:

    ./linuxBuild/build/freezemodule "GetPath" "source/Modules/تحديد_المسارات.alif" /tmp/gp.h
    cmp /tmp/gp.h source/AlifCore/Include/Main/FrozenModules/GetPath.h

Identical means the header is current. Different means the binary you are holding
was built from the old one - compare the header's mtime with the binary's build
time to see which build it belongs to. Do this before believing any measurement
that touches a frozen module, and after editing one of those three sources.

## One canonical reference binary, and the recipe that produces it

By 29 December there were two different binaries in circulation, both honestly
called "reference", both built from the same commit: one from the merge gate and
one from another lane's own rebuild. Same tree, different hash, so the recipe
differed and the two numbers could never be reconciled after the fact.

The rule: the merge gate's build is the canonical reference, every lane quotes
that hash, and a lane's own rebuild is a cross-check. When the two disagree, the
first thing to suspect is the recipe, not the tree.

The canonical recipe, exactly:

    cd linuxBuild
    find build -name '*.o' -delete          # every object, every time
    rm -f build/alif build/freezemodule build/alif-reference
    make release USE_RUST_LEXER=0 USE_RUST_PARSER=0 USE_RUST_COMPILER=0 \
                 USE_RUST_EVAL=0 USE_RUST_CLI=0 USE_RUST_TYPES=0 \
                 USE_RUST_MODULES=0 USE_RUST_RUNTIME=0 USE_RUST_USTR=1

That is `scripts/build-reference.sh`'s flag set run without the script's own
object deletion, so the build can be continued after being interrupted. Then
`cp build/alif build/alif-reference`, and publish the md5 with the commit and the
build time - a hash without its commit is a label, not a record. `USE_RUST_USTR=1`
is not optional: the C++ formatter body no longer exists.

## The reference has two modes now, and every number must say which one produced it

Until 3e369395 the reference was a rebuild: `scripts/build-reference.sh` produced a
C++-only binary from the same tree the shipped build came from, and every divergence
was measured against it. That commit deleted the C++ eval loop - 3,000 lines - so
from that point a reference cannot be rebuilt from the tree at all. It is frozen:

    commit d4d5688c
    archived binary md5 c6b7d52a6776c41ccaffe8c3f204af7a
    size 8,353,304 bytes, canonical recipe, two independent clean builds agreed

Two modes therefore exist, and a number means nothing without its mode:

- **rebuilt** - up to and including d4d5688c. The reference was built from the same
  tree; the number can be reproduced by rebuilding that commit.
- **archived** - after d4d5688c. The reference is the archived binary above; the
  shipped build is compared against a file, not against a rebuild.

The gate prints which mode it used (`scripts/conformance.sh` says "reference side:
an archived binary, not a rebuild"). A reader comparing a 572 from a rebuilt
reference with a 568 from a shipped build without knowing the modes will draw the
wrong conclusion, and that mistake costs a night.

Both guards are in place so nobody debugs a linker instead: `make` with
`USE_RUST_EVAL` not set to 1 stops with one sentence naming the archived reference
and its commit, and `scripts/build-reference.sh` exits the same way before it starts.

A default-profile C++-only binary cannot be built any more either. The archived one
from d4d5688c is md5 dce8dd511c14cfd808f8f1eb5af345d2, 8,706,368 bytes, recorded for
the same reason: a class C divergence settled against a default-profile build is a
different claim from one settled against the canonical reference.

## A stamp must never read a variable that a target appends to

`build/.config-stamp` is the dependency that makes a configuration change rebuild
the objects. It was rewritten at least once per run, and every object depends on
it, so every object rebuilt on every invocation: invisible to a build that
finishes in one pass, fatal to a build chopped into command windows, which can
never converge.

The cause was one line: the stamp's content was `$(CPPFLAGS)`, and `CPPFLAGS`
gains `$(RELEASE_FLAGS)` through target-specific assignments on `freeze_release`
and `alif_release`. So the stamp's content depended on which target expanded it -
the outer `make release` wrote one content, the inner `make -j freeze_release`
wrote another, and they traded places forever. The stored file ended
`...clinic   -O2 -w` while the recipe's expansion ended `...clinic   `.

The rule: a stamp's content must be the configuration, and nothing that any
target appends. Here it is `$(filter-out $(RELEASE_FLAGS),$(CPPFLAGS))` -
`-O2 -w` is a compile flag that belongs to the rules, not a configuration. And
the comparison runs where `CPPFLAGS` is already complete: at the end of the
Makefile, not next to the variable's first assignment.

## A crate is live only when the entry point calls into it

Symbol presence in `nm` proves the archive was on the link line. It does not prove
the code runs. On 29 December the objects crate was linked, `nm` showed all three
`alifRustObjects_` symbols, the gate was green - and the function that actually ran
was the C++ one. `objdump -d` on `alifSlice_new` showed the C++ body manipulating
`_alifNoneClass_` and refcounts directly, with no call into the crate.

Two proofs are acceptable, and both are direct:

- `objdump -d` on the entry point shows a call to the `alifRust*` symbol, or
- sabotaging the Rust function changes the corpus. Breaking
  `alifRustObjects_sliceAdjustIndices` takes the suite from 573/0/4/2 to
  546 passed / 27 failed; restoring it brings it back.

The cause was a copy-paste: `rust-port/objects/switch_prep.sh` was cloned from the
ustr one and its rename list still held `alifUStr_*` names, so it renamed nothing,
kept the C++ definitions in `SliceObject_rustc.o`, and printed "no symbols to
rename - the C++ bodies are deleted" as though that were success. That object sits
first in the link line with `--allow-multiple-definition`, so the C++ definition
won and the switch's forwarder was dead code.

The rule that follows: a `switch_prep` that renames zero symbols must fail when its
object still defines one of the names it is supposed to own. "Nothing to rename" is
only success when the C++ bodies are genuinely gone, and the script now tells those
two cases apart instead of assuming the good one.

## A toolchain change means rm -rf, not a re-run

`rust-toolchain.toml` pins the channel because the hash depends on it. Changing
that pin does not, by itself, rebuild everything: cargo rebuilds the Rust crates,
but the C++ objects and the linked binary stay, and the result is a binary that
claims to be built by the new toolchain and is not. That is exactly how a
confident wrong hash is produced - the first pinned build here returned
`c6b7d52a` at 8,353,304 and looked like the pin had failed, when it had simply
resumed objects built by the previous toolchain.

So: after changing the pin, delete `linuxBuild/build` and every
`rust-port/*/target` before building. Delete those two paths and nothing more:
`linuxBuild/` also holds three **tracked** files - `configure`, `Makefile.in`
and the generated `Makefile` - so `rm -rf linuxBuild` leaves a tree that cannot
be configured again (there is no top-level `configure` to regenerate from), and
git only says so as three silent deletions. That cost one window on 29 Dec.

With `linuxBuild/build` and the targets deleted, a clean build at `d4d5688c`
produced `164af019` at 7,443,600 on a third box - the archive - which is the only
evidence that the pin is right.

## A rename set comes from the object, never from an intention

`switch_prep` renames the C++ bodies a crate has taken over to `<name>_cpp`, so the
crate's definition is what a call site reaches and the C++ body stays reachable.
The set it renames must be the symbols the OBJECT defines - `nm --defined-only` on
that object - intersected with the names the family owns. It must never be a hand
list, and never the entry points the switch expects to own.

Both wrong versions were tried, and both fail the same way: the generator describes
what it intends rather than what is true of the object.

- A hand list copied from another family renamed nothing, because the names did not
  match the object, and the C++ body won the link while the script printed success.
  The slice port was dead code for an hour that way.
- Renaming a name whose body was already deleted rewrites that file's internal call
  sites into references to `<name>_cpp`, and nothing defines those. On Windows that
  surfaced as forty unresolved externals (`alifUStr_concat_cpp`,
  `alifEval_evalFrameDefault_cpp`); on Linux objcopy only ever renames symbols the
  object has, so the same mistake could not happen there.

So the rule is one line: derive the rename set from the object's defined symbols.
Where a cross build has no `nm` for the target (MSVC), derive it from the C++
file's own definitions - a definition, not a declaration - which is the same fact
stated where it can be checked.

## A platform that is not the same build says so in the tree

`scripts/known_platform_gaps.txt` records the places where one platform's build is
not the Linux build: the Windows link leaves the Rust modules crate out and runs the
C++ module layer instead, because the crate's posix entry points have no Windows
implementation. That is a deliberate gap, and a green Windows job does not mean
parity.

Two consequences, both binding:

- A gate or corpus number from such a platform is a different population from the
  Linux number. Report it with the platform and the excluded family named in the
  same sentence, never as "the gate is 574".
- The entry is removed when the gap closes, not when it becomes inconvenient. Until
  then it is what stops a green build from being read as a finished port.

## On Windows the bridge, not the switch, is where C linkage belongs

Linux makes a ported C++ body reachable by `objcopy --redefine-sym`, and that
rename is a linkage change as much as a name change: the mangled C++ symbol becomes
the literal plain name, so a bridge that declares it `extern "C"` links. MSVC has
no such rename - `/D` renames the identifier and the compiler still mangles it - so
the same declaration names a symbol nothing defines, and the linker reports the
renamed name as unresolved while the object table shows the definition sitting
right there.

The fix is in the bridge, not the switch: the declaration of the renamed body is
C++ linkage on Windows and `extern "C"` elsewhere, guarded in one place with the
reason next to it. Done that way it removes the need for a shim rather than adding
one. The rule that follows: anything that relies on the Linux rename also relies on
a linkage change, and needs its Windows counterpart stated where the declaration
is.

## قائمة ثانية تعني قائمة ستكذب

تكرّر اليوم مرتين: مجموعة إعادة التسمية صيغت من قائمة يدوية بدل رموز الجسم
المعرَّفة، وقائمة ملفات FreezeModule على ويندوز صيغت من فكرة عمّا يحتاجه
المشروع بدل سطر ربط لينكس نفسه. المرة الأولى أسقطت رموزًا، والثانية ترجمت
البديل المجمَّد بدل `GetPath.cpp` فبقيت تسع عشرة واجهة غير محلولة.

القاعدة: كل قائمة على ويندوز تُشتق من القائمة التي تعمل على لينكس — سطر الربط،
أو الرموز المعرَّفة في الجسم، أو wildcard الملفات — لا من قائمة ثانية تُكتب
بجانبها. إذا احتاج ويندوز استثناءً، فالاستثناء يُكتب مرة واحدة بجانب المشتقة
منه مع سببه، لا كقائمة موازية.

## سطر ربط المنصة يُشتق من سطر ربط لينكس

ثلاث مرات في يوم واحد كلّفت فيها قائمة ثانية نافذة عمل: مجموعة إعادة تسمية
من قائمة يدوية، وقائمة ملفات FreezeModule من فكرة عمّا يحتاجه المشروع، ثم
سطر ربط ويندوز الذي لم يطبّق استثناءات لينكس. القاعدة: كل ما يقرّر ما يدخل
الرابط على ويندوز — الملفات، والاستثناءات، والأرشيفات — يُشتق من سطر ربط
لينكس نفسه، لا من تصوّر لما يحتاجه المشروع.

الفرق الذي يجعل هذا خطيرًا: لينكس يصل إليه كل جسر داخل أرشيف، والعضو لا
يُسحب إلا إذا احتاجه شيء، فالتكرار يمرّ صامتًا. ويندوز يضع كل كائن مباشرة
على سطر الربط، فالتكرار خطأ قاتل. ونتيجةً لذلك تظهر على ويندوز أخطاء كانت
موجودة على لينكس كل الوقت.

## لا /FORCE:MULTIPLE

ممنوع، والسبب ليس أسلوبًا: هو يُسكت كل أصناف التكرار مرة واحدة، وتعريفان
للواجهة نفسها يعني أن إحداهما فقط هي التي تعمل، وقد تكون الخطأ. إذا ظهر
تكرار فالتعريف الزائد يُحذف من مكانه، أو يُطبَّق استثناء لينكس، أو يُدمج
الملف المكرر. لا يُسكت.

ولأن MSBuild لا يفحص التكرار داخل مكتبة ثابتة، فالتكرار يبقى كامنًا في
AlifCore.lib حتى لحظة ربط أول برنامج. لذلك يوجد فحص رابط لبرنامج رمي
(probe) في CI يربط ضد AlifCore.lib، ليكشف الصنف كله مبكرًا.

## بعد تعديل نصّي بسكربت، ابحث عن النص المُدرَج قبل أن تصدّق رسالة الإيداع

رسالة نجاح السكربت تقول إن السكربت عمل، لا إن الملف تغيّر. ومرساة لا تُطابق تُنتج
إيداعًا يدّعي عملًا لم يحدث: حدث ذلك مرتين في ليلة واحدة، مرة ادّعى فيها إيداع أن
قاعدةً أُضيفت إلى مستند ولم تُضف، ومرة ادّعى فيها عدّاد أن أرقامًا سُجّلت ولم تُسجَّل.

والقاعدة الثانية أن السكربت الذي يُجري عدة تعديلات قد ينفّذ بعضها ثم يفشل: التعديلات
قبل موضع الفشل تكون قد كُتبت فعلًا. فقبل أن تصف التغيير، افحص أيّ نصفٍ وقع: `grep`
على النص المُدرَج، و`git diff --stat` على الملفات، لا رسالة السكربت.
## أداة لا تُبلّغ ليست أداة

تكرّر ثلاث مرات في مساء واحد: PostBuildEvent في MSBuild يبتلع stderr الابن،
فمعالج العطل كتب رسالته في لا شيء وبدا العطل صامتًا؛ وسكربت فحص مات بـ
UnicodeEncodeError عند أول رسالة عربية، فبدا الفحص معطوبًا وهو يبلّغ؛ وفحص
نقاط POSIX رُكّب على ثنائي لا يحمل الوحدة أصلًا، فأعطى 49 من 49 «مفقود» وهو
محقّ في مكان خطأ.

القاعدة: كل أداة تُثبت أنها تُبلغ قبل الاعتماد عليها. جرّبها على حالة فاشلة
مرة واحدة وانظر الرسالة بعينك، واجعل مخرجاتها تُحفظ (ملف أو خطوة CI تطبعها)
لا أن تُترك لمستهلك قد يبتلعها. الأداة التي لا تُبلغ تُطيل التشخيص بدل أن
تقصّره.

## A hash names a path and a tree, not a commit

The gate's md5 identifies the binary that was measured, and it is only
comparable with another hash taken from the same build path and the same tree
state. Rebuilding the same tree in the same directory reproduces the hash
exactly (checked twice on 2026-12-29); a hash from another clone, or from a
different commit, is a different binary even when the source is identical.

So every number quoted from a gate run carries the hash and the directory that
produced it, and two hashes are compared only when both of those match. A hash
that has lost its path is evidence of nothing.

## A width change can hide in padding, so an offset is not enough

An offset-only layout check cannot see a field whose width changes but whose
neighbours do not move: `i32 -> i64` in front of an 8-byte pointer shifts
nothing, grows nothing, and passes every offset assertion. That is the same
`long` / `unsigned long` class of bug wearing a disguise.

So the generated header asserts each field's own `sizeof` beside its offset,
per platform, and the generator proves it can fail before anyone trusts it:
`--self-test` perturbs one offset and requires the compile to break on that
assertion and on nothing else. `tools/dump-layout.cpp` is the only source of
those numbers, and `layout_dumps/<platform>.txt` is the recorded dump - a
platform whose dump is missing asserts another platform's numbers, and the
header says so rather than implying the layout was verified.

## The shipped profile is build-release.sh, and a number without its profile is a rumour

`linuxBuild/Makefile` gives `USE_RUST_EVAL`, `USE_RUST_OBJECTS` and
`USE_RUST_RUNTIME` a default of 1, but `USE_RUST_MODULES` has no default at all.
So a plain `make release` builds with the C++ modules and is not the shipped
binary, and a gate number, a benchmark or a symbol count taken from it measures
something else.

The shipped profile is `scripts/build-release.sh` with its eight flags. Any
number quoted from another profile says so in the same sentence ("non-shipped,
modules off"). A quick way to know which binary you are holding: count the Rust
symbols for the family you care about - zero means that family is still C++ in
what you just measured.

Beware the shape of the mistake: `nm -C | grep alifRustEval` returned 0 on a
binary that carries 1578 `alifRust*` symbols, because the demangler rewrote the
names. Count with `nm` and match the mangled text (`nm ... | grep -o
"alifRust[A-Za-z]*" | sort | uniq -c`), or the check reports a false zero.

## قبل أن تصدّق رقمًا، أثبت أن الثنائي هو الذي أردت قياسه

خمسة أخطاء بناء وأدوات في مساء واحد، كلها صامتة: بناء لم يُعِد الربط، وبناء بلا `touch` فأبقى
كائنًا قديمًا، وبناء بالأعلام الثمانية بلا `ALIF_PGO=1` فليس هو المشحون، وبصمة ذُكرت مع أرقام لم
تُقس عليها، وأداة تفكيك أعادت كتابة الأسماء فبدت الدالة غائبة.

العلاج واحد: فحص كان يمكن أن يخرج خطأً. للبناء: بصمة الثنائي (`md5sum`) في الأمر نفسه الذي يبني،
ثم قارنها بالبصمة المتوقعة؛ وسمِّ البروفايل مع كل رقم.

و`rust-port/build.sh` يخرج بصفر دون أن يعيد الربط: الصفر يعني أن الصناديق تُرجمت لا أن الثنائي
تغيّر. بعد أي تعديل، أثبت أن الرمز الجديد صار في الثنائي والقديم ذهب - `nm` أو `strings` - أو أن
البصمة تحرّكت. وبعد رفع تخريب: أعد كتابة الملف، احذف الأرشيف المتأثر، وتأكد أن الرمز والبصمة
تحرّكا قبل أن تصدّق النتيجة.

وميكانيكا `make` هنا لا تتتبّع ترويسات (`-MMD -MP` غير مفعّل)، فتحرير ترويسة لا يعيد تصريف
الكائنات التي تُضمّنها: البناء بعد تعديل ترويسة قد يكون الثنائي السابق، فيبدو التخريب أو الإصلاح
بلا أثر. حتى يُضاف التتبّع: بعد أي تعديل في ترويسة، احذف مجلد الكائنات (`build/obj`) قبل البناء،
ثم أثبت أن البصمة أو الرمز تحرّك. وللمشحون طريق واحد: `scripts/build-release.sh`
بأعلامه الثمانية و`ALIF_PGO=1`، وأي بناء آخر يُسمّى باسمه ("بلا PGO"، "وحدات C++") في الجملة نفسها.

## فحص لم يُرَ فاشلًا ليس فحصًا

أربع مرات في مساء واحد، وكان الفشل واحدًا في كلها: فحص يُبلّغ النجاح ولا يستطيع
أن يُبلّغ الفشل أصلًا. فاحص النفي كان فيه الثقب نفسه الذي في البرنامج الذي يفحصه،
فمرّ الاثنان معًا؛ جسر ميت لم ينادِه أحد فبدا سليمًا لأنه لم يُختبر؛ مسبار
`د.احضر("نسخ")` أعاد `عدم` لكل اسم لأن `احضر` جلبٌ بافتراضي، فبدا كأنه يجيب وهو
يجيب سؤالًا آخر؛ وحارس منع التكرار قارن «٢٤» بـ«٢٥» فطابق لأن «٢٤» بادئة، فلم
يكتب شيئًا وادّعى أنه كتب.

القاعدة: كل فحص يُثبت أنه يفشل قبل أن يُوثق به. اذكر المدخل الذي يجب أن يُفشله،
وشغّله، وانظر الفشل بعينك. تنطبق على الحارس والمسبار وفحص النفي واختبار التخريب
سواءً: النتيجة الناجحة بلا نتيجة فاشلة مرئية لا تقول شيئًا عن الشيء المفحوص.

ومسبار يعطي القيمة نفسها لكل مدخل ليس مسبارًا.
والتخريب نفسه يخضع للقاعدة: تخريب يُسقط كل البرامج لم يقع على الميزة، بل وقع قبل أن
يبدأ القياس. جرّبتُ في مساء واحد تخريبين على عضوية `في` فأوقعا كل برنامج عند
`Importlib._bootstrap` السطر 323، لأن العضوية تُنفَّذ في إقلاع المفسّر قبل السطر الأول
من أي برنامج. فتخريب لا يُبقي شاهدًا ليس تخريبًا قويًّا بل تخريب سبق القياس. الحارس
الصحيح تخريب ضيّق: يُسقط البرنامج المقصود ويُبقي الشهود يمرّون، وعدد الشهود يُذكر مع
النتيجة.

**والحالات التي تختارها أنت تخضع للقاعدة أيضًا.** فحص كُتبت حالاته بالافتراض لم يُختبر:
قد تكون الحالة التي تكشف العطل هي الصغيرة لا «الممثِّلة». مثال من مساء واحد: فحص
تفاضلي للقاموس (`rust-port/checks/dict-stress.sh`) كتبتُه بحالات كبيرة - قاموس
بثلاثة آلاف مفتاح، وآخر بخمسين ألفًا، وحذف ثم مرور - ولم يكشف تشريبًا أزال تخطّي
الفتحات الفارغة، مرتين. الحالة التي كشفته كانت **قاموسًا حرفيًّا بأربعة مفاتيح
أعداد وحذف مفتاح واحد**. فاذكر مع كل فحص الحالة التي تُسقطه، لا الحالة التي تمثّله.

**وأثبت أن التخريب وصل الثنائي قبل أن تفسّر نتيجته.** التخريب الذي لا يغيّر بصمة
الثنائي لم يُطبَّق، ونتيجته قياس على ثنائي نظيف. في ليلة واحدة قارنتُ ثنائيًا
نظيفًا بنفسه مرتين، لأن `touch` وإعادة الكتابة لا تحرّكان وقت التعديل دائمًا هنا،
فلا يرى كارغو ولا make أن شيئًا تغيّر. الترتيب الصحيح: طبّق التخريب، ابنِ، **تأكد
أن البصمة تحرّكت**، ثم اختبر، ثم أزل وأكّد أنها عادت. ولو لم تتحرك البصمة فاحذف
الكائن المعني (`rm -f build/obj/.../X.o`) وأعد البناء.

**اختبار الميت واختبار الحيّ عملية واحدة: الحذف.** احذف الشيء ولاحظ. تغيّر السلوك
فهو حيّ، وقد صار عندك دليل. لم يتغيّر فهو ميت. وما دون ذلك - جسر بلا مستدعٍ، أو
فرع لا يبلغه برنامج، أو علامة على دالة - فرضية عن بناء **آخر** غير الذي تشغّله.
أُخطئ في هذا مرتين في ليلة واحدة: فرع القاموس المشطور، ومسار العائم. والثانية
أثبتت الشكل: **جسر ميت أمام جسم حيّ**، لأن البناءين ينفّذان كودًا مختلفًا خلفه.
فمن قال «غير قابل للوصول» بلا حذف فليقل «فرضية».

**الكاناري يُذكر مع كل رقم.** رقم بلا حركة كاناريه رقاقة لا قياس. وبالمثل: قياس
تحرّك فيه الكاناري بقدر ما يتحرك فيه الأثر **لا ينسب الأثر**. فاذكر حركة الكاناري
بجانب كل نسبة، وإذا تحرّك بقدر النتيجة فقل «غير قابل للقياس» لا «صغير». الشائعة
ليست فقط رقمًا بلا ملف تعريف - بل أيضًا فرقًا أصغر من ضابطه.

**عطوب المرجع تُنسخ لا تُصلح.** النقل يوازي المرجع سلوكًا، بما فيه عيوبه: اختلاف
عن المرجع عيب في المنقول ولو كان المرجع على خطأ. ومن هذه العيوب، مسجَّلة هنا كي
يراها مسار corpus:
- `قاموس(قاموس)` يرفع `خطأ_نظام: <صنف 'فهرس'> قام بالإرجاع بدون ضبط خطأ` (المرجع
  نفسه يفعل ذلك؛ ليس عيب نقل).
- `طول(د.مفاتيح())` يرفع `خطأ_نوع: ليس للكائن من النوع 'مفاتيح_فهرس' طول`.
لا تُصلح هذان ولا تُخفَيا؛ وأي اختبار يفرض السلوك الصحيح عليهما سيُسقط المنقول
لسبب في المرجع لا فيه.

**وشكل الحالة يُنقل مع النتيجة.** الثغرة في تغطية عائلة القاموس تُثبتها تلك الحالة
الصغيرة (أربعة مفاتيح أعداد، حذف واحد، ثم مرور)، لا قاموس كبير بمفاتيح أعداد: الكبير
المبنى بالإسناد لم يُظهر الفرق. من يعيد اشتقاق الثغرة من الحالة الكبيرة سيظنّها
مغلقة وهي مفتوحة.

وبعد كل تخريب، أعد البناء إلى البصمة نفسها قبل أن تنشر رقم بوابة: رقم مقيس على ثنائي
مخرب ليس رقمًا. اذكر بصمة الثنائي مع كل رقم بوابة، لا اسم الفرع وحده.
 إذا أعاد كل اسم `عدم`، أو طابق كل
رقم، فالخطأ في المسبار لا في المقيس.

## A commit that carries port scaffolding is not a baseline for anything before the port

`d4d5688c` is the tree the port is measured against, and it is easy to reach for
it as "the pure C++ reference" when a Windows question comes up. It is not:
AlifEval.cpp line 180 declares `alifEvalRust_ensureHook` with
`__attribute__((weak))`, which is GCC syntax and stops MSVC at C3646. The tree
already contains code written for the port, so "the reference does not build
under MSVC" says nothing about Windows before the port.

The only evidence of Windows behaviour before the port is a released binary. The
`latest` Windows asset was rebuilt at 2026-12-29T00:26:45Z from a tree at
e5bebb1f, and it runs a program and exits 0. Two cautions travel with it: the
workflow that produced it is no longer in the tree, so the behaviour is evidence
but the recipe is not reproducible from here; and a rebuild is not expected to
match it byte for byte.

## A nine-byte sequence is not a finding until the same scan runs on a binary that works

`64 48 8b 14 25 00 00 00 00` appears 488 times in our Windows binary, 2555 times
in the Linux one at the same density, and zero times in the released Windows
binary that runs. Each of those numbers changed the story: the Linux count
retired the "32-bit codegen" theory, and the zero against a working binary is
what pointed at the Rust contribution. Before an instruction-level theory is
built on a byte pattern, run the same scan on a binary that is known to work.

## Read the job, not the run

A push starts every workflow, and a run's newest log is not the log of the job
you meant. Taking the newest run's log once meant reading a makebuild log full
of Android NDK and ld.bfd lines while looking for a Windows fault - a log that
was real, current, and about something else entirely.

So a log is fetched by job id, chosen by workflow name and job name from the
run's job list, and the report says which job it came from. The same rule as
"which binary did I actually build" and "which artifact did I actually read":
before quoting a number, be able to say which object produced it.

And a permanently red job is not background noise. This repository's main
workflow had three failing jobs at once - opcode-emission, linux-build and
windows-build - while the lane in front of us was green, and every one of them
was a real defect: linux-build was failing because `linuxBuild/Makefile` had
been hand-edited with a PATH block that `./configure` does not generate from
Makefile.in. A red job that everyone has learned to scroll past is a check that
cannot report.
## قبل إضافة جسر: ابحث في الموضعين

قبل تعريف جسر جديد باسم `alifRustC_...`، ابحث عن الاسم في **كتلة extern في
رست** وفي **ملف الجسور ++C** معاً. تكرار التعريف تحذير، لكن الخطأ الأسوأ هو
المحاولة الثانية: حذف التعريف الوحيد بدل المكرر، فيظهر الخطأ لاحقاً كمرجع
غير معرَّف من دالة أخرى تماماً. تكرر ذلك ثلاث مرات في ليلة واحدة، والوقت
الضائع كله كان في قراءة رسالة خطأ لا تشير إلى السبب.

## تحقّق من الثنائي المرجعي قبل أول قياس، لا بعده

كل قياس يحتاج مرجعًا، والمرجع الذي لا تتحقق منه ليس مرجعًا. قبل أي جدول أداء أو
بوابة، تحقق من ثنائي المرجع بـmd5 والحجم مقابل ما هو مسجَّل، ومن الثنائي المقارَن
بأنه من الشجرة التي تقول إنها منه:

    md5sum linuxBuild/build/alif_cpp      # 164af019a7da7f60fb72d0c2d63d8c30، 7,443,600 بايت
    md5sum linuxBuild/build/alif

المرجع المؤرشف من d4d5688c هو `164af019`؛ وقاعدة إعادة البناء تقول إن بناء الشجرة
نفسها بمفاتيحها نفسها يعطي البايتات نفسها، فإن اختلف البناءان فالأولى أن تشك في
البناء لا في الشيفرة.

وسبب القاعدة مقيس هذه الليلة ثلاث مرات: بناءٌ للحزم بـcargo وحدها بلا `ALIF_PGO=1`
أعطى 1.9% أبطأ في **كل** البرامج؛ و`git stash` لم يُعِد الشجرة كاملة (ظهر خطأ
inflate عند `pop`)، فصار «الثنائي القديم» ثنائيًا من شجرة ثالثة وأعطى رقمين خاطئين
قبل أن يُكتشف؛ وبناءٌ لشجرة قديمة لم يطابق بناءها السابق فكشف أن أحد البناءين لم
يكن من الشجرة التي ظنّها.

**العلامة العملية**: إذا تحرّك رقم في برنامج لا يمسّه التغيير، فالشك في الأداة أولًا،
لا في الشيفرة. كل مرة ظهرت هذه العلامة الليلة كانت الأداة هي الخطأ.

## A thread-pointer read belongs to the operating system, not to the architecture

`currentThreadId` in `rust-port/eval/src/evalLoop.rs` read `fs:0` for every
`target_arch = "x86_64"`, which is right on Linux and wrong on Windows: Windows
x64 keeps the TEB on GS (`__readgsqword(48)`, which is what the C++ stores in the
object header) and leaves the FS base unset, so an `fs:0` read is a read of
address 0. That is how the Windows binary died at startup - 0xC0000005, no output,
the faulting instruction an inlined `mov rdx, fs:[0]` in every eval-loop
monomorphization, 488 of them in the binary.

Two rules follow, and both cost a night to learn:

- Gate a platform read on `target_os` as well as `target_arch`, and keep the Rust
  and the C++ reading the same place. A refcount fast path that compares a thread
  identity against a differently-sourced one fails quietly or corrupts, so the
  value has to be the same value, not merely a plausible one.
- The COFF machine type cannot tell `x86_64-pc-windows-msvc` from
  `x86_64-unknown-linux-gnu`; both are x64. What separates them is content -
  fs-relative versus gs-relative TLS, the producer string, `_tls_index`. A
  per-member check that looks at the machine type answers a question nobody asked.

Verify a Windows-targeted crate without a Windows box: `rustup target add
x86_64-pc-windows-msvc`, then `cargo build --release --target
x86_64-pc-windows-msvc`, and count the prefixes in the rlib. Before the fix the
Windows rlib carried 488 exact `fs:[0]` reads; after it, 0 fs-prefixed loads and
489 gs-prefixed ones.

## A green gate on a warm clone proves nothing about a fresh one

`main` was red in CI for two and a half hours and every lane reported green,
because every lane ran its gate in a clone that already had generated artifacts -
the frozen module headers, the object files, the Rust archives. The failure
(`Frozen.cpp: FrozenModules/Importlib._bootstrap.h: No such file or directory`)
cannot happen in a tree that has built before, so no amount of local green could
see it. The commit that caused it was 164e347e and the ten runs after it all
failed the same way.

Two rules follow.

- Every gate claim says which clone it ran in: **fresh** (a clone that has never
  built) or **warm** (any clone with objects, headers or archives from an earlier
  build). A warm green is evidence about your box, not about `main`.
- A generated directory is not a generated file. A rule that decides "already
  done" by testing whether a directory exists will skip in every fresh clone,
  because committed files (`GetPath.h`, `README.md`) make the directory exist
  before anything has been generated into it. Test for the artifact, or generate
  unconditionally and let `cmp` keep the result stable.

Before trusting a build claim on `main`, check the run, not the tree:
`actions/workflows/<id>/runs?branch=main` and read the conclusion.

## A delta smaller than its own control is not a measurement

The benchmark harness measured against itself - the same binary in both slots,
seven rounds - and the noise floor is about **1% on a TOTAL median** and about
**3% on a single program's median**, with individual ranges far wider because of
outliers. So:

- a TOTAL delta under 1% is not reported and not attributed to a change;
- a single-program delta under 3% is not read as an effect;
- anything above that is reported with its range and the canary run beside it;
- sabotage proofs are unaffected: a crash versus a clean run is not a measurement.

This is the profile rule one level down. A number without its profile is a
rumour, and so is a delta smaller than its own control. A family-level ratio is
usually large enough to clear the floor; say so rather than assume it.
## بصمة تحرّكت ليست تخريبًا حيًّا

خرّبتُ `list_sortImpl` فتحرّكت البصمة ولم يتحرك رقم البوابة، فبدا أن الفرز لا يستخدمه برنامج
واحد. الحقيقة أن الدالة الحيّة كانت `alifList_sort`، والاسم الأظهر لم يكن الاسم المنفَّذ. البصمة
تثبت أن الشيفرة تغيّرت، ولا تثبت أن الشيفرة التي خرّبتها هي التي تحت الاختبار.

القاعدة: التخريب حيّ فقط عندما يسقط البرنامج الذي يجب أن يسقط، بالاسم. اذكر البرنامج
(`objlist41_sort`)، شغّله، وانظر الفشل بعينك؛ وإن مرّ فالتخريب وقع على دالة ميتة أو على نسخة
أخرى من الدالة، فابحث عن الرمز المنفَّذ بـ `nm` قبل أن تستنتج أن الميزة بلا استخدام. ورقم بوابة
لم يتحرك بعد تخريب هو سؤال عن موضع التخريب، لا دليل على أن الميزة غير مستخدمة.

## A job that cannot run its check must fail, and a platform header can rename your field

Two more members of the build-lies family, both found on the Windows job.

**continue-on-error turns a broken job into a green one.** The Windows job carried
it, so every failure inside it reported success to the run. The exe step printed
`alif.exe missing, skipping` and passed, which is why windows-build looked green
all night while producing no binary at all. A step that cannot find the thing it
is supposed to test must fail: "missing, skipping" is a lie with a friendly face.
When you see continue-on-error on a job whose whole purpose is verification, the
job is not verifying anything.

**A platform header can rename a field out from under you.** `TupleObject.cpp:80`
declares `AlifObject* small[16]`. `rpcndr.h` does `#define small char`, so MSVC
reads it as `AlifObject* char[16]` and stops with C2062/C2143. Every Windows build
since that line landed died there. g++ on Linux has no such macro, so nothing
local could see it. Two habits follow: a struct member named like a common English
word (`small`, `near`, `far`, `interface`, `min`, `max`, `byte`) is a portability
hazard, and a Windows compile failure at a line that looks perfectly ordinary is
often a macro from a system header rather than a syntax error.
لم يتحرك بعد تخريب هو سؤال عن موضع التخريب، لا دليل على أن الميزة غير مستخدمة.

## بناء على نواة واحدة: نوافذ متعددة، والسكربت يستأنف

على صندوق بنواة واحدة لا يكتمل بناء المشحون في نافذة أمر واحدة. هذا ليس فشلًا:
`scripts/build-release.sh` بلا `--clean` يستأنف من الكائنات الموجودة، فتشغيله أربع مرات متتالية
يُكمل البناء، وآخر تشغيل يربط ويطبع «تم بناء لغة ألف بنجاح». أما `--clean` فيحذف كل كائن في كل مرة،
فبناء لا يكتمل في نافذة لا يكتمل أبدًا معه. ومتى نجح البناء، اذكر البصمة في الأمر نفسه:
`md5sum linuxBuild/build/alif`.

وبعد إعادة تشغيل الصندوق لا يكون `cargo` على المسار، فيفشل البناء فورًا برسالة
`cargo: command not found` التي تُقرأ كعيب في الشيفرة وليست إلا تصديرًا ناقصًا:
`export PATH="/workspace/toolchain/cargo/bin:$PATH"` قبل كل استدعاء. الرسالة لا تسمّي المسار،
فمن يقرأ سجل البناء أول مرة يظن أن المشروع لا يُبنى.

## قبل أن تقترح بناء أداة، ابحث عنها في الشجرة

طُلبت أداة تعدّ الأوامر: عدّاد في حلقة التقييم يُطبع خلف راية. كانت موجودة منذ زمن:
`ALIF_RUST_COUNT=1` يطبع عشرين أمرًا الأكثر تنفيذًا، و`ALIF_RUST_COUNT_ALL=1` يطبع الـ٢٥٦، والحلقة
مُتخصَّصة على كونه مغلقًا فلا يدفع المسار المشحون ثمنه. اقتراح بناء بديل كان سيكلّف نافذة كاملة
لبناء ما هو تحت المنضدة.

القاعدة: ابحث في الشجرة عن الأداة قبل أن تقترح بناءها - `grep` على اسم الراية أو على كلمة
count/trace/stat في مجلدات المنفذ، واقرأ متغيرات البيئة التي يقرأها الكود فعلًا. والنمط نفسه في
الاستنتاج: «لا يوجد برنامج يبلغ gallop» كانت تُقرأ «لا يمكن بلوغه» حتى كُتب برنامج بالشكل الصحيح.
غياب مؤكَّد بالبحث شيء، وغياب مفترض من الذاكرة شيء آخر.

## قبل أن تتحسّس اسمًا، اقرأ الخريطة التي تسمّيه

قِيس ثلاث مرات بأسامٍ مخمّنة: `__نسق__` ظُنّ بروتوكول التنسيق فكان `__تنسيق__`، و`__اجمع_ع__` ظُنّ
معاملًا في المكان فكان `__radd__`، و`__كل__` ظُنّ بروتوكول التكرار فكان `__all__`. الخريطة الكاملة
في `source/AlifCore/Include/Core/AlifCore_GlobalString.h`، سطر لكل اسم بصيغة
`STRUCT_FOR_USTR(__add__, "__اجمع__")`.

القاعدة: اقرأ الخريطة أولًا، ثم اختبر الاسم الذي تعطيه الخريطة. والاسم المخمّن لا يخطئ في الاختبار
وحده - يمرّ كحقيقة إلى تقرير، فيصل إلى من يقرأ التقرير ويظل يسافر. والملاحظة نفسها تنطبق على أي
جدول تسمية في المشروع: جدول الكلمات في `AlifParser.cpp`، وجدول الضمنيات في `clinic/BltinModule.cpp.h`،
وخريطة الأسماء أعلاه - هذه ثلاثة ملفات تُقرأ قبل أي ادّعاء عن اسم.

## A branch is not safe to delete until its commits are merged

`formatter/writestr` was deleted twice tonight. The first time it was correct - the
branch was fully contained in `dict/checks`, proved by comparing file contents at
both refs rather than by reading the graph. The second time it carried an unmerged
commit (`d0ebce4e`, seven duplicate definitions removed from the ustr bridges) and
deleting the branch left that commit reachable only as an object and as a workflow
run head. `git fetch origin <sha>` refuses, no ref points at it, and the work was
recovered only because the API still served its patch.

Two rules follow.

- Never delete a branch whose head is not an ancestor of `main`. The containment
  test is content, not the compare endpoint's `ahead_by`: fetch both refs' copies
  of the files the branch touches and compare them. If they differ, the branch has
  work.
- A branch whose head is newer than the merge you verified is still in use. Before
  deleting, compare the head's commit date with the time it was merged: a lane can
  work in long stretches on a branch whose last merged commit is old, and
  containment in the graph says nothing about whether someone is still pushing to
  it. `eval/s4-bytes` was merged at 6ded6cd9 and deleted as contained; the lane's
  next push was rejected as stale while it had new allocator work committed.
- Every commit names its branch in the message. A commit message that says
  "on io/readline" survives the deletion of `io/readline`; a hash on its own does
  not, and a hash nobody can resolve is not a record.

The same applies to a lane that rebases: a force-push replaces commits, and the
old ones become unreachable the moment the reflog expires. Say what moved.

## The gate's wall time is a tracked number, not a side effect

A port that put eight FFI crossings on `new_reference` - about 600,000 calls per
corpus - made the gate's own wall time climb, and nobody was reading it. The pass
count stayed green through every one of those pushes, because a slower correct
answer is still a correct answer to a pass/fail check.

So the gate prints its wall time next to the pass count on every run, and compares
it with a baseline kept in the workflow:

    gate: 882 passed, 0 failed, 0 port regressions
    gate wall: 24.1s against baseline 24.1s (+0.0%)

- A move of more than 5% either way raises a `::warning` naming the percentage.
  Warning, not failure: a shared runner wobbles, and a gate that goes red on
  noise teaches people to ignore it.
- The baseline is updated deliberately, in a commit that says why the new time is
  the right one. A baseline that drifts by itself detects nothing.
- Any change that touches a hot path quotes the gate's wall time before and
  after, the same way it quotes the benchmark. A benchmark measures seven
  programs; the gate runs the whole corpus, and it is the cheaper of the two
  signals to collect.
- The gate builds with `scripts/build-release.sh --clean`, the same script that
  produces the shipped artifact, and it runs only after `linux-build` succeeds.
  A gate that builds a different binary tests something nobody ships: run
  52714961005 was green in the gate at 882/0/0 while `linux-build` was red in the
  same tree, because the two built differently, and the freeze-module link was
  broken in the one that ships.
- A baseline recorded against a different build is not a baseline. When the
  build itself changes, the constant goes back to zero (unset), the next green
  run's number becomes the new one, and a commit says so.

## "Faster than C++" means the whole spread is below the reference

The owner's rule is that nothing is released until the total is faster than C++.
With a noise floor of 1% on a TOTAL median, that cannot mean "the point estimate
is under 1.0". A tree measured 0.989 with a spread of 0.977-1.001 contains 1.0:
one round in it was not faster, so the tree is at parity, and rounding that to
"faster" is the kind of claim this repository has spent the night disproving.

- The bar is the spread: every round's ratio below 1.0, so the slowest round is
  still faster than the reference. Quote the spread with the total, always.
- A total under 1.0 whose spread crosses 1.0 is parity. Report it as parity, say
  which rounds crossed, and say what the gap would have to be to clear it.
- The same measurement rules apply: shipped profile, quiet box, archived
  reference named with its digest, five rounds minimum, and the binary's own hash
  quoted beside the number.

## A sabotaged Rust port needs the freeze step bypassed, not the proof skipped

`build/freezemodule` links the same Rust objects as the language binary, and the
`frozen` target runs it before the final link. So a sabotage that makes object
creation crash (`refLocal = 2`) crashes the freeze tool first, the build stops at
`freeze failed: GetPath`, and no sabotaged binary is ever linked - the port stays
unproven by the one proof this repository relies on.

The obvious workarounds do not work: the rule for `build/freezemodule` starts
with `@rm -f $@`, so it is relinked on every run, and `-o build/freezemodule` on
`release` does not reach the sub-make that does it.

What works, and was run at `ca395ed9`:

1. Build clean, and keep the tool: `cp -p build/freezemodule /tmp/freezemodule.real`.
2. Sabotage `rust-port/objects/src/lib.rs`, `touch` it (cargo does not notice an
   edit that leaves the mtime alone), and rebuild - the build fails at the freeze
   step, which is expected.
3. `cp -p /tmp/freezemodule.real build/freezemodule`, then
   `make -o build/freezemodule alif_release <the eight flags>`. The frozen step
   runs the clean tool and the final link uses the sabotaged archive.
4. Run the gate: 0 passed, 884 failed, every program crashing.
5. Restore the source, `rm -f build/freezemodule`, rebuild, and require the
   binary's md5 to come back exactly (`9532986298608dbd96c6caa31b8ef630`).

## A merge that changes `rust-port/objects/src/lib.rs` needs the crate rebuilt first

Seen at `af5441f9` (merging `eval/s4-bytes` into `main`): the merge itself was
clean, and the build then failed at the freeze step with `undefined reference` to
functions that are defined in the merged `lib.rs` (`alifRustBool_fromLong`,
`alifRustObjects_tupleRepr`). The cause was not the merge. Cargo had not rebuilt
the archive, so the frozen step linked a stale one, and the missing symbols read
exactly like a conflict between the two branches.

Fix, and the check before blaming the other branch: `touch
rust-port/objects/src/lib.rs`, `cargo build --release` inside
`rust-port/objects`, confirm the symbol with `nm target/release/libalif_objects.a
| grep <sym>`, then `make`. At `af5441f9` that linked and gated green
(887 passed, 0 failed, 898 programs).

## Build traps that produce a stale binary that still runs

1. Every call inside a build gets an internal `timeout` shorter than the outer
   call's. An outer kill cuts the build between archiving and linking, which
   leaves a **new archive and an old binary**, and the next build continues from
   there. Its signature is a fingerprint that does not move after a source edit.
2. After any build, `stat` the binary against the archives; the binary must be
   newer. `scripts/build-release.sh` now ends with that check and exits 1 with
   `FATAL: ... ربط قديم` instead of letting a stale binary be measured.
3. Before a measurement run, `rm -f linuxBuild/build/alif` - cheap, and it closes
   the class.

## A fingerprint means nothing unless the binary is newer than the archives it links

A gate number or a binary fingerprint is only evidence about the sources when the
binary was linked after the archives it contains. Check with `stat`, do not
assume `make` is wrong everywhere:

    stat -c '%y %n' linuxBuild/build/alif rust-port/*/target/release/*.a

Measured in this tree: touching `rust-port/objects/src/lib.rs` with no content
change rebuilt the archive (16:23:47) and relinked the binary (16:24:19), so the
dependency chain here is intact: both link targets (`linuxBuild/Makefile:685`
for `alif`, `:660` for `freezemodule`) list `$(USTR_DEPS) $(OBJECTS_DEPS)
$(RUNTIME_DEPS) $(TYPES_DEPS) $(RUST_ALL_DEPS)`. A binary older than any archive
is the case to chase, and the lane that measured it owns the missing target.

Cheap precaution before a measurement run, which closes the whole class:
`rm -f linuxBuild/build/alif` first.

## cargo does not track `lib.rs` as an input: closed with `build.rs`

Cargo does not treat a crate's sources as build inputs by default, so a merge
that rewrites `lib.rs` (or an edit that leaves the mtime alone) can leave a
stale archive that the build then links while reporting success. That cost three
manual `touch` rebuilds in one day, the clearest at `af5441f9`, where the freeze
step failed with `undefined reference` to functions that were already in the
merged `lib.rs`.

Every crate under `rust-port/` now carries a `build.rs` that declares its whole
source directory:

```rust
fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=build.rs");
}
```

Proven, not assumed: editing `rust-port/objects/src/lib.rs` without `touch` now
prints `Compiling alif-objects`, and a second run with no edit prints only
`Finished` (0.07s), so the declaration does not cause gratuitous rebuilds. The
manual `touch` step is gone from the merge routine.

## Before blaming the entry point, check that the arguments reached it

The file/string split is a good first cut: when the same source raises the right
error as a file and the internal "returned without setting an error" message as
a string, look at where the two paths diverge. But the divergence is not always
in the parser.

Measured on `ترجم` (t19, 30 December): `/tmp/bad19.alif` raised `خطأ_نسق` with
the seven-part payload while `ترجم("...")` raised the internal message, and the
two paths do split (`alifParser_astFromFile` takes an `_error` callback,
`_alifParserEngine_runParserFromString` passes `nullptr`). The split was not the
cause. `ترجم` takes three arguments (source, filename, mode); the test passed
one, so the call died in the argument check, and the raise there was muted. With
three arguments the reference itself raises `خطأ_نسق` with the payload, so there
was never a parser gap.

The rule: when a call raises the internal message, prove the arguments were
accepted before reading the body. A missing-argument raise that is commented out
looks exactly like a parser that returns nothing.
## The port-or-leave threshold: 8 C++ lines deleted per new bridge

A function is worth porting when the port deletes at least eight lines of C++ for
every new bridge it needs. Below that the bridge adds more crossing than it
removes. Report the ratio for each slice, not the size and not an impression:
88 lines were ported in the lists family and 40 were left, so size does not
decide.

| function | C++ lines / bridges | ratio | decision |
| --- | --- | --- | --- |
| `list_extendFast` | 27 / 2 | 13.5 | ported |
| `listAssSlice` | 88 / 7 | 12.6 | ported |
| `listExtendIter` | 74 / 8 | 9.3 | ported |
| `listRepeat` | 38 / 5 | 7.6 | ported, close to the line, a judgement call |
| `list_reprImpl` | 40 / 7 | 5.7 | left: a wrapper around the UStr writer |
| `list_clearImpl` | 14 / 3 | 4.7 | left: deallocation and GC protocol |
| `list_resize` | - | - | left: raw memory management |
| `list_popImpl` | - | - | dead code: defined, called nowhere in the repository |

The threshold is evidence, not law. A function under it that sits on a startup
path, or that is the only door to something larger, can still be ported, and the
report says the reason out loud.

## va_list is a wall, and the hot error check is an inline that stays inline

The errors/args family looks like the biggest remaining port target and is not.
Two of its entry points in Errors.cpp are C-variadic (`_alifErr_format`,
`alifErr_format`) and five in GetArgs.cpp are too (`alifArg_parseTuple`,
`alifArg_parseTupleAndKeywords`, `_alifArg_parseStackAndKeywords`,
`alifArg_unpackTuple`, `_alifArg_unpackStack`). Rust 1.83 cannot define a
C-variadic function or consume a `va_list`, so those stay C++ - the owner's rule
applied honestly, not a preference. Write the reason next to the function when it
is left behind, or the next reader will port it and find out at the linker.

The second wall is the opposite one: `_alifErr_occurred` is a `static inline` in
AlifCore_Errors.h that every translation unit inlines, two loads and a compare,
called on every error test in the interpreter. Porting it to Rust would put a
call there - the same mistake as the eight crossings on `new_reference`, which
cost 11% of the corpus. A function that is already inlined in a header is not a
port target; it is the thing ports must not slow down.

What is worth moving is the out-of-line remainder, and it is cold: the raise and
read pair (18 and 16 call sites), the syntax-location chain (2 to 6), import
errors (6), errno (8). Port those with a sabotage each and expect the gate's wall
time to stay flat, which is the point - cold code moving to Rust is about the
language owning its behaviour, not about the number.

## One variadic wall is a doorway, the other is a wall

Both families in errors/args are blocked by C varargs, and they are not blocked
equally. Say which is which when you write it down, because the difference decides
whether a workaround exists.

- **errors: a thin shell around one call.** `_alifErr_formatV(thread, exception,
  format, va_list)` is three statements - clear the thread's error, build the
  string with `alifUStr_fromFormatV(format, vargs)`, set the exception object.
  Only the middle statement touches the `va_list`. `alifUStr_fromFormatV`
  (UStrObject.h:34) is the wall, and it is one call: a Rust caller holding an
  already-built string loses nothing, and that is why the raise/read pair could
  move at b8afd609.
- **args: the loop itself.** `convert_simple` (GetArgs.cpp:383) calls
  `va_arg(*_pVa, ...)` inside the per-format-character loop and then writes the
  converted value through the pointer it just fetched, interleaved with the
  conversion decisions - overflow checks, type checks, raising. Capture and
  conversion are the same loop, so there is no already-built argument list to hand
  a Rust caller. No rearrangement of the entry points gets past this; the only
  thing that would is a non-variadic twin for each format the callers use, and that
  is a new API, not a port.

The doorway is worth walking through; the wall is worth marking so nobody spends a
day on a workaround that cannot exist.

## Filtering the entry object is not porting the family

A family was counted as ported when its C++ object left the link. That test is not
sufficient, and the front-end experiment on 2026-12-30 is the proof: `AlifCompile.o`
is filtered out of the link and the compiler family reads as Rust, but
`nm -u rust-port/compiler/target/release/libalif_compiler.a` lists undefined
references to `_alifCodegen_body`, `alifAST_optimize`, `alifAssemble_makeCodeObject`,
`alifST_isFunctionLike` and `alifSymtable_build`. The Rust compiler is a driver that
calls C++ for symtable, codegen, AST, CFG and assembly.

So a family is ported when both hold:

1. its C++ objects are filtered out of the link, **and**
2. the Rust side implements the behaviour instead of calling back into C++ for it.

The measurable column is `nm -u` on the crate against the global symbols defined in
`build/obj` alone (not the crate's own bridges). Current reading, in
`documents/implemented-or-driving.md`: runtime 249 callbacks, objects 73, modules 44,
parser 19, ustr 13, compiler 4, eval 2, lexer 1, types 0, cli 0. Three families
implement; the rest drive C++ to some degree, and the number says how much.

## A filter that changes nothing is not a filter that worked

The first front-end deletion attempt reported a successful build, a byte-identical
binary (md5 027ddb26) and no undefined references - because `FRONTEND_FILTER` had
been defined inside the `USE_RUST_MODULES` else-branch, so it expanded to nothing and
the filter removed nothing. The build passing was the symptom, not the evidence.

Verify a link filter by reading the link command: `make -n <target>` and count the
filtered object's name. It must appear once, in the `filter-out` list, and never in
the object list. A filter whose object appears nowhere in the command is not applied,
and a build that succeeds with it proves nothing.
## A patch that applies is not a patch that lands where you meant

Two more of the build-lies family, both from wiring a new crate into the link, and
both failed loudly only by luck.

**A multi-line link recipe and an appended variable.** The link command is one
recipe spread over several physical lines with backslash continuations. Appending
`$(NEW_LIBS)` to the *first* physical line put it after a `\` followed by a space,
which the shell reads as an escaped space rather than a continuation: the rest of
the object list became separate shell commands. It was caught because one of those
"commands" was `alloc-counter.o`, which produced a duplicate `main`. Without that
stray object the link would have quietly used a shorter object list.

**A dependency list whose last line has no continuation.** `RUST_ALL_DEPS` ended
with a line carrying no trailing backslash. Appending an entry after it did not
extend the variable at all - it created a recipe line with no target, and make
reported `recipe commences before first target` several screens away from the
edit.

Both are the same shape as everything else here: the change appears to apply and
does something else. The habit that catches them is to read the *generated*
Makefile's link line after `./configure`, not the template you edited, and to
confirm the new thing appears exactly once and in the right place.

## A port claim names the branch and the gate

The Windows lines in this tree are not a separate module. `#ifdef _WINDOWS` blocks
live inside functions that also serve POSIX - the directory and pipe handling sits
in the same stat function as the POSIX branch - so "port the Windows half" is not
something that can be done. Porting a function ports both branches.

Which means every port claim must say which branch and which gate:

- "ported, proved by the Linux gate" covers the POSIX branch and nothing else.
- A Windows branch is unproven until a Windows build runs it, and no Linux gate
  result makes it proven.
- A function with no caller in any corpus program is not ported, it is recorded.

The failure this prevents is the one the moved-hash rule prevents, in a different
costume: a claim stronger than the evidence behind it. "Ported" without the branch
and the gate reads as done on both platforms when it is done on one.

## The binary hash is not an identity check across rebuilds

This tree does not build byte-reproducibly across build sequences: the freeze step
regenerates headers, so the same clean tree can produce a different binary. It was
measured today - a tree at e32bbe70 rebuilt, clean, to bc907a03.

So the hash is evidence of exactly one thing: **whether a build changed within one
sequence**. That is what the sabotage rule needs - "did my edit reach the binary" -
and it stays useful for it.

It is not evidence that a tree is unchanged, that a restore worked, or that two
sessions built the same code. Behaviour is proved by the gate; a restored tree is
proved by the gate, not by an md5 that happens to match. A future reader who
compares hashes across sessions will otherwise conclude a tree is dirty when it is
not, or clean when nobody checked.

## Removing a duplicate is not removing dead code

The six `alifRustC_*` definitions deleted from `rust-port/ustr/bridges.cpp` were
not dead. They were duplicates: `modules/bridges.o` and `UStrObject.cpp` provided
the same symbols on the Linux link, so removing one copy changed nothing there -
and the Windows link, which includes neither of those objects, lost all six and
failed with LNK1120.

So the deletion test proves less than it looks. It proves that **on the links you
can build**, one provider was enough. A duplicate is safe to remove only if every
link keeps a provider.

The check for a duplicate is therefore not "does the gate stay green" but: **which
objects define this symbol, and which of them is in every link?** A green gate on
one platform answers that for one platform.

The general form is worth running whenever a symbol's provider changes: list what
each platform's link resolves from where, and compare. A symbol one platform needs
and the other does not is the shape of this bug, and it is cheaper to find by
comparison than by a red build on the platform nobody is watching.

## A symbol that exists and is still unresolved is a linkage question

When the linker says "unresolved external symbol alifRustC_incref" it is showing
you the name it wanted. The object may define the function perfectly well under a
different name - C++-mangled, because the definition sat outside an `extern "C"`
block.

That is what happened when six definitions were restored at the end of
`rust-port/ustr/bridges.cpp`: the file has one `extern "C" {` block near the top,
and anything appended after its closing brace is outside it. Five of the six came
back mangled and "missing"; the sixth, written `extern "C"` by habit, resolved.
One symbol resolving and five not, from the same block, is the signature of this.

So anything that adds a bridge definition answers for its linkage explicitly - on
the definition or by placing it inside the block - rather than inheriting whatever
the surrounding file does. And when a symbol looks missing, check the name in the
object before adding a definition: the fix is often `extern "C"`, not new code.

## ١٢٣ من ١٢٧ تكرارًا هي الملف نفسه مرتين، فلا يمكن أن تختلف

قياس على ١٢٧ رمزًا معرّفًا مرتين في الثنائي المشحون: ١٢٣ زوجًا مصدرهما ملف واحد بُني مرتين (آلية المفتاح: نسخة لمسار ++C ونسخة لمسار USE_RUST_COMPILER)، ومصدر واحد يعني جسمًا واحدًا بالبناء، فلا يمكن أن يختلف الجسم. أربعة أزواج فقط مصدراها ملفان مختلفان: `alifOS_fsPath` (GetPath.cpp مقابل GetPathFreeze.o)، `alifRustC_runIncref` (تصادم توقيع: ALIF_NEWREF مقابل ALIF_INCREF)، `main` (عدّاد التخصيص في مقعد القياس)، و`alifInit_posix` (يختلفان فقط في كائن الوحدة الذي يهيّئانه، وهو التفويض نفسه). الثلاثة الأولى معروفة ومُعالجة. الحصيلة: الثنائي المشحون ليس معتمدًا على ترتيب الكائنات إلا في الحالات المحددة، و`--allow-multiple-definition` يبقى آليةً لا عيبًا.

## A green Linux gate does not prove the Windows build

Three times in one day a real problem surfaced only because the Windows link refused what Linux accepted: a bridge whose C++ symbol lived outside the `extern "C"` block (one of six resolved, five did not), a signature collision where the bridge declared `void alifRustC_runIncref` while the definition returned `ALIF_NEWREF`, and a duplicate that MSVC refuses and GNU ld tolerates. The Windows build is not a portability chore; it is the second opinion that finds these. A green gate on Linux says nothing about them, because it never compiles the `#ifdef _WINDOWS` half and never links the fixed bridge list.

## تعديل المصدر أثناء rebase لا يعيد بناء الكائن، والحكم nm لا make

تعديل ملف مصدر على فرع أُعيد تركيبه (rebase) لا يضمن أن الكائن القديم أُعيد بناؤه: الطابع الزمني للملف قد يبقى أقدم من الكائن، فيقول `make` "نجح" وهو يربط كائنًا من قبل التعديل. حدث هذا اليوم: كائن `AlifObject.o` كان بتاريخ 13:31، أي قبل الـrebase، فلم يكن يحتوي رموزًا نُقلت إلى المصدر، والربط على فرع آخر فشل بـ`undefined reference` لرموز تعريفها موجود في المصدر. الحل: `touch` للمصدر أو حذف الكائن، ثم البناء.

القاعدة: **نجاح `make` لا يثبت أن الكائن بُني من المصدر الحالي، والحكم هو `nm` على الكائن** - هل يعرّف الرمز الذي تقول إنك نقلته؟ هذا نفس عائلة الفالس جرين التي أزلناها: بناء "ناجح" على حالة قديمة. والفرق أنه أخطر هنا، لأن الكائن القديم قد يعمل تمامًا ويخفي أن التعديل لم يصل.

## ALIF_BEGIN_ALLOW_THREADS يفتح كتلة على ويندوز ولا يفتحها على لينكس

على لينكس `ALIF_BEGIN_ALLOW_THREADS` و`ALIF_END_ALLOW_THREADS` لا شيء، وعلى ويندوز يفتحان كتلة حقيقية حول تحرير القفل العام. فمتغير يُعلن بينهما — `BOOL ok = CreateDirectoryW(...)` — يبقى في النطاق على لينكس ويختفي على ويندوز، فيفشل البناء بـ`C2065` على اسم ليس فيه خطأ منطقي أصلًا. القاعدة: **أعلن قبل الماكرو، وأسنِد داخله.** هذا من عائلة "يُترجم على لينكس" التي تخفي عيوب ويندوز.

## عيوب المرجع المكتشفة أثناء النقل

### `_alifExcNotImplementedError` معلَن وغير معرَّف

`source/AlifCore/Include/Main/AlifErrors.h:75` يعلن `_alifExcNotImplementedError` عبر `ALIFEXCAPI_DATA`، ولا يوجد له تعريف في أي كائن في الشجرة (`grep` على كل `.cpp` لا يجد شيئًا). فأي شيفرة ترفع هذا النوع تُنتج رمزًا غير محلول عند الربط - على أي منصة، لا على ويندوز وحدها. اكتُشف عند نقل جسور `نظام_التشغيل` إلى ويندوز (2026-12-30)، حيث كان أول استعمال حقيقي له.

**لا يُعرَّف في الترويسة**: تعريف كائن استثناء جديد يغيّر واجهة الشجرة المرجعية، والمرجع مجمّد. البديل المستعمل: `_alifExcOSError_` مع `EOPNOTSUPP`، وهو ما يرجعه ++C فعلًا لـ`dir_fd` غير مدعوم.

## «cargo رد fresh» يمرّر أرشيفًا صدئًا، ونجاح `make` لا يعني بناءً

`make release` **بينادي cargo** على كل كريت في `rust-port/` — القواعد موجودة في `linuxBuild/Makefile.in` ولكل كريت قاعدة بأرشيفه كمصدور. العيب ليس غياب النداء: cargo نفسه يرد «fresh» ولا يلمس الأرشيف حين يكون الملف الأحدث داخل مجلد الكريت **غير مُصرَّف** بواسطة الـcrate (ملف `.rs` غير معلَن في `lib.rs`)، أو حين يكون الأرشيف من هدف/عَلم بناء آخر. القاعدة حينها «تنجح»، والربط يأخذ أرشيفًا قديمًا، والبصمة لا تتحرك — وهذا أسوأ من فشل لأنه يُقرأ أخضر.

الحارس في `linuxBuild/Makefile.in` (`rust_build_guarded`): يأخذ بصمة زمن الأرشيف قبل cargo، ويقارنها بعده؛ فإن كان مصدر أحدث من الأرشيف **ولم يتغيّر** الأرشيف، يفشل ويسمّي الملف. «cargo لم يُنادَ» و«cargo رد fresh» حالتان، والحارس يمسك الثانية.

الاختبار الذي يعدّي: عدّل سطرًا في ملف **مُصرَّف** في `rust-port/objects`، شغّل `make release` وحده، والبصمة لازم تتحرك (جُرِّب: `877b42d76dcbd5059d7693702a4831f8` ← `f0e0237b9383eb37ff44439d2ca78e2f`، 8,351,464 بايت، كريت objects، `make release` بأعلام `USE_RUST_*` الثمانية). ولو عدّلت ملفًا غير مُصرَّف فالثابتة لا تتحرك — وهذا ما يمسكه الحارس.

## `set -euo pipefail` + أنبوب بيرجع ١ = خروج صامت، وخطوة بصفر إخراج فشل لا نجاح

`scripts/build-release.sh` مات **بصمت** عند `dup=$(grep -ao 'pub struct …' "$f" | sort | uniq -d)`: أول ملف في `rust-port/*/src/*.rs` (`rust-port/all/src/lib.rs`) بلا `pub struct`، فـgrep رجع ١، و`pipefail` رفع الفشل للـassignment، و`set -e` خرج من السكربت **بلا رسالة**. النتيجة في CI: الخطوة `build the full Rust path` فشلت بعد `bridge files: each compiles standalone` مباشرة، بلا سطر واحد، وكل الخطوات بعدها `skipped` — أي أن المسار الكامل بثمانية أعلام لم يُبنَ أصلًا، والرقم الأخضر كان لبروفايل lexer-only.

القواعد:
- **`grep` تحت `set -e` إما `|| true` أو `if grep -q`.** grep بلا تطابق يرجع ١ ويقتل السكربت.
- **كل خطوة في CI تطبع سطر علامة قبل أي أمر يمكن أن يفشل** — لأن الفشل الصامت يُقرأ أخضر.
- **خطوة بصفر إخراج = فشل، لا نجاح.** لو ما فيه سطر علامة بعد آخر سطر معروف، فالسكربت مات في مكان ما.
- **أي سكربت بياخد أعلام يفشل على علم غير معروف ويسمّيه، ولا يتجاهله.** `run-tests.sh` كان `*) break` فتجاهل `--shard` بعد اسم الثنائي، وشغّل الكل مرتين.
- **«التخريب حرّك صفر» إشارة للتحقيق، مش للتصنيف.** التصنيف («منقولة بلا دليل تنفيذ») آخر احتمال، مش أول تفسير: الأول افحص `switch.cpp` — دالة متقدّمة منه كود ميت أصلًا.

## PGO في CI غير مُفعَّل، والبناء يسقط إلى غير PGO بصمت

`scripts/build-release.sh` بيبني بـ`ALIF_PGO=1`، لكن على runner الـCI:
`warning: .../rust-port/eval/pgo/eval.profdata: unsupported instrumentation profile format version` — ملف الـprofdata المرتكب مولَّد بـLLVM مختلف عن toolchain الـCI، فالبناء بيكمّل **بلا PGO** ويقول «تم بناء لغة ألف بنجاح».

الدليل الرقمي (run `52796175116`، `6bd699c9`): ثنائي CI حجمه `8,351,464` بايت = حجم `make release` غير PGO بالحرف، ومختلف عن PGO المحلي `8,422,584`. فالثنائي المشحون من CI **غير PGO**.

القاعدة: **التحذير ليس إعدادًا.** أي علم بيغيّر البناء (PGO، target، profile) لازم يتأكد من **الحجم أو التفكيك**، لا من وجوده في السكربت. والفرق بين مسارين لازم يتسمّى في كل رقم.

## `--allow-multiple-definition` يختار واحدًا بهدوء، فلا تُصدِّق رابطًا صامتًا

جسران بنفس الاسم وتوقيعين مختلفين يمرّان في ربط لينكس بلا خطأ: الرابط يأخذ واحدًا ويترك الآخر. النتيجة دلالة لين كاملة تُقرأ غلط (مؤشر استثناء يُقرأ كـ«نوع» ⇒ `ValueError` بدل `OverflowError`). القاعدة: **افحص التوقيعات لا الأسماء** — `scripts/check-bridge-signatures.py` يفشل لو حمل اسم واحد توقيعين، ويسمّي الملفين. ولا تشيل `--allow-multiple-definition`؛ هو آلية `*_switch.o`، وشيله يعطي `multiple definition of main`.

## A failing report prints the first differing position, not only the verdict

The Windows conformance report failed 83 programs on 920 (run 52827506018, `build/ci` `bbd66eb7`) and printed no differing line for 81 of them: the verdict compares `TrimEnd()` of the two strings, the diagnosis compares the split lines, and the two do not agree, so the diagnosis found nothing to show. A report that counts failures and cannot name one leaves 81 unknown defects behind a number that looks complete.

- **Every failing comparison prints the first position that differs under a literal (`-ceq` / `CompareOrdinal`) comparison, with the code points around it.** Length alone (`outLen` vs `wantLen`) is not a position.
- **Print how many failures found no line-level difference.** A count of unnamed failures is the measure of how much the report cannot tell you.
- **`long` on MSVC is 32 bits.** `mod01_math` expected `2432902008176640000` and got `2192834560` (20! mod 2^32): an integer multiply on the Windows path goes through 32-bit `long`. `check-bridge-widths.py` rejects `long` in bridges, and this path is not a bridge, so the guard does not see it. Integer arithmetic in code MSVC compiles uses `int64_t`/`long long` explicitly, and the check is one program that prints 20!.

## A guard in the original code is part of the port, and the width guard covers both sides

- **When a body is ported, its guards come with it.** `source/Modules/MathModule.cpp` guards the factorial table with `#if SIZEOF_LONG >= 8`; the Rust port kept the table whole (`[u64; 21]`) and dropped the guard, so 20! printed `2192834560` (20! mod 2^32) on Windows while staying right on Linux. A dropped guard is a silent defect, not a simplification.
- **`SIZEOF_LONG` appears 38 times in 11 files under `source/`.** Each site is a question when its file is ported: what is the Rust counterpart of this condition?
- **`c_long`/`c_ulong` in Rust is `long`/`unsigned long`:** 64 bits on Linux, 32 on MSVC. It is rejected in any signature inside `extern "C"` or on a `#[no_mangle]` function; `u64`/`i64`/`usize`/`c_longlong` are accepted. Existing sites are counted in `scripts/rust_long_baseline.txt` and may not grow. `check-bridge-widths.py --selftest` runs in the gate first: a guard that does not fail on a known bad input is not a guard.


## البصمة والقياس

- رقم البوابة صالح فقط إذا كان `linuxBuild/build/alif` أحدث من كل أرشيفات رست
  التي يربطها. تحقق بـ`stat`؛ ولا تفترض أن `make` مخطئ في كل الحالات.
- قبل أي قياس بعد تغيير في رست: `rm -f linuxBuild/build/alif` (احتياط رخيص).
- البصمة تُقارن قبل/بعد داخل الصندوق نفسه، لا بين صناديق.
