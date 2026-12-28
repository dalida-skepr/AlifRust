# Eval loop: the reference record at 6068083f

**After the C++ loop goes, a gate compares against this record, not against a
binary that already contains the Rust loop. Read that before any number below.**

The C++ interpreter is the reference the eval port is measured against, and it is
about to stop existing. This file is the record that replaces it: every number a
later gate needs, taken from binaries built at commit **6068083f**, before any
deletion. A gate that compares against this record is comparing against the C++
result. A gate that compares the Rust loop against a build that already contains
the Rust loop is comparing Rust against Rust, which is why this file exists.

How to read it: the record is a snapshot, not a living number. If the language
changes on purpose, a new record is written at a new commit and this one stays.

## Build and environment

- commit `6068083f`, rust `1.83.0` (the pin), `c++` with `-std=c++20`, 1 core.
- C++ binary: `cd linuxBuild && ./configure && make release -j2` -> `build/alif`,
  copied to `build/alif_cpp`.
- Rust-loop binary: `bash rust-port/build.sh`, then
  `rm -f build/alif && USE_RUST_EVAL=1 make release -j2` -> `build/alif`.
- The Rust loop is the default in the release binary; `ALIF_CPP_EVAL=1` selects
  the C++ loop. That fallback is what this record replaces.

## Gate: benchmarks/eval/check.sh

266 programs per phase (6 benchmarks, the whole `tests/` series, `examples/`,
`rust-port/repro/`). All six phases were run to completion:

| phase | configuration | result |
|---|---|---|
| 1 wiring | C++ vs default | 266 identical, 0 differ |
| 2 Rust loop | `ALIF_RUST_LOOP=1` | 266 identical, 0 differ |
| 3 Rust object | `ALIF_RUST_LOOP=1 ALIF_RUST_OBJ=1` | 266 identical, 0 differ |
| 4 every frame | `ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1` | 266 identical, 0 differ |
| 5 object + hook | `ALIF_RUST_LOOP=1 ALIF_RUST_HOOK=1 ALIF_RUST_OBJ=1` | 266 identical, 0 differ |
| 6 assert boundary | `ALIF_RUST_ASSERT=1` | 266 identical, 0 differ |

## Suite, format gate, benchmarks

- `scripts/run-tests.sh`: 250 passed, 0 failed, on both binaries.
- `rust-port/eval/formatcases.sh`: 85/85 against the recorded reference.
- Output checksums (sha256, first 12 hex, stdout+stderr, C++ == Rust loop on all
  eleven): b1 `ec70bb1694dc`, b2 `deefa37ea3e7`, b3 `5d189a3ab9da`,
  b4 `118c73465a43`, b5 `81ca2baac0ed`, b6 `9a271f2a916b`, b7 `1a0e421ae6bb`,
  b8 `81ca2baac0ed`, b9 `c0807848fe5b`, b10 `c0807848fe5b`, b11 `1c7cd8ac9fb2`.

b1_nested, one run each, same box: C++ 792 ms, default (Rust loop) 738 ms,
`ALIF_CPP_EVAL=1` 789 ms, `ALIF_RUST_LOOP=1` 724 ms. Parity, not a speed claim.

## Proof the Rust loop executes bytecode

`ALIF_RUST_TRACE=1 ./alif benchmarks/b1_nested.alif` prints 4,000 `[op]` lines
(codes 29 POP_TOP, 149 RESUME, 81 LOAD_FAST, 16 GET_ITER, 67 FOR_ITER, ...).
This settles the open question in `rust-port/NOTES.md` that said the Rust loop
never executed a benchmark: it does. Use the same trace, with `ALIF_CPP_EVAL=1`
as the control, to prove any later test reaches the handler it claims to cover.

## What is not covered here

23 of the 101 handlers are never executed by the six benchmarks
(`benchmarks/eval/opcodes-used.md` lists them). Their gates need purpose-built
programs; the corpus above cannot stand in for them.
