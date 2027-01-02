#!/bin/bash

# تحقُّق بالنسب: في ٢٠٢٧-٠١-٠١ اشتُغل الـ١١٢٤ برنامج على مرجع مبني من `d4d5688c`
# (md5 164af019) في مجلد جانبي: ١٠٨٩ مطابق، ٢٩ مختلف ومعلن، ٠ غير معلن، ١٩ غير قابل للقياس.
# التفاصيل في documents/corpus-provenance.md. البصمات تحت ما اتغيّرتش.
# كل ملف .expected يجب أن يكون قابلاً لإعادة الاشتقاق من المرجع المجمّد، إلا ما سُجّل
# افتراقًا مقصودًا بسبب مكتوب. هذا السكربت يجيب السؤال الذي لا تسأله البوابة: البوابة
# تقارن بناءنا بالتوقّع، ولا تقارن التوقّع بالمرجع. فثنائي متقادم استُخدم مرة لتوليد
# توقّع يمرّ من البوابة إلى الأبد.
#
# القاعدة: .expected يُولَّد من مرجع من القائمة المعروفة تحت، عبر norm نفسه.
#
# ⚠ البصمة تُقارن فعلًا. الحارس الذي يطبع بصمة ولا يقارنها يقبل أي ثنائي قابل
# للتنفيذ ويقول «قبل» — وده أسوأ من حارس غائب، لأنه يُقرأ كتغطية. فثنائي غير معروف
# في القائمة يفشل، إلا لو شُغّل بـALIF_REFERENCE_UNVERIFIED=1، وساعتها يقول صريحًا
# إن النتيجة ليست حجّة.
set -u
ROOT="$(pwd)"

# المراجع المعروفة:
#   164af019a7da7f60fb72d0c2d63d8c30 - المرجع الموثَّق في هذا التعليق سابقًا (من d4d5688c، غير موجود على الجهاز)
#   c6b7d52a6776c41ccaffe8c3f204af7a - حزمة المرجع (/workspace/ref/refpkg/refpkg/alif)، وهي التي اشتُقّ منها الكوربس الحالي
#   7ec2ace6e81ad038a6ec02ba6363f619 - بناء نظيف من d4d5688c (/workspace/refbuild)
# ⚠ مرجع قانوني واحد (٢٠٢٧-٠١-٠٢). القايمة كانت تلات بصمات، والقياس على الـ١١٤٨ برنامج
# بيقول إن `7ec2ace6` و`c6b7d52a` **بيختلفوا في ٦ برامج بالظبط** — وهما نفس الستّة اللي
# كانوا «دَينًا» في expected-source-open.txt. يعني خلاف «مين صح» كان خلاف مرجع، مش سلوك.
#   - `164af019` (بناء d4d5688c، اللي الكوربس الأصلي اتسجّل عليه): **مش موجود على الجهاز**،
#     فبقاؤه في القايمة بيوهم بتغطية مش موجودة.
#   - `c6b7d52a` (`/workspace/ref/refpkg`): الشجرة نفسها بتقول «مصدره مجهول، بلا كوميت».
#     قبول مرجع مجهول المصدر في حارس بيقيس الانحراف بيخلّي الحارس نفسه غير موثوق.
#   - `7ec2ace6`: بناء نظيف من `d4d5688c`، موجود في `/workspace/refd4d` و`/workspace/refbuild`،
#     وهو المرجع القانوني حسب known-limits.md. **ده الوحيد المقبول.**
KNOWN_MD5="
7ec2ace6e81ad038a6ec02ba6363f619
"

REF="${ALIF_REFERENCE:-/workspace/refd4d/linuxBuild/build/alif-reference}"
if [ ! -x "$REF" ]; then
	echo "no reference binary at $REF - set ALIF_REFERENCE" >&2
	exit 2
fi
got_md5=$(md5sum "$REF" | cut -d' ' -f1)
echo "reference: $REF md5 $got_md5"
if ! printf '%s\n' $KNOWN_MD5 | grep -qx "$got_md5"; then
	if [ "${ALIF_REFERENCE_UNVERIFIED:-0}" = "1" ]; then
		echo "WARN: بصمة المرجع غير معروفة ($got_md5) - شُغّل بـALIF_REFERENCE_UNVERIFIED=1، فالنتيجة ليست حجّة" >&2
	else
		echo "FAIL: بصمة المرجع غير معروفة: $got_md5" >&2
		echo "      المعروف: $(printf '%s ' $KNOWN_MD5)" >&2
		echo "      لو الثنائي مرجع فعلًا، شغّل بـALIF_REFERENCE_UNVERIFIED=1 وقُل في التقرير إن البصمة مش متحققة." >&2
		exit 2
	fi
