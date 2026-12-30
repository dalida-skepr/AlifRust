#!/bin/bash
# مقارنة تفاضلية للقاموس: يشغّل برنامج الإجهاد على ثنائي رست وعلى مرجع ++C
# ويقارن المخرَج **بعد التطبيع** والرمز. أي فرق يعني أن نقل عائلة القاموس غيّر
# سلوكًا.
#
# التطبيع يطابق ما تفعله البوابة: مسار الشجرة وكل عنوان ست عشري. بدونه، أول
# أثر تتبّع يحمل عنوانًا يجعل الفحص يصيح على فرق غير موجود - وفحص يصيح كذبًا
# يُتجاهَل في القراءة الثالثة.
#
#   bash rust-port/checks/dict-stress.sh <rust-binary> <cpp-reference>
set -u
RUST=${1:?rust binary}
REF=${2:?cpp reference}
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
PROG="$HERE/dict_stress.alif"
out_r=$(mktemp); out_c=$(mktemp)
norm_r=$(mktemp); norm_c=$(mktemp)

normalise() {
	sed -E -e "s|$ROOT|<repo>|g" -e 's/0x[0-9a-fA-F]{6,}/<addr>/g' "$1"
}

"$RUST" "$PROG" > "$out_r" 2>&1; rc_r=$?
"$REF"  "$PROG" > "$out_c" 2>&1; rc_c=$?
normalise "$out_r" > "$norm_r"
normalise "$out_c" > "$norm_c"

if [ "$rc_r" != "$rc_c" ]; then
	echo "DIFF: exit rust=$rc_r ref=$rc_c"
	diff "$norm_r" "$norm_c" | head -20
	rm -f "$out_r" "$out_c" "$norm_r" "$norm_c"; exit 1
fi
if ! diff -q "$norm_r" "$norm_c" > /dev/null; then
	echo "DIFF: output differs (exit $rc_r both)"
	diff "$norm_r" "$norm_c" | head -20
	rm -f "$out_r" "$out_c" "$norm_r" "$norm_c"; exit 1
fi
echo "dict stress: identical (exit $rc_r, $(wc -l < "$norm_r") lines)"
rm -f "$out_r" "$out_c" "$norm_r" "$norm_c"
