#!/bin/bash
# The canonical release build, in one place so CI and a local run execute the
# same commands. Anything measured or shipped comes from this, and a build with
# extra defines is a different binary whose numbers do not belong in the same
# table (see rust-port/NOTES.md, "The one canonical benchmark build").
set -euo pipefail

# cargo قد لا يكون على PATH بعد إعادة تشغيل البيئة، فيموت البناء عند
# rust-port/build.sh:27 بـ"cargo: command not found" - فشلٌ يبدو كفشل شيفرة
# وليس فشل بيئة. يُصلَح هنا مرة واحدة.
if ! command -v cargo >/dev/null 2>&1; then
	export PATH="$HOME/.cargo/bin:$PATH"
	if [ -d /workspace/toolchain/cargo/bin ]; then
		export RUSTUP_HOME="${RUSTUP_HOME:-/workspace/toolchain/rustup}"
		export CARGO_HOME="${CARGO_HOME:-/workspace/toolchain/cargo}"
		export PATH="/workspace/toolchain/cargo/bin:$PATH"
	fi
fi
if ! command -v cargo >/dev/null 2>&1; then
	echo "FATAL: cargo غير موجود على PATH - هذه مشكلة بيئة لا شيفرة" >&2
	exit 1
fi
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
cd "$ROOT"

# علامة البوابة: `linuxBuild/build/.gate-passed`، أربعة حقول بصيغة `key=value`:
#   head=<sha>                 رأس الشجرة اللي اتبنى منها الثنائي
#   bin=<sha256>               بصمة الثنائي نفسه
#   gate=<ran>/<pass>/<fail>   أرقام البوابة اللي عدّت
#   when=<iso>
# التلاتة الأولى هي اللي بتخلّي «مُبوَّب» **حالة تتقرأ** بدل إعادة تُعاد. الرأس لوحده
# ما يكفيش: ثنائي مختلف على نفس الرأس بناءٌ آخر. والبصمة لوحدها ما تكفيش: نفس البصمة
# على رأس تاني شجرة أخرى. وبدون الثلاثة، أعرف إن البناء مُبوَّب إلا بإعادة البوابة.
# الثنائي ما بيضيعش لما البناء يفشل. المسح (تغيّر الشجرة أو `--clean`) بيحذف
# `build/alif` قبل ما يبني بديله، والنداء اللي بيتقتل عند السقف بيسيب الشجرة بلا
# ثنائي - وأداة توزيع تفشل وتسيب المستخدم بلا نسخة شغالة عيب مش إزعاج.
# نسخة احتياطية واحدة + ردّ عند الخروج بلا ثنائي. الردّ مشروط بغياب الثنائي،
# فبناء نجح ما بيتمسحش منه حاجة.
BIN_BACKUP=""
if [ -x "$ROOT/linuxBuild/build/alif" ]; then
	BIN_BACKUP="$ROOT/linuxBuild/build/.alif.before-build"
	cp -p "$ROOT/linuxBuild/build/alif" "$BIN_BACKUP" 2>/dev/null || BIN_BACKUP=""
fi
restore_bin_on_failure() {
	_rc=$?
	if [ -n "${BIN_BACKUP:-}" ] && [ -f "$BIN_BACKUP" ] && [ ! -x "$ROOT/linuxBuild/build/alif" ]; then
		mv -f "$BIN_BACKUP" "$ROOT/linuxBuild/build/alif" 2>/dev/null \
			&& echo "build-release: البناء ما اكتملش - الثنائي السابق اترجع مكانه" >&2
	elif [ -n "${BIN_BACKUP:-}" ] && [ -f "$BIN_BACKUP" ]; then
		# ثنائي موجود ⇒ النسخة الاحتياطية انتهى دورها (نجاح، أو توزيع من بناء قائم)
		rm -f "$BIN_BACKUP"
	fi
	exit "$_rc"
}
trap restore_bin_on_failure EXIT

# بصمة **مدخلات البناء**: ما يمكن أن يغيّر الثنائي. `git rev-parse HEAD` مش مدخل
# بناء: كوميت في `docs/` أو `.gitignore` أو `documents/` مستحيل يغيّر الثنائي،
# وربط الختم بالرأس كان بيبطّل بوابة صحيحة على كوميت مستندات. البصمة دي بتتحرك لما
# يتغيّر ملف متتبَّع أو غير مرتكب **جوّه** الشجرات التلاتة اللي بتُبنى، و`build/`
# مستثنى لأن الختم نفسه بيتكتب جوّاه - أول نسخة كانت بتتغيّر بمجرد كتابة العلامة،
# فالعلامة تُكتب وترفض نفسها.
build_inputs_digest() {
	{ git -C "$ROOT" ls-files -s -- source rust-port linuxBuild 2>/dev/null
	  git -C "$ROOT" status --porcelain -- source rust-port linuxBuild ':(exclude)linuxBuild/build' 2>/dev/null
	} | sha256sum | cut -d' ' -f1
}

gate_marker_ok() {
	_m="$ROOT/linuxBuild/build/.gate-passed"
	[ -f "$_m" ] || return 1
	_h=$(sed -n 's/^head=//p' "$_m" | head -1)
	_b=$(sed -n 's/^bin=//p' "$_m" | head -1)
	# الشرط: بصمة مدخلات البناء. الرأس سياق يُطبع ولا يُشترط.
	_i=$(sed -n 's/^inputs=//p' "$_m" | head -1)
	[ -n "$_i" ] || return 1
	_now_inputs=$(build_inputs_digest)
	[ -n "$_now_inputs" ] && [ "$_i" = "$_now_inputs" ] || return 1
	[ -x "$ROOT/linuxBuild/build/alif" ] || return 1
	_now_bin=$(sha256sum "$ROOT/linuxBuild/build/alif" 2>/dev/null | cut -d' ' -f1)
	[ -n "$_now_bin" ] && [ "$_b" = "$_now_bin" ] || return 1
	# الاكتمال لا الشكل: الختم يقبل شوارد متعددة، بشرط إن مجموعها يساوي حجم
	# الكوربس وكل شارد موجود. تشغيل كامل واحد مستحيل في نافذة النداء، وشرط
	# مستحيل بيقفل الأداة بدل ما يحميها.
	_n=$(sed -n 's/^shards=//p' "$_m" | head -1)
	_t=$(sed -n 's/^total=//p' "$_m" | head -1)
	_c=$(sed -n 's/^crash=//p' "$_m" | head -1)
	_g=$(sed -n 's/^hang=//p' "$_m" | head -1)
	[ -n "$_n" ] && [ -n "$_t" ] || return 1
	_lines=$(sed -n 's/^shard=//p' "$_m" | wc -l | tr -d ' ')
	[ "$_lines" = "$_n" ] || return 1
	_sum=$(sed -n 's/^shard=[0-9]*://p' "$_m" | awk -F/ '{p+=$1; f+=$2; s+=$3} END{print p+f+s}')
	[ -n "$_sum" ] || return 1
	_fail=$(sed -n 's/^shard=[0-9]*://p' "$_m" | awk -F/ '{f+=$2} END{print f+0}')
	[ "$_fail" = "0" ] || return 1
	[ "$((_sum + ${_c:-0} + ${_g:-0}))" = "$_t" ] || return 1
	return 0
}

