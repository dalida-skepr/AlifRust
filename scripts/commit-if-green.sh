#!/bin/sh
# Commit only if the C++ build and the test suite are green.
#
# Usage: scripts/commit-if-green.sh "commit message" <path> [<path> ...]
#
# Builds the C++ interpreter, runs every tests/*.alif against its .expected,
# and only then commits the given paths. A red build or a failing test means
# nothing is committed and the script exits non-zero.
#
# Staged mode, for boxes where build + checks + suite does not fit in one command
# window (background jobs are killed when a call returns, so it cannot be
# backgrounded either). Each stage records its own exit status and the tree it
# ran on; the commit stage refuses unless all three are green and HEAD has not
# moved since:
#
#   scripts/commit-if-green.sh --stage build
#   scripts/commit-if-green.sh --stage checks
#   scripts/commit-if-green.sh --stage tests
#   scripts/commit-if-green.sh --stage commit "message" <path>...
#
# A wrapper people route around protects nothing, so this one has to be usable.
set -e
cd "$(dirname "$0")/.."

STATE=.git/alif-gate-state
stage=""
if [ "${1:-}" = "--stage" ]; then
    stage="${2:-}"
    shift 2 || true
fi

record() { # record <name> <status>
    mkdir -p "$STATE"
    printf '%s %s\n' "$2" "$(git rev-parse HEAD)" > "$STATE/$1"
}

staged_ok() { # staged_ok <name>
    [ -f "$STATE/$1" ] || { echo "stage $1 has not run" >&2; return 1; }
    set -- $(cat "$STATE/$1")
    [ "$1" = "0" ] || { echo "stage $1 recorded failure" >&2; return 1; }
    [ "$2" = "$(git rev-parse HEAD)" ] || { echo "stage $1 ran on $2, HEAD is now $(git rev-parse HEAD)" >&2; return 1; }
    return 0
}

do_build() {
    echo "== build"
    if ! bash scripts/build-release.sh > /tmp/alif-build.log 2>&1; then
        echo "BUILD FAILED - nothing committed"; tail -20 /tmp/alif-build.log; return 1
    fi
    if ! ./rust-port/eval/layoutcheck.sh > /tmp/alif-layout.log 2>&1; then
        echo "LAYOUT CHECK FAILED - nothing committed"; tail -5 /tmp/alif-layout.log; return 1
    fi
    return 0
}

do_checks() {
    echo "== cheap checks"
    if ! bash scripts/check-opcode-coverage.sh > /tmp/alif-cov.log 2>&1; then
        echo "OPCODE COVERAGE FAILED - nothing committed"; tail -10 /tmp/alif-cov.log; return 1
    fi
    if ! bash scripts/check-port-symbols.sh linuxBuild/build/alif rust-port/types/ported.types.txt > /tmp/alif-sym.log 2>&1; then
        echo "PORT SYMBOLS FAILED - nothing committed"; tail -10 /tmp/alif-sym.log; return 1
    fi
    echo "== runtime guard coverage"
    if ! ./scripts/check-runtime-guards.sh > /tmp/alif-guards.log 2>&1; then
        echo "GUARD CHECK FAILED - nothing committed"; cat /tmp/alif-guards.log; return 1
    fi
    tail -1 /tmp/alif-guards.log
    return 0
}

do_tests() {
    echo "== tests"
    if ! ./scripts/run-tests.sh linuxBuild/build/alif; then
        echo "TESTS FAILED - nothing committed"; return 1
    fi
    return 0
}

run_stage() { # run_stage <name> <function>
    if "$2"; then record "$1" 0; else record "$1" 1; return 1; fi
}

case "$stage" in
    "")
        run_stage build do_build || exit 1
        run_stage checks do_checks || exit 1
        run_stage tests do_tests || exit 1
        ;;
    build|checks|tests)
        run_stage "$stage" "do_$stage" || { echo "stage $stage failed - recorded, nothing committed"; exit 1; }
        echo "stage $stage green on $(git rev-parse --short HEAD); run the next stage"
        exit 0
        ;;
    commit)
        for st in build checks tests; do
            staged_ok "$st" || { echo "refusing to commit: $st is not green on this tree"; exit 1; }
        done
        ;;
    *)
        echo "usage: scripts/commit-if-green.sh [--stage build|checks|tests|commit] \"message\" <path>..." >&2
        exit 2
        ;;
esac

msg="$1"
shift || true
if [ -z "$msg" ]; then
    echo "usage: scripts/commit-if-green.sh [--stage ...] \"message\" <path>..." >&2
    exit 2
fi

echo "== commit"
git add "$@"
git commit -m "$msg" "$@"
rm -rf "$STATE"
