#!/bin/sh
# حارس حتمية البناء: نفس المصدر ⇒ نفس البصمة.
#
# لماذا: خطوة التجميد (`freezemodule` + بيانات الوحدات المجمّدة) بتاخد **حالة
# الأرشيفات اللي على القرص وقت تشغيلها**. فأرشيف قديم أو مخروب على القرص بيتحوّل
# لبيانات مجمّدة **داخل الثنائي**، والبصمة بتتغيّر، والبناء بيبقى غير حتمي بالنسبة
# لحالة الشجرة لا لمصدرها. الدليل: تخريب في أرشيف ثم بناء من مصدر نضيف طلع **نفس**
# البصمة المخروبة، لأن التجميد اتعمل والأرشيف المخروب لسه على القرص.
#
# والحارس ده مش بيكشف التجميد بس: بيكشف أي اعتماد على حالة غير معلنة — أرشيفات،
# كائنات قديمة، وقت، مسار.
#
# الاستخدام:  scripts/check-build-determinism.sh
#   0 = البناءان متطابقان · 1 = اختلفا (عيب) · 2 = لم يُقس (مفيش toolchain)
#
# ⚠ الحارس بيمسح مخرجات البناء مرتين ويعيد البناء. ما يتشغّلش على شجرة فيها عمل
# غير مرتكب.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2

for t in make c++ cargo; do
	command -v "$t" >/dev/null 2>&1 || {
		echo "determinism: $t غير موجود - لا شيء مقيس" >&2
		exit 2
	}
done
[ -f linuxBuild/Makefile ] || { echo "determinism: لا linuxBuild/Makefile - لا شيء مقيس" >&2; exit 2; }

# الملفات اللي بتدخل التجميد: ملفات `.alif` المجمّدة + الأرشيفات المذكورة في
# الميكفايل. الأرشيفات **المذكورة فقط**: `rust-port/all` و`lexer` مش مربوطين،
# فمقارنتهم بتقارن حاجة مش بتدخل الثنائي.
FROZEN_SRCS="source/Modules/تحديد_المسارات.alif
library/مكتبة_الاستيراد/برنامج_الاقلاع.alif
library/مكتبة_الاستيراد/برنامج_الاقلاع_الخارجي.alif"
ARCHIVES=""
for a in rust-port/*/target/release/*.a; do
	[ -f "$a" ] || continue
	grep -q -- "$(basename "$a")" linuxBuild/Makefile.in || continue
	ARCHIVES="$ARCHIVES $a"
done
HDRS="source/AlifCore/Include/Main/FrozenModules/GetPath.h
source/AlifCore/Include/Main/FrozenModules/Importlib._bootstrap.h
source/AlifCore/Include/Main/FrozenModules/Importlib._bootstrap_external.h"

BIN=linuxBuild/build/alif
hash_of() { sha256sum "$1" 2>/dev/null | cut -d' ' -f1; }

# بناء واحد كامل. المخرجات تُمسح قبله، فالبناءان من نفس المصدر لا من نفس الحالة.
# ⚠ **اختبار حتمية لازم يجبر الخطوة تشتغل من جديد.** مسح `build/` وحده **ما
# بيجبرش خطوة التجميد**: الختم `.frozen-stamp` بيفضل سليم، فالتجميد ما بيشتغلش في
# البناء التاني، والحارس بيقارن بناءين **ما اشتغلتش فيهم الخطوة اللي بيسأل عنها** —
# ويعدّي وهو مش بيقيس حاجة، وده أسوأ من غياب الحارس لأنه بيدّي إحساسًا بالأمان.
# فمسح الختم جزء من معنى «بناء من نفس المصدر»، لا تحسين.
build_once() {
	rm -rf linuxBuild/build
	rm -f linuxBuild/build/.frozen-stamp
	( cd linuxBuild && make alif_release >/dev/null 2>&1 ) || return 1
	# دليل إن التجميد اشتغل فعلًا، لا إن make قالت «مفيش حاجة»: الختم لازم يكون
	# اتولد من جديد بعد مسحه.
	[ -f linuxBuild/build/.frozen-stamp ] || return 1
	[ -x "$BIN" ] || return 1
	return 0
}

# سطر لكل ملف: مسار|بصمة|حجم|وقت. الوقت للتقارير لا للحكم.
snapshot() {
	_out=$1
	: > "$_out"
	for f in $HDRS $ARCHIVES; do
		[ -f "$f" ] || continue
		printf '%s|%s|%s|%s\n' "$f" "$(hash_of "$f")" "$(stat -c %s "$f" 2>/dev/null || echo 0)" "$(stat -c %y "$f" 2>/dev/null || echo -)" >> "$_out"
	done
	printf '%s|%s|%s|%s\n' "$BIN" "$(hash_of "$BIN")" "$(stat -c %s "$BIN" 2>/dev/null || echo 0)" "$(stat -c %y "$BIN" 2>/dev/null || echo -)" >> "$_out"
}

TMP=$(mktemp -d) || exit 2
trap 'rm -rf "$TMP"' EXIT
if ! build_once; then
	echo "determinism: البناء الأول فشل - لا شيء مقيس" >&2
	exit 2
fi
snapshot "$TMP/a.txt"
if ! build_once; then
	echo "determinism: البناء الثاني فشل - لا شيء مقيس" >&2
	exit 2
fi
snapshot "$TMP/b.txt"

# N = الملفات اللي بتدخل التجميد (والثنائي، لأنه ناتجها)، M = اللي بصمتها اتطابقت.
N=$(grep -c '' "$TMP/a.txt" || true)
[ "$N" -eq 0 ] && { echo "determinism: صفر ملف مقيس - لا شيء مقيس" >&2; exit 2; }
M=0
DIFFS=""
while IFS='|' read -r path ha sa ta; do
	hb=$(awk -F'|' -v p="$path" '$1==p{print $2}' "$TMP/b.txt")
	if [ -n "$hb" ] && [ "$ha" = "$hb" ]; then
		M=$((M+1))
	else
		DIFFS="$DIFFS
  $path
    بناء ١: $ha ($sa بايت، $ta)
    بناء ٢: ${hb:-<غايب>}"
	fi
done < "$TMP/a.txt"

# الحكم من M وحده: بصمة الثنائي مختلفة تعني أن البناء غير حتمي، والمصدر واحد.
if [ "$M" -lt "$N" ]; then
	echo "determinism: FAIL - $M من $N ملفًا تطابقت بين بناءين من نفس المصدر" >&2
	echo "  الملفات المختلفة: $DIFFS" >&2
	echo "  أول ما يُشتبه به: خطوة التجميد بتقرا أرشيفات من القرص. لو الفرق في الثنائي" >&2
	echo "  والهيدرات، فالتجميد اتعمل على حالة أرشيفات مختلفة لا على مصدر مختلف." >&2
	exit 1
fi
echo "determinism: OK - $M من $N ملفًا تطابقت بين بناءين من نفس المصدر (الثنائي $(hash_of "$BIN"))"