# حارس مفقود = فشل، لا تعدٍّ صامت. الحُرّاس اللي مسكوا أربع عيوب حقيقية كانوا مربوطين
# بـ`[ -f ... ]`: ملف بيتشال أو بيتغيّر اسمه، والبناء يفضل أخضر بلا إشارة. والفرع القديم
# اللي الحراس الجديدة مش موجودة عنده لازم يفشل أيضًا - بس يفشل ويقول له يعمل إيه.
require_guard() {
	if [ ! -f "$1" ]; then
		echo "FATAL: الحارس $1 مطلوب وغير موجود." >&2
		echo "       الأرجح إن فرعك أقدم من الحراس. اسحب main وأعد المحاولة." >&2
		echo "       لا تبنِ بلا حراس - البناء بلا حراس بيدّي رقماً كذاباً." >&2
		exit 1
	fi
}

# كل حارس يرجّع: 0 = نجح، 1 = عيب، 2 = لم يُقس.
# 1 يُسقط البناء. 2 يُطبع باسمه ويكمّل: حارس رفض يقيس ليس فشلًا، وقتله للبناء
# بيعلّم الناس `--skip` بدل ما يصلّحوا. والعكس كان يمرّ أخضر قبل كده: `2` يُقرأ
# «نجاح» في نداء بلا معالجة، فيبقى الحارس اللي ما قاسش حاجةً شهادةَ نظافة.
# حارس ما اشتغلش مش حارس نجح. rc=2 («لم يُقس») كان تحذيرًا وبيمرّ، فماكينة بلا cargo
# كانت بتدخل أخضر عبر check-build-determinism. يُجمع في UNMEASURED ويُطبع رقمًا
# ظاهرًا، ويفشل قبل علامة البوابة إلا لو الحارس معلن استثناءً في guards-exceptions.txt.
UNMEASURED=""
guard_verdict() {
	_v_name="$1"
	_v_rc="$2"
	case "$_v_rc" in
	0) return 0 ;;
	1) return 1 ;;
	*) echo "warning: الحارس $_v_name لم يُقس (rc=$_v_rc) - ليس PASS" >&2
	   UNMEASURED="$UNMEASURED $_v_name"
	   return 0 ;;
	esac
}
# يشغّل حارسًا باسمه. المسار مطلق دائمًا: الحارس بيحسب جذره من `$0`، فنداء نسبي
# بعد أي `cd` بيخلّي `$ROOT` غلط ويرجع 2 على شجرة سليمة.
guard_rc() {
	_g_name="$1"
	shift
	_g_rc=0
	"$@" || _g_rc=$?
	guard_verdict "$_g_name" "$_g_rc"
}

# قفل البناء: كل حارس بيقرأ كاتج (`.o`/`.a`/الثنائي) بيسأل عنه، ويرفض يقيس وهو شغّال.
# بصاحب واحد: القفل بيحمل pid البناء، والحُرّاس بيسمحوا له لأن `ALIF_BUILD_PID` بيطابق.
# بناءان متوازيان على نفس الشجرة بيقيسان خليطًا، فالثاني يُرفض بدل ما يفسد الأول.
BUILD_LOCK="$ROOT/linuxBuild/.alif-build-in-progress"
if [ -f "$BUILD_LOCK" ]; then
	other=$(tr -dc '0-9' < "$BUILD_LOCK" 2>/dev/null || true)
	if [ -n "$other" ] && [ "$other" != "$$" ] && kill -0 "$other" 2>/dev/null; then
		echo "FATAL: بناء آخر شغّال على نفس الشجرة (pid $other) - بناءان متوازيان يقيسان خليطًا" >&2
		exit 1
	fi
fi
mkdir -p "$ROOT/linuxBuild"
printf '%s\n' "$$" > "$BUILD_LOCK"
export ALIF_BUILD_PID="$$"
trap 'rm -f "$BUILD_LOCK"' EXIT INT TERM

CLEAN=0
# مرحلة: البناء الكامل يتجاوز نافذة الأمر، وتشغيل يُقتل في نصفه ثم يعاد من أوله
# لا يكمل أبدًا. ALIF_BUILD_STAGE=1 بناء الكريتات، 2 freeze، 3 الربط والفحوص،
# all (الافتراضي) الثلاثة. كل مرحلة تستأنف من حيث انتهت لأن make تزايدي.
STAGE="${ALIF_BUILD_STAGE:-all}"
DIST=0
for arg in "$@"; do
	case "$arg" in
		--clean) CLEAN=1 ;;
		--stage) shift; STAGE="${1:-}" ;;
		--stage=*) STAGE="${arg#--stage=}" ;;
		--dist) DIST=1 ;;
		*) echo "build-release: unknown option $arg" >&2; exit 2 ;;
	esac
done
# --dist وظيفتها التوزيع، لا إعادة إثبات إن الشجرة بتبني. لو الثنائي مبني ومُبوَّب
# ومطابق للرأس الحالي، تطلّع الحزمة منه بلا أي إعادة بناء: مرحلة `frozen` وحدها
# ١١٨ ثانية، والنداء بيتقتل عند السقف قبل ما يوصل للتوزيع - فيبقى `--dist` أشهر
# في الفشل منه في التوزيع. وإلا تبني كل المراحل: أرشيف من مرحلة نصفية = نسخة من
# كود نصف مبني.
if [ "$DIST" = "1" ]; then
	if gate_marker_ok; then
		STAGE=dist
		echo "build-release: dist - بناء مُبوَّب مطابق لمدخلات الشجرة ($(git -C "$ROOT" rev-parse --short HEAD 2>/dev/null))، توزيع بلا إعادة بناء"
	else
		# لا سقوط صامت لبناء كامل: «رفض صامت اتحوّل لبناء صامت» أسوأ الاتنين. اللي
		# بيطلب --dist مستني حزمة لا بناء خمس دقايق، ولو النداء اتقتل في النص
		# الشجرة بتفضل بلا ثنائي.
		echo "REFUSED: مفيش علامة بوابة صالحة لمدخلات الشجرة دي - مش هبني من الصفر في صمت" >&2
		echo "  مدخلات الشجرة الحالية: $(build_inputs_digest)" >&2
		echo "  العلامة: $(tr '\n' ' ' < "$ROOT/linuxBuild/build/.gate-passed" 2>/dev/null || echo '<مفيش>')" >&2
		echo "  للتجديد: build-release.sh --stage=all ثم scripts/run-tests.sh (كل الشوارد)" >&2
		echo "  و--dist بعدها تطلّع الحزمة في ثانية." >&2
		exit 2
	fi
fi
case "$STAGE" in 1|2|3|all|dist) ;; *) echo "build-release: --stage يقبل 1 أو 2 أو 3 أو all" >&2; exit 2 ;; esac

