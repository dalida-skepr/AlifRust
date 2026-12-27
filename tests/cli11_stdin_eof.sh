#!/bin/sh
# نهاية الإدخال فوراً (Ctrl-D على سطر فارغ): رمز الخروج ٢.
. "$(dirname "$0")/cli-lib.sh"

run_stdin eof_at_once /dev/null "$ALIF"
run_stdin dash_and_eof /dev/null "$ALIF" -
