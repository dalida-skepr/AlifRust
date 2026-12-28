#!/bin/bash
# بناء المرجع ++C: التكوين الذي تُترجم فيه أجساد ++C بدل أغلفة رست.
#
# `make release` وحده ليس مرجعًا: linuxBuild/Makefile فيه `USE_RUST_RUNTIME ?= 1`،
# فكل بناء عادي يُصرّف بـ-DALIF_RUST_RUNTIME ويُسقط كل جسم ++C خلف الحارس.
#
# ولا يكفي مفتاح واحد: هناك تسعة مفاتيح USE_RUST_*، لكل واحد افتراضه. تُمرَّر كلها
# هنا صريحة، ولا يُترك منها شيء على افتراضه، لأن افتراضيًّا يتبدّل يحوّل المرجع إلى
# هجين بصمت — وهذا بالضبط ما كلّف ليلة كاملة.
#
# الدليل الذي يُقدّمه السكربت هو ما دخل الرابط فعلًا: أسماء الحُزم على سطر الربط،
# لا أسماء الرموز. الأسماء تضلّل: alifRustC_ وalifRustP_ وalifRustAST_ دوال ++C
# جسورٌ تناديها رست، لا رمز رست، وعدّها كان يوهم بأن البناء هجين.
#
# USE_RUST_USTR=1 إجباري، وليس اختيارًا: لا يوجد في الشجرة محرّك تنسيق ++C أصلًا.
# جسم uStr_fromFormatArg المسمّى ++C ينادي alifRustUStr_formatTo، وتعريف
# AlifFormatValue نفسه داخل `#if defined(ALIF_RUST_USTR)`. فبناء USTR=0 لا يُصرَّف
# (UStrObject.cpp:1794: AlifFormatValue was not declared). النتيجة التي تُقرأ مع كل
# قياس: كل برنامج يطبع نصًا يمر بمحرّك رست للتنسيق في الثنائيين، فالفرق في التنسيق
# لا يكشفه هذا المرجع.
#
#   bash scripts/build-reference.sh [مجلد الخروج]
set -euo pipefail
cd "$(dirname "$0")/.." || exit 2
. "$(dirname "$0")/rust-env.sh"

OUT=${1:-linuxBuild/build/alif-reference}

FLAGS="USE_RUST_LEXER=0 USE_RUST_PARSER=0 USE_RUST_COMPILER=0 USE_RUST_EVAL=0 \
USE_RUST_CLI=0 USE_RUST_TYPES=0 USE_RUST_MODULES=0 USE_RUST_RUNTIME=0 \
USE_RUST_USTR=1"

cd linuxBuild || exit 2

# القيم الفعلية كما يراها make بعد كل الشروط في الملف، لا كما مرّرناها.
echo "build-reference: effective USE_RUST_* as make sees them:"
make -p -n release $FLAGS 2>/dev/null | grep -E '^USE_RUST_[A-Z]+ *[?:]?=' | sort

# هل وصل -DALIF_RUST_RUNTIME إلى أمر تصريف ملف محروس؟
if make -n -B build/obj/AlifCore/Objects/AlifRun.o $FLAGS 2>/dev/null | grep -q -- '-DALIF_RUST_RUNTIME'; then
	echo "build-reference: FAIL - guarded object still compiled with -DALIF_RUST_RUNTIME"
	exit 1
fi
echo "build-reference: no -DALIF_RUST_RUNTIME on guarded objects"

# حُزم رست التي سيدخلها الرابط، من سطر الربط نفسه.
linked=$(make -n -B build/alif $FLAGS 2>/dev/null | grep -o 'rust-port/[^ ]*\.a' | sort -u || true)
echo "build-reference: rust archives on the link line:"
echo "${linked:-<none>}"

bad=0
for a in runtime parser compiler eval cli modules types abiport; do
	if echo "$linked" | grep -q "rust-port/$a/"; then
		echo "build-reference: FAIL - the $a crate is on the link line"
		bad=1
	fi
done
if ! echo "$linked" | grep -q 'rust-port/ustr/'; then
	echo "build-reference: FAIL - the string crate is missing; this build cannot exist as described"
	bad=1
fi
[ "$bad" -eq 0 ] || exit 1

find build -name '*.o' -delete
rm -f build/alif build/freezemodule "$(basename "$OUT")"
make release $FLAGS

cp -f build/alif "../$OUT"
echo "build-reference: $OUT"

# المسار جزء من الثنائي: يبحث عن مكتبة المنصة نسبةً إلى شجرة البناء. نسخة في
# /workspace تطبع "لم يتم العثور على مكتبة المنصة المنفصلة" وتُسقط كل اختبار
# صامتًا (0/266)، وهذا كلّف خطًا آخر قراءة خاطئة. فيُتحقق هنا لا في مكان آخر.
printf 'اطبع(1)\n' > build/.refcheck.alif
if "$OUT" build/.refcheck.alif 2>&1 | grep -q 'مكتبة المنصة'; then
	echo "build-reference: FAIL - $OUT cannot find its platform library from here; it must live inside linuxBuild/build" >&2
	rm -f build/.refcheck.alif
	exit 1
fi
rm -f build/.refcheck.alif
echo "build-reference: OK, runs from its own directory; it must stay in linuxBuild/build (a copy elsewhere cannot find its platform library)"
# كل ثنائي مرجعي يسمّي الالتزام الذي بُني منه وحجمه: قارن اثنان من شجرتين مختلفتين
# وكل منهما واثق، وهذا حدث أربع مرات في ليلة.
echo "build-reference: commit $(git -C .. rev-parse --short HEAD) size $(stat -c%s "$OUT") path $(cd .. && pwd)/$OUT"

if nm "$OUT" 2>/dev/null | grep -q alifRustRuntime_; then
	echo "build-reference: FAIL - alifRustRuntime_ present: the runtime crate is in the binary"
	exit 1
fi
# عائلات الرموز للعِلم: alifRustUStr_ وحدها رمز رست هنا.
nm "$OUT" 2>/dev/null | grep -o 'alifRust[A-Za-z]*_' | sort | uniq -c | sort -rn || true
ustr=$(nm "$OUT" 2>/dev/null | grep -c 'alifRustUStr_' || true)
echo "build-reference: alifRustUStr_ = $ustr (the string crate, linked by design)"
echo "build-reference: OK - no Rust crate except the string engine is linked"