# مانيفست `.expected`: هل عُدّل `.expected` بلا إعادة اشتقاقه من المرجع؟
# الحارس موجود منذ cont36 ومسك عيبًا حقيقيًا (سطر مانيفست ناقص لـcont36_compare_ops)،
# لكنه لم يكن موصولًا بأي شيء: مسكه من شغّله بإيده، والخطوة اليدوية التي وُجد لمنعها هي
# نفسها التي كانت تشغّله. **حارس لا يناديه أحد وثيقة تُقرأ كتغطية.**
# الكلفة مقيسة: ٢٢ مللي ثانية على ١٠٧٦ ملفًا — الأرخص في البناء كله، وأول ما يُسأل،
# لأن خرجًا لم يُعَد اشتقاقه يلوّث كل رقم بعده.
# التوزيع من بناء موجود مش محتاج حرّاس قبل البناء: الحرّاس بتسأل «ينفع نبني؟»
# والسؤال بعد البناء. وكلهم هنا بيكلّفوا (تصريف كرْتات، تصريف كل جسر).
if [ "$STAGE" != "dist" ]; then
require_guard "$ROOT/scripts/check-expected-manifest.sh"
guard_rc check-expected-manifest bash "$ROOT/scripts/check-expected-manifest.sh" || {
	echo "FATAL: .expected اتعدّل بلا إعادة اشتقاق من المرجع - لا تبنِ على خرج لم يُعَد اشتقاقه" >&2
	echo "       أعد الاشتقاق بـscripts/check-expected-source.sh، ثم سجّل: bash scripts/check-expected-manifest.sh --record" >&2
	exit 1
}

