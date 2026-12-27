#!/bin/sh
# ملف فيه خطأ نسق: التتبع على مخرج الأخطاء، ورمز الخروج ١.
. "$(dirname "$0")/cli-lib.sh"

run syntax_error "$ALIF" "$FIXTURES/err.alif"
