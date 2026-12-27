#!/bin/sh
# مدخلات فارغة (ملف صفري الطول): رمز الخروج ٢ ولا مخرج.
# لا يوجد طرفية تفاعلية في هذه النسخة، والمدخلات لا تُقرأ إطلاقاً.
. "$(dirname "$0")/cli-lib.sh"

: >"$CLI_TMP/empty"
run_stdin empty_stdin "$CLI_TMP/empty" "$ALIF"
