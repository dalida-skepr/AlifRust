#!/bin/bash
# يبني حِزمة النص لهدف غير هدف المضيف (أندرويد aarch64 مثلًا)، ويضع الأثر في
# المسار الذي يربطه linuxBuild/Makefile حرفيًّا:
#   rust-port/ustr/target/release/libalif_ustr.a
# فيصير البناء الافتراضي على ذلك الهدف صحيحًا بلا أي تغيير في Makefile.
#
# الاستعمال (من linuxBuild في سير عمل أندرويد):
#   CXX="$TOOLCHAIN/bin/aarch64-linux-android24-clang++" \
#       bash ../rust-port/ustr/build-target.sh aarch64-linux-android
#
# لماذا نسخة لا رابط: كائنَا الجسرين (bridges.o وswitch.o) يُترجمان بـ$CXX
# المضيف في rust-port/build.sh، فلو رُبطا في بناء أندرويد لكان الخلط في المعمار
# لا في الرمز. هنا يُترجمان بمترجم الهدف نفسه.
#
# ملاحظة على المسار: الكتابة على target/release/ تُبطل أثر المضيف. البناء
# المضيف يعيده (rust-port/build.sh يبني الحِزمة للمضيف)، والربط بمعمار خاطئ
# يفشل بصوت عالٍ لا بصمت. البديل الأنظف متغيّر USTR_A في Makefile، وهو ملف
# العامل الرئيسي.
set -euo pipefail
TARGET="${1:-}"
if [ -z "$TARGET" ]; then
	echo "usage: build-target.sh <rust-target-triple>   (CXX=<target c++> optional)" >&2
	exit 2
fi
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
SRC="$ROOT/source"
INC="-I $SRC/Alif
 -I $SRC/AlifCore/Include/Core
 -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics
 -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib
 -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic"
CXX="${CXX:-c++}"

echo "== ustr bridges for $TARGET (CXX=$CXX)"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/bridges.cpp" -o "$HERE/bridges.o"
$CXX -std=c++20 -O2 -w $INC -c "$HERE/switch.cpp"  -o "$HERE/switch.o"

echo "== cargo: ustr for $TARGET"
( cd "$HERE" && cargo build --release --target "$TARGET" )

A="$HERE/target/$TARGET/release/libalif_ustr.a"
if [ ! -f "$A" ]; then
	echo "build-target: FAILED - no $A" >&2
	exit 1
fi
# فحص المعمار: e_machine عند الإزاحة 18 في رأس ELF لأول عضو في الأرشيف.
# 183 = AArch64، 62 = x86-64. فحص يمنع تسليم أرشيف المضيف على أنه أرشيف الهدف.
first=$(ar t "$A" | head -1)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
( cd "$tmp" && ar x "$A" "$first" )
machine=$(od -An -tu2 -j18 -N2 "$tmp/$first" | tr -d ' ')
echo "== archive machine: $machine ($first)"
case "$TARGET" in
	aarch64-linux-android) [ "$machine" = "183" ] || { echo "build-target: FAILED - archive is not aarch64 (machine $machine)" >&2; exit 1; } ;;
	armv7-linux-androideabi) [ "$machine" = "40" ] || { echo "build-target: FAILED - archive is not arm (machine $machine)" >&2; exit 1; } ;;
esac

cp -f "$A" "$HERE/target/release/libalif_ustr.a"
echo "== done: $A -> target/release/libalif_ustr.a"
