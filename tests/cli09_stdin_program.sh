#!/bin/sh
# برنامج سليم على المدخلات: لا يُنفَّذ ولا يُقرأ، ورمز الخروج ٢.
. "$(dirname "$0")/cli-lib.sh"

run_stdin program_on_stdin "$FIXTURES/ok.alif" "$ALIF"
