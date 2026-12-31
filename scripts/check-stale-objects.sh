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
# الأرشيف الذي يدخل الربط هو `target/<profile>/lib*.a` وحده. أرشيفات `target/*/deps/`
# وسيطة بتتولد بالبناء ولا تدخل الربط، فمقارنتها بالمصدر تعطي فشلًا وهميًا في كل
# بناء - وحارس بيصرخ على الفاضي بيتقفل بعد أسبوع. والمقارنة بالملفات لا بالمجلدات:
# mtime مجلد `src` بيتغيّر لما أي ملف جواه يتلمس، حتى لو ده مش ملف بناء.
for a in $(find rust-port -path '*/target/*/lib*.a' 2>/dev/null); do
	case "$a" in */deps/*) continue;; esac
	crate=$(echo "$a" | sed -E 's|(.*)/target/[^/]+/.*|\1|')
	[ -d "$crate/src" ] || continue
	newer=$(find "$crate/src" -type f -newer "$a" -print -quit 2>/dev/null)
	if [ -n "$newer" ]; then
		echo "stale-objects: $a أقدم من $newer" >&2
		stale=$((stale+1))
	fi
done

# كائنات مولَّدة: `X_rustc.o` نسخة من `X.o` بعد `objcopy --redefine-sym`، فلا `.cpp`
# يقابلها بالاسم، وكانت تخرج من الفحص أعلاه. مقياسها ثلاثة: مصدر `X.cpp`، والكائن
# الأصلي `X.o`، وقاعدة التوليد (`Makefile`/`Makefile.in`). كائن منها أقدم من أي
# منهم = بُني من شجرة أخرى، والبوابة تقيس عليه بلا أن تراه.
for o in $(find linuxBuild/build -name '*_rustc.o' 2>/dev/null); do
	base=$(basename "$o" _rustc.o)
	src=$(find source -name "$base.cpp" -print -quit 2>/dev/null)
	if [ -n "$src" ] && [ "$o" -ot "$src" ]; then
		echo "stale-objects: $o أقدم من $src" >&2
		stale=$((stale+1))
	fi
	plain=$(find linuxBuild/build/obj -name "$base.o" -print -quit 2>/dev/null)
	if [ -n "$plain" ] && [ "$o" -ot "$plain" ]; then
		echo "stale-objects: $o أقدم من $plain" >&2
		stale=$((stale+1))
	fi
	for mk in linuxBuild/Makefile linuxBuild/Makefile.in; do
		if [ -f "$mk" ] && [ "$o" -ot "$mk" ]; then
			echo "stale-objects: $o أقدم من $mk" >&2
			stale=$((stale+1))
		fi
	done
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
