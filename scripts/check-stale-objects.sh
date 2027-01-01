#!/bin/sh
# حارس التقادم: بناء يقول «نجاح» على كائنات أقدم من مصادرها = بوابة تقيس باينري قديم.
#
# نفس صنف `--allow-multiple-definition`: البناء يمرّ، والرقم يُقاس على شيء آخر.
#
# **تاريخ هذا الملف**: النسخة الأولى قارنت كل `.o` بـ`.cpp` **في نفس المجلد**
# (`c="${o%.o}.cpp"`)، والـMakefile يضع الكائنات في `build/obj/...` والمصادر في
# `source/...`. فكان `[ -f "$c" ]` يفشل لكل كائن ++C، واللوب `continue`، والسكربت
# يطبع «OK» بعد ما قارن **صفر** كائن ++C. حارس فاضي، أخضر، في كل بوابة.
# والعلاج ليس تصحيح المسار فقط، بل ثلاث قواعد:
#   1. التبعيات تُقرأ من `.d` الذي يولّده المترجم نفسه (`-MMD -MP`)، لا تُخمَّن:
#      فيه كل ترويسة فعلية، بما فيها العابرة، بمساراتها. تخمين `#include` يدويًا
#      يسقط ترويسة فيصير الحارس أعمى جزئيًا - وهو أسوأ من أعمى كليًا لأنه يطمئن.
#   2. كائن بلا `.d` = تبعيات مجهولة = **فشل**، لا تخطٍّ.
#   3. صفر كائن مقيس = **فشل** (exit 2، كـ`check-link-symbols.sh`)، لا نجاح.
# ويفشل أيضًا على أي `*.orig` أو `*.rej` متتبَّع في git: آثار حل تعارض لم تُنظَّف.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2

# كاتج البناء بيتغيّر تحت إيد الحارس: `nm` على كائن نصف مكتوب بيرجّع صفرًا لرمز
# معرَّف في المصدر، فيُقرأ «مفيش دليل» كأنه حكم. يُرفض القياس وقت بناء شغّال (2 = لم يُقس).
sh "$ROOT/scripts/build-in-progress.sh" || exit 2

stale=0
compared=0
nodeps=0

