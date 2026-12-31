#!/bin/sh
# حارس التقادم: بناء يقول «نجاح» على كائنات أقدم من مصادرها = بوابة تقيس باينري قديم.
#
# نفس صنف `--allow-multiple-definition`: البناء يمرّ، والرقم يُقاس على شيء آخر.
# الفحص يقارن كل `.o` بـ`.cpp` الذي يجيله إن وُجد، ويفشل إن كان الكائن أقدم.
# ويفشل أيضًا على أي `*.orig` أو `*.rej` متتبَّع في git: آثار حل تعارض لم تُنظَّف.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2

stale=0
for o in $(find linuxBuild/build rust-port -name '*.o' 2>/dev/null); do
	c="${o%.o}.cpp"
	[ -f "$c" ] || continue
	if [ "$o" -ot "$c" ]; then
		echo "stale-objects: $o أقدم من $c" >&2
		stale=$((stale+1))
	fi
done

# أرشيفات رست: `.a` أقدم من أي `.rs` أو `Cargo.toml` في حزمته = أرشيف من شجرة أخرى.
# `make` لا يعيد بناء الحزمة دائمًا (cargo يقرر بنفسه)، فحارس الكائنات وحده لا يرى هذا.
for a in $(find rust-port -path '*/target/release/*.a' 2>/dev/null); do
	crate=$(echo "$a" | sed -E 's|(.*)/target/release/.*|\1|')
	[ -d "$crate/src" ] || continue
	newer=$(find "$crate/src" "$crate/Cargo.toml" -newer "$a" -print -quit 2>/dev/null)
	if [ -n "$newer" ]; then
		echo "stale-objects: $a أقدم من $newer" >&2
		stale=$((stale+1))
	fi
done

tracked=$(git ls-files '*.orig' '*.rej' 2>/dev/null)
if [ -n "$tracked" ]; then
	echo "stale-objects: ملفات تعارض متتبَّعة:" >&2
	echo "$tracked" >&2
	stale=$((stale+1))
fi

if [ "$stale" -gt 0 ]; then
	echo "stale-objects: FAIL" >&2
	exit 1
fi
echo "stale-objects: OK - لا كائن أقدم من مصدره، ولا أثر تعارض متتبَّع"