# كل ملف جسور يُصرَّف لوحده قبل البناء: الكتلة المنقولة من ذيل مشترك تصل بلا ترويساتها،
# والخطأ يظهر في ملف لم يلمسه أحد. الفحص syntax فقط، كلفته ثوانٍ.
guard_rc check-bridge-standalone bash "$ROOT/scripts/check-bridge-standalone.sh" || {
	echo "FATAL: جسر لا يُصرَّف وحده - الكتلة المنقولة وصلت بلا ترويساتها" >&2
	exit 1
}
# «باتش محدَّث» قد يضيف بنية موجودة أصلًا: patch يطبّق بـfuzz وgit apply يعلن النجاح،
# والنتيجة مرآتان لنفس البنية - إحداهما لا يفحصها أحد. الفحص هنا سطران.
for f in rust-port/*/src/*.rs; do
	[ -f "$f" ] || continue
	# `|| true`: تحت `set -e` و`pipefail`، ملف بلا `pub struct` كان يجعل grep
	# يرجع 1 فيُسقط السكربت **بصمت** - بلا رسالة وبلا بناء. أول ملف في الشجرة
	# (`rust-port/all/src/lib.rs`) بلا `pub struct`، فكانت الخطوة تفشل بعد سطر
	# فحص الجسور مباشرة، وكل ما بعدها (بناء المسار الكامل، الربط، البراهين) لا يعمل.
	dup=$(grep -ao 'pub struct [A-Za-z_][A-Za-z0-9_]*' "$f" | sort | uniq -d || true)
	if [ -n "$dup" ]; then
		echo "FATAL: بنية مكرَّرة في $f: $dup" >&2
		exit 1
	fi
done
# ALIF_PGO: صريح 0، لا 1. الملف المرتكب rust-port/eval/pgo/eval.profdata مرفوض من
# toolchain 1.83 في كل مكان (CI ومحليًا): `unsupported instrumentation profile format
# version`، والبناء كان بيكمّل بغير PGO ويقول PGO. الحارس في rust-port/build.sh بقى
# يفشل لو اتعمل ALIF_PGO=1 والبروفايل مرفوض، فالثنائي المشحون هنا **غير PGO** ومكتوب
# كذلك في التقرير. يتغيّر لـ1 بعد ما يتولّد eval.profdata بنفس toolchain الـCI.
# فحص تصريف الكرْتات: **بره شرط المرحلة**. كل المسالك بتبني بـ`--stage=3` بعد
# `cargo build`، فحارس جوّه `STAGE=1` كان مش بيدور في المسار اللي الكل بيستخدمه.
# القاعدة ٧ (`make` بيربط الـstaticlib ولا بيبنيه) بتحتاج الحارس ده بالظبط هناك.
guard_rc check-crates-compile bash "$ROOT/scripts/check-crates-compile.sh" || {
	echo "FATAL: تصريف كرْتات رست فشل - البناء بلا staticlib" >&2
	exit 1
}

if [ "$STAGE" = "all" ] || [ "$STAGE" = "1" ]; then
	# المسح **مرة واحدة لكل حالة شجرة**، لا في كل تشغيل ولا مع --clean وحده.
	# السبب الأول (يمنع المسح المشروط): بعد `git checkout`/`rebase` تكون كائنات
	# `build/obj` أحدث من مصادرها فيتخطاها make، فتقيس ثنائيًا فيه كود فرع آخر.
	# حصل فعلًا: `ListObject.o` من فرع آخر بقي في الشجرة. ومقارنة الأوقات لا تكشف
	# ذلك: الكائن أحدث من مصدره وهو من كود آخر، و`check-stale-objects.sh` يقارن
	# الأوقات وحدها. فالمسح الدائم كان يحمي من هذا فعلًا.
	# والسبب الثاني (يمنع المسح الدائم): حذف كل كائن في كل تشغيل يعني أن بناءً لا
	# يكتمل في نافذة أمر واحدة لا يكتمل أبدًا - كل محاولة تمسح ما بناه سابقتها،
	# والتقدّم التراكمي صفر. وهذا يناقض وعد هذا الملف نفسه أعلى الملف: «كل مرحلة
	# تستأنف من حيث انتهت لأن make تزايدي».
	# الحسم بحالة الشجرة لا بالوقت: بصمة (HEAD + `git status --porcelain`) تُكتب
	# **قبل** البناء. تغيّرت الشجرة ⇒ مسح كامل (كائنات ++C ورست والأرشيفات)، ثم
	# تُكتب البصمة فيستأنف التشغيل التالي نفس الشجرة بلا مسح. عودة إلى شجرة سابقة
	# لا تفلت: البصمة تحمل آخر شجرة مُسحت، فالعودة إليها تعني بصمة مختلفة ⇒ مسح.
	# ما لا تغطيه البصمة: ملفات مُولَّدة مُتجاهَلة من git تتغيّر بلا تغيّر البصمة،
	# و`check-stale-objects.sh` يبقى الفحص الذي يمنع قياس ثنائي قديم.
	# `--clean` يتجاوز البصمة دائمًا (البلوك أدناه).
	# البصمة تُكتب داخل مجلد git لا داخل الشجرة: ملف داخل الشجرة يظهر في
	# `git status`، ولو دخل في البصمة لما استقرّت أبدًا - كل تشغيل يرى الشجرة
	# متغيّرة فيمسح، وهو العيب نفسه الذي جاء هذا البلوك ليُصلحه. واعتماد ذلك على
	# سطر في `.gitignore` وحده هشّ: `.gitignore` يتغيّر، والحالة تُحفظ في git.
	STAMP=""
	TREE_DIGEST=""
	if GIT_DIR_ABS=$(git -C "$ROOT" rev-parse --absolute-git-dir 2>/dev/null) && [ -n "$GIT_DIR_ABS" ]; then
		STAMP="$GIT_DIR_ABS/alif-build-tree-stamp"
		if command -v sha256sum >/dev/null 2>&1; then
			TREE_DIGEST=$( { git -C "$ROOT" rev-parse HEAD 2>/dev/null || true; git -C "$ROOT" status --porcelain 2>/dev/null || true; } | sha256sum | cut -d' ' -f1 )
		else
			TREE_DIGEST=$( { git -C "$ROOT" rev-parse HEAD 2>/dev/null || true; git -C "$ROOT" status --porcelain 2>/dev/null || true; } | cksum | tr ' ' '-' )
		fi
	fi
	if [ -z "$TREE_DIGEST" ]; then
		echo "build-release: بلا git - بصمة الشجرة غير متاحة، مسح كامل قبل البناء"
		SWEEP=1
	elif [ -f "$STAMP" ] && [ "$(cat "$STAMP" 2>/dev/null || true)" = "$TREE_DIGEST" ]; then
		echo "build-release: نفس الشجرة التي مُسحت آخر مرة - استئناف بلا مسح"
		SWEEP=0
	else
		echo "build-release: شجرة مختلفة عن آخر مسح - مسح كامل قبل البناء"
		SWEEP=1
	fi
	if [ "$SWEEP" = 1 ]; then
		find linuxBuild/build/obj -name "*.o" -delete 2>/dev/null || true
		find rust-port -name '*.o' -delete 2>/dev/null || true
		find rust-port -name '*.a' -path '*/release/*' -delete 2>/dev/null || true
		rm -f linuxBuild/build/alif linuxBuild/build/freezemodule
		printf '%s\n' "$TREE_DIGEST" > "$STAMP" 2>/dev/null || true
	fi
	ALIF_PGO="${ALIF_PGO:-0}" bash "$ROOT/rust-port/build.sh"
fi
# المسح اختياري كما في بناء المرجع: حذف كل كائن في كل تشغيل يعني أن بناءً لا
# يكتمل في نافذة أمر واحدة (نافذة الحارة ١١٨ ثانية) لا يكتمل أبدًا. مع --clean
# يبقى المسح الكامل طريقًا إلى بصمة من الصفر؛ وبدونه يُستأنف، ومبدّل الإعدادات
# في Makefile يعيد تصريف ما تغيّر.
if [ "$CLEAN" = 1 ]; then
	echo "build-release: --clean: every object is deleted before building"
	find linuxBuild/build/obj -name "*.o" -delete 2>/dev/null || true
	rm -f linuxBuild/build/alif
	rm -f linuxBuild/build/freezemodule
	# كائنات وأرشيفات رست كذلك: `--clean` كان يمسح كائنات ++C وحدها، فـ`types_switch.o`
	# وأرشيف كريت يبقيان من بناء سابق، والربط "ينجح" على شجرة دافية. المقياس الذي لا
	# يمسح كل شيء لا يستحق اسم "من الصفر".
	find rust-port -name '*.o' -delete 2>/dev/null || true
	find rust-port -name '*.a' -path '*/release/*' -delete 2>/dev/null || true
elif [ -d linuxBuild/build/obj ] && [ -n "$(find linuxBuild/build/obj -name '*.o' -print -quit 2>/dev/null)" ]; then
	echo "build-release: resuming an existing build (pass --clean for a from-zero build)"
fi
# لا يُحذف الثنائي استباقيًا: الحذف في أول التشغيل يترك الشجرة بلا ثنائي إذا انقطع
# البناء في النص، ويُقرأ ذلك خطأً كعيب ربط. الحارس هو الذي يمنع قياس ثنائي قديم
# (scripts/check-stale-objects.sh)، و`make` يعيد الربط وحده لأن الأرشيف والكائنات
# من متطلبات الهدف. الحذف مطلوب في --clean وحده، لأنه يعني «من الصفر» صراحةً.
# الرابط لا يكشف التعريف المزدوج في خمسة مسارات تحمل
# --allow-multiple-definition (آلية *_switch.o تعتمد عليه)، فالفحص سكربت.
# تقرير لا بوابة: الرمز في ملفين سؤال عن مسار التصريف، ليس عيبًا بذاته.
# رمز الخروج من السكربت لا من الأنبوب: `pipefail` كان بينقذ الرمز، لكن `sed`
# كان بياخده لو الاتنين اتفقوا على الغلط - والقراءة من ملف تفصل الاثنين.
_bd_log=$(mktemp)
_bd_rc=0
python3 "$ROOT/scripts/check-bridge-duplicates.py" "$ROOT" > "$_bd_log" 2>&1 || _bd_rc=$?
sed 's/^/build-release: /' "$_bd_log"
rm -f "$_bd_log"
guard_verdict check-bridge-duplicates "$_bd_rc" || {
	echo "FATAL: تعريف مزدوج جديد في الجسور" >&2
	exit 1
}
# regen-check: مولِّدات هذه الشجرة تُفحص قبل البناء. التوليد الذي يغيّر المرتكب
# يعني أن الملف المرتكب ليس ناتج المولِّد الحالي، والانحراف يُكتشف هنا لا في ربط
# يفشل بعد أسبوع. الفحص لا يعدّل الشجرة.
guard_rc ast-mirror-gen python3 "$ROOT/scripts/ast_mirror_gen.py" --check || {
	echo "FATAL: مولِّد مرآة الشجرة ينتج غير المرتكب - لا تبنِ على ملف منحرف" >&2
	exit 1
}
# مولِّد الجسور: كان يُنادى من لا مكان، فبقي أحمر بلا أن يراه أحد - وكان أحمر
# بسبب مسار بيئة لا بسبب شجرة. مولِّد يكتب ملفًا فاضيًا بلا شكوى هو أسوأ من مولِّد
# غائب: المرتكب يبدو متسقًا وهو ليس ناتج المولِّد الحالي.
# جسم المصدر: اسم مسجَّل «منقولًا» وله جسم ++C فيه شغل = العدّاد منفوخ. الحارس
# كان تقريرًا يخرج 0 على ثلاثة أجسام شغّالة، والتقرير الذي لا يفشل يُقرأ «تمام».
require_guard "$ROOT/scripts/check-ported-source-bodies.py"
_psb_rc=0
python3 "$ROOT/scripts/check-ported-source-bodies.py" > /tmp/ported-source.log 2>&1 || _psb_rc=$?
guard_verdict check-ported-source-bodies "$_psb_rc" || {
		echo "FATAL: اسم مسجَّل منقولًا وله جسم ++C يعمل - العدّاد منفوخ" >&2
		tail -5 /tmp/ported-source.log >&2
		exit 1
	}
require_guard "$ROOT/scripts/check-dual-impl.sh"
guard_rc check-dual-impl bash "$ROOT/scripts/check-dual-impl.sh" || {
		echo "build-release: FAIL - تنفيذ مزدوج جديد (#ifdef ALIF_RUST_RUNTIME مع #else بجسم)" >&2
		exit 1
	}

require_guard "$ROOT/scripts/check-bridges-regen.sh"
guard_rc check-bridges-regen bash "$ROOT/scripts/check-bridges-regen.sh" || {
		echo "FATAL: مولِّد الجسور ينتج غير المرتكب - لا تبنِ على ملف منحرف" >&2
		exit 1
	}
cd linuxBuild
fi
# USE_RUST_TYPES is on deliberately: the type-object ports cannot move a
# benchmark, and code that measures the same is code we ship - the point is
# deleting C++, not only deleting slow C++. If this ever moves a benchmark the
# wrong way, it goes back off with the number attached.
MAKE_FLAGS="USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_TYPES=1 USE_RUST_MODULES=1"
# DEPS: Makefile:830 يبني قائمة ملفات التبعية من $(BUILD_DIR) و$(RUSTPORT_DIR) معًا،
# فيلتقط ملفات .d تحت rust-port/*/target/ وبعضها بمسارات من صندوق قديم، ويعلّق make في
# stat عليها (٤٠ ثانية مقابل ٠٫٠٨ في القياس). نمرّر القائمة من build وحده: تتبّع تعديل
# الترويسة يبقى للكائنات التي نبنيها، وتُستثنى ملفات cargo التي لا تعنينا.
# على استنساخ نظيف لا وجود لـ`build`، فـ`find` يرجع ١، و`pipefail`+`set -e` يخرجان
# من السكربت بلا رسالة ولا بناء (rc=1 وأول سطر بعده غائب). نفس صنف `grep` تحت `set -e`.
mkdir -p build
DEPS_LOCAL="$(find build -name '*.d' 2>/dev/null | tr '\n' ' ' || true)"
if [ "$STAGE" = "all" ] || [ "$STAGE" = "2" ]; then
	echo "build-release: stage 2 - freeze"
	# < /dev/null ليس تجميلًا: make يقرأ stdin الموروث، ولو وصل إلى طرفية أو أنبوب لا ينتهي
	# يقف عند 0.0% CPU بسجل فارغ بلا خطأ - وهذا يُقرأ خطأً كصندوق بطيء. التجويع ليس بطئًا.
	make -j"$(nproc)" freeze_release $MAKE_FLAGS DEPS="$DEPS_LOCAL" < /dev/null
