#!/bin/sh
# Commit only if the C++ build and the test suite are green.
#
# Usage: scripts/commit-if-green.sh "commit message" <path> [<path> ...]
#
# Builds the C++ interpreter, runs every tests/*.alif against its .expected,
# and only then commits the given paths. A red build or a failing test means
# nothing is committed and the script exits non-zero.
set -e
cd "$(dirname "$0")/.."

msg="$1"
shift || true
if [ -z "$msg" ]; then
    echo "usage: scripts/commit-if-green.sh \"message\" <path>..." >&2
    exit 2
fi

echo "== build"
if ! ( cd linuxBuild && make release -j4 > /tmp/alif-build.log 2>&1 ); then
    echo "BUILD FAILED - nothing committed"
    tail -20 /tmp/alif-build.log
    exit 1
fi

echo "== rust crates"
# The Rust crates are part of the build too: a C++ green build with a crate that
# does not compile still ships a red CI run. This is the hole that let three
# commits through on 26 Dec with build.sh failing on eval/bridges.cpp.
# A fresh box may have the toolchain somewhere else, or on PATH already. Only
# point at the workspace copy when it is actually there, so this guard cannot
# fail for a reason that has nothing to do with the code.
if [ -x /workspace/toolchain/cargo/bin/cargo ]; then
    export PATH=/workspace/toolchain/cargo/bin:$PATH
    export RUSTUP_HOME=/workspace/toolchain/rustup
    export CARGO_HOME=/workspace/toolchain/cargo
elif ! command -v cargo >/dev/null 2>&1; then
    echo "NO RUST TOOLCHAIN - install the pinned 1.83.0 toolchain or put cargo on PATH"
    exit 1
fi
if ! ./rust-port/build.sh > /tmp/alif-rust-build.log 2>&1; then
    echo "RUST BUILD FAILED - nothing committed"
    grep -E "error" /tmp/alif-rust-build.log | head -20
    exit 1
fi
if ! ./rust-port/eval/layoutcheck.sh > /tmp/alif-layout.log 2>&1; then
    echo "LAYOUT CHECK FAILED - nothing committed"
    tail -5 /tmp/alif-layout.log
    exit 1
fi

echo "== tests (C++ paths)"
if ! ./scripts/run-tests.sh linuxBuild/build/alif cpp; then
    echo "TESTS FAILED - nothing committed"
    exit 1
fi

# The switches are make variables, not configure options: `./configure USE_...=1`
# is silently ignored and builds the default tree. That mistake made a whole
# session's "flag on" evidence an off build compared with an off build, so the
# gate builds and tests the switched tree itself, and checks the Rust symbols
# are really in the binary rather than trusting the label on the build.
echo "== tests (USE_RUST_MODULES=1 USE_RUST_RUNTIME=1)"
if ! ( cd linuxBuild && rm -f build/alif && make USE_RUST_MODULES=1 USE_RUST_RUNTIME=1 release -j4 > /tmp/alif-build-rust.log 2>&1 ); then
    echo "RUST BUILD FAILED - nothing committed"
    tail -20 /tmp/alif-build-rust.log
    exit 1
fi
for sym in alifRustRuntime_initialize alifRustStatus_ok alifRustWStringList_clear; do
    if ! nm linuxBuild/build/alif | grep -q " $sym$"; then
        echo "SWITCHED BUILD IS MISSING $sym - nothing committed"
        exit 1
    fi
done
if ! ./scripts/run-tests.sh linuxBuild/build/alif rust; then
    echo "RUST TESTS FAILED - nothing committed"
    exit 1
fi

echo "== config fields (C++ path vs Rust path)"
if ! ./scripts/check-config.sh > /tmp/alif-config-check.log 2>&1; then
    echo "CONFIG CHECK FAILED - nothing committed"
    tail -12 /tmp/alif-config-check.log
    exit 1
fi
head -1 /tmp/alif-config-check.log

echo "== restore default build"
( cd linuxBuild && rm -f build/alif && make release -j4 > /tmp/alif-build-restore.log 2>&1 ) || true

echo "== commit"
git add "$@"
git commit -m "$msg" "$@"
