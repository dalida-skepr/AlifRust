#!/bin/bash
# كل ملف .expected يجب أن يكون قابلاً لإعادة الاشتقاق من المرجع المجمّد، إلا ما سُجّل
# افتراقًا مقصودًا بسبب مكتوب. هذا السكربت يجيب السؤال الذي لا تسأله البوابة: البوابة
# تقارن بناءنا بالتوقّع، ولا تقارن التوقّع بالمرجع. فثنائي متقادم استُخدم مرة لتوليد
# توقّع يمرّ من البوابة إلى الأبد.
#
# القاعدة: .expected يُولَّد من /workspace/refd4d/linuxBuild/build/alif-reference
# (md5 164af019a7da7f60fb72d0c2d63d8c30، من d4d5688c) عبر norm نفسه، أو من بناء
# الشجرة عند غياب المرجع — ولا يُولَّد أبدًا من ثنائي محفوظ مثل alif-cpp-current.
set -u
ROOT="$(pwd)"
REF="${ALIF_REFERENCE:-/workspace/refd4d/linuxBuild/build/alif-reference}"
if [ ! -x "$REF" ]; then
	echo "no reference binary at $REF - set ALIF_REFERENCE" >&2
	exit 2
fi
echo "reference: $REF md5 $(md5sum "$REF" | cut -d' ' -f1)"
norm() { sed -e "s|$ROOT|<repo>|g" -e "s|0x[0-9a-fA-F]\{6,\}|<addr>|g"; }
bad=0
checked=0
for exp in tests/conformance/*.expected tests/*.expected; do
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
echo "checked=$checked mismatched=$bad"
[ "$bad" -eq 0 ] || exit 1
