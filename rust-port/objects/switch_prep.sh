#!/bin/bash
# OBJCOPY: cross builds cannot use the host objcopy on a foreign-architecture
# object (the android build hit "Unable to recognise the architecture"), so the
# NDK's llvm-objcopy is passed in there.
# انسخ SliceObject.o وسمِّ الدوال التي أخذها رست <الاسم>_cpp، ثم ابنِ المفتاح.
# مثل switch_prep.sh: الاسم المفكوك هو ما يقرأه إنسان، والمشوَّه هو ما يعيد
# objcopy تسميته.
set -euo pipefail
OBJ="$1"; OUT="$2"; CXX="${3:-c++}"; shift 3
HERE="$(cd "$(dirname "$0")" && pwd)"
SRC="$HERE/../../source"
INC="-I $SRC/Alif -I $SRC/AlifCore/Include/Core -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic"
cp -f "$OBJ" "$OUT"
ARGS=()
while read -r sym; do
  plain=$(echo "$sym" | c++filt)
  plain=${plain%%(*}
  case "$plain" in
    alifUStr_subString|alifUStr_concat|alifUStr_join|alifUStr_joinArray|alifUStr_compareWithASCIIString|_alifUStr_equalToASCIIString|_alifUStr_fastFill|alifUStr_fill|alifUStr_partition|alifUStr_rpartition|alifUStr_replace|_alifUStr_xStrip|_alifUStr_doStrip|_alifUStr_split|_alifUStr_rsplit|_alifUStr_isAscii|_alifUStr_isAlnum|_alifUStr_removePrefix|_alifUStr_removeSuffix|_alifUStr_startsWith|_alifUStr_endsWith) ARGS+=("--redefine-sym" "$sym=${plain}_cpp") ;;
  esac
done < <(nm --defined-only "$OBJ" | awk '$2=="T"{print $3}')
# لا رموز تُعاد تسميتها حين تُحذف كل الأجساد ++C: المفتاح يملك الأسماء وحده.
# الحالة مقصودة لا خطأ، فتُذكر ولا تُفشل البناء.
if [ ${#ARGS[@]} -eq 0 ]; then
  echo "switch_prep(objects): لا رموز تُعاد تسميتها - أجساد ++C محذوفة، المفتاح يملك الأسماء"
else
  ${OBJCOPY:-objcopy} "${ARGS[@]}" "$OUT"
  echo "switch_prep(objects): renamed $((${#ARGS[@]}/2)) symbols"
fi
$CXX $INC "$@" -c "$HERE/switch.cpp" -o "$HERE/switch.o"
