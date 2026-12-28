# lexbench - the lexing benchmark input

The original input, `/workspace/lexbench/lexbench.alif`, lived in one workspace and
is gone; so is the generator that produced it. What survived is its recorded
shape, in `benchmarks/parsebench/README.md`:

- 3,048,803 bytes
- 596,201 tokens
- 2,200 generated blocks
- 48,400 statements
- generator parameters: SEED 20251225, 2,200 blocks

`gen.py` here rebuilds that shape from those parameters. It does not try to land
on the exact byte or token counts - those belonged to a generator nobody can read
any more - and it does not need to: the point of the file is a lexer workload of
the same size and the same statement mix.

## Generating it

    python3 benchmarks/lexbench/gen.py /tmp/lexbench.alif

Output on the day this was written: 1,831,673 bytes, 2,200 blocks, 48,400
statements, 67,374 lines. Half the bytes of the original for the same statement
count, because the original's statements carried longer text; the block and
statement counts, which is what the parser and lexer see as work, are the
recorded ones.

## Measuring

    sh benchmarks/lexbench/run.sh ./alif-rust-lexer ./alif-cpp-lexer

It generates the file, runs each binary five times, and prints mean and best for
each. Both binaries must lex the same file: give it binaries built from the same
tree.

## Warning about the binaries in the repository root

`alif-rust-lexer` and `alif-cpp-lexer` are committed binaries last updated at
`efb28e95` and they are not rebuilt by `linuxBuild/Makefile`, which has no
lexer-binary target - the lexer choice is a compile flag (`USE_RUST_LEXER=1`),
not a separate program. Measured on the generated file they take 0.595 s and
0.593 s (means of five), which says nothing about either lexer: they are stale
artifacts from another tree.

So the 502.7 ms / 17.7 ms figures in `AGENTS.md` cannot be reproduced from what
is committed.

## The measurement, both sides

Input: `python3 benchmarks/lexbench/gen.py` - SEED 20251225, 2,200 blocks, 48,400
statements, 1,831,673 bytes, **463,557 tokens**.

Both sides run through `benchmarks/lexbench/cpplex.cpp`, the same driver, which
calls `_alifTokenizerFromUTF8` and then `alifTokenizer_get` in a loop - the entry
point the interpreter itself calls. The only difference between the two binaries
is the `USE_RUST_LEXER` flag, which replaces `alifTokenizer_get` with the switch
in `rust-port/abiport/lexer_switch.cpp` that forwards to the Rust lexer.

    cd linuxBuild && find build/obj -name '*.o' -delete && make release -j4
    make -C linuxBuild lexbench-cpp
    ./linuxBuild/build/lexbench-cpp /tmp/lexbench.alif 5          # C++ lexer

    cd linuxBuild && find build/obj -name '*.o' -delete
    make release USE_RUST_LEXER=1 -j4
    make -C linuxBuild lexbench-cpp USE_RUST_LEXER=1
    ./linuxBuild/build/lexbench-cpp /tmp/lexbench.alif 5          # Rust lexer

Measured 2026-12-28, same machine, same session:

| lexer | runs (ms) | best | tokens |
| --- | --- | --- | --- |
| C++ (`AlifLexer.cpp`) | 376.4, 368.9, 379.4, 368.2, 372.7 | 368.2 | 463,557 |
| Rust (`rust-port/abiport`) | 137.7, 137.0 (last two of five) | 136.6 | 463,557 |

About 2.7x on best, and that is the honest size of it: the Rust lexer is faster,
not thirty times faster. The identical token count on both sides is what makes
the milliseconds comparable - two harnesses counting the same stream.

## The historical figures, retired

`AGENTS.md` carried "lexbench 596,201 tokens - C++ 502.7 ms against Rust 17.7 ms",
a 28x gap. Two things are wrong with it, and the second is the serious one:

1. The input is gone: `/workspace/lexbench/lexbench.alif` and its generator lived
   in one workspace and no longer exist. The file here is 1.8 MB against its
   3.0 MB, so the two sets of milliseconds describe different work.
2. The 17.7 ms was measured with `rust-port/lexer`'s `alif-lex` binary, which is a
   **standalone lexer crate, not the lexer the interpreter ships**. The shipped
   one is `rust-port/abiport`. So the 28x was never a port comparison: it was the
   C++ interpreter's lexer against a different program. On the same file and the
   same driver, `alif-lex` still reports 11.5 ms - a number that says nothing
   about the binary we ship.

The pair above replaces it.
