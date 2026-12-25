#!/bin/sh
# Regenerate the C++ code dumps that the Rust compiler must match.
#
# Run from the repo root after building codedump:
#   ./benchmarks/codegen/make-baseline.sh
#
# The dumps are committed so the gate does not depend on a local build.
set -e
cd "$(dirname "$0")/../.."
OUT=benchmarks/codegen/baseline
DUMP=linuxBuild/build/codedump
[ -x "$DUMP" ] || { echo "build codedump first (see benchmarks/codegen/README.md)" >&2; exit 1; }
mkdir -p "$OUT"
for f in tests/*.alif benchmarks/*.alif examples/*.alif; do
    [ -f "$f" ] || continue
    name=$(echo "$f" | tr '/' '_')
    ( cd linuxBuild/build && "./codedump" "../../$f" > "../../$OUT/$name.dump" 2>/dev/null || true )
    printf '%s %s\n' "$(wc -c < "$OUT/$name.dump")" "$f"
done
