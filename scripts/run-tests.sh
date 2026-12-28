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
known=0
# tests/ and examples/ both: a program a user runs is a program the gate runs.
for t in tests/*.alif examples/*.alif; do
    exp="${t%.alif}.expected"
    if [ ! -f "$exp" ]; then
        skip=$((skip + 1))
        continue
    fi
    # The exit code matters: a crash produces no output, so comparing stdout
    # alone counted a segfault as a pass (seven tests were doing exactly that).
    # Ordinary non-zero exits are still judged by their output, because a test
    # that raises on purpose exits 1 with a traceback in its .expected.
    outFile=$(mktemp)
    # ملف .env بجانب الاختبار يضبط بيئته صراحةً: سطر NAME=value لكل متغيّر،
    # بلا مسافات. اختبار يقرأ اللغة أو البيئة لا يرث بيئة الصندوق.
    envFile="${t%.alif}.env"
    if [ -f "$envFile" ]; then
        env $(cat "$envFile") "$BIN" "$t" > "$outFile" 2>&1
    else
        "$BIN" "$t" > "$outFile" 2>&1
    fi
    rc=$?
    got="$(norm < "$outFile")"
    rm -f "$outFile"
    if [ "$rc" -ge 128 ]; then
        if grep -qx "$t" scripts/known_crashes.txt 2>/dev/null; then
            known=$((known + 1))
            echo "KNOWN-CRASH [$LABEL] $t (rc=$rc)"
            continue
        fi
        fail=$((fail + 1))
        echo "FAIL [$LABEL] $t crashed with rc=$rc"
        continue
    fi
    # رمز الخروج المتوقّع: ملف .exit بجانب الاختبار، وإلا لا مقارنة.
    expExit="${t%.alif}.exit"
    if [ -f "$expExit" ]; then
        wantExit=$(cat "$expExit")
        if [ "$rc" != "$wantExit" ]; then
            fail=$((fail + 1))
            echo "FAIL [$LABEL] $t (exit $rc, want $wantExit)"
            continue
        fi
    fi
    want="$(norm < "$exp")"
    ok=1
    [ "$got" = "$want" ] || ok=0
    if [ "$ok" = "1" ]; then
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
if [ "$known" -gt 0 ]; then
    echo "[$LABEL] KNOWN CRASHES: $known - see scripts/known_crashes.txt; this number can only go down"
fi
[ "$fail" -eq 0 ]
[ "$fail" -eq 0 ]
