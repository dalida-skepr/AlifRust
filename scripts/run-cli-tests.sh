#!/bin/sh
# Run the CLI tests: every tests/cli*.sh with a .expected next to it.
#
# Usage:
#   scripts/run-cli-tests.sh <alif binary> [label]
#   scripts/run-cli-tests.sh --record <alif binary>
#
# Each test script prints a transcript (exit code, stdout, stderr, with <eof>
# markers) and the .expected holds the same transcript. The transcripts are
# recorded from the C++ reference build, so a Rust CLI that answers differently
# fails here, on the same bytes.
#
# The paths in a transcript are normalised by tests/cli-lib.sh: the binary is
# <alif>, the repository root is <repo>, and the compiler tag in the version
# line is [compiler], so a transcript is valid for any checkout and any compiler.
#
# Set TRANSCRIPT_DIR to keep the transcripts: the CLI gate diffs the C++
# binary's transcripts against the Rust binary's, byte for byte.
set -u
ORIG="$(pwd)"
cd "$(dirname "$0")/.." || exit 2
ROOT="$(pwd)"

record=0
if [ "${1:-}" = "--record" ]; then
	record=1
	shift
fi

BIN="${1:-}"
LABEL="${2:-cli}"
if [ -z "$BIN" ]; then
	echo "usage: scripts/run-cli-tests.sh [--record] <alif binary> [label]" >&2
	exit 2
fi
case "$BIN" in
	/*) ;;
	*) BIN="$ORIG/$BIN" ;;
esac
if [ ! -x "$BIN" ]; then
	echo "run-cli-tests: no executable at $BIN" >&2
	exit 2
fi

pass=0
fail=0
for t in tests/cli[0-9]*.sh; do
	exp="${t%.sh}.expected"
	got=$(ALIF="$BIN" sh "$t")
	code=$?
	if [ "$code" -ne 0 ]; then
		fail=$((fail + 1))
		echo "FAIL [$LABEL] $t (the test script itself exited $code)"
		continue
	fi
	if [ -n "${TRANSCRIPT_DIR:-}" ]; then
		mkdir -p "$TRANSCRIPT_DIR"
		printf '%s\n' "$got" >"$TRANSCRIPT_DIR/$(basename "$t").out"
	fi
	if [ "$record" = 1 ]; then
		printf '%s\n' "$got" >"$exp"
		echo "RECORDED [$LABEL] $t"
		continue
	fi
	if [ ! -f "$exp" ]; then
		fail=$((fail + 1))
		echo "FAIL [$LABEL] $t (no .expected)"
		continue
	fi
	want=$(cat "$exp")
	if [ "$got" = "$want" ]; then
		pass=$((pass + 1))
		echo "PASS [$LABEL] $t"
	else
		fail=$((fail + 1))
		echo "FAIL [$LABEL] $t"
		printf '%s\n' "$want" >/tmp/cli-test-want.$$
		printf '%s\n' "$got" >/tmp/cli-test-got.$$
		diff -u /tmp/cli-test-want.$$ /tmp/cli-test-got.$$ | head -30
		rm -f /tmp/cli-test-want.$$ /tmp/cli-test-got.$$
	fi
done

if [ "$record" = 1 ]; then
	echo "[$LABEL] recorded: $((pass + fail))"
	exit 0
fi
echo "[$LABEL] passed: $pass  failed: $fail"
[ "$fail" -eq 0 ]
