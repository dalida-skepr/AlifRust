#!/bin/bash
# فحص رموز الربط: كل رمز تطلبه كائناتنا ويخصّ مشروعنا يجب أن يكون معرَّفًا
# في كائن أو أرشيف من نفس البناء.
#
# السبب: `make alif_release` وحده لا يكشف كل undefined reference، لأن
# `freezemodule` هدف آخر بيربط نفس الأرشيفات. وأسوأ من كده: cargo مقتول في
# منتصف البناء يترك أرشيفًا جزئيًا **أحدث من مصدره**، فيعدّي
# `check-stale-objects.sh` ويُربط بلا شكوى حتى يسقط في هدف آخر. الفحص هنا
# يقارن الطلب بالتعريف مباشرة، فلا يعتمد على زمن ولا على هدف واحد.
#
# الاستخدام: scripts/check-link-symbols.sh [جذر الشجرة]
set -u
ROOT="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
cd "$ROOT" || exit 2

# كاتج البناء بيتغيّر تحت إيد الحارس: `nm` على كائن نصف مكتوب بيرجّع صفرًا لرمز
# معرَّف في المصدر، فيُقرأ «مفيش دليل» كأنه حكم. يُرفض القياس وقت بناء شغّال (2 = لم يُقس).
sh "$ROOT/scripts/build-in-progress.sh" || exit 2
BUILD=linuxBuild/build
[ -d "$BUILD" ] || { echo "check-link-symbols: لا بناء في $BUILD" >&2; exit 2; }

# ٠) اكتمال البناء: حارس على بناء ناقص = إنذار كاذب.
# بناء ناقص بيرفع «رموز غير معرَّفة» كلها رموز بيانات من كائنات لسه ما اتبنتش:
# الحارس محقّ في الفشل وغلط في السبب، وصاحب المسلك يفتّش في الكود.
#
# **العدد ليس الدليل**: `source/**/*.cpp` = 139 بينما الكائنات المبنية 136، لأن
# فلاتر الـMakefile تستبعد كائنات من الربط بالتصميم (`MODULES_FILTER` وحده يستبعد
# ستة). فمقارنة العددين تعطي «بناء ناقص» على كل بناء سليم - أي أن الحارس يُعطّل
# نفسه بنفسه ويطبع SKIP إلى الأبد، وهو أسوأ من فشل كاذب لأنه لا يُقرأ.
# الدليل الحقيقي ثلاث علامات لا تعتمد على عدّ:
#   (أ) `.d` بلا `.o` = ترجمة اتقطعت (‑MMD يكتب .d بجانب كل كائن)،
#   (ب) الثنائي غائب = الربط لم يحدث،
#   (ج) كائن أحدث من الثنائي = ربط قديم على كائنات جديدة.
orphans=$(find "$BUILD" -name '*.d' 2>/dev/null | while read -r d; do
	[ -f "${d%.d}.o" ] || printf '%s\n' "${d%.d}.o"
done | head -3)
BIN="$BUILD/alif"
if [ -n "$orphans" ]; then
	echo "check-link-symbols: SKIP - ترجمة مقطوعة بلا كائن: $(printf '%s ' $orphans)" >&2
	echo "  الفحص على بناء ناقص يبلّغ عن رموز من كائنات ما اتبنتش كأنها عيب ربط. أعد البناء أولًا." >&2
	exit 2
fi
if [ ! -x "$BIN" ]; then
	echo "check-link-symbols: SKIP - لا ثنائي في $BIN: الربط لم يحدث" >&2
	exit 2
fi
newer=$(find "$BUILD/obj" -name '*.o' -newer "$BIN" -print -quit 2>/dev/null)
if [ -n "$newer" ]; then
	echo "check-link-symbols: SKIP - كائن أحدث من الثنائي: $newer (ربط قديم)" >&2
	exit 2
fi
n_obj=$(find "$BUILD/obj" -name '*.o' 2>/dev/null | wc -l)
echo "check-link-symbols: البناء مكتمل - $n_obj كائنًا، كلها أقدم من الثنائي"

TMP=$(mktemp -d) || exit 2
trap 'rm -rf "$TMP"' EXIT

# ١) الرموز المطلوبة: من كائنات ++C التي تُربط فعلًا. كائنات متبقية في
# rust-port (مثل rust-port/types/bridges.o من إعداد بناء آخر) لا تدخل الربط،
# فعدّها هنا يعطي فشلًا كاذبًا.
find "$BUILD/obj" -name '*.o' -print0 2>/dev/null | xargs -0 -r nm -u 2>/dev/null \
	| awk '{print $NF}' | sort -u > "$TMP/undef_raw"

# ٢) نُبقي رموز مشروعنا فقط: alif* و _alif* — ضجيج libc وllvm لا يخصّنا.
grep -E '^_?alif' "$TMP/undef_raw" | sort -u > "$TMP/undef" || true

# ٣) الرموز المعرَّفة: كل كائنات ++C، كائنات rust-port، وكل أرشيفات رست.
{
	find "$BUILD/obj" -name '*.o' -print0 2>/dev/null | xargs -0 -r nm --defined-only 2>/dev/null
	find rust-port -maxdepth 2 -name '*.o' -print0 2>/dev/null | xargs -0 -r nm --defined-only 2>/dev/null
	find rust-port -name '*.a' -print0 2>/dev/null | xargs -0 -r nm --defined-only 2>/dev/null
	find "$BUILD" -maxdepth 1 -name '*.a' -print0 2>/dev/null | xargs -0 -r nm --defined-only 2>/dev/null
} | awk 'NF>=3 {print $NF}' | sort -u > "$TMP/def"

comm -23 "$TMP/undef" "$TMP/def" > "$TMP/missing"
n=$(wc -l < "$TMP/missing")
if [ "$n" -gt 0 ]; then
	echo "check-link-symbols: FAIL - $n رمزًا مطلوبًا وغير معرَّف:" >&2
	head -20 "$TMP/missing" >&2
	exit 1
fi
n=$(wc -l < "$TMP/undef")
if [ "$n" -eq 0 ]; then
	echo "check-link-symbols: لا شيء مقيس - صفر رمز مطلوب (لا كائنات ++C في البناء)" >&2
	exit 2
fi
echo "check-link-symbols: OK - $n رمزًا مطلوبًا، كلها معرَّفة"
