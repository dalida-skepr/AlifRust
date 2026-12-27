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
# The toolchain lives under /workspace in the development sandbox; on CI it is on
# PATH already, so only pin it when that tree exists.
if [ -d /workspace/toolchain/rustup ]; then

        export PATH=/workspace/toolchain/cargo/bin:$PATH
        export RUSTUP_HOME=/workspace/toolchain/rustup
        export CARGO_HOME=/workspace/toolchain/cargo
fi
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
# فحص النص التفاضلي: يبني مسار ++C ومسار رست ويقارن ناتج برامج النص بايتًا ببايت.
if ! ./rust-port/eval/ustrcheck.sh > /tmp/alif-ustr.log 2>&1; then
    echo "USTR CHECK FAILED - nothing committed"
    tail -10 /tmp/alif-ustr.log
    exit 1
fi
# محرّك التنسيق: كل حالة تُنسَّق بمحرّك ++C وبمحرّك رست وتُقارن في نفس التشغيل.
if ! ./rust-port/eval/formatcases.sh > /tmp/alif-format.log 2>&1; then
    echo "FORMAT CHECK FAILED - nothing committed"
    tail -10 /tmp/alif-format.log
    exit 1
fi

echo "== tests"
if ! ./scripts/run-tests.sh linuxBuild/build/alif cpp; then
    echo "TESTS FAILED - nothing committed"
    exit 1
fi

echo "== commit"
git add "$@"
git commit -m "$msg" "$@"
