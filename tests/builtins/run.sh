#!/bin/bash
# Builtin inventory: one program per builtin, expected output from the reference.
#   ./run.sh <alif-binary>
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
B="${1:?usage: run.sh <alif-binary>}"
pass=0; fail=0
for src in "$HERE"/*.alif; do
	name="$(basename "$src" .alif)"
	got="$("$B" "$src" 2>&1 | sed 's/0x[0-9a-f]*/0xADDR/g')"
	if [ "$got" = "$(cat "$HERE/$name.expected")" ]; then
		pass=$((pass+1))
	else
		printf 'FAIL %s\n' "$name"
		diff <(printf '%s\n' "$got") "$HERE/$name.expected" | sed 's/^/     /'
		fail=$((fail+1))
	fi
done
printf 'builtins: %d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