fi

# برامج لها .expected وما لهاش .alif بالتصميم (اختبارات واجهة سطر الأوامر تُغذّى
# بأعلام أو مدخل قياسي). الاستثناء مكتوب لا صامت: كل سطر لازم يكون موجودًا فعلًا،
# وما يكونش له .alif، وإلا القائمة نفسها بايتة.
EXCLUDE_FILE="scripts/expected_without_program.txt"
excluded=0
if [ -f "$EXCLUDE_FILE" ]; then
	while IFS= read -r line; do
		case "$line" in ''|'#'*) continue ;; esac
		excluded=$((excluded + 1))
		if [ ! -f "$line" ]; then
			echo "FAIL: $line مذكور في $EXCLUDE_FILE ومش موجود - القائمة بايتة" >&2
			exit 1
		fi
		if [ -f "${line%.expected}.alif" ]; then
			echo "FAIL: $line له .alif - لازم يُقاس، فما ينفعش يكون مستثنى" >&2
			exit 1
		fi
	done < "$EXCLUDE_FILE"
else
	echo "FAIL: $EXCLUDE_FILE مش موجود - الاستثناء لازم يكون مكتوبًا" >&2
	exit 1
fi

norm() { sed -e "s|$ROOT|<repo>|g" -e "s|0x[0-9a-fA-F]\{6,\}|<addr>|g"; }
bad=0
checked=0
# النطاق: كل مجلد فيه برامج بيشغّلها المستخدم أو البوابة — conformance · builtins · examples
# (الأمثلة المشحونة: لو واحد فيهم اتغيّر ومحدش شاف، المستخدم هو اللي بيكتشفها) · tests.
# ⚠ `tests/reference-crashes/` **بره النطاق بالتصميم**: المرجع بينهار على الستّة (قياس
# ٢٠٢٧-٠١-٠٢: ٦×rc=139، والبورت بيرجّع ٠)، فمفيش توقّع قابل للاشتقاق منه. والبوابة
# ما بتشغّلهمش أصلًا. الاستثناء مكتوب هنا مش صامت، ومذكور في expected-source-open.txt.
for exp in tests/conformance/*.expected tests/builtins/*.expected examples/*.expected tests/*.expected; do
	[ -f "$exp" ] || continue
	t="${exp%.expected}.alif"
	[ -f "$t" ] || continue
	checked=$((checked + 1))
	got=$(timeout 30 "$REF" "$t" 2>&1 | norm)
	want=$(norm < "$exp")
	[ "$got" = "$want" ] && continue
	name="$(basename "${t%.alif}")"
	if awk -v n="$name" '$1 == n && $2 == "deliberate" { found = 1 } END { exit !found }' \
		scripts/conformance_known_diffs.txt 2>/dev/null; then
		echo "DELIBERATE $name (not re-derivable from the reference, by record)"
		continue
	fi
	bad=$((bad + 1))
	echo "MISMATCH $t: the .expected is not what the reference prints"
done
# المقام من القرص لا يكفي: لو مجلد الكوربس غاب، الحلقة لا تجد شيئًا وتطبع
# `checked=0 mismatched=0` وتخرج **ناجحة**. الحارس الذي يقيس صفرًا ليس حارسًا ناجحًا.
total=$(ls -1 tests/conformance/*.expected tests/builtins/*.expected examples/*.expected tests/*.expected 2>/dev/null | wc -l)
want_checked=$((total - excluded))
echo "checked=$checked mismatched=$bad expected_files=$total excluded=$excluded want_checked=$want_checked"
if [ "$total" -eq 0 ]; then
	echo "check-expected-source: FAIL - لا ملفات .expected على القرص: الكوربس غائب، لا شيء مقيس" >&2
	exit 1
fi
if [ "$checked" -eq 0 ]; then
	echo "check-expected-source: FAIL - صفر برنامج مقيس، لا شيء مقيس" >&2
	exit 1
fi
if [ "$checked" -ne "$want_checked" ]; then
	echo "check-expected-source: FAIL - $checked مقيسًا، والمتوقع $want_checked ($total توقّعًا ناقص $excluded مستثنى مكتوبًا): $(($want_checked - $checked)) فرق" >&2
	exit 1
fi
[ "$bad" -eq 0 ] || exit 1
