#!/bin/sh
# شاهد دائم لمسارات الخطأ: الكوربس يقارن خرجًا مطبوعًا، ورسالة الخطأ تخرج على stderr
# وتوقف البرنامج — فلا يقارنها شيء. هذا السكربت يقارن stderr + rc + السطر/العمود.
#
# الاستخدام: run.sh <المرجع> <ثنائينا>
# يطبع PASS/FAIL لكل برنامج، ويخرج 0 فقط لو كلهم PASS.
set -u
REF=${1:-}
OURS=${2:-}
if [ -z "$REF" ] || [ -z "$OURS" ]; then
	echo "usage: run.sh <reference-binary> <our-binary>" >&2
	exit 2
fi
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
fail=0
checked=0
for f in "$HERE"/*.alif; do
	[ -f "$f" ] || continue
	checked=$((checked + 1))
	# المسارات تُطبَّع إلى <repo> لأن الرسالة تطبع اسم الملف كما مُرّر.
	ro=$(cd "$ROOT" && "$REF"  "$f" 2>&1; echo "rc=$?")
	oo=$(cd "$ROOT" && "$OURS" "$f" 2>&1; echo "rc=$?")
	ro=$(printf '%s\n' "$ro" | sed "s|$ROOT|<repo>|g")
	oo=$(printf '%s\n' "$oo" | sed "s|$ROOT|<repo>|g")
	if [ "$ro" = "$oo" ]; then
		echo "PASS $(basename "$f")"
	else
		fail=$((fail + 1))
		echo "FAIL $(basename "$f")"
		printf '%s\n' "$ro" | sed 's/^/  ref  | /'
		printf '%s\n' "$oo" | sed 's/^/  ours | /'
	fi
done
# حارس بلا قياس: صفر برنامج ليس نجاحًا.
if [ "$checked" -eq 0 ]; then
	echo "error-paths: لا برنامج — الفحص لم يقس شيئًا" >&2
	exit 2
fi
echo "error-paths: $checked برنامجًا · $fail فشل"
[ "$fail" -eq 0 ]
