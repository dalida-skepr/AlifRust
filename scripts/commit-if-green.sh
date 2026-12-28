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
# The build is the canonical one, in one script: a gate with its own private flag
# set is how "the build" stops meaning one thing (this line ran a bare
# `make release`, which stopped being a valid build when the strings crate became
# part of the default link).
if ! bash scripts/build-release.sh > /tmp/alif-build.log 2>&1; then
    echo "BUILD FAILED - nothing committed"
    tail -20 /tmp/alif-build.log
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
if ! ./scripts/run-tests.sh linuxBuild/build/alif; then
    echo "TESTS FAILED - nothing committed"
    exit 1
fi

echo "== commit"
git add "$@"
git commit -m "$msg" "$@"
