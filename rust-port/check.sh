#!/bin/bash
# Rebuild both ported crates and print the two numbers that matter.
#   compiler errors : must go DOWN or stay flat
#   parser          : must print COMPILES
# Usage: ./check.sh [--no-gen]
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
# The toolchain lives under /workspace in the development sandbox; on CI it is on
# PATH already, so only pin it when that tree exists.
if [ -d /workspace/toolchain/rustup ]; then

    export PATH=/workspace/toolchain/cargo/bin:$PATH RUSTUP_HOME=/workspace/toolchain/rustup CARGO_HOME=/workspace/toolchain/cargo
fi
cd "$HERE/compiler" || exit 1
if [ "${1:-}" != "--no-gen" ]; then
  if ! python3 tools/gen_extra.py > /tmp/gen_extra.log 2>&1; then
    echo "GENERATION FAILED (gen_extra.py) - the count below would be stale"
    tail -5 /tmp/gen_extra.log
    exit 1
  fi
  if ! python3 tools/gen_all.py --crate > /tmp/gen_all.log 2>&1; then
    echo "GENERATION FAILED (gen_all.py) - the count below would be stale"
    tail -5 /tmp/gen_all.log
    exit 1
  fi
fi
lines=$(wc -l < src/rules.rs)
if [ "$lines" -lt 800 ]; then
  echo "GENERATION BROKEN: rules.rs is only $lines lines (expected ~1000)"
  echo "compiler errors: SKIPPED (a tiny rules.rs makes the count meaningless)"
  exit 1
fi
n=$(cargo build --release 2>&1 | grep -c "^error")
echo "compiler errors: $n"
cd "$HERE/parser/tools" || exit 1
out=$(python3 gen_all.py 2>&1 | tail -3)
echo "$out" | grep -q COMPILES && echo "parser: COMPILES" || { echo "parser: BROKEN"; echo "$out"; }
