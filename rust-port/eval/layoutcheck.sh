#!/bin/bash
# Build and run the layout check: every number in src/frame.rs must equal the
# C++ compiler's. The passthrough symbol needs a stub here because this check
# links the crate on its own, without the interpreter.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
SRC="$HERE/../../source"
INC="-I $SRC/Alif -I $SRC/AlifCore/Include/Core -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic -I $SRC/Modules/_io -I $SRC/Modules/_io/clinic"
# The toolchain lives under /workspace in the development sandbox; on CI it is on
# PATH already, so only pin it when that tree exists.
if [ -d /workspace/toolchain/rustup ]; then

    export PATH=/workspace/toolchain/cargo/bin:$PATH RUSTUP_HOME=/workspace/toolchain/rustup CARGO_HOME=/workspace/toolchain/cargo
fi
# The generated header is rebuilt from the recorded dump before the check runs, so
# the assertions in it are the dump's, not a stale copy of it.
ROOT="$HERE/../.."
python3 "$ROOT/scripts/gen-layout-header.py" --linux "$ROOT/layout_dumps/linux.txt" \
  --out "$HERE/layout_generated.h"
( cd "$HERE" && cargo build --release )
STUB=$(mktemp --suffix=.cpp)
# Every bridge symbol the crate references needs a stub here: this check links the
# crate on its own, without the interpreter. None of them is ever called.
{
  printf 'extern "C" void* alifEval_evalFrameDefault_cpp(void*, void*, int) { return nullptr; }\n'
  # Every alifRustC_* bridge the crate references - eval and ustr alike. Stubbing
  # them all is what keeps this check free of the interpreter: linking
  # ustr_bridges.o instead would drag the whole C++ runtime in and fail on
  # alifErr_setString.
  grep -rhoE 'fn alifRustC_[A-Za-z0-9_]+' "$HERE/src" | sed 's/^fn //' | sort -u | \
    sed 's/.*/extern "C" void &() {}/'
} > "$STUB"
${CXX:-c++} -std=c++20 -O2 -w $INC "$HERE/layoutcheck.cpp" "$STUB" -o /tmp/layoutcheck_eval \
  -Wl,--allow-multiple-definition -Wl,--start-group "$HERE/target/release/libalif_eval.a" -Wl,--end-group
rm -f "$STUB"
/tmp/layoutcheck_eval
