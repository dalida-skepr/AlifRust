#!/bin/sh
# خيار غير معروف: رمز الخروج ١، لا شيء على المخرج القياسي، والاستخدام على مخرج الأخطاء.
#
# العيب ١٦ في عيوب-الـ-C++-الأصلية.md: بناء C++ يطبع «خيار غير معروف» أربع مرات على
# سطر واحد بلا اسم الخيار (لأن الدليل تقدّم قبل الصيغة)، ومسار رست يطبع الاسم مرة
# واحدة في كل سطر. الاختلاف مقصود بقرار ٢٧ ديسمبر: لا يُقلَّد عيب التشخيص، ويُثبَّت
# هنا الشكل الذي يراه المستخدم من مسار رست، مع بقاء رمز الخروج والمخرج القياسي
# وسطر الاستخدام كما هي في المرجع - فهذه ليست العيب.
. "$(dirname "$0")/cli-lib.sh"

present() {
	if grep -q "$2" "$CLI_TMP/err"; then
		echo "$1: present"
	else
		echo "$1: absent"
	fi
}

check_unknown() {
	name=$1
	shift
	"$@" </dev/null >"$CLI_TMP/out" 2>"$CLI_TMP/err"
	code=$?
	echo "--- $name"
	echo "exit: $code"
	echo "stdout:"
	norm <"$CLI_TMP/out"
	echo "<eof>"
	echo "stderr:"
	# الحضور لا العدد: بناء C++ يكرّر الرسالة أربعًا على سطر واحد، ومسار رست يطبعها
	# في ثلاثة أسطر - والعدد نفسه هو ما يختلف. العيب ١٦.
	present "unknown-flag" "خيار غير معروف"
	present "usage" "طريقة_الاستخدام"
	present "help-hint" "alif -م"
	echo "<eof>"
}

check_unknown unknown_flag "$ALIF" --ماذا
check_unknown unknown_flag_before_file "$ALIF" --ماذا "$FIXTURES/ok.alif"