# قراءة `.d`: الملف سطر (أو أسطر بامتداد `\`) بصيغة
#   target: prereq1 prereq2 ...
# الهدف الأول قبل `:` هو الكائن نفسه، وما بعده تبعياته. المسارات نسبية إلى
# `linuxBuild/` لأن make يعمل هناك.
for o in $(find linuxBuild/build/obj -name '*.o' 2>/dev/null); do
	d="${o%.o}.d"
	if [ ! -f "$d" ]; then
		echo "stale-objects: $o بلا ملف تبعيات ${d##*/} - تبعياته مجهولة فلا يُقاس" >&2
		nodeps=$((nodeps+1))
		continue
	fi
	compared=$((compared+1))
	# أسطر الامتداد تُلحم، ثم يُحذف الهدف ويبقى ما بعده
	deps=$(sed -e ':a' -e '/\\$/N; s/\\\n/ /; ta' "$d" | sed -e 's/^[^:]*:[[:space:]]*//')
	for p in $deps; do
		case "$p" in
			/*) f="$p" ;;
			*)  f="linuxBuild/$p" ;;
		esac
		[ -f "$f" ] || continue
		if [ "$o" -ot "$f" ]; then
			echo "stale-objects: $o أقدم من $f" >&2
			stale=$((stale+1))
		fi
	done
done

# كائنات الجسور خارج `build/obj`: `rust-port/<crate>/bridges.o` كائن ++C يُبنى في
# مكانه لا في `build/obj`، فكان يخرج من كل فحص. الحالة التي أنشأت هذا القسم: رابط
# `--stage=2` سقط بـ`undefined reference to _alifTuple_resize` من `bridges.o` تاريخه
# أقدم من نقل الدالة - والرمز **موجود في المصدر**. المطارد يروح يدوّر في الكود بدل
# الكائن، ويضيّع نافذة. القاعدة: كل `.o` في الشجرة يُقاس، لا `.o` داخل مجلد واحد.
for o in $(find rust-port -name '*.o' 2>/dev/null); do
	d="${o%.o}.d"
	src="${o%.o}.cpp"
	if [ -f "$d" ]; then
		compared=$((compared+1))
		deps=$(sed -e ':a' -e '/\\$/N; s/\\\n/ /; ta' "$d" | sed -e 's/^[^:]*:[[:space:]]*//')
		for p in $deps; do
			case "$p" in
				/*) f="$p" ;;
				*)  f="$(dirname "$o")/$p" ;;
			esac
			[ -f "$f" ] || continue
			if [ "$o" -ot "$f" ]; then
				echo "stale-objects: $o أقدم من $f" >&2
				stale=$((stale+1))
			fi
		done
	elif [ -f "$src" ]; then
		compared=$((compared+1))
		if [ "$o" -ot "$src" ]; then
			echo "stale-objects: $o أقدم من $src" >&2
			stale=$((stale+1))
		fi
	else
		echo "stale-objects: $o بلا مصدر ولا تبعيات - لا يُقاس" >&2
		nodeps=$((nodeps+1))
	fi
done

# أرشيفات رست: **الحكم لـcargo لا للوقت**.
# كان الحارس يستنتج «البناء قديم» من `source.mtime > archive.mtime`. الاستنتاج باطل
# لما الوقت نفسه هو المشكوك فيه: إعادة تحميل الصندوق بترجّع الملفات من لقطة بتوقيتات
# أحدث، فالمصادر تبان أحدث من أرشيف سليم. قِيس فعلًا: ١٢ أرشيفًا «متقادمًا»، وcargo
# لكل واحد رجّع `Finished` في ٢-٣ ثوانٍ بلا `Compiling` وبلا كتابة أرشيف، والبصمة لم
# تتغيّر. **cargo عنده الهاشات وdep-info، فحكمه هو المرجع.**
#
# الكلفة ~٢٥ ثانية للـ١٢ كرْتة، فهو **ليس في المسار السريع**: يُطلب بـ`--rust-archives`
# من المرحلة ٤ وحدها. وبدونه لا يُدّعى شيء عن الأرشيفات.
if [ "${1:-}" = "--rust-archives" ]; then
	sh "$(dirname -- "$0")/build-in-progress.sh" || exit 2
	if ! command -v cargo >/dev/null 2>&1; then
		echo "stale-objects: cargo غير موجود - أرشيفات رست لم تُقس" >&2
		exit 2
	fi
	crates=$(find rust-port -maxdepth 2 -name Cargo.toml -printf '%h\n' 2>/dev/null | sort)
	rebuilt=0
	checked=0
	for c in $crates; do
		[ -d "$c/target/release" ] || continue
		checked=$((checked+1))
		compared=$((compared+1))   # أرشيف مقيس يُحسب، فلا يُقرأ «صفر مقيس» OK ولا العكس
		before=$(sha256sum "$c"/target/release/lib*.a 2>/dev/null | sha256sum | cut -d' ' -f1)
		out=$( cd "$c" && cargo build --release --offline 2>&1 )
		rc=$?
		if [ $rc -ne 0 ]; then
			case "$out" in
				*"attempting to make an HTTP request"*|*"no matching package"*|*"failed to download"*|*"unable to update"*)
					echo "stale-objects: $c — --offline غير متاح في هذه الشجرة (لا vendor). أرشيفات رست لم تُقس." >&2
					exit 2 ;;
			esac
			echo "stale-objects: FAIL $c — cargo build فشل:" >&2
			printf '%s\n' "$out" | tail -5 >&2
			stale=$((stale+1))
			continue
		fi
		if printf '%s\n' "$out" | grep -q '^ *Compiling '; then
			# الحكم على **محتوى** الأرشيف لا على إعادة التصريف: cargo قد يعيد التصريف
			# وينتج نفس الأرشيف، وهذا ليس تقادمًا - هو مطابقة. والفشل فقط لما البصمة تتغيّر.
			after=$(sha256sum "$c"/target/release/lib*.a 2>/dev/null | sha256sum | cut -d' ' -f1)
			if [ "$before" != "$after" ]; then
				echo "stale-objects: $c كان متقادمًا فعلًا - أعدت بناءه الآن، البصمة $before → $after" >&2
				rebuilt=$((rebuilt+1))
			else
				echo "stale-objects: $c أُعيد تصريفه والبصمة لم تتغيّر ($after) - الأرشيف يطابق المصدر، ليس متقادمًا"
			fi
		fi
	done
	if [ "$rebuilt" -gt 0 ]; then
		echo "stale-objects: $rebuilt كرْتًا من $checked كان متقادمًا فعلًا وأُعيد بناؤه — البصمة اتغيّرت، أعد تشغيل البوابة على البناء الجديد" >&2
		stale=$((stale+rebuilt))
	fi
	if [ "$checked" -eq 0 ]; then
		echo "stale-objects: لا أرشيف رست في الشجرة - أرشيفات رست لم تُقس" >&2
	fi
fi

# كائنات مولَّدة: `X_rustc.o` نسخة من `X.o` بعد `objcopy --redefine-sym`، فلا `.cpp`
# يقابلها بالاسم، وكانت تخرج من الفحص أعلاه. مقياسها ثلاثة: مصدر `X.cpp`، والكائن
# الأصلي `X.o`، وقاعدة التوليد (`Makefile`/`Makefile.in`). كائن منها أقدم من أي
# منهم = بُني من شجرة أخرى، والبوابة تقيس عليه بلا أن تراه.
for o in $(find linuxBuild/build -name '*_rustc.o' 2>/dev/null); do
	compared=$((compared+1))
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

if [ "$stale" -gt 0 ] || [ "$nodeps" -gt 0 ]; then
	echo "stale-objects: FAIL - $stale كائنًا متقادمًا، $nodeps بلا تبعيات، من $compared مقيس" >&2
	exit 1
fi
if [ "$compared" -eq 0 ]; then
	echo "stale-objects: لا شيء مقيس - صفر كائن (لا بناء في الشجرة؟)" >&2
	exit 2
fi
echo "stale-objects: OK - $compared كائنًا مقيسًا بتبعيات المترجم، لا واحد أقدم من مصدره أو ترويسة، ولا أثر تعارض متتبَّع"
