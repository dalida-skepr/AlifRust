#!/bin/bash
# حارس: الثنائي يعمل من أي مجلد، لا من جذر الشجرة وحده.
# السبب: `run-tests.sh` بيشغّل كل برنامج من جذر الشجرة، فجذر المكتبة عندنا كان
# الـcwd — يعني `library/` موجود بالصدفة، وكل بوابة خضرا. من `/tmp` بيفشل بـ
# «فشل استيراد مكتبة الترميزات» والمرجع بيعمل. الاعتماد على البيئة مستحيل يظهر
# في بوابة بتشغّل من الجذر، فالحارس ده بيشغّل برنامجًا واحدًا من مجلد مؤقت.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${1:-$ROOT/linuxBuild/build/alif}"
PROG="$ROOT/tests/conformance/01_arith.alif"
EXP="$ROOT/tests/conformance/01_arith.expected"
[ -x "$BIN" ] || { echo "cwd-independence: لا ثنائي $BIN - لا شيء مقيس" >&2; exit 2; }
[ -f "$PROG" ] || { echo "cwd-independence: لا برنامج $PROG - لا شيء مقيس" >&2; exit 2; }
TMPD=$(mktemp -d)
cp "$PROG" "$TMPD/prog.alif"
out=$(cd "$TMPD" && "$BIN" "$TMPD/prog.alif" 2>&1)
want=$(sed -e "s|<repo>|$ROOT|g" "$EXP")
rm -rf "$TMPD"
if [ "$out" != "$want" ]; then
	echo "cwd-independence: FAIL - الثنائي لا يعمل من مجلد خارج الشجرة" >&2
	echo "  من $TMPD كان المتوقع خرج $PROG، والخرج الفعلي:" >&2
	printf '%s\n' "$out" | head -3 >&2
	echo "  المشتبه الحيّ: program_full_path المبني من alifRustC_cfgStr(config, F_EXECUTABLE) في" >&2
	echo "  rust-port/runtime/src/pathconfig.rs:118 — لو فاضي أو نسبي، كل اشتقاق مسار يرجع للـcwd." >&2
	echo "  (exec_prefix = null ليس السبب: المرجع نفسه يُبنى بـ EXEC_PREFIX nullptr ويعمل.)" >&2
	exit 1
fi
echo "cwd-independence: OK - الثنائي عمل من مجلد مؤقت بمسارات مطلقة"
