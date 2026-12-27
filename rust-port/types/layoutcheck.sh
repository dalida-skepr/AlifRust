#!/bin/bash
# Build and run the layout check: every offset and flag in src/layout.rs must
# equal the C++ compiler's. The bridge symbols need stubs here because this check
# links the crate on its own, without the interpreter; none of them is called.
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
( cd "$HERE" && cargo build --release )
STUB=$(mktemp --suffix=.cpp)
{
  grep -rhoE 'fn alifRustTypes_[A-Za-z0-9_]+' "$HERE/src" | sed 's/^fn //' | sort -u | \
    grep -v '^alifRustTypes_layout$' | sed 's/.*/extern "C" void &() {}/'
} > "$STUB"
${CXX:-c++} -std=c++20 -O2 -w $INC "$HERE/layoutcheck.cpp" "$STUB" -o /tmp/layoutcheck_types \
  -Wl,--allow-multiple-definition -Wl,--start-group "$HERE/target/release/libalif_types.a" -Wl,--end-group
rm -f "$STUB"
/tmp/layoutcheck_types
