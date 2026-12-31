#!/bin/bash
# حارس: نداء داخلي في كائن ++C بيروح لجسم ++C بعد إعادة التسمية.
# objcopy --redefine-sym بيعيد تسمية الرمز، والـrelocation اللي بيشاور عليه بيمشي معاه،
# فالنداء الداخلي بيتحوّل لـ<الاسم>_cpp تلقائيًا ويستدعي جسم ++C بدل جسم رست.
# التخريب على جسم رست بعد كده لا يثبت شيئًا عن هذا المسار.
set -u
BUILD="${1:-linuxBuild/build}"
ALLOWED="${SWITCH_BYPASS_ALLOWED-AlifCompile_rustc.o:_alifCompiler_exitScope_cpp
AlifCompile_rustc.o:_alifCompiler_getRefType_cpp
AlifCompile_rustc.o:_alifCompiler_optimizeAndAssemble_cpp}"
LIST=$(mktemp); printf '%s\n' "$ALLOWED" > "$LIST"
FOUND=$(mktemp)
for f in "$BUILD"/*.o; do
	[ -e "$f" ] || continue
	objdump -dr "$f" 2>/dev/null | grep -E 'R_X86_64_(PLT32|PC32)' | awk '{print $3}' \
		| sed 's/-0x[0-9a-f]*$//' | grep '_cpp$' | sort -u | while read -r sym; do
			plain=$(printf '%s' "$sym" | c++filt | sed 's/(.*//')
			printf '%s:%s\n' "$(basename "$f")" "$plain"
		done >> "$FOUND"
done
sort -u -o "$FOUND" "$FOUND"
total=$(grep -c '' "$FOUND" || true)
allowed=$(grep -c '' "$LIST" || true)
new=$(comm -23 "$FOUND" <(sort -u "$LIST") | grep -c '' || true)
gone=$(comm -13 "$FOUND" <(sort -u "$LIST") | grep -c '' || true)
echo "switch-bypass: $total internal call(s) reach a C++ body after renaming (allowed $allowed)"
fail=0
if [ "$new" -gt 0 ]; then
	echo "FAIL: internal call(s) to a C++ body that are not on the allowed list:" >&2
	comm -23 "$FOUND" <(sort -u "$LIST") | sed 's/^/  /' >&2
	echo "  fix: delete the C++ body so internal and external calls both reach Rust (see UStrObject.cpp), or stop renaming the function." >&2
	fail=1
fi
if [ "$gone" -gt 0 ]; then
	echo "FAIL: allowed entries no longer found - the fix landed, update ALLOWED in this script:" >&2
	comm -13 "$FOUND" <(sort -u "$LIST") | sed 's/^/  /' >&2
	fail=1
fi
rm -f "$LIST" "$FOUND"
[ "$fail" -eq 0 ] && echo "switch-bypass: OK - no unlisted internal call reaches a C++ body"
exit "$fail"
