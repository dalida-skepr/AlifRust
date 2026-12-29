#!/bin/bash
# مسح سريع: كل سطر تعبير يُنفَّذ في ثنائي المرجع وثنائي المشحَن، ويُقارن رمز
# الخروج والمخرج. ما يُطبع هو الشذوذ فقط: انهيار (rc >= 128) في أي منهما، أو
# اختلاف بينهما. السكوت يعني أن كل السطور تصرّفت تصرفًا واحدًا متطابقًا.
#
#   bash scripts/conformance_sweep.sh <reference> <shipped>
#
# أُضيف بعد أن وجد هذا المسح انهيارين حقيقيين في 29 تعبيرًا: قسمة عائم على صفر،
# وجمع قائمة بشيء ليس قائمة. كلاهما في المرجع والمشحَن معًا، ومسجَّلان في
# scripts/known_crashes.txt.
set -uo pipefail
REF=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
SHP=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -x "$REF" ] || { echo "sweep: $REF is not executable" >&2; exit 2; }
[ -x "$SHP" ] || { echo "sweep: $SHP is not executable" >&2; exit 2; }
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
hits=0
total=0
while IFS= read -r expr; do
	[ -z "$expr" ] && continue
	printf '%s\n' "$expr" > "$TMP/case.alif"
	total=$((total + 1))
	( cd "$TMP" && "$REF" case.alif > r.out 2>&1 ); r=$?
	( cd "$TMP" && "$SHP" case.alif > s.out 2>&1 ); s=$?
	if [ "$r" -ge 128 ] || [ "$s" -ge 128 ] || [ "$r" != "$s" ]; then
		hits=$((hits + 1))
		printf 'ref=%-3s ship=%-3s %s\n' "$r" "$s" "$expr"
	fi
done <<'CASES'
اطبع(عدم + 1)
اطبع("ا" + 1)
اطبع([1] + (2,))
اطبع((2,) + [1])
اطبع([1] + "ا")
اطبع([1] + {"ا": 1})
اطبع(1 \ 0)
اطبع(1.0 \ 0)
اطبع(1.0 \ 0.0)
اطبع(0.0 \ 0)
اطبع(1.0 \* 0)
اطبع(1.0 \\ 0)
اطبع(1 \* 0)
اطبع(1 \\ 0)
اطبع(1 < "ا")
اطبع({} < {})
اطبع(1())
اطبع("ا".لا_يوجد())
اطبع(صحيح("x"))
اطبع(عشري("x"))
اطبع(1 << 1000)
اطبع({}["لا"])
اطبع([][0])
اطبع(()[0])
اطبع("ا"[5])
اطبع(صحيح(2 ^ 5000))
د = {}
د[[1]] = 2
اطبع(مرتب([1, "ا"]))
اطبع(اقصى([]))
اطبع(طول(عدم))
اطبع(عدم())
CASES
echo "[sweep] $total cases, $hits anomalous"
