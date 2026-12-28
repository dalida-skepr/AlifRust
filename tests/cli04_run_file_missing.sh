#!/bin/sh
# ملف غير موجود: رسالة على المخرج، ورمز الخروج ٢.
. "$(dirname "$0")/cli-lib.sh"

run missing_file "$ALIF" "$FIXTURES/no_such_file.alif"