fi
# فحص رموز الربط: cargo مقتول في منتصف البناء يترك أرشيفًا جزئيًا أحدث من مصدره،
# فيمرّ من فحص التقادم ويُربط بلا شكوى حتى يسقط في هدف آخر (freezemodule). الفحص
# يقارن الطلب بالتعريف، فلا يعتمد على زمن ملف ولا على هدف واحد. موضعه بعد stage 2
# لأن كائنات ++C لا تكون موجودة قبلها.
# لا يُشغَّل على صفر كائنات: بعد --clean يكون build/obj موجودًا وفارغًا، فيطبع
# الحارس "OK - 0 رمزًا" — نجاح أجوف على لا شيء، وهو أخطر من فشل لأنه يُقرأ أخضر.
if [ -n "$(find build/obj -name '*.o' -print -quit 2>/dev/null)" ]; then
	# 1 = رمز مطلوب بلا تعريف (فشل)، 2 = لم يُفحص (بناء ناقص أو صفر رموز).
	# 2 ليس PASS وليس فشلًا: يُطبع ولا يُسقط البناء، كما في فحص إغلاق الربط أدناه.
	rc=0
	# مسار مطلق ووسيط مطلق. السكربت عمل `cd linuxBuild` فوق، فـ`../scripts/...` بيخلّي
	# `$0` نسبيًا، والحارس يحسب `ROOT` منه فيبقى `..`؛ و`$ROOT/scripts/build-in-progress.sh`
	# من جذر الشجرة يعني والد المستودع ⇒ `cannot open ../scripts/build-in-progress.sh`،
	# والحارس يخرج ٢ («لم يُقس») على شجرة سليمة. نفس العيب وقع في `check-link-closure.sh`
	# واتصلّح بحساب `script_dir` قبل أي `cd`. القاعدة: أي نداء حارس، المسار مطلق والوسيط مطلق.
	bash "$ROOT/scripts/check-link-symbols.sh" "$ROOT" || rc=$?
	if [ $rc -eq 1 ]; then
		echo "FATAL: رمز تطلبه كائناتنا بلا تعريف - الربط سيفشل في مسار آخر" >&2
		exit 1
	fi
	if [ $rc -eq 2 ]; then
		echo "warning: فحص رموز الربط لم يكتمل (بناء ناقص) - ليس PASS" >&2
	fi
fi
# أداة التجميد تربط نفس أرشيفات رست التي يربطها الثنائي، وهدف `frozen` بيشغّلها بعد
# كده لتوليد الترويسات المجمّدة - فأداة قديمة تُخبز وحدات قديمة في الثنائي، و`run-tests.sh`
# بيرفض القياس عليه. `freeze_release` في المرحلة ٢ وحدها، فمسار بيبني كرْت بـ`cargo` ثم
# يقيس بـ`--stage=3` - وهو مسار كل المسالك - كان يوصل بحالة يرفضها القياس: **بناء شرعي
# وقياس ممنوع**، والحل اليدوي (`rm build/freezemodule && make release`) يعرفه من رآه فقط.
# السؤال عن الحالة لا عن العدد: أرشيف أحدث من الأداة، أو الأداة غائبة ⇒ أعد الربط هنا،
# قبل ربط الثنائي، لأن `frozen` بيولّد الترويسات بالأداة اللي على القرص في اللحظة دي.
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	FREEZE_BIN="$ROOT/linuxBuild/build/freezemodule"
	FREEZE_STALE=""
	if [ ! -x "$FREEZE_BIN" ]; then
		FREEZE_STALE="(أداة التجميد غير موجودة)"
	else
		FREEZE_STALE=$(find "$ROOT/rust-port" -path '*/target/release/*.a' -newer "$FREEZE_BIN" -print -quit 2>/dev/null || true)
	fi
	if [ -n "$FREEZE_STALE" ]; then
		echo "build-release: أداة التجميد أقدم من $FREEZE_STALE - إعادة ربطها قبل ربط الثنائي"
		make -j"$(nproc)" freeze_release $MAKE_FLAGS DEPS="$DEPS_LOCAL" < /dev/null
	fi
fi
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	echo "build-release: stage 3 - link"
	# حارس بيشيل الأثر اللي بيحرسه أسوأ من حارس غايب: `make` بيمسح الهدف لو الربط
	# اتقطع، فيفضل المستخدم بلا ثنائي خالص. النسخة الاحتياطية بتتحط قبل الربط
	# وبتترجّع في التشغيل اللي بعده لو الثنائي غايب، وبتتشال بعد نجاح الربط.
	# BIN_A بيتعرّف بعد كده في السكربت (سطر ٥١٥)، و`set -u` بيرفض المتغيّر الغايب
	# قبل ما يتعرّف. التعريف هنا مستقل عن الترتيب.
	BIN="$ROOT/linuxBuild/build/alif"
	if [ -x "$BIN" ]; then cp -f "$BIN" "$BIN.prev" 2>/dev/null || true
	elif [ -f "$BIN.prev" ]; then cp -f "$BIN.prev" "$BIN" 2>/dev/null && echo "build-release: رجّعت الثنائي من النسخة الاحتياطية (ربط سابق اتقطع)"; fi
	# لا حذف للثنائي هنا: `make` يعيد الربط لأن الأرشيف والكائنات من متطلبات
	# الهدف، وحارس التقادم يرفض قياس ثنائي أقدم من أي كائن أو أرشيف.
	make alif_release $MAKE_FLAGS DEPS="$DEPS_LOCAL" < /dev/null
	[ -n "${BIN_BACKUP:-}" ] && rm -f "$BIN_BACKUP"
	rm -f "$BIN.prev" 2>/dev/null || true
	# البناء ما بيسيبش أثرًا في الشجرة: ترويسة مولَّدة متغيّرة أو كائن مقصوص = ثنائي
	# مش من الشجرة الملتزمة، ومحدش بيبص. الحارس مستقل عن سبب الأثر.
	sh "$ROOT/scripts/check-build-clean.sh" || exit 1
