#!/bin/sh
# حارس: كل اسم مكتوب في ported.txt كنقل عادي يجب ألا يبقى لجسم ++C وجود.
#
# الحارس الآخر (switch-bypass) يعدّ relocations، والطيّ inline يخفيه: النداء يُطوى
# وقت التصريف، فتصير نسخة من جسم ++C داخل الكود بلا أي relocation تشاور على `_cpp`.
# فيبقى "أخضر" بلا معنى. هذا الحارس يقيس الحقيقة التي تهم: كم اسم له جسمان.
#
# القاعدة من switch_prep: `override:` تعني أن الرمز ما يكونش موجودًا في الكائن أصلًا.
# فالاسم المكتوب نقلًا عاديًا وباقٍ له `_cpp` في كائن = جسم ++C حيّ.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2

# كاتج البناء بيتغيّر تحت إيد الحارس: `nm` على كائن نصف مكتوب بيرجّع صفرًا لرمز
# معرَّف في المصدر، فيُقرأ «مفيش دليل» كأنه حكم. يُرفض القياس وقت بناء شغّال (2 = لم يُقس).
sh "$(dirname -- "$0")/build-in-progress.sh" || exit 2

# القائمة **مشتقّة**: كل `rust-port/*/ported.txt`، لا `types` وحدها. الحارس كان
# يقيس كرْتة واحدة ويطبع OK كأنه حكم على البورت كله - و`types` هي الملف الوحيد من
# نوعه في الشجرة، فكانت `parser`/`compiler`/`eval`/`objects`/`modules` بلا حارس
# أصلًا. القاعدة: الحارس يعلن ما قاسه، ولا يقول OK عن ما لم يره.
if [ -n "${1:-}" ]; then
	PORTED_LIST="$1"
