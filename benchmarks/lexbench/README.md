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

## What can be measured today

The Rust lexer alone, built from this tree:

    cd rust-port/lexer && cargo build --release      # produces target/release/alif-lex

On the generated file (1,831,673 bytes, 2,200 blocks, 48,400 statements,
SEED 20251225), five runs, stdout discarded:

    mean 0.105 s, best 0.080 s (warm runs 0.080-0.087 s; the first run 0.198 s
    while the file is cold in page cache)

There is no C++ counterpart to compare it against. Nothing in the tree builds a
C++ tokenizer-only binary: no source references `alifTokenizer` except
`benchmarks/parsebench/parsebench.cpp`, the ABI shim and the lexer switch, and
the Makefile has only the `USE_RUST_LEXER` flag on the whole interpreter.
`parsebench` cannot stand in either - its `main` calls
`alifRustParser_parseFile`, so it does not link against C++ objects at all.

So this file carries one honest number with its provenance, and no ratio. A
ratio needs a C++ driver that does not exist yet.
