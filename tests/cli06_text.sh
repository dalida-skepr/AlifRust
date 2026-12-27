#!/bin/sh
# -ص: برنامج يُمرَّر كنص.
#
# برنامج ناجح لا يطبع شيئاً عبر أنبوب، لأن مخرج لغة ألف لا يُفرَّغ في هذا
# المسار (AlifRun.cpp)، والبرنامج نفسه يعمل: الخطأ يصل على مخرج الأخطاء.
# هذا سلوك المرجع، ولا يُصلح هنا.
. "$(dirname "$0")/cli-lib.sh"

run text_program "$ALIF" -ص 'اطبع(7)'
run text_empty "$ALIF" -ص ''
run text_syntax_error "$ALIF" -ص 'اطبع('
run text_name_error "$ALIF" -ص 'اكتب("س")'
