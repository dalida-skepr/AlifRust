#!/bin/bash
# قيد صريح لا يُتجاوَز: هذا المرجع يُبنى بـUSE_RUST_USTR=1 إجباريًا لعدم وجود محرك
# تنسيق ++C في الشجرة. أي فرق في التنسيق بين البورت والمرجع **لا يكشفه هذا المرجع**:
# الطرفان يمرّان على نفس محرك رست، ف«صفر اختلاف» في التنسيق هنا ليس قياسًا بل نفس
# الكود على الناحيتين. أي ادعاء بتكافؤ التنسيق يُبنى على قراءة الكود لا على هذا المرجع.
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

CLEAN=0
OUT=linuxBuild/build/alif-reference
for arg in "$@"; do
	case "$arg" in
		--clean) CLEAN=1 ;;
		-*) echo "build-reference: unknown option $arg" >&2; exit 2 ;;
		*) OUT=$arg ;;
	esac
done

FLAGS="USE_RUST_LEXER=0 USE_RUST_PARSER=0 USE_RUST_COMPILER=0 USE_RUST_EVAL=0 \
USE_RUST_CLI=0 USE_RUST_TYPES=0 USE_RUST_MODULES=0 USE_RUST_RUNTIME=0 \
USE_RUST_USTR=1"

cd linuxBuild || exit 2

# حلقة التقييم ++C حُذفت في 3e369395، فلا يوجد من هذه الشجرة مرجع يُبنى. الرسالة
# هنا قبل أي فحص، لأن الفحص نفسه يفشل الآن بسبب انعدام الحلقة ويوهم بأن العيب
# في الشجرة لا في أن المرجع صار مؤرشفًا.
if ! grep -q 'alifEval_evalFrameDefault(AlifThread' ../source/AlifCore/Objects/AlifEval.cpp 2>/dev/null; then
	echo "build-reference: the C++ eval loop was deleted at 3e369395; a reference cannot be rebuilt from this tree." >&2
	echo "build-reference: the reference is frozen at commit d4d5688c - archived binary md5 c6b7d52a6776c41ccaffe8c3f204af7a, 8353304 bytes." >&2
	echo "build-reference: measure divergences against that archive, not against a rebuild." >&2
	exit 1
fi

# شجرة نظيفة ليس فيها build/ ولا حزمة نصوص مبنية. كان السكربت يفشل في أول
# تشغيل من نسخة جديدة: `find build` بلا مجلد، ثم فحص سطر الربط يطلب حزمة لم
# يبنها أحد بعد. وصفة لا تُتبع من الصفر ليست وصفة، فيُنشأ المجلد وتُبنى حزمة
# النصوص هنا قبل أي فحص.
echo "build-reference: preparing a clean tree: build/ and the string archive"
make "../rust-port/ustr/target/release/libalif_ustr.a" $FLAGS < /dev/null

# القيم الفعلية كما يراها make بعد كل الشروط في الملف، لا كما مرّرناها.
echo "build-reference: effective USE_RUST_* as make sees them:"
make -p -n release $FLAGS 2>/dev/null | grep -E '^USE_RUST_[A-Z]+ *[?:]?=' | sort

# هل وصل -DALIF_RUST_RUNTIME إلى أمر تصريف ملف محروس؟
if make -n -B build/obj/AlifCore/Objects/AlifRun.o $FLAGS 2>/dev/null | grep -q -- '-DALIF_RUST_RUNTIME'; then
	echo "build-reference: FAIL - guarded object still compiled with -DALIF_RUST_RUNTIME"
	exit 1
fi
echo "build-reference: no -DALIF_RUST_RUNTIME on guarded objects"

# حُزم رست التي سيدخلها الرابط. تُقرأ من متغيّرات make الفعلية لا من تجربة
# ربط جافة: `make -n -B build/alif` في شجرة نظيفة يموت بـ«No rule to make target
# build/obj» لأن -B يفرض إعادة بناء المجلدات أيضًا، فيبدو سطر الربط فارغًا
# ويُرفض البناء في أول تشغيل. المتغيّرات تُطبع دائمًا.
dump=$(make -p -n release $FLAGS 2>/dev/null || true)
linked=$(printf '%s\n' "$dump" | grep -E '^(USTR_LIBS|RUSTLEX_LIBS|RUSTPARSE_LIBS|RUSTC_LIBS|RUSTE_LIBS|TYPES_LIBS|MODULES_LIBS|RUNTIME_LIBS) *=' | sort -u)
echo "build-reference: rust archives on the link line:"
echo "${linked:-<none>}"

# المتغيّرات تُطبع بقيمها غير موسّعة (`$(USTR_LIBDIR)/libalif_ustr.a`)، فالبحث
# هنا باسم المكتبة لا بمسارها: بحثٌ عن «rust-port/ustr/» لا يجد شيئًا أبدًا.
bad=0
for a in runtime parser compiler eval cli types modules abiport; do
	case "$a" in
		abiport) lib=libalif_lexer_abi.a ;;
		*) lib=libalif_$a.a ;;
	esac
	if printf '%s\n' "$linked" | grep -q -- "$lib"; then
		echo "build-reference: FAIL - the $a crate is on the link line ($lib)"
		bad=1
	fi
done
if ! printf '%s\n' "$linked" | grep -q -- 'libalif_ustr\.a'; then
	echo "build-reference: FAIL - the string crate is missing; this build cannot exist as described"
	bad=1
fi
[ "$bad" -eq 0 ] || exit 1

# المسح صار اختياريًّا: كان يمسح كل كائن في كل تشغيل، فبناءٌ لا يكتمل في نافذة
# أمر واحدة (نافذة الحارة ١١٨ ثانية، والبناء عشر دقائق) لا يكتمل أبدًا، ويُربط
# في كل مرة شجرة نصف مبنية. مع --clean يبقى المسح الكامل هو الطريق إلى بصمة
# موثوقة؛ وبدونه يُستأنف البناء، ومبدّل الإعدادات في Makefile يعيد تصريف ما تغيّر.
if [ "$CLEAN" = 1 ]; then
	echo "build-reference: --clean: every object is deleted before building"
	if [ -d build ]; then
		find build -name '*.o' -delete
	fi
	rm -f build/alif build/freezemodule "$(basename "$OUT")"
elif [ -d build/obj ] && [ -n "$(find build/obj -name '*.o' -print -quit 2>/dev/null)" ]; then
	echo "build-reference: resuming an existing build (pass --clean for a from-zero build)"
fi
make release $FLAGS < /dev/null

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
