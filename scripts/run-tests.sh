#!/bin/sh
# Run every tests/*.alif that has a .expected file and compare the output.
#
# Usage: scripts/run-tests.sh <path-to-alif-binary> [label]
#
# Output paths differ per checkout, so both sides are normalised: any occurrence
# of the repository root becomes <repo>. Exit status is non-zero on any mismatch.
set -u
ORIG="$(pwd)"
cd "$(dirname "$0")/.." || exit 2
ROOT="$(pwd)"
BIN="${1:-}"
LABEL="${2:-alif}"
if [ -z "$BIN" ]; then
    echo "usage: scripts/run-tests.sh <alif binary> [label]" >&2
    exit 2
fi
# The binary path is relative to the caller's directory, not to the repo root.
case "$BIN" in
    /*) ;;
    *) BIN="$ORIG/$BIN" ;;
esac
if [ ! -x "$BIN" ]; then
    echo "run-tests: no executable at $BIN" >&2
    exit 2
fi
BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"

norm() { sed "s|$ROOT|<repo>|g"; }

pass=0
fail=0
skip=0
# tests/ and examples/ both: a program a user runs is a program the gate runs.
for t in tests/*.alif examples/*.alif; do
    exp="${t%.alif}.expected"
    if [ ! -f "$exp" ]; then
        skip=$((skip + 1))
        continue
    fi
    got="$("$BIN" "$t" 2>&1 | norm)"
    want="$(norm < "$exp")"
    if [ "$got" = "$want" ]; then
        pass=$((pass + 1))
        echo "PASS [$LABEL] $t"
    else
        fail=$((fail + 1))
        echo "FAIL [$LABEL] $t"
        printf '%s\n' "$got" > /tmp/alif-test-got.$$ 
        printf '%s\n' "$want" > /tmp/alif-test-want.$$
        diff -u /tmp/alif-test-want.$$ /tmp/alif-test-got.$$ | head -20
        rm -f /tmp/alif-test-got.$$ /tmp/alif-test-want.$$
    fi
done
echo "[$LABEL] passed: $pass  failed: $fail  skipped (no .expected): $skip"
[ "$fail" -eq 0 ]
