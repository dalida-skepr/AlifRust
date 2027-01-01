#!/bin/bash
# Witnesses where the C++ reference crashes and this build does not.
#
#   ./run.sh <alif-binary> [reference-binary]
#
# Without a reference binary, this checks that our build produces the expected
# output. With one, it also asserts that the reference dies with SIGSEGV (139),
# which is the whole point of the set: a program in here that the reference
# starts passing is no longer evidence and should be moved to the ordinary corpus.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OURS="${1:?usage: run.sh <alif-binary> [reference-binary]}"
REF="${2:-}"

pass=0; fail=0; crashed=0; alive=0

for src in "$HERE"/*.alif; do
	name="$(basename "$src" .alif)"
	exp="$HERE/$name.expected"

	got="$("$OURS" "$src" 2>&1)"; rc=$?
	if [ "$rc" -ne 0 ]; then
		printf 'FAIL %-32s exit %s, expected 0\n' "$name" "$rc"
		fail=$((fail + 1))
	elif [ "$got" != "$(cat "$exp")" ]; then
		printf 'FAIL %-32s output differs\n' "$name"
		diff <(printf '%s\n' "$got") "$exp" | sed 's/^/     /'
		fail=$((fail + 1))
	else
		printf 'ok   %-32s output matches\n' "$name"
		pass=$((pass + 1))
	fi

	if [ -n "$REF" ]; then
		# the subshell keeps bash from printing "Segmentation fault" for each one
		# a nested shell reports the SIGSEGV itself, so its stderr can be dropped
		bash -c '"$1" "$2" >/dev/null 2>&1' _ "$REF" "$src" 2>/dev/null
		rrc=$?
		if [ "$rrc" -eq 139 ]; then
			printf 'ok   %-32s reference SIGSEGV (139)\n' "$name"
			crashed=$((crashed + 1))
		else
			printf 'FAIL %-32s reference exited %s, expected 139 -- no longer a witness\n' "$name" "$rrc"
			alive=$((alive + 1))
		fi
	fi
done

printf '\nours: %d passed, %d failed\n' "$pass" "$fail"
if [ -n "$REF" ]; then
	printf 'reference: %d crashed as expected, %d no longer crash\n' "$crashed" "$alive"
fi

[ "$fail" -eq 0 ] && [ "$alive" -eq 0 ]
