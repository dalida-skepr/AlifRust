#!/bin/bash

# حارس التقاطع بين السجل والتشغيل.
#
# المشكلة اللي بيمنعها: `check-expected-source.sh` بيسأل «التوقّع هو اللي المرجع بيطبعه؟»،
# والبوابة بتسأل «بناءنا هو اللي التوقّع بيقوله؟». السؤالان منفصلان، فبرنامج ممكن يكون
# توقّعه مولَّدًا من ثنائي متقادم فيمرّ من البوابة للأبد. الحارس ده بيقفل الفتحة:
# **كل .expected بيختلف عن المرجع لازم يكون له سطر يعترف بيه** — إما
#   - `conformance_known_diffs.txt`  (`deliberate`): إحنا عارفين وعايزين، وليه سبب.
#   - `expected-source-open.txt`     (دَين): إحنا عارفين ومش عايزين، وله مالك.
# واللي في ولا واحد ⇒ البوابة تقف، لأنه انحراف محدش يعرفه.
#
# ⚠ المرجع غايب ⇒ `unmeasured` (rc=2) مش `FAIL`. حارس بيفشل لأن مرجعه مش موجود
# بيلقّن الناس إزاي يعطّلوه.
#
# ⚠ التكلفة: أول تشغيل ~٨٦ ثانية (بيشغّل المرجع على ~١١٠٠ برنامج). فبيكاش النتيجة
# بمفتاح (بصمة المرجع · مدخلات الشجرة · بصمة السجلين)، والتشغيل اللي بعده فوري.
set -u
ROOT="$(pwd)"
KD="scripts/conformance_known_diffs.txt"
OPEN="scripts/expected-source-open.txt"
CACHE="linuxBuild/build/.expected-source.cache"
REF="${ALIF_REFERENCE:-/workspace/refd4d/linuxBuild/build/alif-reference}"

if [ ! -x "$REF" ]; then
	echo "check-diff-registry: unmeasured - مفيش مرجع قابل للتنفيذ في $REF" >&2
	echo "check-diff-registry: التوقّعات مش متحققة النهاردة، والرقم مش حجّة على التقاطع" >&2
	exit 2
fi
[ -f "$KD" ] || { echo "check-diff-registry: FAIL - $KD غايب، مفيش سجل مرجعي" >&2; exit 1; }
[ -f "$OPEN" ] || { echo "check-diff-registry: FAIL - $OPEN غايب، مفيش سجل دَين (وملف فاضي مقبول)" >&2; exit 1; }

_key() {
	{
		md5sum "$REF" | cut -d' ' -f1
		git -C "$ROOT" ls-files -s -- tests 2>/dev/null | sha256sum | cut -d' ' -f1
		sha256sum "$KD" "$OPEN" 2>/dev/null | sha256sum | cut -d' ' -f1
		# الحارس نفسه جزء من المفتاح: لو اتغير منطق الفحص أو نطاق الملفات، الكاش البايت
		# بيدّي «ok» على فحص مش هو اللي اتعمل.
		sha256sum scripts/check-expected-source.sh scripts/check-diff-registry.sh 2>/dev/null | sha256sum | cut -d' ' -f1
	} | sha256sum | cut -d' ' -f1
}
KEY="$(_key)"

if [ -f "$CACHE" ] && [ "$(sed -n '1p' "$CACHE")" = "$KEY" ]; then
	_verdict="$(sed -n '2p' "$CACHE")"
	echo "check-diff-registry: كاش ($_verdict) - نفس المرجع ونفس التوقّعات ونفس السجلين"
	case "$_verdict" in
		ok) exit 0 ;;
		bad) sed -n '3,$p' "$CACHE" >&2; exit 1 ;;
		*) echo "check-diff-registry: FAIL - كاش مقروء غلط" >&2; exit 1 ;;
	esac
fi

_out="$(mktemp)"
bash scripts/check-expected-source.sh >"$_out" 2>&1
_rc=$?
if [ "$_rc" -eq 2 ]; then
	cat "$_out" >&2
	rm -f "$_out"
	echo "check-diff-registry: unmeasured - السكربت المصدر رجع ٢ (مرجع غايب أو بصمة غير معروفة)" >&2
	exit 2
fi

_bad=""
while IFS= read -r _line; do
	_name="$(printf '%s\n' "$_line" | sed -nE 's|^MISMATCH [^ ]*/([A-Za-z0-9_]+)\.alif:.*|\1|p')"
	[ -n "$_name" ] || continue
	# معلن؟
	awk -v n="$_name" '$1 == n && $2 == "deliberate" { f = 1 } END { exit !f }' "$KD" 2>/dev/null && continue
	# دَين مفتوح؟
	awk -v n="$_name" '$1 == n { f = 1 } END { exit !f }' "$OPEN" 2>/dev/null && continue
	_bad="$_bad $_name"
done < <(grep -E '^MISMATCH ' "$_out")

_n_bad=$(printf '%s\n' "$_bad" | wc -w)
_n_all=$(grep -cE '^MISMATCH ' "$_out")
_n_del=$(grep -cE '^DELIBERATE ' "$_out")
echo "check-diff-registry: مختلف=$_n_all · معلن=$_n_del · دَين=$(awk 'NF && $1 !~ /^#/ {c++} END {print c+0}' "$OPEN") · غير معترَف به=$_n_bad"
rm -f "$_out"

if [ "$_n_bad" -gt 0 ]; then
	_msg="غير معترَف به:$_bad"
	echo "$_msg" >&2
	for _n in $_bad; do
		echo "  - $_n: توقّعه مش اللي المرجع بيطبعه، ومش في $KD ولا في $OPEN" >&2
	done
	mkdir -p "$(dirname "$CACHE")" 2>/dev/null
	{ echo "$KEY"; echo bad; echo "$_msg"; } > "$CACHE" 2>/dev/null
	exit 1
fi
mkdir -p "$(dirname "$CACHE")" 2>/dev/null
{ echo "$KEY"; echo ok; } > "$CACHE" 2>/dev/null
exit 0
