#!/bin/bash
# بوابة التنسيق: يبني جدول الحالات (مواصفة + قيمة) ويقارن ناتج ++C بالمرجع المحفوظ.
# لاحقًا يُضاف عمود رست: نفس الجدول عبر محرّك التنسيق المنقول، ويُقارن بنفس الملف.
#
#   ./rust-port/eval/formatcases.sh
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT" || exit 2
SRC="$ROOT/source"
INC="-I $SRC/Alif -I $SRC/AlifCore/Include/Core -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

OBJS=$(find linuxBuild/build/obj -name '*.o' \
	| grep -v 'build/obj/Alif/alif.o' \
	| grep -v 'build/obj/FreezeModule/FreezeModule.o' \
	| grep -v 'AlifCore/Objects/GetPath.o' | tr '\n' ' ')

c++ -std=c++20 -O1 -w $INC "$HERE/formatcases.cpp" $OBJS -rdynamic -ldl -lpthread -lm -o "$TMP/formatcases" \
	|| { echo "formatcases: FAILED - could not build the table"; exit 1; }

"$TMP/formatcases" > "$TMP/out" 2>&1 || { echo "formatcases: FAILED - the table crashed (see defects/ d10)"; tail -3 "$TMP/out"; exit 1; }

if ! diff -q "$TMP/out" "$HERE/formatcases.expected" > /dev/null; then
	echo "formatcases: FAILED - the reference output changed"
	diff "$HERE/formatcases.expected" "$TMP/out" | head -10
	exit 1
fi
echo "formatcases: OK - $(wc -l < "$TMP/out") cases match the reference"
