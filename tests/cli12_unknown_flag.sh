#!/bin/sh
# خيار غير معروف: رسالة الخطأ والاستخدام على مخرج الأخطاء، ورمز الخروج ١.
. "$(dirname "$0")/cli-lib.sh"

run unknown_flag "$ALIF" --ماذا
run unknown_flag_before_file "$ALIF" --ماذا "$FIXTURES/ok.alif"
