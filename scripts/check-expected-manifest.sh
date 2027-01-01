#!/bin/bash
# فحص رخيص: هل تغيّر أي .expected من غير أن يُعاد اشتقاقه؟
# scripts/check-expected-source.sh هو الفحص الكامل (يعيد تشغيل المرجع على ٩٠٠ برنامج)،
# وهذا السكربت يثبت أن الفحص الكامل جرى بعد آخر تعديل: بيقارن بصمات كل ملفات .expected
# بملف البصمات المسجَّل. أي اختلاف معناه أن .expected تعدّل ولم يُعَد اشتقاقه.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2
MANIFEST="scripts/expected-manifest.sha256"
if [ "${1:-}" = "--record" ]; then
	find tests examples -name '*.expected' -type f | LC_ALL=C sort | xargs sha256sum > "$MANIFEST"
	echo "recorded $(grep -c '' "$MANIFEST") expectations in $MANIFEST"
	exit 0
fi
if [ ! -f "$MANIFEST" ]; then
	echo "no manifest at $MANIFEST - run: bash scripts/check-expected-manifest.sh --record" >&2
	exit 2
fi

# الفحص الثاني: نفس الغلطة **قبل** أن تدخل، لا بعد ما تحصل. الأول يسأل «هل تغيّر
# .expected بلا إعادة اشتقاق؟»؛ هذا يسأل «هل دخل كوميت فيه .expected بلا سطر مانيفست
# في نفس الكوميت؟». سببه مقيس: cont36 ثم cont37 في يوم واحد، والاثنان من سبب واحد -
# التسجيل خطوة يدوية بعد الشاهد. الذاكرة تفشل، فالخطوة تُفرض.
# وموضعه هنا لا بعد المقارنة: فحص يوضع بعد exit 0 على المطابقة لا يُنفَّذ في الحالة
# التي يمنعها.
# الحافة: مستودع بلا سلف (أول كوميت) أو clone سطحي - لا شيء يُقارن به، فيُقال ذلك
# ويُكمَل؛ الصمت هنا كان سيُقرأ «لا شاهد جديد» وهو لم يفحص.
if git -C "$ROOT" rev-parse --git-dir >/dev/null 2>&1 && git -C "$ROOT" rev-parse -q --verify HEAD~1 >/dev/null 2>&1; then
	changed_exp=$(git -C "$ROOT" diff --name-only HEAD~1 HEAD -- '*.expected' | grep -c . || true)
	changed_man=$(git -C "$ROOT" diff --name-only HEAD~1 HEAD -- "$MANIFEST" | grep -c . || true)
	if [ "${changed_exp:-0}" -gt 0 ] && [ "${changed_man:-0}" -eq 0 ]; then
		echo "MISMATCH: الكوميت الأخير فيه $changed_exp ملف .expected بلا تحديث $MANIFEST في نفس الكوميت" >&2
		git -C "$ROOT" diff --name-only HEAD~1 HEAD -- '*.expected' | head -5 | sed 's/^/  /' >&2
		echo "  شاهد جديد بلا سطر مانيفست - سجّله في نفس الكوميت: bash scripts/check-expected-manifest.sh --record" >&2
		exit 1
	fi
else
	echo "expected manifest: لا مستودع أو لا سلف لـHEAD (شجرة مُصدَّرة، أول كوميت، أو clone سطحي) - فحص «نفس الكوميت» تخطّى، وفحص الشجرة جرى"
fi
current=$(mktemp)
find tests examples -name '*.expected' -type f | LC_ALL=C sort | xargs sha256sum > "$current"
if diff -q "$MANIFEST" "$current" > /dev/null; then
	echo "expected manifest matches: $(grep -c '' "$MANIFEST") files"
	rm -f "$current"
	exit 0
fi
# العدد أولًا: `sed -n '1,20p'` وحده كان يخفي الحجم — 115 ملفًا ناقصًا بدا كأنه 12 سطرًا.
cut -c67- "$MANIFEST" | LC_ALL=C sort > "$current.rec"
cut -c67- "$current" | LC_ALL=C sort > "$current.now"
n_add=$(comm -13 "$current.rec" "$current.now" | grep -c '' || true)
n_del=$(comm -23 "$current.rec" "$current.now" | grep -c '' || true)
rm -f "$current.rec" "$current.now"
echo "MISMATCH: an .expected changed without re-deriving it from the reference" >&2
echo "  المسجَّل $(grep -c '' "$MANIFEST") · الموجود $(grep -c '' "$current") · ناقص من السجل $n_add · في السجل وغير موجود $n_del" >&2
diff "$MANIFEST" "$current" | sed -n '1,20p' >&2
echo "run scripts/check-expected-source.sh, then record with --record in the same commit" >&2
rm -f "$current"
exit 1
