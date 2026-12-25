#!/bin/sh
# Compare a code-dump binary against the committed C++ baseline.
#
#   ./benchmarks/codegen/check.sh linuxBuild/build/codedump_rust
#
# Prints one line per file and exits non-zero if anything differs.
set -u
cd "$(dirname "$0")/../.."
DUMP="$1"
BASE=benchmarks/codegen/baseline
[ -x "$DUMP" ] || { echo "usage: $0 <codedump binary>" >&2; exit 2; }
fail=0; n=0
for ref in "$BASE"/*.dump; do
    name=$(basename "$ref" .dump)
    src=$(echo "$name" | sed 's|^\([a-z]*\)_|\1/|')
    [ -f "$src" ] || { echo "SKIP $src (gone)"; continue; }
    n=$((n + 1))
    got=$(mktemp)
    ( cd "$(dirname "$DUMP")" && "./$(basename "$DUMP")" "../../$src" > "$got" 2>/dev/null ) || true
    if diff -q "$ref" "$got" > /dev/null; then
        echo "same  $src"
    else
        echo "DIFF  $src"
        diff "$ref" "$got" | head -6
        fail=$((fail + 1))
    fi
    rm -f "$got"
done
echo "compared $n files, $fail differ"
[ "$fail" -eq 0 ]
