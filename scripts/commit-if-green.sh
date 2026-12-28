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
# The differential harnesses (ustrcheck.sh, formatcases.sh) rebuild the tree and
# run past any sane local budget, so they live in CI, where a red build is the
# backstop. A gate people route around protects nothing; this one has to fit in a
# single command a person runs on every commit.
echo "== cheap checks"
if ! bash scripts/check-opcode-coverage.sh > /tmp/alif-cov.log 2>&1; then
    echo "OPCODE COVERAGE FAILED - nothing committed"
    tail -10 /tmp/alif-cov.log
    exit 1
fi
if ! bash scripts/check-port-symbols.sh linuxBuild/build/alif rust-port/types/ported.txt > /tmp/alif-sym.log 2>&1; then
    echo "PORT SYMBOLS FAILED - nothing committed"
    tail -10 /tmp/alif-sym.log
    exit 1
fi

echo "== runtime guard coverage"
if ! ./scripts/check-runtime-guards.sh > /tmp/alif-guards.log 2>&1; then
    echo "GUARD CHECK FAILED - nothing committed"
    cat /tmp/alif-guards.log
    exit 1
fi
tail -1 /tmp/alif-guards.log

echo "== tests"
if ! ./scripts/run-tests.sh linuxBuild/build/alif; then
    echo "TESTS FAILED - nothing committed"
    exit 1
fi

echo "== commit"
git add "$@"
git commit -m "$msg" "$@"
