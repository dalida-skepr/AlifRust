#!/bin/sh
# أرشيفات رست: البناء في مرحلة البناء، والقياس في مرحلة القياس.
#
# لماذا هذا الملف: `check-stale-objects.sh --rust-archives` كان يبني **كل** كرْتة لها
# `Cargo.toml` - ١٣ كرْتة - وفيهم `rust-port/all` و`rust-port/lexer`، وأرشيفهما
# (`libalif_all.a` / `libalif_lex.a`) لا يظهر في `linuxBuild/Makefile.in` أصلًا.
# `all` تقول في Cargo.toml بالنص إن لينكس لا يربطها. فكان يبني أرشيفًا لا يدخل الثنائي،
# ووقته يصير أحدث من `freezemodule` ⇒ «freezemodule أقدم من libalif_all.a» ⇒ إعادة
# تصريف يدوية؛ وبعد الربط يجد أرشيفًا أحدث من الثنائي ⇒ «أعد البناء قبل القياس» ⇒ حلقة.
# القاعدة: كل ما يبني يجري قبل كل ما يقيس.
#
# القائمة **مشتقّة من الربط**: كرْتة يُبنى أرشيفها فقط إن كان اسم الأرشيف مذكورًا في
# الميكفايل. كرْتة غيره تُتخطّى بسبب مطبوع - لا صامتًا.
#
#   sh scripts/rust-archives.sh           # ابنِ (مرحلة البناء)
#   sh scripts/rust-archives.sh --check   # 0 = لا شغل، 1 = البناء ناقص، 2 = لم يُقس
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2
MODE=${1:-}
MK=linuxBuild/Makefile.in

# `--check` ما بيبناش، فما بيحتاجش cargo. طلبه هنا كان بيخلّي القياس يتوقف لأداة
# مش مستعملة فيه.
if [ "$MODE" != "--check" ] && ! command -v cargo >/dev/null 2>&1; then
	echo "rust-archives: cargo غير موجود على PATH - مشكلة بيئة لا شيفرة" >&2
	exit 2
fi
[ -f "$MK" ] || { echo "rust-archives: لا $MK - لا شيء مقيس" >&2; exit 2; }

linked=0
skipped=0
compiled=0
failed=0
for c in rust-port/*/Cargo.toml; do
	[ -f "$c" ] || continue
	d=$(dirname "$c")
	lib=$(awk -F'"' '/^\[lib\]/{f=1} f && /^name *=/{print $2; exit}' "$c")
	[ -n "$lib" ] || continue
	arch="lib$(printf '%s' "$lib" | tr '-' '_').a"
	if ! grep -q -- "$arch" "$MK"; then
		skipped=$((skipped+1))
		echo "rust-archives: تخطّي $d - $arch لا يظهر في $MK، فربط لينكس ما بيستخدمهوش"
		continue
	fi
	linked=$((linked+1))
	[ "$MODE" = "--check" ] && continue
	out=$( cd "$d" && cargo build --release --offline 2>&1 )
	rc=$?
	if [ $rc -ne 0 ]; then
		case "$out" in
			*"attempting to make an HTTP request"*|*"no matching package"*|*"failed to download"*|*"unable to update"*)
				echo "rust-archives: $d - --offline غير متاح في هذه الشجرة (لا vendor). أرشيفات رست لم تُقس." >&2
				exit 2 ;;
		esac
		echo "rust-archives: FAIL $d - cargo build فشل:" >&2
		printf '%s\n' "$out" | tail -5 >&2
		failed=$((failed+1))
		continue
	fi
	if printf '%s\n' "$out" | grep -q '^ *Compiling '; then
		compiled=$((compiled+1))
		[ "$MODE" = "--check" ] && echo "rust-archives: $d احتاج تصريفًا" >&2
	fi
done

if [ "$failed" -gt 0 ]; then
	echo "rust-archives: $failed كرْتة فشل بناءها" >&2
	exit 1
fi
if [ "$linked" -eq 0 ]; then
	echo "rust-archives: صفر كرْتة مربوطة في الشجرة - لا شيء مقيس" >&2
	exit 2
fi
if [ "$MODE" = "--check" ]; then
	# القياس لا يبني: `cargo build` كان بيجدّد `mtime` الأرشيف **بعد** الربط، فيصير
	# الثنائي «أقدم من أرشيفه» على ربط سليم - والحارس نفسه كان يطبع «صفر كرْتة احتاجت
	# تصريفًا» في نفس التشغيل. القياس اللي بيغيّر اللي بيقيسه مرفوض.
	# هنا يُقرأ **حال**: الأرشيف موجود؟ أحدث من مصادره؟ أحدث من الثنائي؟ وكل حالة غير
	# متسقة = 2 (لم يُقس)، لا 1 (قديم) ولا 0 (سليم).
	BIN=${2:-linuxBuild/build/alif}
	if [ ! -f "$BIN" ]; then
		echo "rust-archives: لا $BIN - لا شيء مقيس" >&2
		exit 2
	fi
	bad=0
	for c in rust-port/*/Cargo.toml; do
		[ -f "$c" ] || continue
		d=$(dirname "$c")
		lib=$(awk -F'"' '/^\[lib\]/{f=1} f && /^name *=/{print $2; exit}' "$c")
		[ -n "$lib" ] || continue
		arch="lib$(printf '%s' "$lib" | tr '-' '_').a"
		grep -q -- "$arch" "$MK" || continue
		a=$(ls "$d"/target/release/"$arch" "$d"/target/*/release/"$arch" 2>/dev/null | head -1)
		if [ -z "$a" ] || [ ! -f "$a" ]; then
			echo "rust-archives: $d - لا $arch على القرص، البناء لم يجرِ" >&2
			bad=$((bad+1))
			continue
		fi
		newer=$(find "$d/src" "$c" -newer "$a" -print -quit 2>/dev/null)
		if [ -n "$newer" ]; then
			echo "rust-archives: $d - $newer أحدث من $arch، البناء لم يكتمل قبل القياس" >&2
			bad=$((bad+1))
			continue
		fi
		if [ "$a" -nt "$BIN" ]; then
			echo "rust-archives: $a أحدث من الثنائي - أُعيد بناء الأرشيف بعد الربط، والقياس غير صالح" >&2
			bad=$((bad+1))
		fi
	done
	if [ "$bad" -gt 0 ]; then
		echo "rust-archives: $bad من $linked كرْتة حالتها غير متسقة - لم يُقس (2)" >&2
		exit 2
	fi
	echo "rust-archives: $linked أرشيفًا، حالتها متسقة مع $BIN، صفر بناء بعد الربط، تخطّي $skipped كرْتة غير مربوطة"
	exit 0
fi
echo "rust-archives: $linked كرْتة مربوطة مبنيّة ($compiled احتاجت تصريفًا)، تخطّي $skipped كرْتة غير مربوطة"
