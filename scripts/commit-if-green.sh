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

echo "== tests"
if ! ./scripts/run-tests.sh linuxBuild/build/alif cpp; then
    echo "TESTS FAILED - nothing committed"
    exit 1
fi

echo "== commit"
git add "$@"
git commit -m "$msg" "$@"
