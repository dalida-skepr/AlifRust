#!/bin/sh
# يفشل إن كان في مكتبة رست الساكنة ناقصًا رمزٌ يصرّح به مستدعٍ ++C.
#
# السبب: cargo قد يعدّ المكتبة حديثة بينما ملف .a أقدم من المصدر المدموج، فيصل
# البناء إلى الربط برسائل "undefined reference" لأسماء موجودة نصًّا في lib.rs.
# الخطأ يظهر على بعد ثلاث طبقات من سببه، وقد دفع ثمنه مساران في ليلة واحدة.
#
# الاستعمال: scripts/check-rust-staticlibs.sh
# يخرج بالحالة 1 ويطبع الأسماء الناقصة لكل مكتبة.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 2

missing=0
check() {
    lib=$1; shift
    [ -f "$lib" ] || { echo "check-rust-staticlibs: لا مكتبة في $lib" >&2; missing=$((missing+1)); return; }
    have=$(nm --defined-only "$lib" 2>/dev/null | awk '$2=="T"{print $3}')
    for sym in "$@"; do
        if ! printf '%s\n' "$have" | grep -qx "$sym"; then
            echo "check-rust-staticlibs: $lib ينقصه $sym" >&2
            missing=$((missing+1))
        fi
    done
}

check rust-port/ustr/target/release/libalif_ustr.a \
    alifRustUStr_subString alifRustUStr_concat alifRustUStr_join alifRustUStr_joinArray \
    alifRustUStr_compareWithASCIIString alifRustUStr_equalToASCIIString \
    alifRustUStr_fastFill alifRustUStr_fill alifRustUStr_partition alifRustUStr_rpartition \
    alifRustUStr_replace alifRustUStr_hash alifRustUStr_compare alifRustUStr_formatTo

if [ "$missing" -ne 0 ]; then
    echo "check-rust-staticlibs: $missing رمزًا ناقصًا - المس المكتبة المصدر وأعد البناء (touch ثم cargo build)" >&2
    exit 1
fi
echo "check-rust-staticlibs: كل الرموز المصرَّح بها موجودة"
