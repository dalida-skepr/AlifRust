#!/bin/bash
# فحص رموز وحدة نظام_التشغيل: كل اسم alifRustC_* تناديه posix.rs يجب أن يكون
# معرَّفًا في الثنائي. القائمة تُشتق من posix.rs، لا تُكتب بيد.
#
# الاستعمال: scripts/check-posix-entrypoints.sh <binary>
# على لينكس يُقرأ بـnm؛ فرع ويندوز (dumpbin /symbols) لم يُكتب بعد.
#
# ما يثبته: أن الاسم يُحلّ في الثنائي. وما لا يثبته: أن جسم رست هو الذي ينفّذ —
# ذلك يحتاج تخريبًا، ولا يُستشهد بهذا الفحص كدليل على نقل.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
BIN="${1:-$ROOT/linuxBuild/build/alif}"
SRC="$ROOT/rust-port/modules/src/posix.rs"

[ -f "$BIN" ] || { echo "check-posix: لا يوجد ثنائي: $BIN" >&2; exit 2; }
[ -f "$SRC" ] || { echo "check-posix: لا يوجد $SRC" >&2; exit 2; }

# أسماء تناديها رست
python3 - "$SRC" > /tmp/posix_called.txt <<'PY'
import re, sys
s = open(sys.argv[1], encoding='utf-8').read()
for n in sorted(set(re.findall(r'alifRustC_[A-Za-z0-9_]+', s))):
    print(n)
PY

# رموز الثنائي: معرَّفة (T) أو غير معرَّفة (U) — نريد المعرَّفة فقط
if command -v nm >/dev/null 2>&1 && nm "$BIN" >/dev/null 2>&1; then
	nm "$BIN" | awk '$2=="T"{print $3}' | sort -u > /tmp/posix_defined.txt
else
	echo "check-posix: nm لا يصلح لهذا الثنائي (ويندوز: استعمل dumpbin /symbols)" >&2
	exit 2
fi

missing=0
while read -r name; do
	grep -qx "$name" /tmp/posix_defined.txt || { echo "مفقود: $name"; missing=$((missing+1)); }
done < /tmp/posix_called.txt

total=$(wc -l < /tmp/posix_called.txt)
if [ "$missing" -ne 0 ]; then
	echo "check-posix: $missing من $total رمزًا مفقود في $BIN" >&2
	exit 1
fi
echo "check-posix: $total رمزًا كلها موجودة في $BIN"
