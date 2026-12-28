#!/bin/sh
# تشغيل برنامج من ملف: المخرج كما هو، ورمز الخروج صفر.
. "$(dirname "$0")/cli-lib.sh"

run file "$ALIF" "$FIXTURES/ok.alif"
