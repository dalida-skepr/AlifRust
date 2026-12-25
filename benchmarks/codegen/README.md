# codedump and codebench - the codegen stage's gates

## codedump
Compiles a .alif file and prints the generated code in a normalized text form:
the code object's name, flags, argument counts, stack size, first line, locals/cells/frees,
the consts and names tables (as repr, so strings keep their quotes), the locals-plus names,
the bytecode as raw 16-bit code units two per line, and the exception table bytes.
No addresses and no pointer values appear anywhere, so two runs diff cleanly.

Build it like the tree dump (links the interpreter's objects):

    cd /workspace/alif
    INC="-I source/Alif -I source/AlifCore/Include/Core -I source/AlifCore/Include/Main \
         -I source/AlifCore/Include/Main/Atomics -I source/AlifCore/Include/Main/mimalloc \
         -I source/AlifCore/Include/Main/StringLib -I source/AlifCore/Include/Main/FrozenModules \
         -I source/AlifCore/Objects/clinic -I source/Modules/_io -I source/Modules/_io/clinic"
    g++ -std=c++20 -O1 $INC benchmarks/codegen/codedump.cpp \
        $(find linuxBuild/build/obj -name '*.o' ! -name 'alif.o' ! -path '*FreezeModule*' ! -name 'GetPathFreeze.o') \
        -o linuxBuild/build/codedump

Run it from `linuxBuild/build` (the runtime looks for its platform library there):

    cd linuxBuild/build && ./codedump /workspace/alif/tests/t5_equality.alif

The gate: the C++ compiler and the Rust compiler must print identical output for every test file.

## codebench
Parse plus compile with no execution, measured on the same file as the other benchmarks:

    cd linuxBuild/build && ./codebench --compile /workspace/lexbench/lexbench.alif 5

`--rust` runs the Rust parser in front of the C++ compiler; once the compiler itself is ported, the
same flag will select the Rust compiler too. The printed checksum covers the statement tree plus the
top-level code object's stack size and frame size, so a run that compiled something different shows a
different number.

First measurement, lexbench.alif (3,048,803 bytes, 48,400 statements), 3 runs, best:
C++ parse+compile 698.1 ms, Rust parser + C++ compiler 757.7 ms, same checksum.
That is the baseline the codegen port starts from.

## Baseline and the comparison script

`make-baseline.sh` writes the C++ dumps for every test, benchmark and example into
`baseline/`; they are committed so the gate does not depend on a local build. The dumps are
deterministic (two runs are byte-identical) and carry no addresses.

`check.sh <dump-binary>` compares that binary's output against the baseline for every file:

    ./benchmarks/codegen/check.sh linuxBuild/build/codedump          # C++ against itself: 20 files, 0 differ
    ./benchmarks/codegen/check.sh linuxBuild/build/codedump_rust     # the Rust compiler against the C++ baseline
