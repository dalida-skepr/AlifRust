#!/bin/sh
# كل رمز alifRust* تحتاجه كائنات ++C يجب أن يعرّفه كائن أو مكتبة ثابتة في الرابط.
#
# السبب: cargo يعتبر الحزمة حديثة أحيانًا بينما libalif_*.a أقدم من المصدر بعد
# دمج، فيظهر العطل متأخرًا كـ«undefined reference to alifRust...» من داخل الرابط.
# هذا الفحص يقرأ الرموز فعليًا ويسمّي الناقص قبل أن يصل الأمر إلى linker.
set -u
cd "$(dirname "$0")/.."

objdir=linuxBuild/build/obj
[ -d "$objdir" ] || { echo "staticlib check: لا كائنات بعد ($objdir)"; exit 0; }

need=$(
    {
        find "$objdir" -name '*.o' -print0 2>/dev/null | xargs -0 nm -u 2>/dev/null
        find rust-port -name '*.o' -print0 2>/dev/null | xargs -0 nm -u 2>/dev/null
    } | awk '/ alifRust| _alifRust/ {print $NF}' | sort -u
)
[ -n "$need" ] || { echo "staticlib check: لا رموز رست مطلوبة"; exit 0; }

have=$(
    {
        find "$objdir" -name '*.o' -print0 2>/dev/null | xargs -0 nm 2>/dev/null
        find rust-port -name '*.o' -print0 2>/dev/null | xargs -0 nm 2>/dev/null
        find rust-port -name '*.a' -print0 2>/dev/null | xargs -0 nm 2>/dev/null
    } | awk '$2 ~ /^[TtWwDdBbRrVv]$/ {print $3}' | sort -u
)

needf=$(mktemp)
havef=$(mktemp)
printf '%s\n' "$need" > "$needf"
printf '%s\n' "$have" > "$havef"
missing=$(grep -Fxv -f "$havef" "$needf" 2>/dev/null)
rm -f "$needf" "$havef"
if [ -n "$missing" ]; then
    echo "STATICLIB CHECK FAILED: رموز تحتاجها ++C ولا يعرّفها كائن ولا مكتبة:"
    printf '%s\n' "$missing" | head -20
    echo "العلاج المعتاد: touch rust-port/<الحزمة>/src/lib.rs ثم cargo build --release فيها."
    exit 1
fi
echo "staticlib check: OK ($(printf '%s\n' "$need" | wc -l) رمزًا مطلوبًا، كلها معرّفة)"
