#!/usr/bin/env bash
# link-only.sh - build build/alif by running the Makefile's own recipe steps,
# one phase at a time.
#
# WHY THIS EXISTS
#   A single `make build/alif` call does not finish inside a ~115 s tool window
#   on a loaded box, and a killed call leaves a half-written object behind
#   (`objcopy: build/AlifLexer_rustlex.o: file format not recognized`).
#   Measured on 2026-12-31 on a loaded box: preparation + symbol renaming 47 s,
#   rebuild of the guarded objects 23 s, the final link 0.9 s. The link was never
#   the problem. The dry run this script starts with costs ~26 s on its own, so a
#   single phase is ~30 s at minimum before any of the work above; on a quiet box
#   the link phase finished in seconds. Treat these as a floor under load, not as
#   fixed numbers.
#
# WHERE THE COMMANDS COME FROM
#   They are not written here by hand. The script asks `make -n` for the dry run
#   of the real recipe and executes the printed commands verbatim, in three
#   phases. If the Makefile changes, this script follows it.
#
# THE TWO EDITS APPLIED TO THE PRINTED TEXT, AND WHY
#   1. `make -n` prints the recipe's line continuation as a literal `\` before
#      `-o build/alif`. Executed as-is, the backslash escapes the space and ld
#      receives a mangled argument, so it is removed.
#   2. The old output file is deleted before the link. make removes it on a
#      failed link anyway; doing it up front keeps a stale binary from being
#      mistaken for a fresh one, which is exactly how a sabotaged binary once
#      stayed on disk and produced a meaningless "no change" measurement.
#
# USAGE
#   scripts/link-only.sh            # all three phases, in order
#   scripts/link-only.sh prep       # phase 1 only
#   scripts/link-only.sh runtime    # phase 2 only
#   scripts/link-only.sh link       # phase 3 only
#   scripts/link-only.sh all        # same as no argument
#
# NOTE ON -o frozen
#   `-o frozen` skips the frozen-library target. That target regenerates headers
#   from library/**/*.alif with build/freezemodule; it does not build C++. It is
#   safe to skip when no file under library/ changed since the headers in
#   FROZEN_DIR were generated. Verify that before quoting any number built here.

set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BUILD_DIR="$HERE/../linuxBuild"
PHASE="${1:-all}"

DEFINES=(
  USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1
  USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_TYPES=1 USE_RUST_MODULES=1
)

cd "$BUILD_DIR" || exit 1

RECIPE="$(mktemp)"
trap 'rm -f "$RECIPE"' EXIT

# DEPS= is empty on purpose: header dependency tracking is off for these runs.
# Every number produced through this script must be reported as such.
make -n build/alif -o frozen DEPS= "${DEFINES[@]}" < /dev/null > "$RECIPE" || exit 1

# Join the continuation line make printed after a literal backslash, drop the
# backslash-space pair, and drop the echo lines (they carry no work).
COMMANDS="$(awk '
  /^[ \t]/ { prev = prev $0; next }
  { if (prev != "") print prev; prev = $0 }
  END { if (prev != "") print prev }
' "$RECIPE" | sed 's/\\ -o/ -o/' | grep -v '^echo ' )"

run_phase() {
  local want="$1" cmd
  while IFS= read -r cmd; do
    case "$want" in
      prep)
        case "$cmd" in
          "rm -f "*) continue ;;
          "set -e;"*) continue ;;
          *"-o build/alif "*) continue ;;
        esac
        ;;
      runtime)
        case "$cmd" in
          "rm -f "*|"set -e;"*) ;;
          *) continue ;;
        esac
        ;;
      link)
        case "$cmd" in
          *"-o build/alif "*) ;;
          *) continue ;;
        esac
        ;;
    esac
    echo "+ ${cmd:0:100}..."
    eval "$cmd" || { echo "phase $want failed" >&2; return 1; }
  done <<< "$COMMANDS"
}

status=0
case "$PHASE" in
  prep|all)    run_phase prep    || status=1 ;;
esac
if [ "$status" -eq 0 ]; then
  case "$PHASE" in
    runtime|all) run_phase runtime || status=1 ;;
  esac
fi
if [ "$status" -eq 0 ]; then
  case "$PHASE" in
    link|all)
      rm -f build/alif
      run_phase link || status=1
      ;;
  esac
fi

if [ "$status" -eq 0 ] && [ -f build/alif ]; then
  echo "linked: build/alif sha256 $(sha256sum build/alif | cut -c1-16)"
fi

# Printed on every run, pass or fail, so that no number leaves this script
# without its caveat attached. Header dependency tracking is off in these
# builds; stale C++ objects can survive an incremental rebuild and quietly
# invalidate a measurement.
echo "NOTE: DEPS= empty - this is an incremental build; stale objects can survive"

exit "$status"
