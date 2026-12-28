#!/bin/sh
# خطأ نسق على المدخلات: لا يُقرأ ولا يُبلَّغ عنه، ورمز الخروج ٢.
. "$(dirname "$0")/cli-lib.sh"

run_stdin syntax_error_on_stdin "$FIXTURES/err.alif" "$ALIF"
