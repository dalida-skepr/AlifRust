#!/bin/bash
# Which opcodes a program actually executes in the Rust loop.
#
# A slice gate has to prove the test reaches the handler it claims to cover: the
# fastsearch lane learned that the hard way when a "handoff" test never reached
# the handoff. This prints the opcode histogram the Rust loop itself counted, and
# fails unless the program's output matches the reference binary byte for byte -
# a handler that runs but answers differently is not evidence of anything.
#
#   rust-port/eval/tools/opcodes-reached.sh <program.alif> [<opcode-id> ...]
#
# Binaries: ALIF_REF_BIN (default linuxBuild/build/alif-reference) and
# ALIF_EVAL_BIN (default linuxBuild/build/alif_eval).
#
# The default EVAL binary is alif_eval because the loop counter only exists in the
# Rust loop build. A plain `make release` leaves USE_RUST_EVAL unset and produces
# the C++ loop (no [opcount] output at all), so counting against build/alif silently
# reports every opcode as unreached.
#
# With no ids it prints every opcode the program executed. With ids it prints
# "reached" or "MISSED" per id and exits 1 if any was missed.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
CPP="${ALIF_REF_BIN:-$ROOT/linuxBuild/build/alif-reference}"
EVAL="${ALIF_EVAL_BIN:-$ROOT/linuxBuild/build/alif_eval}"
prog="${1:-}"
[ -n "$prog" ] || { echo "usage: $0 <program.alif> [opcode-id ...]" >&2; exit 2; }
[ -f "$prog" ] || { echo "no such program: $prog" >&2; exit 2; }
for b in "$CPP" "$EVAL"; do
    [ -x "$b" ] || { echo "missing $b: set ALIF_REF_BIN / ALIF_EVAL_BIN" >&2; exit 2; }
done
shift || true

dir="$(cd "$(dirname "$prog")" && pwd)"
base="$(basename "$prog")"

cppOut="$( cd "$dir" && timeout 120 "$CPP" "$base" 2>&1 </dev/null; echo "rc=$?" )"

# The counter writes to stderr, and so does the language's own traceback. Capturing
# stderr straight into the counter file swallowed every error message the program
# printed and made error cases look like a difference between the two builds, so the
# two streams are split by content instead of by file descriptor.
( cd "$dir" && ALIF_RUST_COUNT=1 ALIF_RUST_COUNT_ALL=1 timeout 120 "$EVAL" "$base" </dev/null > /tmp/opall.txt 2>&1 )
runRc=$?
grep '^\[opcount\]' /tmp/opall.txt > /tmp/opcount.err 2>/dev/null
grep -v '^\[opcount\]' /tmp/opall.txt > /tmp/opout.txt 2>/dev/null
runOut="$(cat /tmp/opout.txt; echo "rc=$runRc")"

if [ "$cppOut" != "$runOut" ]; then
    echo "FAIL: output differs from the reference binary on $prog"
    diff <(printf '%s\n' "$cppOut") <(printf '%s\n' "$runOut") | head -20
    exit 1
fi

if [ "$#" -eq 0 ]; then
    awk '/^\[opcount\] [0-9]/ {c[$2]+=$3} END{for (i in c) print i, c[i]}' /tmp/opcount.err | sort -n
    exit 0
fi

missed=0
for id in "$@"; do
    n=$(awk -v id="$id" '/^\[opcount\] [0-9]/ && $2 == id {c+=$3} END{print c+0}' /tmp/opcount.err)
    if [ "${n:-0}" -gt 0 ]; then
        printf 'reached  %-4s %s\n' "$id" "$n"
    else
        printf 'MISSED   %-4s\n' "$id"
        missed=$((missed+1))
    fi
done
[ "$missed" -eq 0 ] || { echo "FAIL: $missed opcode(s) not reached by $prog"; exit 1; }
echo "all requested opcodes reached"
