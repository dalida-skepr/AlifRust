#!/bin/bash
# مقارنة تفاضلية للقاموس: يشغّل برنامج الإجهاد على ثنائي رست وعلى مرجع ++C
# ويقارن المخرَج والرمز. أي فرق يعني أن نقل عائلة القاموس غيّر سلوكًا.
#
#   bash rust-port/checks/dict-stress.sh <rust-binary> <cpp-reference>
set -u
RUST=${1:?rust binary}
REF=${2:?cpp reference}
HERE="$(cd "$(dirname "$0")" && pwd)"
PROG="$HERE/dict_stress.alif"
out_r=$(mktemp); out_c=$(mktemp)
"$RUST" "$PROG" > "$out_r" 2>&1; rc_r=$?
"$REF"  "$PROG" > "$out_c" 2>&1; rc_c=$?
if [ "$rc_r" != "$rc_c" ]; then
	echo "DIFF: exit rust=$rc_r ref=$rc_c"
	diff "$out_r" "$out_c" | head -20
	rm -f "$out_r" "$out_c"; exit 1
fi
if ! diff -q "$out_r" "$out_c" > /dev/null; then
	echo "DIFF: output differs (exit $rc_r both)"
	diff "$out_r" "$out_c" | head -20
	rm -f "$out_r" "$out_c"; exit 1
fi
echo "dict stress: identical (exit $rc_r, $(wc -l < "$out_r") lines)"
rm -f "$out_r" "$out_c"
