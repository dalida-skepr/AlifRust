#!/bin/bash
# كل ملف جسور مستقل يحمل ترويساته: يُصرَّف لوحده بلا أي #include قبله.
#
# ثالث مرة في يوم واحد انتقلت كتلة من ذيل مشترك بلا ترويساتها، وظهر النقص كخطأ
# تصريف في ملف لم يلمسه أحد. الفحص هنا رخيص (syntax فقط) ويقع قبل البناء.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
SRC="$ROOT/source"
CXX="${CXX:-c++}"
INC="-I $SRC/Alif
 -I $SRC/AlifCore/Include/Core
 -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics
 -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib
 -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic
 -I $SRC/Modules/_io
 -I $SRC/Modules/_io/clinic"

bad=0
for f in "$ROOT"/rust-port/*/bridges_*.cpp; do
	[ -f "$f" ] || continue
	if ! $CXX -std=c++20 -fsyntax-only -w $INC "$f" 2>/tmp/bridge-check.err; then
		echo "FATAL: $f لا يُصرَّف لوحده:" >&2
		head -5 /tmp/bridge-check.err >&2
		bad=1
	fi
done
if [ "$bad" = 1 ]; then
	exit 1
fi
echo "bridge files: each compiles standalone"
