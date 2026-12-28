#!/bin/sh
# -ن و --نسخة: سطر النسخة على المخرج، ورمز الخروج صفر.
. "$(dirname "$0")/cli-lib.sh"

run version "$ALIF" -ن
run version_long "$ALIF" --نسخة
