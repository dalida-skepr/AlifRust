#!/bin/sh
# وحدات رست غير موصولة: ملف `.rs` موجود في `src/` ولا يصرّفه `lib.rs`.
#
# إضافة ملف صامتة أخطر من تعارض ظاهر: التعارض يوقف الدمج، والملف الجديد يدخل الشجرة
# بلا أن يصرّفه شيء، فالبوابة لا تراه ولا تصرخ. والملف غير المتتبَّع أسوأ: يؤثر في
# بناء محلي ولا يدخل الالتزام أصلًا، فيقيس مسار على كود ليس في التسليم.
#
# الفحص: كل `.rs` في `rust-port/*/src/` يجب أن يكون `lib.rs`/`main.rs` أو يطابق
# `mod <اسم>;` في `lib.rs` الخاص بحزمته. وأي `.rs` غير متتبَّع في git = فشل.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2

bad=0
for d in rust-port/*/src; do
	[ -d "$d" ] || continue
	lib="$d/lib.rs"
	[ -f "$lib" ] || continue
	for f in "$d"/*.rs; do
		[ -f "$f" ] || continue
		b=$(basename "$f" .rs)
		case "$b" in lib|main) continue ;; esac
		# ملف قد يُوصل بـ`mod b;` أو بـ`include!("b.rs")` - الاثنان تصريف.
		if ! grep -qE "^[[:space:]]*(pub )?mod ${b};" "$lib" &&
		   ! grep -qE "include!\(\"[^\"]*${b}\.rs\"\)" "$lib"; then
			echo "orphan-modules: $f غير مصرَّف - لا 'mod $b;' ولا include!(\"$b.rs\") في $lib" >&2
			bad=$((bad+1))
		fi
	done
done

untracked=$(git ls-files --others --exclude-standard 'rust-port/*/src/*.rs' 2>/dev/null)
if [ -n "$untracked" ]; then
	echo "orphan-modules: ملفات رست غير متتبَّعة في git:" >&2
	echo "$untracked" >&2
	bad=$((bad+1))
fi

if [ "$bad" -gt 0 ]; then
	echo "orphan-modules: FAIL" >&2
	exit 1
fi
echo "orphan-modules: OK - كل ملف رست مصرَّف، ولا ملف غير متتبَّع"
