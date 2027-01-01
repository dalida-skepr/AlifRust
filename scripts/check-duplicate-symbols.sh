#!/bin/sh
# حارس الرموز المكررة: رمز `extern "C"` معرَّف في أكثر من كائن = عيب صامت.
#
# سطر الربط يحمل `-Wl,--allow-multiple-definition`، فتعريفان لنفس الاسم لا يُنتجان
# خطأ: يفوز أحدهما حسب ترتيب الأوبجكتات، ويُهمل الآخر بهدوء. حدث مرتين في يوم واحد
# (٣١ ديسمبر): `longBothAreCompact`/`longIsCompact`/`longDigitCount` في `la-9`،
# ثم `alifRustC_objects_errSetString` بتوقيعين مختلفين في `bridges.cpp:693`
# و`bridges_numeric.cpp:35` - فازت النسخة الرقمية، وكل نداء يمرّر مؤشر استثناء
# قُصِّر إلى عدد صحيح. لا البناء ولا `nm` على الثنائي يكشفان هذا: الربط يحسمه أولًا.
#
# الفحص يقرأ الكائنات والأرشيفات، لا الثنائي.
#
# خط الأساس (`duplicate-symbols-baseline.txt`): التكرارات القائمة يوم إدخال الحارس.
# أكثرها نسخ `objcopy --redefine-sym` (`*_rustc.o`) لأوبجكتات ++C نفسها، وبعضها
# مساعدات مشتركة بين حزم رست (`bridges.o` في كل حزمة). كلها تُرحَّل للمراجعة، لكن
# لا تُفشل البوابة اليوم - حارس يفشل على ٣٤ اسمًا قديمًا لا يُقرأ.
# **الجديد وحده يُفشل.** أي اسم يظهر خارج خط الأساس = تعريف مزدوج أُدخل الآن.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2
BASE="scripts/duplicate-symbols-baseline.txt"

# الأنماط ثابتة العمق، وكائن `obj/AlifCore/Objects/dtoa/DoubleToASCII.o` على أربع
# مستويات فما كانش مطابقًا لأي نمط: الحارس كان يطبع OK وهو لم يفحصه. `find` بلا عمق
# ثابت - وهو الحارس الوحيد الذي يكشف الرموز المكررة التي `--allow-multiple-definition`
# يخفيها، وصنف العيب ده وقع مرتين في يوم واحد.
OBJS=$(find linuxBuild/build/obj -name '*.o' 2>/dev/null; ls linuxBuild/build/*.o 2>/dev/null)
# `rust-port/all` كرْتة تجميع: أرشيفها يحوي نسخًا من رموز كل الكرْتات، فمقارنته
# بأرشيفاتها الأم تُنتج "تكرارًا" في كل رمز بحكم التصميم. لا يُربط في الشجرة، فيُستثنى.
LIBS=$(ls rust-port/*/*.o rust-port/*/target/release/*.a 2>/dev/null | grep -v '^rust-port/all/')
[ -n "$OBJS$LIBS" ] || { echo "duplicate-symbols: لا كائنات - البناء أولًا" >&2; exit 2; }

# shellcheck disable=SC2086
nm -A --defined-only $OBJS $LIBS 2>/dev/null \
  | awk '$2 ~ /^[Tt]$/ && $3 ~ /^alifRust/ {f=$1; sub(/:[0-9a-fA-F]+$/, "", f); print $3, f}' \
  | sort -u > /tmp/dup-syms.$$ || exit 2

# القائمة الحالية: الاسم ثم ملفاته، لا الاسم وحده. الاسم وحده يقول «فيه تكرار»
# ولا يقول أين، فقائمة تولّدت على شجرة لا تصلح لشجرة أخرى.
awk '{c[$1]++; if(!($1 in f)) f[$1]=$2; else if(index(f[$1],$2)==0) f[$1]=f[$1]","$2}
     END{for(n in c) if(c[n]>1) print n" "f[n]}' /tmp/dup-syms.$$ | sort > /tmp/dup-now.$$
rm -f /tmp/dup-syms.$$

if [ ! -f "$BASE" ]; then
	echo "duplicate-symbols: خط الأساس مفقود: $BASE" >&2
	exit 2
fi

# الاسم في الشجرة وليس في خط الأساس = تكرار أُدخل الآن → فشل.
# الاسم في خط الأساس وليس في الشجرة = تكرار أُزيل → تحذير، ويُشال من القائمة.
sort "$BASE" > /tmp/dup-base.$$
NEW=$(comm -23 /tmp/dup-now.$$ /tmp/dup-base.$$)
GONE=$(comm -13 /tmp/dup-now.$$ /tmp/dup-base.$$)
rm -f /tmp/dup-base.$$
rm -f /tmp/dup-now.$$

if [ -n "$GONE" ]; then
	echo "duplicate-symbols: WARN - أسماء في خط الأساس لم تعد مكررة (شيلها من $BASE):" >&2
	echo "$GONE" >&2
fi
if [ -n "$NEW" ]; then
	echo "duplicate-symbols: FAIL - تكرار جديد خارج خط الأساس (الاسم وملفاته):" >&2
	echo "$NEW" >&2
	exit 1
fi
echo "duplicate-symbols: OK - لا تكرار جديد خارج خط الأساس ($(wc -l < "$BASE") اسمًا قديمًا)"
