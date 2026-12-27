#!/bin/sh
# Fails when the opcode set the compiler emits drifts from the pinned map, or when
# an opcode the compiler emits has no arm in the Rust loop.
#
# Measured from the compiler's own output (ALIF_OPCODE_DUMP), not from the TARGET
# blocks in the C++ switch: an opcode can be handled inside another handler's block
# and never appear as a TARGET of its own (CALL_INTRINSIC_2 is one), so a TARGET
# comparison reports "no gaps" while a program dies on the port.
#
# Run from the repo root after ./configure:
#   scripts/check-opcode-emission.sh
# It patches two source files, builds a measuring binary, then restores them.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

cleanup() {
    python3 scripts/opcode_instrument.py --revert >/dev/null 2>&1 || true
    rm -f linuxBuild/build/alif-cpp-count
}
trap cleanup EXIT INT TERM

python3 scripts/opcode_instrument.py --apply
(
    cd linuxBuild
    rm -f build/obj/Alif/alif.o \
          build/obj/AlifCore/Objects/AlifParser.o \
          build/obj/AlifCore/Objects/AlifEval.o \
          build/obj/AlifCore/Objects/CodeObject.o build/alif
    make release -j2 >/dev/null
)
cp linuxBuild/build/alif linuxBuild/build/alif-cpp-count

python3 scripts/opcode_coverage.py \
    --bin linuxBuild/build/alif-cpp-count \
    --out /tmp/opcode-coverage-ci.md \
    --set corpus --set examples \
    --check-baseline benchmarks/eval/opcode-emission.txt