fi

# حارس التقادم بعد الربط لا قبله: قبل البناء تكون الكائنات من تصريف آخر، وبعده هي
# التي دخلت الثنائي فعلًا. كان تعليق هذا السكربت يشير إليه كأنه يعمل هنا، ولم يكن
# يُنادى من أي مكان في البناء - كان يُنادى من `run-tests.sh` وحده، فبناء يجري
# ويُدفع بلا أن يُسأل سؤاله. السؤال الذي يجيبه: هل الثنائي بُني من هذه المصادر؟
require_guard "$ROOT/scripts/check-stale-objects.sh"
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	if ! sh "$ROOT/scripts/check-stale-objects.sh"; then
		echo "FATAL: كائنات متقادمة بعد الربط - الثنائي لا يخص هذه المصادر" >&2
		exit 1
	fi
fi

# حراس وقت التشغيل: كل ملف فيه تعريف محاط بـ`#ifndef ALIF_RUST_RUNTIME` يجب أن يُعاد
# بناؤه قسرًا، والسكربت يقرأ **أمر الترجمة الفعلي** من make لا القائمة وحدها. موضعه هنا
# بعد الربط لأن الكائنات موجودة وأمر الترجمة نهائي.
# كلفته ٣٧ ثانية (مقيسة)، فأُخرج من بوابة الكوميت: بوابة بيتأخر فيها كل كوميت ٣٧ ثانية
# هي بوابة يتجاوزها الناس أو يعملوا `--no-verify`، وحارس لا يُشغَّل ليس حارسًا.
# و`< /dev/null` صريح: السكربت بينادي `make -p` و`make -n -B`، و`make` بيقرأ stdin
# الموروث - أنبوب مش بينتهي هنا يعلّق البناء بلا رسالة، ويُقرأ ذلك «الصندوق بطيء».
require_guard "$ROOT/scripts/check-runtime-guards.sh"
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	if ! bash "$ROOT/scripts/check-runtime-guards.sh" < /dev/null; then
		echo "FATAL: حارس وقت التشغيل فشل - كائن محاط لا يُعاد بناؤه قسرًا" >&2
		exit 1
	fi
fi

# أرشيفات رست: الحكم لـcargo لا للوقت. مقارنة mtime بتغلط بعد إعادة تحميل الصندوق
# (المصادر ترجع بتوقيت أحدث من أرشيف سليم)، وcargo عنده الهاشات وdep-info.
# كلفته ~٢٥ ثانية للـ١٢ كرْتة، فهو في المرحلة ٤ وحدها لا في المسار السريع.
ARCHIVES_UNMEASURED=0
if [ "$STAGE" = "all" ] || [ "$STAGE" = "4" ]; then
rc=0
sh "$ROOT/scripts/check-stale-objects.sh" --rust-archives || rc=$?
if [ $rc -eq 2 ]; then
echo "warning: أرشيفات رست لم تُقس (لا cargo، أو --offline غير متاح، أو كرْتة احتاجت تصريفًا وقت القياس) - ليس PASS" >&2
# الثنائي لم يُقارن بأرشيفه، فلا يُلام عليه أدناه.
ARCHIVES_UNMEASURED=1
elif [ $rc -ne 0 ]; then
echo "FATAL: أرشيف رست لم يُبنَ قبل القياس - أعد build-release.sh من أوله" >&2
exit 1
fi
fi

