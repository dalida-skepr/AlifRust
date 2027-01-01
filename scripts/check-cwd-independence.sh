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
# مسار نسبي كان بيفشل بعد `cd` للمجلد المؤقت بـ`No such file`، والحارس يعلن «الثنائي لا
# يعمل من مجلد خارج الشجرة» - تشخيص مضلِّل: العيب في الاستدعاء لا في الكود. يُثبَّت مطلقًا
# مرة واحدة، بعد فحص الوجود ليبقى المسار في رسالة الغياب كما أُعطي.
BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"
[ -f "$PROG" ] || { echo "cwd-independence: لا برنامج $PROG - لا شيء مقيس" >&2; exit 2; }
TMPD=$(mktemp -d)
ERRF=$(mktemp)
cp "$PROG" "$TMPD/prog.alif"
# stderr في ملف منفصل، لا مدموجًا في المقارنة: عدّاد مؤقت في الثنائي بيطبع على stderr كان
# بيكسر الحارس بنفس رسالة «لا يعمل من مجلد خارج الشجرة»، والثنائي سليم. المقارنة على stdout
# وحده، وstderr يُعرض عند الفشل بدل ما يُخفى.
out=$(cd "$TMPD" && "$BIN" "$TMPD/prog.alif" 2>"$ERRF")
rc=$?
err=$(head -5 "$ERRF")
errn=$(grep -c '' "$ERRF" || true)
want=$(sed -e "s|<repo>|$ROOT|g" "$EXP")
rm -rf "$TMPD"
rm -f "$ERRF"
if [ "$out" != "$want" ]; then
	echo "cwd-independence: FAIL - الثنائي لا يعمل من مجلد خارج الشجرة (rc=$rc)" >&2
	echo "  من مجلد مؤقت كان المتوقع خرج $PROG، والخرج الفعلي:" >&2
	printf '%s\n' "$out" | head -3 >&2
	if [ "$errn" -gt 0 ]; then
		echo "  وعلى stderr ($errn سطرًا):" >&2
		printf '%s\n' "$err" >&2
	fi
	echo "  الفشل يقع قبل حساب مسار البحث أصلًا، فلا تبدأ من pathconfig.rs." >&2
	echo "  مصدر الرسالة: build/obj/AlifCore/Objects/GetPath.o و InitConfig.o — والنص عريض UTF-32،" >&2
	echo "  فلا يظهر في grep على المصدر ولا في strings؛ استخدم objdump -s على .rodata." >&2
	echo "  قاعدة المرجع: اصعد من مجلد التنفيذ حتى أول مجلد فيه library/." >&2
	echo "  قيم تهيئتنا عند الفشل: prefix=\"/\" exec_prefix=\"/\" executable=\"\" moduleSearchPaths=[\"/\",\"/\"]." >&2
	exit 1
fi
[ "$errn" -eq 0 ] || echo "cwd-independence: ملاحظة - الثنائي كتب $errn سطرًا على stderr والخرج مطابق (لا يُفشل الحارس)"
echo "cwd-independence: OK - الثنائي عمل من مجلد مؤقت بمسارات مطلقة"
