#!/bin/bash
# The canonical release build, in one place so CI and a local run execute the
# same commands. Anything measured or shipped comes from this, and a build with
# extra defines is a different binary whose numbers do not belong in the same
# table (see rust-port/NOTES.md, "The one canonical benchmark build").
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
cd "$ROOT"

ALIF_PGO=1 bash rust-port/build.sh
find linuxBuild/build/obj -name "*.o" -delete 2>/dev/null || true
rm -f linuxBuild/build/alif
cd linuxBuild
make release USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 \
             USE_RUST_CLI=1 USE_RUST_USTR=1
