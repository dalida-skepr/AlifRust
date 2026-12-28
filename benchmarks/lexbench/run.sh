#!/bin/sh
# Measure lexing on a file generated from the recorded lexbench shape.
#
#   sh benchmarks/lexbench/run.sh ./alif-rust-lexer ./alif-cpp-lexer
#
# Both binaries must be built from the same tree: the point is to compare two
# lexers on identical input, not to compare two checkouts.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
OUT=${LEXBENCH_FILE:-/tmp/lexbench.alif}
REPS=${REPS:-5}

python3 "$HERE/gen.py" "$OUT"

for binary in "$@"; do
    if [ ! -x "$binary" ]; then
        echo "not executable: $binary" >&2
        exit 2
    fi
    i=0
    total=0
    best=""
    while [ "$i" -lt "$REPS" ]; do
        start=$(python3 -c 'import time; print(int(time.time()*1000))')
        "$binary" "$OUT" >/dev/null 2>&1 || { echo "$binary failed on $OUT" >&2; exit 1; }
        end=$(python3 -c 'import time; print(int(time.time()*1000))')
        ms=$((end - start))
        echo "  $binary run $((i + 1)): ${ms} ms"
        total=$((total + ms))
        if [ -z "$best" ] || [ "$ms" -lt "$best" ]; then best=$ms; fi
        i=$((i + 1))
    done
    echo "$binary: mean $((total / REPS)) ms, best $best ms over $REPS runs on $OUT"
done