# إغلاق الربط: كل رمز تطلبه أرشيفات رست يجب أن يكون معرَّفًا داخل ربط هدفه.
# موضعه بعد make لا قبله لأن الفحص يقرأ ملفات .o من القرص: قبل البناء تكون
# كائنات ملف تصريف آخر، فيرفض بدل أن يسمّي كائنات ملفٍ باسم غيره.
# الفشل (رمز بلا تعريف) يُسقط البناء؛ الرفض/التخطي (٢) يُطبع ولا يُسقطه، لأن
# «لم يُفحص» ليس «فيه عيب» - لكنه ليس نجاحًا أيضًا.
# المسار نسبي من linuxBuild: السطر أعلاه cd linuxBuild، وهذا الفحص يعمل من هناك.
require_guard "$ROOT/scripts/check-link-closure.sh"
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	# `|| rc=$?` لا `rc=$?`: مع `set -e` كان خروج الحارس ٢ («لم يُقس») يقتل
	# السكربت **بعد بناء ناجح**، فيُقرأ `rc=2` على نجاح. الرفض يُطبع ولا يُسقط.
	rc=0
	bash "$ROOT/scripts/check-link-closure.sh" --profile full || rc=$?
	if { [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; } && [ $rc -eq 1 ]; then
		echo "FATAL: رمز تطلبه أرشيفات رست بلا تعريف في ربط هدفه - الربط سيفشل في مسار آخر" >&2
		exit 1
	elif [ $rc -eq 2 ]; then
		echo "warning: فحص إغلاق الربط لم يكتمل (ليس PASS)" >&2
	fi
fi

# الحارس: الثنائي الأقدم من أرشيف يعني ربطًا قديمًا، والقياس عليه قياس على كود
# غير الذي عدّلته. القتل الخارجي لنداء البناء يقطع بين الأرشفة والربط ويترك هذه
# الحالة بالضبط، فتفشل بصوت عالٍ بدل أن تُقاس.
# المسارات مطلقة من $ROOT: السكربت عمل `cd linuxBuild` فوق، فـ`linuxBuild/build/alif`
# نسبيًا كان يعني `linuxBuild/linuxBuild/build/alif` - لا يوجد أبدًا. فشل الفحص كان
# يقرأ «بناء مقطوع» على بناء نجح، وحارس الصدأ كان `ls` على مسار غير موجود فيخرج
# فارغًا **بصمت**، أي أنه لم يعمل قط في هذا السكربت.
BIN_A="$ROOT/linuxBuild/build/alif"
if { [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; } && [ ! -x "$BIN_A" ]; then
	echo "FATAL: $BIN_A غير موجود - بناء مقطوع (rm -f في أوله ثم انقطاع)" >&2
	exit 1
fi
# الأرشيفات **المربوطة** فقط: `rust-port/all` و`rust-port/lexer` أرشيفهما لا يظهر في
# `linuxBuild/Makefile.in`، فمقارنة الثنائي بهما تقول «ربط قديم» على ربط سليم.
NEWEST_A=""
for _a in "$ROOT"/rust-port/*/target/release/*.a; do
	[ -f "$_a" ] || continue
	grep -q -- "$(basename "$_a")" "$ROOT/linuxBuild/Makefile.in" || continue
	if [ -z "$NEWEST_A" ] || [ "$_a" -nt "$NEWEST_A" ]; then NEWEST_A="$_a"; fi
done
# الحارس لازم يتكلم: حارس بصفر إخراج لا يُعرف أشتغل أم لا، وقد كان معطّلًا فعلًا
# هنا (مسار نسبي بعد cd). سطر واحد يثبت أنه قارن.
if [ -z "${NEWEST_A:-}" ]; then
	echo "build-release: تحذير - لا أرشيف رست تحت $ROOT/rust-port/*/target/release - الحارس لم يقارن شيئًا" >&2
else
	echo "build-release: guard - binary $(stat -c %s "$BIN_A" 2>/dev/null || echo 0) bytes, newest archive $NEWEST_A ($(stat -c %s "$NEWEST_A" 2>/dev/null || echo 0) bytes)"
fi
# `-ot` قرينة لا حكم: أرشيف أحدث من الثنائي معناه **حالة** غير متسقة (بُني أرشيف بعد
# الربط)، لا أن الثنائي «قديم». الحالة غير المتسقة = 2 (لم يُقس) لا 1 (قديم) - وإلا
# صار كل قياس يجدّد `mtime` أرشيفًا يُنتج «أعد البناء» على ربط سليم، وهي الحلقة نفسها.
if { [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; } && [ "$ARCHIVES_UNMEASURED" -eq 0 ] && [ -n "${NEWEST_A:-}" ] && [ "$BIN_A" -ot "$NEWEST_A" ]; then
	echo "REFUSED: $NEWEST_A أحدث من $BIN_A - أُعيد بناء أرشيف بعد الربط، والقياس على هذا الثنائي غير صالح (2 = لم يُقس)" >&2
	echo "  السبب المعتاد: خطوة قياس بنت. أعد build-release.sh من أوله؛ ولا تلمس mtime لتمرير حارس." >&2
	exit 2
fi

# تكرار التعريف في أي شيء يدخل الربط: بوابة السلوك لا تراه لأن الثنائي يعمل - بالتعريف
# الغامي. الحارس كان موجودًا وبلا مستدعٍ، ومحتاج كائنات مبنية، فمكانه هنا لا في run-tests.
require_guard "$ROOT/scripts/check-link-duplicates.sh"
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	guard_rc check-link-duplicates bash "$ROOT/scripts/check-link-duplicates.sh" || {
		echo "FATAL: رمز معرَّف مرتين في ما يدخل الربط - الرابط بيختار واحدًا بصمت" >&2
		exit 1
	}
fi

# حتمية البناء: نفس المصدر ⇒ نفس البصمة. بيحتاج بناءين، فمكانهما هنا لا في البوابة.
# rc=2 («لم يُقس»، مفيش toolchain) بيمرّ بتحذير عبر guard_verdict - وهو ليس PASS.
require_guard "$ROOT/scripts/check-build-determinism.sh"
# check-build-determinism بيعمل بناء كامل تاني، فمش مكانه مسار البناء: بيطوّل البناء
# أكتر من أي حارس تاني ويقطع النافذة قبل الربط. مكانه البوابة، بعد ما الثنائي يكون موجود.
# الحارس ده بيمسح مخرجات البناء ويعيد البناء مرتين ⇒ الحزمة كانت بتبني الشجرة تلات مرات،
# وتقطع النافذة، و`make` بيمسح الهدف لما الربط يتقطع، فتفضل الشجرة بلا ثنائي.
# **مش مكانه مسار البناء ولا الحزمة.** يتشغّل بالطلب أو في CI:
#     bash scripts/check-build-determinism.sh

# حارس استقلال الـcwd: البوابة كلها تشغّل من جذر الشجرة، فثنائي يعمل من الجذر وحده
# يبقى أخضر عندنا ومكسورًا عند المستخدم. يشغّل برنامجًا واحدًا من مجلد مؤقت.
require_guard "$ROOT/scripts/check-cwd-independence.sh"
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	bash "$ROOT/scripts/check-cwd-independence.sh" "$BIN_A" || {
		echo "build-release: FAIL - الثنائي لا يعمل من مجلد خارج الشجرة (اعتماد على cwd)" >&2
		exit 1
	}
fi

# رقم الحرّاس اللي ما قاستش: رقم ظاهر لا تحذير. أي واحد مش معلن استثناءً بيمنع العلامة،
# لأن علامة بوابة على حرّاس ما اشتغلتش بتختم تغطية على ورق.
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	_umn=0
	[ -n "$UNMEASURED" ] && _umn=$(printf '%s\n' $UNMEASURED | wc -l)
	echo "build-release: guards: unmeasured=$_umn${UNMEASURED:+ ·$UNMEASURED}"
	if [ "$_umn" -gt 0 ]; then
		_ubad=""
		for _u in $UNMEASURED; do
			grep -qE "^${_u}(\.sh|\.py)?([[:space:]]|$)" "$ROOT/scripts/guards-exceptions.txt" 2>/dev/null || _ubad="$_ubad $_u"
		done
		if [ -n "$_ubad" ]; then
			echo "REFUSED: حرّاس لم تُقس وليست في scripts/guards-exceptions.txt:$_ubad" >&2
			echo "  كل واحد: يتصلّح شرطه، أو يتكتب بسبب في guards-exceptions.txt. حارس ما اشتغلش مش حارس نجح." >&2
			exit 1
		fi
	fi
fi

# علامة البوابة: رأس الشجرة اللي مرّت الحرّاس في مرحلة الربط. `--dist` بيقراها
# ويرفض يطلّع أرشيفًا على غيره.
if [ "$STAGE" = "all" ] || [ "$STAGE" = "3" ]; then
	# العلامة بثلاثة حقول، لا الرأس وحده: من يقرأها يعرف **أي ثنائي** و**أي بوابة**،
	# مش بس أي شجرة. `gate=` يُحفظ من العلامة السابقة لأن البوابة بتتشغّل في ملف تاني.
	_prev_gate=$(sed -n 's/^gate=//p' "$ROOT/linuxBuild/build/.gate-passed" 2>/dev/null | head -1)
	{
		echo "head=$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo unknown)"
		# `inputs=` بيتكتب من `run-tests.sh` وحده: هو اللي بيعيد كتابة الختم كامل بعد
		# البوابة، فكتابته هنا بتسيب سطرين في نفس الملف. كاتب واحد.
		echo "bin=$(sha256sum "$ROOT/linuxBuild/build/alif" 2>/dev/null | cut -d' ' -f1)"
		echo "gate=${_prev_gate:-unknown}"
		echo "when=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
	} > "$ROOT/linuxBuild/build/.gate-passed" 2>/dev/null || true
fi

# ---------------------------------------------------------------------------
# --dist: نسخة تتفرّك وتشتغل.
#
# «قابلة للاستخدام» ليست صفة تُدّعى: أرشيف يتفكّ في مجلد فاضي ويشغّل برنامجًا بلا
# المستودع ولا make ولا cargo. ولا شيء في الشجرة كان يطلّع أرشيفًا قبل هذا.
#
# شرطان:
#   1. الثنائي من شجرة مرّت بوابة كاملة: علامة `build/.gate-passed` تُكتب في نهاية
#      مرحلة الربط الناجحة وتحمل رأس الشجرة. أرشيف من شجرة حراسها حمرا هو نفس عيب
#      «رقم على كود غلط»، فـ`--dist` يرفضه (2) بدل أن يطلّعه.
#   2. الأرشيف نفسه يتحقق: يُفكّ في مجلد مؤقت، ويُشغّل `hello.alif` من cwd آخر،
#      ويُمسح إن لم يطبع. أرشيف بيفكّ وما بيقلعش أسوأ من مفيش أرشيف.
#
# موضع المكتبة القياسية: الإقلاع يبحث **تصاعديًا** من مجلد التنفيذي عن
# `library/نظام_التشغيل.aliflib` (`source/Modules/تحديد_المسارات.alif:181-186`)،
# فـ`library/` في جذر الأرشيف جنب `bin/` تُوجد بصعود خطوة واحدة. الموضع كله في
# متغيّر واحد: لو التجربة قالت غير كده، `DIST_LIB_PREFIX` وحده يتغيّر.
# الموضع **مقيس** (١ يناير): `library/` جوّه مجلد الثنائي ✅، و`lib/library/` ❌
# («لم يتم العثور على مكتبة المنصة المنفصلة» + `rc=1`). الاسم `library` حرفيًّا، لا
# `lib` ولا `share`. الموضع كله في المتغيّر ده.
DIST_LIB_PREFIX="bin/"
if [ "$DIST" = "1" ]; then
	echo "build-release: dist - حزمة نسخة قابلة للاستخدام"
	BIN_A="$ROOT/linuxBuild/build/alif"
	[ -x "$BIN_A" ] || { echo "FATAL: لا $BIN_A - ابنِ أولًا" >&2; exit 1; }
	HEAD_SHA=$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo "")
	if ! gate_marker_ok; then
		echo "REFUSED: البوابة ما مرّتش على رأس الشجرة ده، أو الثنائي اتغيّر بعد البوابة - ما يطلعش أرشيف من شجرة حراسها حمرا" >&2
		echo "  HEAD=$HEAD_SHA · العلامة: $(tr '\n' ' ' < "$ROOT/linuxBuild/build/.gate-passed" 2>/dev/null || echo '<مفيش>')" >&2
		echo "  الثنائي الحالي: $(sha256sum "$ROOT/linuxBuild/build/alif" 2>/dev/null | cut -d' ' -f1)" >&2
		echo "  شغّل: build-release.sh --stage=all ثم scripts/run-tests.sh (التشغيل الكامل الناجح بيكتب العلامة)" >&2
		exit 2
	fi
	SHORT=$(printf '%s' "$HEAD_SHA" | cut -c1-7)
	STAGE_DIR=$(mktemp -d) || exit 2
	PKG="$STAGE_DIR/alif-$SHORT"
	mkdir -p "$PKG/bin" "$PKG/$DIST_LIB_PREFIX"
	cp "$BIN_A" "$PKG/bin/alif"
	cp -r "$ROOT/library" "$PKG/${DIST_LIB_PREFIX}library"
	cp -r "$ROOT/docs" "$PKG/docs"
	# برنامجان لا واحد: الأول يثبت أن الثنائي بيقلع، والتاني يثبت أن المكتبة القياسية
	# **اتحمّلت** لا إنها موجودة. الأول لوحده بيمرّ و`library/` غايبة.
	printf 'اطبع("مرحبا")\n' > "$PKG/hello.alif"
	printf 'استورد الوقت\nاطبع("المكتبة القياسية اتحمّلت")\n' > "$PKG/stdlib.alif"
	cat > "$PKG/README" <<'EOF'
alif - a small release bundle
=============================

Run
    bin/alif hello.alif          prints: مرحبا
    bin/alif stdlib.alif         prints: المكتبة القياسية اتحمّلت  (loads the standard library)

The standard library lives in `bin/library/`, next to the executable. The name is
literally `library` (not `lib`, not `share`) and the startup searches upward from the
executable's own directory, so `bin/library/` is found in one step. A bundle with the
library in `lib/library/` fails to start: `لم يتم العثور على مكتبة المنصة المنفصلة`.

Requirements: a Linux x86-64 system with libstdc++, libm, libgcc_s and libc. There are
no project-specific shared libraries, so no LD_LIBRARY_PATH is needed.

The bundle is self-contained: no repository, no make, no cargo, no Rust toolchain.

If startup prints `لم يتم العثور على مكتبة المنصة المنفصلة` (the separate platform
library was not found), the library is not where the executable looks: put `library/`
next to the binary - `bin/library/` - and it starts.
EOF
	OUT_DIR="${ALIF_DIST_DIR:-$ROOT/dist}"
	mkdir -p "$OUT_DIR"
	TARBALL="$OUT_DIR/alif-$SHORT.tar.gz"
	tar -czf "$TARBALL" -C "$STAGE_DIR" "alif-$SHORT"
	n_files=$(tar -tzf "$TARBALL" | grep -c . || true)
	TEST_DIR=$(mktemp -d)
	tar -xzf "$TARBALL" -C "$TEST_DIR"
	SMOKE=0
	( cd / && "$TEST_DIR/alif-$SHORT/bin/alif" "$TEST_DIR/alif-$SHORT/hello.alif" ) > "$TEST_DIR/out.txt" 2>&1 || SMOKE=$?
	OUT=$(cat "$TEST_DIR/out.txt")
	LIB_RC=0
	( cd / && "$TEST_DIR/alif-$SHORT/bin/alif" "$TEST_DIR/alif-$SHORT/stdlib.alif" ) > "$TEST_DIR/lib.txt" 2>&1 || LIB_RC=$?
	LIB_OUT=$(cat "$TEST_DIR/lib.txt")
	echo "build-release: dist - $n_files مدخلًا · hello: rc=$SMOKE · stdlib: rc=$LIB_RC"
	printf '%s\n' "$OUT" | head -2 | sed 's/^/  hello  /'
	printf '%s\n' "$LIB_OUT" | head -2 | sed 's/^/  stdlib /'
	rm -rf "$STAGE_DIR" "$TEST_DIR"
	# دعويان مختلفتان، فحكمان مختلفان في **الرسالة** لا في النتيجة: حزمة بتقلع وما
	# بتستوردش مش حزمة - دي أسوأ من مفيش حزمة لأنها بتوهم إنها شغالة. الاتنين بيمسحوا.
	if [ "$SMOKE" -ne 0 ] || ! printf '%s' "$OUT" | grep -q "مرحبا"; then
		rm -f "$TARBALL"
		echo "REFUSED: فشل الإقلاع - الثنائي ما اشتغلش، والأرشيف اتمسح. الرسالة فوق." >&2
		exit 1
	fi
	if [ "$LIB_RC" -ne 0 ] || ! printf '%s' "$LIB_OUT" | grep -q "اتحمّلت"; then
		rm -f "$TARBALL"
		echo "REFUSED: فشل تحميل المكتبة القياسية - library/ مش في المكان الصح (جنب الثنائي)، والأرشيف اتمسح" >&2
		printf '%s\n' "$LIB_OUT" | head -3 | sed 's/^/  /' >&2
		exit 1
	fi
	echo "build-release: dist OK - $TARBALL"
fi
