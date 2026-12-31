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

OBJS=$(ls linuxBuild/build/obj/*/*.o linuxBuild/build/obj/*/*/*.o linuxBuild/build/*.o 2>/dev/null)
LIBS=$(ls rust-port/*/*.o rust-port/*/target/release/*.a 2>/dev/null)
[ -n "$OBJS$LIBS" ] || { echo "duplicate-symbols: لا كائنات - البناء أولًا" >&2; exit 2; }

# shellcheck disable=SC2086
nm -A --defined-only $OBJS $LIBS 2>/dev/null \
  | awk '$2 ~ /^[Tt]$/ && $3 ~ /^alifRust/ {print $3, $1}' \
  | sort -u > /tmp/dup-syms.$$ || exit 2

awk '{c[$1]++; f[$1]=f[$1]" "$2} END{for(n in c) if(c[n]>1) print n}' /tmp/dup-syms.$$ | sort -u > /tmp/dup-now.$$
rm -f /tmp/dup-syms.$$

if [ ! -f "$BASE" ]; then
	echo "duplicate-symbols: خط الأساس مفقود: $BASE" >&2
	exit 2
fi
NEW=$(comm -23 /tmp/dup-now.$$ "$BASE")
rm -f /tmp/dup-now.$$

if [ -n "$NEW" ]; then
	echo "duplicate-symbols: FAIL - رموز مكررة جديدة خارج خط الأساس:" >&2
	echo "$NEW" >&2
	exit 1
fi
echo "duplicate-symbols: OK - لا تكرار جديد خارج خط الأساس ($(wc -l < "$BASE") اسمًا قديمًا)"
