#!/usr/bin/env bash
# حارس المولِّد: هل ناتج gen_extra.py يطابق الملفين المرتكبين؟
#
# السبب: الملفان المولَّدان (bridges_extra_gen.cpp وextramap.rs) مرتكبان،
# والمولِّد قد ينحرف عنهما. الانحراف الخطر ليس حذف رمز فقط: قِيس أن المولِّد
# يعلن alifRustC_alifDict_next بأربعة معاملات بينما الجسر يأخذ خمسة - إعادة
# توليد وكميت كانت ستبني ثم تنادي دالة بمعاملات ناقصة.
#
# القاعدة: لا تُرتكب إعادة توليد تُغيّر ما هو مرتكب. هذا الفحص يولّد في مكانه
# ثم يعيد المرتكب، ويقارن. الفروق المعروفة محفوظة في
# scripts/bridges_regen_baseline.txt بعددها؛ القاعدة سقّاطة: العدد يجوز أن
# ينقص (بإصلاح المولِّد) ولا يجوز أن يزيد.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
gen="$root/rust-port/compiler/tools/gen_extra.py"
files="rust-port/compiler/bridges_extra_gen.cpp rust-port/compiler/src/extramap.rs"
baseline="$root/scripts/bridges_regen_baseline.txt"
tmpd=$(mktemp -d); trap 'rm -rf "$tmpd"' EXIT

for f in $files; do cp "$root/$f" "$tmpd/$(basename "$f").committed"; done
python3 "$gen" >/dev/null 2>"$tmpd/gen.err" || { echo "FAIL: المولِّد فشل - وليس هذا نتيجة" >&2; cat "$tmpd/gen.err" >&2; exit 2; }
diffs=0
for f in $files; do
	b=$(basename "$f")
	n=$(diff "$tmpd/$b.committed" "$root/$f" | grep -c '^[<>]')
	diffs=$((diffs + n))
	if [ "$n" -gt 0 ]; then
		echo "  $f: $n سطرًا مختلفًا عن المرتكب"
		diff "$tmpd/$b.committed" "$root/$f" | grep '^[<>]' | head -4 | sed 's/^/    /'
	fi
	cp "$tmpd/$b.committed" "$root/$f"   # أعد المرتكب كما كان
done
known=$(grep -v '^#' "$baseline" 2>/dev/null | tr -dc '0-9' || true); known=${known:-0}
if [ "$diffs" -gt "$known" ]; then
	echo "FAIL: المولِّد ينحرف عن المرتكب في $diffs سطرًا، والحد المعروف $known." >&2
	echo "  أصلح المولِّد، أو ارفع الرقم في scripts/bridges_regen_baseline.txt بقرار مكتوب." >&2
	exit 1
fi
echo "PASS: انحراف المولِّد $diffs سطرًا، في حدود المعروف ($known)"
