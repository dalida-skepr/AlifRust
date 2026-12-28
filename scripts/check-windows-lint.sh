#!/bin/bash
# لنت قبل الدفع: ما لا يوجد على MSVC في الأسطر المضافة.
#
# الفحص الكامل بـ-D_WINDOWS مستحيل على لينكس (winapifamily.h من SDK ويندوز)، لكن
# ما أسقط بناء ويندوز مرتين كان معرّفات لا وجود لها هناك: ssize_t وwrite في مرة،
# وsched.h في أخرى. هذا يقرأ الأسطر المضافة فقط، ويتجاهل ما يقع داخل حارس
# #ifdef _WINDOWS، فلا يعترض على شيفرة مقصورة على لينكس عن قصد.
#
#   bash scripts/check-windows-lint.sh [ref]   # الافتراضي origin/main
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2
REF=${1:-origin/main}

if ! git rev-parse --verify -q "$REF" >/dev/null; then
	echo "check-windows-lint: لا مرجع $REF" >&2
	exit 2
fi

# الرموز التي لا تُصرَّف على MSVC أو لا وجود لها فيه.
TOKENS='ssize_t|unistd\.h|sys/socket\.h|sys/mman\.h|sys/time\.h|dlfcn\.h|pthread\.h|sched\.h|dirent\.h|<cxxabi\.h>|\bdlopen\s*\(|\bfork\s*\(|\bpipe\s*\('

bad=0
while IFS= read -r entry; do
	file=${entry%%:*}
	rest=${entry#*:}
	line=${rest%%:*}
	# الحارس: آخر ثلاثة أسطر قبل السطر المضاف
	start=$((line > 3 ? line - 3 : 1))
	ctx=$(sed -n "${start},${line}p" "$file" 2>/dev/null)
	if echo "$ctx" | grep -qE '#\s*(if|ifdef|ifndef|elif|else).*_WINDOWS'; then
		continue
	fi
	echo "check-windows-lint: $file:$line قد لا يُصرَّف على ويندوز:"
	echo "    $(sed -n "${line}p" "$file" | sed 's/^[[:space:]]*//')"
	bad=$((bad+1))
done < <(git diff -U0 "$REF"...HEAD -- '*.cpp' '*.h' 2>/dev/null \
	| grep -E '^\+' | grep -v '^+++' \
	| sed 's/^+//' > /tmp/.winlint.added
	# نمرّ على الملفات لا على الأسطر: نحتاج أرقام الأسطر من الفرق نفسه
	git diff -U0 "$REF"...HEAD -- '*.cpp' '*.h' 2>/dev/null \
	| awk '/^\+\+\+ b\//{f=substr($0,7)} /^@@/{match($0,/\+[0-9]+/); n=substr($0,RSTART+1,RLENGTH-1)+0; next} /^\+/{print f":"n":"$0; n++} ' \
	| grep -E ":(.*($TOKENS))" | grep -vE ':[0-9]+:\+[[:space:]]*(//|\*|/\*)' | sed -E 's/^([^:]+:[0-9]+):.*/\1/')

if [ "$bad" -eq 0 ]; then
	echo "check-windows-lint: نظيف - لا رمز غير متاح على ويندوز في الأسطر المضافة"
	exit 0
fi
echo "check-windows-lint: $bad سطرًا يحتاج حارسًا أو بديلًا"
exit 1
