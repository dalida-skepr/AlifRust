#!/bin/bash
# Build what linuxBuild needs for the Rust paths:
#   USE_RUST_LEXER=1  -> abiport/shim.o + abiport/target/release/libalif_lexer_abi.a
#   USE_RUST_PARSER=1 -> parser/bridges.o  + parser/target/release/libalif_parser.a
# Paths are relative to this file, so the tree builds anywhere it is checked out.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
SRC="$ROOT/source"
INC="-I $SRC/Alif
 -I $SRC/AlifCore/Include/Core
 -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics
 -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib
 -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic
 -I $SRC/Modules/_io
 -I $SRC/Modules/_io/clinic"
CXX="${CXX:-c++}"

echo "== bridges (C++ side)"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/abiport/shim.cpp"   -o "$HERE/abiport/shim.o"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/parser/bridges.cpp" -o "$HERE/parser/bridges.o"

echo "== cargo: lexer"
( cd "$HERE/abiport" && cargo build --release )
echo "== cargo: parser"
( cd "$HERE/parser" && cargo build --release )
echo "== bridges (compiler)"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/compiler/bridges.cpp"           -o "$HERE/compiler/bridges.o"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/compiler/bridges_extra.cpp"     -o "$HERE/compiler/bridges_extra.o"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/compiler/bridges_extra_gen.cpp" -o "$HERE/compiler/bridges_extra_gen.o"
echo "== cargo: compiler"
( cd "$HERE/compiler" && cargo build --release )
echo "== bridges (eval)"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/eval/bridges.cpp" -o "$HERE/eval/bridges.o"
# The switch object owns the original symbol name; linuxBuild links it when
# USE_RUST_EVAL=1, so it has to exist before that build runs.
$CXX -std=c++20 -O2 -w $INC -c "$HERE/eval/eval_switch.cpp" -o "$HERE/eval/eval_switch.o"
echo "== cargo: eval"
( cd "$HERE/eval" && cargo build --release )
echo "== bridges (cli)"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/cli/bridges.cpp" -o "$HERE/cli/bridges.o"
echo "== cargo: cli"
( cd "$HERE/cli" && cargo build --release )
echo "== done"
