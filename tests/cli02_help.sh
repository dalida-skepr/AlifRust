#!/bin/sh
# -م و --مساعدة: رسالة المساعدة كاملة، ورمز الخروج صفر.
. "$(dirname "$0")/cli-lib.sh"

run help "$ALIF" -م
run help_long "$ALIF" --مساعدة
