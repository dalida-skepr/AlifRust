#!/bin/sh
# حارس سجل المنقول: `rust-port/<crate>/ported*.txt` سجلات مِلْك مشترك، ملف لكل مسار.
#
# الحالة التي أنشأته: ثلاثة مسارات كتبت نفس الملف `rust-port/objects/ported.txt`
# بثلاث محتويات (21 و40 و8 أسماء) من ثلاثة فروع. من يدمج الأخير يمسح الأولين
# بصمت، وكل اسم يختفي من السجل يفتح بابًا لعودة جسم ++C بلا أن يراه أحد —
# وهو عكس الغرض من الملف تمامًا. فالقاعدة: **الاسم لا يغيب**، والحل عند التعارض
# اتحاد لا استبدال.
#
# يقارن أسماء خط الأساس بالأسماء الحالية، ويفشل على الغائب. الزائد مسموح
# ويُطبع عدده ليُسجَّل في خط الأساس بنفس الالتزام.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2
BASE="scripts/ported-txt-baseline.txt"
TMPD=$(mktemp -d) || exit 2
trap 'rm -rf "$TMPD"' EXIT INT TERM

[ -f "$BASE" ] || { echo "ported-txt: لا خط أساس $BASE - لا شيء مقيس" >&2; exit 2; }
grep -v '^#' "$BASE" | grep -v '^[[:space:]]*$' | sed 's/[[:space:]]*#.*$//' | LC_ALL=C sort -u > "$TMPD/base"

cur=0
: > "$TMPD/cur"
for f in rust-port/*/ported*.txt; do
	[ -f "$f" ] || continue
	cur=$((cur+1))
	c=$(basename "$(dirname "$f")")
	grep -v '^#' "$f" | grep -v '^[[:space:]]*$' | sed 's/[[:space:]]*#.*$//' | sed "s|^|$c |" >> "$TMPD/cur"
done
LC_ALL=C sort -u "$TMPD/cur" > "$TMPD/cur.s"

if [ "$cur" -eq 0 ]; then
	echo "ported-txt: صفر ملف ported*.txt - لا شيء مقيس" >&2
	exit 2
fi

gone=$(comm -23 "$TMPD/base" "$TMPD/cur.s")
added=$(comm -13 "$TMPD/base" "$TMPD/cur.s")
# `printf '%s\n' ""` يطبع سطرًا فارغًا، فـ`grep -c ''` يعطي 1 على لا شيء.
# الحارس نفسه وقع في «صفر مقيس يبدو كقياس» أول ما شغّلته.
if [ -n "$gone" ]; then ngone=$(printf '%s\n' "$gone" | grep -c ''); else ngone=0; fi
if [ -n "$added" ]; then nadded=$(printf '%s\n' "$added" | grep -c ''); else nadded=0; fi
total=$(grep -c '' "$TMPD/cur.s" || true)
base=$(grep -c '' "$TMPD/base" || true)

# اسم واحد لا يجوز أن يكون «منقولًا» و«قرارًا منقولًا» معًا: الأولى تخبر العدّاد
# أن الجسم ++C اختفى، والثانية تقول إنه باقٍ. التعارض يجعل العدّاد يعدّ الشغل مرتين
# أو يعدّ ما لم يتم.
both=0
for f in rust-port/*/decision*.txt; do
	[ -f "$f" ] || continue
	c=$(basename "$(dirname "$f")")
	grep -v '^#' "$f" | grep -v '^[[:space:]]*$' > "$TMPD/dec.$$"
	while read -r dn; do
		[ -n "$dn" ] || continue
		if grep -qx "$c $dn" "$TMPD/cur.s"; then
			echo "ported-txt: FAIL - $dn في $c مسجَّل منقولًا وفي decision في الوقت نفسه" >&2
			both=$((both+1))
		fi
	done < "$TMPD/dec.$$"
	rm -f "$TMPD/dec.$$"
done
if [ "$both" -gt 0 ]; then exit 1; fi

if [ "$ngone" -gt 0 ]; then
	echo "ported-txt: FAIL - $ngone اسمًا غاب عن سجل المنقول (من $base، والآن $total):" >&2
	printf '%s\n' "$gone" | sed 's/^/  /' >&2
	echo "  fix: ضُم ولا تستبدل - سجل تراكمي، والاسم الغائب يفتح باب عودة جسم ++C" >&2
	exit 1
fi
echo "ported-txt: OK - $total اسمًا في $cur كرْتة، لم يغب اسم عن خط الأساس ($base)، زائد $nadded جديدًا (سجّلها بخط أساس جديد)"