else
	PORTED_LIST=$(ls rust-port/*/ported*.txt 2>/dev/null)
fi
BUILD="${2:-linuxBuild/build}"
[ -n "$PORTED_LIST" ] || { echo "ported-bodies: لا ملف ported*.txt في rust-port/*/ - لا شيء مقيس" >&2; exit 2; }
for pf in $PORTED_LIST; do
	[ -f "$pf" ] || { echo "ported-bodies: لا يوجد $pf" >&2; exit 2; }
done
crates=$(printf '%s\n' $PORTED_LIST | wc -l)
[ -d "$BUILD" ] || { echo "ported-bodies: لا يوجد $BUILD - ابنِ أولًا" >&2; exit 2; }

TMPD=$(mktemp -d) || exit 2
trap 'rm -rf "$TMPD"' EXIT INT TERM

for pf in $PORTED_LIST; do
	grep -v '^#' "$pf" | grep -v '^override:' | grep -v '^[[:space:]]*$'
done | sort -u > "$TMPD/plain"
[ -s "$TMPD/plain" ] || { echo "ported-bodies: صفر اسم منقول في $crates كرْتة - لا شيء مقيس" >&2; exit 2; }

find "$BUILD" -name '*.o' > "$TMPD/objs"
[ -s "$TMPD/objs" ] || { echo "ported-bodies: لا كائنات في $BUILD - ابنِ أولًا" >&2; exit 2; }

# shellcheck disable=SC2046
# صيغة `nm -A`: `file:addr type name` - بلا مسافة بعد النقطتين، فالحقل الأول ملف:عنوان.
nm --defined-only -A $(cat "$TMPD/objs") 2>/dev/null \
	| awk '$2 ~ /^[TtWw]$/ && $3 ~ /_cpp$/ {print $3, $1}' \
	| sed 's/_cpp / /' \
	| sort -u > "$TMPD/defs"
# `nm` فاشل يُبلَع بـ`2>/dev/null`، فيصير `count=0` و«0 من N … OK». صفر تعريفات
# ++C مستخرَجة = القياس لم يحدث، لا أن البورت اكتمل.
if [ ! -s "$TMPD/defs" ]; then
	echo "ported-bodies: صفر تعريف ++C مستخرج من $BUILD - nm لم يقرأ شيئًا، لا شيء مقيس" >&2
	exit 2
fi

# `override:` صنف آخر له معنى آخر: الرمز يجب ألا يكون موجودًا في الكائن أصلًا.
# كان يُطرح من العدّاد بلا فحص، فبقيت سبعة أسماء في القوائم لا يسأل عنها حارس:
# القوائم تقول «منقول» ولا شيء يتحقق. فحصها هنا: الرمز أو نسخته `_cpp` موجودة = فشل.
grep '^override:' $(printf '%s ' $PORTED_LIST) 2>/dev/null | sed 's/^override://' | sort -u > "$TMPD/override"
override_bad=0
if [ -s "$TMPD/override" ]; then
	nm --defined-only $(cat "$TMPD/objs") 2>/dev/null | awk '{print $NF}' | sort -u > "$TMPD/alldefs"
	while read -r oname; do
		[ -n "$oname" ] || continue
		if grep -qx "$oname" "$TMPD/alldefs" || grep -qx "${oname}_cpp" "$TMPD/alldefs"; then
			echo "ported-bodies: FAIL - $oname مكتوب override: ورمزه ما زال معرَّفًا في كائن" >&2
			override_bad=$((override_bad+1))
		fi
	done < "$TMPD/override"
fi
n_override=$(grep -c '' "$TMPD/override" || true)

# أسماء نقلها عادي ولسه جسم ++C بتاعها معرَّف في كائن.
join "$TMPD/plain" "$TMPD/defs" > "$TMPD/hits" 2>/dev/null || true
# خط الأساس: أسماء معلومة بأن لها جسمين اليوم. الفشل على **الجديد** فقط، وإلا صار
# الحارس عقبة تُعطَّل بدل أن تكون حاجزًا. وخط الأساس يُقصّ: اسم اختفى جسمه من خط
# الأساس = الإصلاح وصل، والخط يجب أن ينزل معه.
BASE="${PORTED_BODIES_BASELINE:-scripts/ported-bodies-baseline.txt}"
[ -f "$BASE" ] && grep -v '^#' "$BASE" | grep -v '^[[:space:]]*$' | sort -u > "$TMPD/base" || : > "$TMPD/base"
cut -d' ' -f1 "$TMPD/hits" | sort -u > "$TMPD/hitnames.all"
# أغلفة مقصودة: الجسم ++C يبقى لأن الرست تناديه. تُطرح من العدّ وتُذكر صريحًا،
# وإلا صار الحارس يطالب بحذف ما لا يجوز حذفه.
WRAP="${PORTED_BODIES_WRAPPERS:-scripts/ported-bodies-wrappers.txt}"
[ -f "$WRAP" ] && grep -v '^#' "$WRAP" | grep -v '^[[:space:]]*$' | sort -u > "$TMPD/wrap" || : > "$TMPD/wrap"
comm -23 "$TMPD/hitnames.all" "$TMPD/wrap" > "$TMPD/hitnames"
wrappers=$(comm -12 "$TMPD/hitnames.all" "$TMPD/wrap" | grep -c '' || true)
new=$(comm -23 "$TMPD/hitnames" "$TMPD/base" | grep -c '' || true)
gone=$(comm -13 "$TMPD/hitnames" "$TMPD/base" | grep -c '' || true)
count=$(grep -c '' "$TMPD/hitnames" || true)
total=$(grep -c '' "$TMPD/plain" || true)
base=$(grep -c '' "$TMPD/base" || true)
echo "ported-bodies: $count من $total اسمًا منقولة نقلًا عاديًا لا يزال جسم ++C لها معرَّفًا (خط الأساس $base، أغلفة مقصودة $wrappers، كرْتات مقيسة $crates، override مقيس $n_override)"
fail=0
# الغلاف مقفول الباب: يُقاس طول جسم ++C لكل اسم في ملف الأغلفة، ويفشل لو تجاوز
# الحد. غلاف فيه `if` أو تحويل أو تخصيص جسم حقيقي لا يُحتسب، وباب يتوسّع بعد أسبوع.
WRAP_LIMIT="${PORTED_BODIES_WRAP_LIMIT:-10}"
wrapfail=0
if [ -s "$TMPD/wrap" ]; then
	while read -r wname; do
		[ -n "$wname" ] || continue
		span=$(awk -v n="$wname" '
			FNR == 1 { inb = 0; start = 0 }
			!inb && index($0, n "(") > 0 && /^[A-Za-z_].*\(/ { start = FNR; inb = 1; next }
			inb && /^}/ { print FNR - start + 1; exit }
		' source/AlifCore/Objects/*.cpp source/AlifCore/*/*.cpp 2>/dev/null | head -1)
		[ -n "$span" ] || span="?"
		echo "ported-bodies: غلاف $wname - جسم ++C $span سطرًا (الحد $WRAP_LIMIT)"
		if [ "$span" != "?" ] && [ "$span" -gt "$WRAP_LIMIT" ]; then
			echo "ported-bodies: FAIL - الغلاف $wname تجاوز الحد: $span > $WRAP_LIMIT - فيه منطق، لا يُحتسب غلافًا" >&2
			wrapfail=1
		fi
	done < "$TMPD/wrap"
fi

if [ "$new" -gt 0 ]; then
	echo "ported-bodies: FAIL - أسماء جديدة لها جسمان:" >&2
	comm -23 "$TMPD/hitnames" "$TMPD/base" | sed 's/^/  /' >&2
	fail=1
fi
if [ "$gone" -gt 0 ]; then
	echo "ported-bodies: FAIL - أسماء في خط الأساس لم يبق لها جسم ++C - أنزل الخط:" >&2
	comm -13 "$TMPD/hitnames" "$TMPD/base" | sed 's/^/  /' >&2
	fail=1
fi
if [ "$wrapfail" -eq 1 ]; then
	fail=1
fi
if [ "$override_bad" -gt 0 ]; then
	fail=1
fi
if [ "$fail" -eq 1 ]; then
	echo "  fix: احذف جسم ++C، ثم انقل الاسم إلى override: في ملف ported.txt الخاص بالكرْتة" >&2
	exit 1
fi
echo "ported-bodies: OK - لا اسم جديد منقول نقلًا عاديًا له جسم ++C معرَّف"
