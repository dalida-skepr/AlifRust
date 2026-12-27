#!/bin/sh
# مشترك بين اختبارات الواجهة (tests/cli*.sh).
#
# كل اختبار يطبع سجلًّا نصيًّا: اسم الحالة، ورمز الخروج، وما كتبه البرنامج على
# المخرج وعلى مخرج الأخطاء، وعلامة <eof> بعد كل واحد منهما حتى يظهر الفرق لو
# نقص سطر جديد في آخره. ملف .expected يحمل السجل نفسه، وهو مسجَّل من بناء C++
# المرجعي.
#
# يُمرَّر البرنامج المُختبَر في ALIF. المسارات تُطبَّع حتى يصلح السجل لأي نسخة
# من المستودع: مسار البرنامج يصير <alif>، وجذر المستودع <repo>، ووسم المترجم في
# سطر النسخة [compiler].

ALIF="${ALIF:?ALIF must point at the binary under test}"
ROOT=$(cd "$(dirname "$0")/.." && pwd)
FIXTURES="$ROOT/tests/cli_fixtures"

CLI_TMP=$(mktemp -d) || exit 2
trap 'rm -rf "$CLI_TMP"' EXIT

norm() {
	sed -e "s|$ALIF|<alif>|g" -e "s|$ROOT|<repo>|g" -e 's|\[GCC [0-9.]*\]|[compiler]|'
}

print() {
	echo "--- $1"
	echo "exit: $2"
	echo "stdout:"
	norm <"$CLI_TMP/out"
	echo "<eof>"
	echo "stderr:"
	norm <"$CLI_TMP/err"
	echo "<eof>"
}

# run <name> <command...>            - بلا مدخلات
run() {
	name=$1
	shift
	"$@" </dev/null >"$CLI_TMP/out" 2>"$CLI_TMP/err"
	code=$?
	print "$name" "$code"
}

# run_stdin <name> <stdin file> <command...>
run_stdin() {
	name=$1
	input=$2
	shift 2
	"$@" <"$input" >"$CLI_TMP/out" 2>"$CLI_TMP/err"
	code=$?
	print "$name" "$code"
}
