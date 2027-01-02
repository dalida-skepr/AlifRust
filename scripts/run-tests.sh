#!/bin/sh
# Run every tests/*.alif that has a .expected file and compare the output.
#
# Usage: scripts/run-tests.sh <path-to-alif-binary> [label]
#
# Output paths differ per checkout, so both sides are normalised: any occurrence
# of the repository root becomes <repo>. Exit status is non-zero on any mismatch.
set -u
ORIG="$(pwd)"
cd "$(dirname "$0")/.." || exit 2
ROOT="$(pwd)"
record=0
shard=0
shards=1
# Flags are read in **any** position, in one pass. The old loop stopped at the first
# non-flag (`*) break`), so `run-tests.sh BIN LABEL --shard 2 --shards 12` silently
# ran the whole suite and two "shards" were the same full run twice - a number that
# looks like a measure and is not. An unknown flag now fails by name; nothing is
# ignored.
npos=0
while [ $# -gt 0 ]; do
    case "$1" in
        --record) record=1; shift ;;
        --shard)
            if [ $# -lt 2 ]; then echo "run-tests: --shard needs a value" >&2; exit 2; fi
            shard="$2"; shift 2
            # الحُرّاس في الشارد ٠ يُقرؤون `SHARD` من البيئة، لا `shard` الداخلي. فبلا
            # هذا السطر كان **كل** شارد يعيد تشغيل الحُرّاس الخمسة (~١٠٠ ثانية)، والفحص
            # الواحد كان يأخذ ٨٥ ثانية لخمسة عشر اختبارًا بدل ٥.
            SHARD="$shard"; export SHARD ;;
        --shards)
            if [ $# -lt 2 ]; then echo "run-tests: --shards needs a value" >&2; exit 2; fi
            shards="$2"; shift 2 ;;
        --*)
            echo "run-tests: unknown flag: $1" >&2
            echo "run-tests: known flags: [--record] [--shard N] [--shards M] <binary> [label]" >&2
            exit 2 ;;
        *)
            npos=$((npos + 1))
            case "$npos" in
                1) BIN="$1" ;;
                2) LABEL="$1" ;;
                *) echo "run-tests: too many positional arguments: $1" >&2; exit 2 ;;
            esac
            shift ;;
    esac
done
BIN="${BIN:-}"
LABEL="${LABEL:-alif}"
if [ "$shards" -lt 1 ]; then
    echo "run-tests: --shards must be at least 1" >&2
    exit 2
fi
# الإعداد الفعلي في سطر واحد: الحُرّاس بتشتغل في شارد ٠ وحده (شرط `${SHARD:-0}`)،
# و`SHARD` بيتصدّر من `--shard` وحده. فبلا `--shard` مع `--shards > 1` كل عملية
# بتشغّل الحُرّاس كاملة - وده حصل فعلًا وضيّع وقتًا. السطر ده بيكشف الإعداد من اللوج.
# الحرّاس المطلوبة: القائمة هنا لا من `ls`، لأن الغياب لازم يبان سطرًا لا يُتخطّى.
# حارس غايب كان بيتخطّى في صمت (شرط `[ -f ]`)، والسطر القديم كان بيقول «بتشتغل» من
# `SHARD` وحده. حارس غايب = باب أحمر، مش سطر متخطّى.
GUARDS_REQUIRED="scripts/check-switch-bypass.sh scripts/check-duplicate-symbols.sh scripts/check-stale-objects.sh scripts/check-port-symbols.sh scripts/check-ported-txt.sh scripts/check-ported-linkage.py scripts/check-ported-source-bodies.py scripts/check-ported-bodies.sh scripts/check-orphan-modules.sh scripts/check-negative-assertions.py scripts/check-win-bridges.py scripts/check-posix-entrypoints.py scripts/check-gate-attribution.sh"
_g_total=0; _g_have=0; _g_missing=""
for _g in $GUARDS_REQUIRED; do
    _g_total=$((_g_total + 1))
    if [ -f "$_g" ]; then _g_have=$((_g_have + 1)); else _g_missing="$_g_missing $_g"; fi
done
echo "[gate] shard ${SHARD:-0} of $shards · الحرّاس: $([ "${SHARD:-0}" = "0" ] && echo بتشتغل || echo متخطّاة) · موجود $_g_have من $_g_total"
if [ "${SHARD:-0}" = "0" ] && [ -n "$_g_missing" ]; then
    echo "[gate] MISSING guards:$_g_missing" >&2
    echo "[gate] FAIL: حارس مطلوب مش موجود - الباب بيفشل بدل ما يتخطّى" >&2
    exit 1
fi
if [ "$shard" -lt 0 ] || [ "$shard" -ge "$shards" ]; then
    echo "run-tests: --shard must be 0..$((shards - 1)) — الشوارد تبدأ من ٠ مش ١" >&2
    echo "run-tests: --shards $shards يعني --shard 0 … $((shards - 1)) (٨ قيم لـ٨ شوارد)" >&2
    echo "run-tests: شارد ناقص = الختم ما بيتكتبش، والباقي بيتشغّل كأنه تمام. القيمة الغلط بتوقف هنا." >&2
    exit 2
fi
if [ -z "$BIN" ]; then
    echo "usage: scripts/run-tests.sh <alif binary> [label]" >&2
    exit 2
fi
# The binary path is relative to the caller's directory, not to the repo root.
case "$BIN" in
    /*) ;;
    *) BIN="$ORIG/$BIN" ;;
esac
if [ ! -x "$BIN" ]; then
    echo "run-tests: no executable at $BIN" >&2
    exit 2
fi

# A program listed in known_crashes.txt that also carries an .expected is a
# contradiction, and it is a silent one: the list is only consulted for programs
# without .expected, so the entry is ignored and a documented crash counts as a
# hard failure for every lane. One instance of this cost every lane for as long
# as it lived. Refuse to run rather than let the state exist.
if [ -f scripts/known_crashes.txt ]; then
    contradiction=0
    while IFS= read -r kc; do
        case "$kc" in ''|'#'*) continue ;; esac
        if [ -f "${kc%.alif}.expected" ]; then
            echo "FAIL [$LABEL] $kc is in scripts/known_crashes.txt and also has an .expected" >&2
            contradiction=$((contradiction + 1))
        fi
    done < scripts/known_crashes.txt
    if [ "$contradiction" -gt 0 ]; then
        echo "[$LABEL] known_crashes.txt contradicts the corpus in $contradiction place(s): the listing is ignored for a program that has an .expected, so either the entry or the .expected is wrong" >&2
        exit 1
    fi
fi

# نفس التناقض في ملف الانحدارات: سطره بيتقرأ في فرع الانهيار وحده، فبرنامج عنده
# .expected وبيعدّي بيتجاهل سطره بصمت، والسطر القديم بيفضل للأبد. نفس العيب اللي
# كلّف كل المسالك في known_crashes.txt، فالحال يُرفض بدل ما يعيش.
if [ -f scripts/known_port_regressions.txt ]; then
    rcontra=0
    while IFS= read -r kr; do
        case "$kr" in ''|'#'*) continue ;; esac
        if [ -f "${kr%.alif}.expected" ]; then
            echo "FAIL [$LABEL] $kr is in scripts/known_port_regressions.txt and also has an .expected" >&2
            rcontra=$((rcontra + 1))
        fi
    done < scripts/known_port_regressions.txt
    if [ "$rcontra" -gt 0 ]; then
        echo "[$LABEL] known_port_regressions.txt contradicts the corpus in $rcontra place(s): an entry is only consulted for a crashing run, so an entry beside an .expected is ignored and the stale line stays" >&2
        exit 1
    fi
fi
BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"

# شرط كل حارس هنا كان `[ -x scripts/... ]`، وكل ملفات الحُرّاس مودها في الفهرس
# 100644: `-x` على ملف غير قابل للتنفيذ **دايمًا خطأ**، فالكتلة كلها ما كانتش بتشتغل
# في استخراج نضيف. الحارس بيتنادى بـ`sh`/`bash`/`python3` صريحًا، فالسؤال الصحيح
# «هل الملف موجود؟» لا «هل هو قابل للتنفيذ؟». والفرق مش شكلي: نداء حارس بشرط مستحيل
# أخطر من غياب النداء، لأن غيابه بيبان بالعين وهو بيبان كأنه شغّال.
# حارس تجاوز الجسر: نداء داخلي في كائن ++C بيستدعي جسم ++C بعد إعادة التسمية،
# فالتخريب على جسم رست لا يثبت شيئًا عن هذا المسار. يُفحص مرة واحدة (الشريحة 0).
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-switch-bypass.sh ] && [ -d "$(dirname "$BIN")" ]; then
    # الثنائي يُمرَّر صريحًا: الفحص الثنائي (كل *_cpp له صفر مستدعين) لا يُنفَّذ
    # بلا ثنائي، وبوابة تشغّل نصف الحارس تقرأ «تمام» على نصف التغطية.
    # rc=2 يعني «مفيش أوراكل» (كائنات غايبة) ⇒ غير مقيس، مش FAIL: حارس بيفشل على
    # شجرة سليمة بيعلّم الناس إزاي يعطّلوه، والتغطية المفقودة تتنشر لا تتدفن.
    bash scripts/check-switch-bypass.sh "$(dirname "$BIN")" "$BIN"; _sb=$?
    if [ "$_sb" -eq 2 ]; then
        echo "[gate] switch-bypass: unmeasured (الأوراكل غايبة) - ليس PASS وليس FAIL" >&2
    elif [ "$_sb" -ne 0 ]; then
        echo "[gate] FAIL: switch-bypass guard" >&2
        exit 1
    fi
fi

# كل `AlifTypeObject _alif…Type_` معرّف لازم يكون مسجّل في لستة الأنواع الساكنة في
# AlifObject.cpp، وإلا `alifType_ready` ما بيشتغلش عليه و`tp_dealloc` يفضل NULL،
# و`alif_dealloc` بينده `(*dealloc)(_op)` بلا فحص NULL ⇒ سيغفولت لحظة ما عدّاد
# المكرّر يوصل صفر. العيب ده ما بيبانش في بوابة: سيغفولت بعد وقت تشغيل، مش سطر
# فاشل. فحص ساكن، تكلفته صفر (ما بينفّذش أي برنامج).
# rc=2 يعني «ما قدرش يقيس» (تعريفات أو لستة غايبة) ⇒ غير مقيس في الختم، مش FAIL.
_trout="n/a"
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-type-registry.sh ]; then
    _trout=$(sh scripts/check-type-registry.sh . 2>&1); _tr=$?
    printf '%s\n' "$_trout"
    if [ "$_tr" -eq 2 ]; then
        echo "[gate] type-registry: unmeasured (التعريفات أو اللستة غايبة) - ليس PASS وليس FAIL" >&2
    elif [ "$_tr" -ne 0 ]; then
        echo "[gate] FAIL: type-registry guard" >&2
        exit 1
    fi
fi

# `check-expected-manifest.sh` كان موجودًا ومش متوصّل بالبوابة. باتشين ألحقوا سطرين
# في آخر `expected-manifest.sha256` بدل ما يعيدوا تسجيله: الهاشات نفسها صح والترتيب
# غلط، والفحص رجّع rc=1 على الشجرة المدموجة — **والبوابة عدّت خضرا**، لأن الفحص
# ما كانش بيتنادى. حارس ما بيتنادىش بيطمّن، فهو أسوأ من مفيش حارس.
# rc=2 يعني «ما قدرش يقيس» (مفيش مانيفست) ⇒ غير مقيس في الختم، مش FAIL.
_em="n/a"
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-expected-manifest.sh ]; then
    _emout=$(bash scripts/check-expected-manifest.sh 2>&1); _emrc=$?
    if [ "$_emrc" -eq 0 ]; then
        _em="ok/$(printf '%s\n' "$_emout" | sed -n 's/.*matches: \([0-9]*\) files.*/\1/p' | tail -1)"
    elif [ "$_emrc" -eq 2 ]; then
        _em="unmeasured"
        echo "[gate] expected-manifest: unmeasured (مفيش مانيفست) - ليس PASS وليس FAIL" >&2
    else
        printf '%s\n' "$_emout" >&2
        _em="FAIL"
        echo "[gate] FAIL: expected-manifest guard — .expected اتغيّر بلا إعادة اشتقاق، أو سطر مانيفست ناقص من كوميته" >&2
        exit 1
    fi
    echo "[gate] expected-manifest=$_em"
fi

# رمز `extern "C"` معرَّف مرتين لا يُنتج خطأ ربط: `-Wl,--allow-multiple-definition`
# في سطر الربط يختار واحدًا بهدوء. الجديد وحده يُفشل، والقائم في خط الأساس.
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-duplicate-symbols.sh ]; then
    if ! sh scripts/check-duplicate-symbols.sh; then
        echo "[gate] FAIL: duplicate-symbols guard" >&2
        exit 1
    fi
fi

# كائن أقدم من مصدره = بوابة تقيس باينري قديم. وأثر تعارض متتبَّع (`*.orig`/`*.rej`)
# = حل تعارض لم يُنظَّف. الاثنان يمرّان صامتين بلا هذا الفحص.
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-stale-objects.sh ]; then
    if ! sh scripts/check-stale-objects.sh; then
        echo "[gate] FAIL: stale-objects guard" >&2
        exit 1
    fi
fi

# الأجسام لا الـrelocations: `switch-bypass` يعدّ النداءات المعلنة، والطيّ inline
# يخفيها، فيصير "أخضر" بلا معنى. هذا الحارس يسأل السؤال الصحيح لكل اسم في
# `ported.txt`: هل لا يزال لجسم ++C وجود؟ الفشل على الجديد فقط، وخط الأساس يُقصّ.
# حارس رموز البورت: كان يُنادى من `commit-if-green.sh` وحده، فبوابة تُشغَّل يدويًا
# لا تمرّ عليه. «غير قابل للتطبيق» منه صار 2 لا 0، و2 هنا فشل صريح: بناء لا يحمل
# البورت لا يُقاس عليه رقم.
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-port-symbols.sh ] && [ -f rust-port/types/ported.types.txt ]; then
    if ! bash scripts/check-port-symbols.sh "$BIN" rust-port/types/ported.types.txt > /tmp/port-symbols.$$ 2>&1; then
        echo "[gate] FAIL: port-symbols guard" >&2
        tail -5 /tmp/port-symbols.$$ >&2
        rm -f /tmp/port-symbols.$$
        exit 1
    fi
    rm -f /tmp/port-symbols.$$
fi

# سجل المنقول تراكمي: اسم غاب عن ported.txt = باب عودة جسم ++C بلا أن يراه أحد.
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-ported-txt.sh ]; then
    if ! sh scripts/check-ported-txt.sh; then
        echo "[gate] FAIL: ported-txt guard" >&2
        exit 1
    fi
fi

# ربط المنقول: اسم منقول بلا `extern "C"` في تصريحه ++C لا يقابله تعريف رست،
# والربط يسقط في بناء نظيف فقط. الفحص قبل الربط يوفر النافذة.
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-ported-linkage.py ]; then
    if ! python3 scripts/check-ported-linkage.py; then
        echo "[gate] FAIL: ported-linkage guard" >&2
        exit 1
    fi
fi

# جسم المصدر: `ported-bodies` يقيس آلية `switch_prep`، والنقل بالجسر لا يعيد
# تسمية، فالاسم يمرّ وله جسم ++C كامل. هذا يسأل على مستوى المصدر.
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-ported-source-bodies.py ]; then
    if ! python3 scripts/check-ported-source-bodies.py >/dev/null; then
        echo "[gate] FAIL: ported-source-bodies guard" >&2
        exit 1
    fi
fi

if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-ported-bodies.sh ]; then
    if ! sh scripts/check-ported-bodies.sh; then
        echo "[gate] FAIL: ported-bodies guard" >&2
        exit 1
    fi
fi

# ملف رست موجود ولا يصرّفه `lib.rs` = إضافة صامتة. التعارض يوقف الدمج، أما الملف
# الجديد فيدخل الشجرة بلا أن يراه شيء. والملف غير المتتبَّع أسوأ: يقيس مسار على كود
# ليس في التسليم.
if [ "${SHARD:-0}" = "0" ] && [ -f scripts/check-orphan-modules.sh ]; then
    if ! sh scripts/check-orphan-modules.sh; then
        echo "[gate] FAIL: orphan-modules guard" >&2
        exit 1
    fi
fi

# العنوان يُطبَّع **بعرضه** لا بوجوده: مؤشرات 64-بت تظهر بـ١٠ خانات ست عشرية أو أكثر،
# أما `0x110000` فثابت لغة. النمط القديم `{6,}` كان يمحو أي ثابت من ست خانات، فيُخفي
# فرقًا حقيقيًا في أي شاهد يقارن ثابتًا سادس عشريًا كبيرًا - و`292_chr_bounds` نفسه
# يطبع `0x110000` ويُقارن به.
# جسور لينكس لازم تكون في مشروع ويندوز: الملف اللي مش في المشروع بيسيب رموزه غير
# محلولة عند ربط ويندوز، وعيب الكود المنقول بريء. ثابت ورخيص، فمكانه البوابة.
# الحارس كان موجودًا وبلا مستدعٍ، وكان بيرجّع rc=1 على main يوم وَصْلِه.
if [ "${SHARD:-0}" = "0" ]; then
    if ! python3 scripts/check-win-bridges.py; then
        echo "[gate] FAIL: win-bridges guard" >&2
        exit 1
    fi
fi

# كل رمز تناديه posix.rs لازم يتحلّ في الثنائي المُقاس. الرخيص الوحيد اللي بيسأل
# عن الربط الحقيقي بلا بناء.
if [ "${SHARD:-0}" = "0" ]; then
    if ! python3 scripts/check-posix-entrypoints.py "$BIN"; then
        echo "[gate] FAIL: posix-entrypoints guard" >&2
        exit 1
    fi
fi

# رقم البوابة لازم يُنسب لالتزام: شجرة فيها شيفرة غير ملتزمة = بصمة لا تخص أي التزام،
# والرقم صحيح على شجرة مش موجودة في أي كوميت.
if [ "${SHARD:-0}" = "0" ]; then
    if ! bash scripts/check-gate-attribution.sh HEAD "$BIN"; then
        echo "[gate] FAIL: gate-attribution guard" >&2
        exit 1
    fi
fi

norm() { sed -e "s|$ROOT|<repo>|g" -e "s|0x[0-9a-fA-F]\{10,\}|<addr>|g" -e "s|0xADDR|<addr>|g"; }

# أداة التجميد تُبنى بـtest -x وحده، فتبقى قديمة لو وُجدت: وحدات مجمّدة قديمة
# تُخبز في الثنائي بلا أن يتغيّر شيء ظاهر.
# بناء مقطوع يمسح الثنائي ولا يترك غيره، و`[ a -ot b ]` ترجع true حين `a` غير
# موجود - فالحارس كان يعدّي أو يفشل برسالة غلط. الوجود يُفحص أولًا.
if [ ! -x "$BIN" ]; then
	echo "[$LABEL] FATAL: الثنائي $BIN غير موجود - بناء مقطوع، لا شيء يُقاس" >&2
	exit 1
fi

if [ -x build/freezemodule ] || [ -x linuxBuild/build/freezemodule ]; then
	FREEZE_BIN=$( [ -x linuxBuild/build/freezemodule ] && echo linuxBuild/build/freezemodule || echo build/freezemodule )
	# `ls -t` على كل `*/target/release/*.a` بيعمل stat لكل ملف ويرتّبهم كلهم، وقدام
	# قرص متدهور ده كان بيوقف الشظية عند ٣٣ و٩٥ ثانية قبل تشغيل برنامج واحد - والعائق
	# كان الفحص نفسه لا الاختبارات. `find -newer -quit` بيقف عند أول أرشيف أحدث،
	# فالتكلفة في الحالة السليمة أرشيف واحد بدل آلاف. المعنى لم يتغيّر: أرشيف رست
	# أحدث من أداة التجميد يعني وحدات مجمّدة قديمة تُخبز في الثنائي، فالقياس ممنوع.
	# الأرشيفات **اللي بتدخل الثنائي** فقط: `rust-port/all` و`rust-port/lexer`
	# أرشيفهما (`libalif_all.a` / `libalif_lex.a`) مش مذكور في الميكفايل أصلًا،
	# فمقارنة أداة التجميد بيه بتقارنها بحاجة مش بتُربط بيها. وأي `cargo build`
	# عابر في `rust-port/all` بيجدّد وقته ⇒ `FATAL: freezemodule أقدم من
	# libalif_all.a` كل مرة، وأداة التجميد ما بتُعادش بناها (`test -x` في هدف
	# `frozen`)، فالحالة دائمة والبوابة ما بتشتغلش خالص.
	# نفس القاعدة مطبَّقة في `rust-archives.sh` و`build-release.sh`: الاسم لازم
	# يكون في `linuxBuild/Makefile.in`. والوقوف عند أول أرشيف يبقي التكلفة
	# أرشيفًا واحدًا في الحالة السليمة.
	STALE_A=""
	for _a in $(find rust-port -path '*/target/release/*.a' -newer "$FREEZE_BIN" 2>/dev/null); do
		grep -q -- "$(basename "$_a")" linuxBuild/Makefile.in || continue
		STALE_A=$_a
		break
	done
	if [ -n "${STALE_A:-}" ]; then
		echo "FATAL: $FREEZE_BIN أقدم من $STALE_A - أداة التجميد أقدم من أرشيف رست، ووحدات مجمَّدة من كود قديم تُخبز في الثنائي" >&2
		echo "  شغّل build-release.sh --stage=3 (بيعيد ربطها وحده) أو make freeze_release قبل القياس." >&2
		echo "  ملاحظة: --stage=1 و--stage=2 لوحدهم لا يعيدان الربط بالتصميم، فـ--stage=1 ثم بوابة = نفس الرفض." >&2
		exit 1
	fi
fi

# قبل المجموعة لا بعدها: تأكيد سلبي لا يمكن أن يفشل يجعل كل ما بعده أقل صدقًا،
# وتكلفة الفحص تنفيذ سكربت واحد. يقرأ tests/conformance/*.alif tests/builtins/*.alif بنفسه.
# الفحص مستقل عن الشريحة، وتكلفته على قرص مشغول (٣٧-١٠٠ ثانية) أكبر من كلفة شريحة
# كاملة من البرامج: ثمانية شرائح كانت تدفعها ثماني مرات ولا تقيس برنامجًا واحدًا.
# يُشغَّل مرة واحدة (الشريحة 0) ويُختم ببصمة الشجرة، وباقي الشرائح تقرأ الختم.
# المفتاح على الكوربس لا على HEAD: كل commit وثائق كان يُبطل الختم فيدفع الفحص من جديد.
NEG_KEY=$(ls tests/*.alif examples/*.alif tests/conformance/*.alif tests/builtins/*.alif 2>/dev/null | LC_ALL=C md5sum | md5sum | cut -c1-16)
# git بطيء أو مقفول يرجع فراغًا، فالختم كان يصير "nohead" ولا يُقرأ: الفحص يعيد نفسه
# في كل شريحة ويتحوّل إلى تكلفة ثابتة تُدفع ثماني مرات. البديل عدّاد ملفات لا git.
[ -n "$NEG_KEY" ] || NEG_KEY="nofiles-$(ls tests/*.alif examples/*.alif tests/conformance/*.alif tests/builtins/*.alif 2>/dev/null | LC_ALL=C wc -l)"
NEG_MARK="${TMPDIR:-/tmp}/alif-negcheck.$NEG_KEY.ok"
# لا استثناء للشريحة 0: كان `[ "$shard" = "0" ] ||` بيفرض الفحص على كل شوط أول،
# فالشريحة 0 بتدفع ٣٩-١٠٠ ثانية في كل تشغيل حتى والختم موجود. الختم مبني على بصمة
# الكوربس، فأي شريحة تكتبه وأي شريحة تقرأه، والفحص يُدفع مرة واحدة لكل كوربس.
if [ ! -f "$NEG_MARK" ]; then
    if ! python3 "$ROOT/scripts/check-negative-assertions.py"; then
        echo "run-tests: a negative assertion cannot fail - see the lines above" >&2
        exit 1
    fi
    : > "$NEG_MARK"
fi
# A gate that hangs is not a gate that passed. Two limits, both counted as failures
# with their own name:
#   GATE_TEST_TIMEOUT  seconds a single program may run (default 36)
#   GATE_TIMEOUT       seconds the whole run may take (default 1800)
# The whole-run limit prints "inconclusive" and exits 2 rather than reporting a
# partial pass: a slow sabotage and a clean run must never look the same from
# outside, which is exactly what happened once when a sabotaged build outran the
# caller's timeout and printed nothing.
# ٣٦ ثانية = ١٠× أبطأ برنامج نظيف. قيس ٣٠ ديسمبر على ٩١٧ برنامجًا (ثنائي d4e1b241):
# الأبطأ `examples/شريط_التقدم.alif` ٣٦٠١ مللي (نوم مقصود، شريط تقدّم)، والذي يليه
# ١٩٧ مللي، والباقي تحته. السقف لا يلمس برنامجًا نظيفًا حتى على صندوق مشغول، ويفشل
# على معلّق حقيقي. برنامج يتخطّاه وما هوش في known_hangs.txt = «معلّق غير مسجَّل» وفشل.
GATE_TEST_TIMEOUT="${GATE_TEST_TIMEOUT:-36}"
GATE_TIMEOUT="${GATE_TIMEOUT:-1800}"
START_TIME=$(date +%s)
timedOut=0


recorded=0
pass=0
fail=0
skip=0
known=0
knowndiff=0
regress=0
hang=0
div=0
dgap=0
ddec=0
dhang=0
# tests/ و examples/ و tests/conformance/: برنامج يشغّله المستخدم برنامج تشغّله
# البوابة. مجموعة المطابقة كانت خارج هذا النمط، فلم يقسها شيء.
# A gate nobody can run whole is not a gate: 852 programs do not fit in one
# command window, and lanes have been writing their own runners to get around it.
# The split is deterministic - one list, sorted under LC_ALL=C, and a shard takes
# every `shards`-th entry at offset `shard` - so the shards partition the corpus
# exactly: no program twice, none missing, and the counts add up.
list=$(ls tests/*.alif examples/*.alif tests/conformance/*.alif tests/builtins/*.alif 2>/dev/null | LC_ALL=C sort)
# المقام من **manifest** لا من `ls` على القرص. الرقم الذي يقارن نفسه بنفسه لا يقول
# شيئًا: استنساخ قديم أعطى «973» و«1040» مقابل 1067 في يوم واحد، والبوابة كانت
# خضراء لأن البسط والمقام جاءا من نفس القرص الناقص. المانيفست هو الطرف الثابت.
if [ ! -f scripts/corpus-manifest.txt ]; then
    echo "[$LABEL] FAIL: scripts/corpus-manifest.txt غائب - لا مقام موثوق، لا رقم" >&2
    exit 1
fi
_cm=$(mktemp)
printf '%s\n' $list | LC_ALL=C sort > "$_cm"
# `comm` يشترط مدخلًا مرتبًا، والمانيفست يُكتب بأيدي بشر فقد يأتي غير مرتب؛
# الترتيب هنا يحمي الحارس من أن يفشل بسبب ترتيب سطر لا بسبب كوربس.
LC_ALL=C sort scripts/corpus-manifest.txt > "$_cm.man"
if ! diff -q "$_cm.man" "$_cm" >/dev/null 2>&1; then
    _missing=$(comm -23 "$_cm.man" "$_cm" | wc -l)
    _extra=$(comm -13 "$_cm.man" "$_cm" | wc -l)
    echo "[$LABEL] FAIL: الكوربس يخالف scripts/corpus-manifest.txt - $_missing برنامجًا ناقصًا، $_extra زائدًا" >&2
    comm -23 "$_cm.man" "$_cm" | head -10 >&2
    comm -13 "$_cm.man" "$_cm" | head -10 >&2
    rm -f "$_cm" "$_cm.man"
    exit 1
fi
rm -f "$_cm"
set -- $list
total=$#
# What was asked for, printed with what was understood: a log then carries both,
# and a shard request that did not take cannot look like a full run.
echo "[$LABEL] corpus: $total programs, shard $shard of $shards"
idx=0
ran=0
for t in "$@"; do
    idx=$((idx + 1))
    if [ "$shards" -gt 1 ] && [ $(( (idx - 1) % shards )) -ne "$shard" ]; then
        continue
    fi
    ran=$((ran + 1))
    exp="${t%.alif}.expected"
    if [ "$record" = 1 ] && grep -qx "$t" scripts/known_crashes.txt 2>/dev/null; then
        # الانهيار ليس خرجًا يُثبَّت: تسجيله يجعل البوابة تمرّ على segfault.
        continue
    fi
    if [ "$record" = 1 ] && [ -f "$exp" ]; then
        # لا يُكتب فوق توقّع قائم: التسجيل يملأ الناقص فقط، وإعادة توليد
        # الأساس من أي بناء كانت إلغاءً للبوابة.
        continue
    fi
    if [ "$record" = 1 ]; then
        outFile=$(mktemp)
        envFile="${t%.alif}.env"
        if [ -f "$envFile" ]; then
            env $(cat "$envFile") timeout "$GATE_TEST_TIMEOUT" "$BIN" "$t" > "$outFile" 2>&1
        else
            "$BIN" "$t" > "$outFile" 2>&1
        fi
        rc=$?
        norm < "$outFile" > "$exp"
        rm -f "$outFile"
        expExit="${t%.alif}.exit"
        if [ "$rc" -ne 0 ] && [ "$rc" -lt 128 ]; then
            printf '%s\n' "$rc" > "$expExit"
        else
            rm -f "$expExit"
        fi
        if [ "$rc" -ge 128 ]; then
            echo "RECORD-CRASH $t (rc=$rc)"
        fi
        recorded=$((recorded + 1))
        continue
    fi
    if [ ! -f "$exp" ]; then
        if grep -qx "$t" scripts/known_port_regressions.txt 2>/dev/null; then
            # عيب عندنا لا عند المرجع: يُعدّ على سطر منفصل ولا يُعفى صامتًا.
            "$BIN" "$t" > /dev/null 2>&1
            rc=$?
            if [ "$rc" -ge 128 ]; then
                regress=$((regress + 1))
                echo "PORT-REGRESSION [$LABEL] $t (rc=$rc) - our build is wrong, the reference runs it"
            else
                fail=$((fail + 1))
                echo "FAIL [$LABEL] $t listed as a port regression but no longer crashes (rc=$rc) - compare it and move it"
            fi
            continue
        fi
        if grep -qx "$t" scripts/known_crashes.txt 2>/dev/null; then
            timeout "$GATE_TEST_TIMEOUT" "$BIN" "$t" > /dev/null 2>&1
            rc=$?
            if [ "$rc" -eq 124 ]; then
                if grep -qx "$t" scripts/known_hangs.txt 2>/dev/null; then
                    hang=$((hang + 1))
                    echo "KNOWN-HANG [$LABEL] $t (still hangs; see scripts/known_hangs.txt)"
                    continue
                fi
                fail=$((fail + 1))
                timedOut=$((timedOut + 1))
                echo "FAIL [$LABEL] $t TIMEOUT after ${GATE_TEST_TIMEOUT}s - not in scripts/known_hangs.txt, so this is an unlisted hang"
                continue
            fi
            if [ "$rc" -ge 128 ]; then
                known=$((known + 1))
                echo "KNOWN-CRASH [$LABEL] $t (rc=$rc)"
            else
                fail=$((fail + 1))
                echo "FAIL [$LABEL] $t no longer crashes (rc=$rc) - remove it from scripts/known_crashes.txt"
            fi
            continue
        fi
        skip=$((skip + 1))
        continue
    fi
    # The exit code matters: a crash produces no output, so comparing stdout
    # alone counted a segfault as a pass (seven tests were doing exactly that).
    # Ordinary non-zero exits are still judged by their output, because a test
    # that raises on purpose exits 1 with a traceback in its .expected.
    outFile=$(mktemp)
    # ملف .env بجانب الاختبار يضبط بيئته صراحةً: سطر NAME=value لكل متغيّر،
    # بلا مسافات. اختبار يقرأ اللغة أو البيئة لا يرث بيئة الصندوق.
    envFile="${t%.alif}.env"
    if [ -f "$envFile" ]; then
        env $(cat "$envFile") "$BIN" "$t" > "$outFile" 2>&1
    else
        # البرنامج المسجَّل تعليقًا لا يحتاج المهلة الكاملة: التعليق مؤكد في ثوانٍ،
        # وانتظار ٦٠ ثانية في كل تشغيل يكلّف ساعات على يوم كامل.
        if grep -qx "$t" scripts/known_hangs.txt 2>/dev/null; then
            timeout "${GATE_HANG_TIMEOUT:-8}" "$BIN" "$t" > "$outFile" 2>&1
        else
            timeout "$GATE_TEST_TIMEOUT" "$BIN" "$t" > "$outFile" 2>&1
        fi
    fi
    rc=$?
    if [ "$rc" -eq 124 ]; then
        # التعليق ليس انهيارًا: الانهيار يُسقط برنامجًا ويطبع شيئًا، والتعليق يوقف
        # التشغيل ولا يقول شيئًا. المقيس يُسجَّل على سطره بدل أن يفشل كل تشغيل.
        if grep -qx "$t" scripts/known_hangs.txt 2>/dev/null; then
            hang=$((hang + 1))
            rm -f "$outFile"
            echo "KNOWN-HANG [$LABEL] $t (still hangs; see scripts/known_hangs.txt)"
            continue
        fi
        fail=$((fail + 1))
        timedOut=$((timedOut + 1))
        rm -f "$outFile"
        echo "FAIL [$LABEL] $t TIMEOUT after ${GATE_TEST_TIMEOUT}s - not in scripts/known_hangs.txt, so this is an unlisted hang"
        continue
    fi
    if [ $(( $(date +%s) - START_TIME )) -ge "$GATE_TIMEOUT" ]; then
        echo "gate timed out at ${GATE_TIMEOUT} seconds, inconclusive: stopped at $t" >&2
        echo "[$LABEL] INCONCLUSIVE - the run exceeded its budget, not a pass"
        exit 2
    fi
    got="$(norm < "$outFile")"
    rm -f "$outFile"
    if [ "$rc" -ge 128 ]; then
        if grep -qx "$t" scripts/known_port_regressions.txt 2>/dev/null; then
            regress=$((regress + 1))
            echo "PORT-REGRESSION [$LABEL] $t (rc=$rc) - our build is wrong, the reference runs it"
            continue
        fi
        if grep -qx "$t" scripts/known_crashes.txt 2>/dev/null; then
            known=$((known + 1))
            echo "KNOWN-CRASH [$LABEL] $t (rc=$rc)"
            continue
        fi
        fail=$((fail + 1))
        echo "FAIL [$LABEL] $t crashed with rc=$rc"
        continue
    fi
    # رمز الخروج المتوقّع: ملف .exit بجانب الاختبار، وإلا لا مقارنة.
    expExit="${t%.alif}.exit"
    if [ -f "$expExit" ]; then
        wantExit=$(cat "$expExit")
        if [ "$rc" != "$wantExit" ]; then
            fail=$((fail + 1))
            echo "FAIL [$LABEL] $t (exit $rc, want $wantExit)"
            continue
        fi
    fi
    want="$(norm < "$exp")"
    ok=1
    [ "$got" = "$want" ] || ok=0
    if [ "$ok" = "0" ] && awk '{print $1}' scripts/conformance_known_diffs.txt 2>/dev/null \
        | grep -qx "$(basename "${t%.alif}")"; then
        # برنامج يُنحرف فيه المشحون عن المرجع، والانحراف مكتوب باسم من يملكه.
        # وجوده في الملف ليس عذرًا: إن عاد يطابق، السطر يُحذف.
        knowndiff=$((knowndiff + 1))
        echo "KNOWN-DIFF [$LABEL] $t (see scripts/conformance_known_diffs.txt)"
        continue
    fi
    if [ "$ok" = "1" ]; then
        name="$(basename "${t%.alif}")"
        if awk '$1 == n && $2 == "deliberate" { found = 1 } END { exit !found }' \
            n="$name" scripts/conformance_known_diffs.txt 2>/dev/null; then
            # افتراق مقصود: مطابقته لملفه المتوقّع هي الوضع الطبيعي، لا سطر قديم.
            # يُعدّ هنا لا في الملف: برنامج معلن يكون مقصيًا أو انهيارًا ما كانش بيتنفّذ،
            # فطرح عدد سطور الملف من الناجح كان بيقلل «مطابق للمرجع» بلا سبب.
            div=$((div + 1))
            # التفصيل يتعدّ في التشغيل: سطر الملف بيوصف الملف، وبرنامج معلن مقصي أو
            # انهيار ما كانش بيتنفّذ كان بيتحسب في التفصيل بلا سبب.
            case "$(awk -v n="$name" '$1 == n && $2 == "deliberate" { print $3; exit }' scripts/conformance_known_diffs.txt 2>/dev/null)" in
                gap) dgap=$((dgap + 1)) ;;
                decision) ddec=$((ddec + 1)) ;;
                hang) dhang=$((dhang + 1)) ;;
            esac
            echo "DELIBERATE-DIVERGENCE [$LABEL] $t (intentional, see scripts/conformance_known_diffs.txt; the line stays)"
        elif awk '{print $1}' scripts/conformance_known_diffs.txt 2>/dev/null \
            | grep -qx "$name"; then
            echo "MATCHES-REFERENCE [$LABEL] $t (listed in scripts/conformance_known_diffs.txt; the line goes when the shipped build matches too)"
        fi
        pass=$((pass + 1))
        echo "PASS [$LABEL] $t"
    else
        fail=$((fail + 1))
        echo "FAIL [$LABEL] $t"
        printf '%s\n' "$got" > /tmp/alif-test-got.$$ 
        printf '%s\n' "$want" > /tmp/alif-test-want.$$
        diff -u /tmp/alif-test-want.$$ /tmp/alif-test-got.$$ | head -20
        rm -f /tmp/alif-test-got.$$ /tmp/alif-test-want.$$
    fi
done
if [ "$record" = 1 ]; then
    echo "[$LABEL] recorded: $recorded"
    exit 0
fi
echo "[$LABEL] passed: $pass  failed: $fail  skipped (no .expected): $skip"
# رقمين منفصلين، عمرهم ما يتدمجوا: كم اختبار طابق توقّعه (المشتق من المرجع) وكم
# تباعد مقصود مسجّل. الرقم الواحد المخلوط كان بيقرأ «كله مطابق للمرجع» وفيه تباعد.
printf '[%s] matched-reference: %d · deliberate-divergence: %d (من %d ناجحًا)\n' \
  "$LABEL" "$((pass - div))" "$div" "$pass"
# المقام يُطبع مع النتيجة: رقم بلا مقام لا يُقارن برقم لين أخرى. الملفات هي
# البرامج التي لها ملف، والانهيارات المعروفة والافتراقات تُعدّ داخل المقام.
printf '[%s] programs: %d (files %d, skipped %d, known-crash %d, known-hang %d, known-diff %d, regression %d)\n' \
  "$LABEL" "$total" "$ran" "$skip" "$known" "$hang" "$knowndiff" "$regress"
# حجم الثنائي وبصمته مع الرقم: run-tests لا يبني، فهو لا يعرف من أي مسار تصريف
# جاء الثنائي. حجم مختلف أو بصمة مختلفة = مسار مختلف، وده يمنع رقمًا على ثنائي
# غلط قبل أن يُنشر.
if [ -f "$BIN" ]; then
	printf '[%s] binary: %s bytes, md5 %s\n' "$LABEL" "$(wc -c < "$BIN" | tr -d ' ')" "$(md5sum "$BIN" | cut -d' ' -f1)"
fi
if [ "$knowndiff" -gt 0 ]; then
    echo "[$LABEL] KNOWN DIFFS: $knowndiff - see scripts/conformance_known_diffs.txt; each line is a port bug with an owner"
fi
# عدد الانحرافات المعلنة عن المرجع: رقم «ناجح/مقام» بلا هذا العدد يُقرأ «كله مطابق
# للمرجع»، والحقيقة أن بعض التوقّعات خرج البورت لا خرج المرجع. المصدر الوحيد للملف.
# العدّ من عمود التصنيف لا من كلمة 'deliberate' وحدها: سطر التعليق في رأس الملف يحمل
# الكلمة، فكان العدّ يزيد واحدًا عن الحقيقة (١٥ بدل ١٤).
DECLARED=$(grep -cE '^[a-zA-Z0-9_]+ +deliberate +' scripts/conformance_known_diffs.txt 2>/dev/null || true)
printf "[%s] declared divergences IN THE FILE: %s line(s) in conformance_known_diffs.txt - NOT the executed count.\n" \
  "$LABEL" "${DECLARED:-0}"
printf "[%s]   الخانة اللي بتتقاس: executed divergent + executed hang = %s (ده اللي في تقرير البوابة، مش الملف)\n" \
  "$LABEL" "${DECLARED:-0}"
# التمييز اللي يهم القارئ: فجوة قدرة في المرجع ليست قرارًا منّا، والاثنان يُعدّان انحرافًا.
# التفصيل معدود من التشغيل لا مقروء من الملف: الرقم اللي بيتحسب من الملف مش قياس.
printf "[%s]   of which: %d reference capability gap(s) · %d port decision(s) · %d hang(s) by design (معدودة من التشغيل)\n" \
  "$LABEL" "$dgap" "$ddec" "$dhang"
# برامج المرجع نفسه مش قادر يقيسها — قايمة بأسماء لا رقم. كل مسار فيها لازم يكون في
# المانيفست، وإلا القايمة بتشاور على حاجة مش موجودة والحارس بيفشل بدل ما يطبع رقمًا.
RU_FILE="scripts/reference-unmeasurable.txt"
if [ -f "$RU_FILE" ]; then
    RU_ALL=$(grep -vc '^#' "$RU_FILE" || true)
    RU_CRASH=$(grep -v '^#' "$RU_FILE" | awk '{print $2}' | grep -c '^crash$' || true)
    RU_TIME=$(grep -v '^#' "$RU_FILE" | awk '{print $2}' | grep -c '^timeout$' || true)
    RU_BAD=$(grep -v '^#' "$RU_FILE" | awk '{print $1}' | while read -r _p; do
        grep -qxF "$_p" scripts/corpus-manifest.txt || echo "$_p"
    done)
    RU_OTHER=$(grep -v '^#' "$RU_FILE" | awk '{print $2}' | grep -vcE '^(crash|timeout)$' || true)
    if [ -n "$RU_BAD" ] || [ "${RU_OTHER:-0}" -ne 0 ]; then
        echo "[$LABEL] FAIL: reference-unmeasurable.txt — مسار مش في المانيفست أو سبب مش crash/timeout:" >&2
        [ -n "$RU_BAD" ] && echo "$RU_BAD" | sed 's/^/  /' >&2
        fail=$((fail + 1))
    else
        printf '[%s] reference-unmeasurable=%s (%s crash · %s timeout)\n' "$LABEL" "$RU_ALL" "$RU_CRASH" "$RU_TIME"
    fi
fi
if [ "$known" -gt 0 ]; then
    echo "[$LABEL] KNOWN CRASHES: $known - see scripts/known_crashes.txt; the reference crashes too, this number can only go down"
fi
if [ "$regress" -gt 0 ]; then
    echo "[$LABEL] PORT REGRESSIONS: $regress - see scripts/known_port_regressions.txt; OUR build is wrong and the reference is right"
    echo "[$LABEL]   not tolerated: these are bugs waiting on a fix, not crashes of the language"
fi
if [ "$shards" -gt 1 ]; then
    # سطر واحد، لا اثنان: تحذير مكرر بيتقرا مرة وبعدين بيتخطّى، والتحذير المتخطّى أسوأ
    # من مفيش تحذير لأنه بيعلّم إن التحذيرات ضجة. والرقم اللي ولّد القاعدة في السطر نفسه.
    # لا رقم مكتوب بالإيد هنا: التقدير القديم («١٢ شارد = ١٠٦٩») بقي على ١٠٦٩ والمقام
# صار ١١٢٤. اللي يتطبع هو المقام الحقيقي وتوزيع الشارد، لا ذكرى.
echo "[$LABEL] SHARDED RUN (shard $((shard + 1))/$shards، $ran من $total) - مش رقم بوابة: الرقم من تشغيل واحد كامل (--shards 1)."
fi
# علامة البوابة. الشارد بيسجّل نفسه في ملف، والختم بيتجمّع لما كل الشوارد تكمّل.
# السبب: تشغيل كامل واحد ~٤٨٠ ثانية، ونافذة النداء ١١٨ ثانية - فشرط «تشغيل كامل
# واحد» شرط ما بيتحققش أبدًا، وقاعدة بتطلب حالة مستحيلة بتقفل الأداة بدل ما تحميها.
# والقبول مش على الشكل (شوارد = ١) بل على **الاكتمال**: مجموع الناجحين والفاشلين
# والمقصيين + الانهيارات والتعليقات لازم يساوي حجم الكوربس، وكل شارد موجود.
GATE_DIR="$(dirname "$BIN")"
GATE_HEAD=$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || echo unknown)
# مدخلات البناء لا الرأس: كوميت في `docs/` أو `.gitignore` مستحيل يغيّر الثنائي.
GATE_INPUTS=$( { git -C "$ROOT" ls-files -s -- source rust-port linuxBuild 2>/dev/null
                 git -C "$ROOT" status --porcelain -- source rust-port linuxBuild ':(exclude)linuxBuild/build' 2>/dev/null
               } | sha256sum | cut -d' ' -f1 )
GATE_BIN=$(sha256sum "$BIN" 2>/dev/null | cut -d' ' -f1)
GATE_REC="$GATE_DIR/.gate-shard-$shard.rec"
{
	echo "shard=$shard"
	echo "shards=$shards"
	echo "head=$GATE_HEAD"
	echo "inputs=$GATE_INPUTS"
	echo "bin=$GATE_BIN"
	echo "total=$total"
	echo "pass=$pass"
	echo "fail=$fail"
	echo "skip=$skip"
	echo "crash=$known"
	echo "hang=$hang"
	echo "declared=$DECLARED"
	echo "div=$div"
} > "$GATE_REC" 2>/dev/null || echo "[$LABEL] warning: ما قدرتش أكتب سجل الشارد $GATE_REC" >&2

# التجميع: كل الشوارد ٠..N-1 موجودة، نفس الرأس والبصمة والمقام، وفشل صفر.
# إعادة تشغيل شارد بتستبدل ملفه، فما بيتجمّعش مرتين.
# جرد المستدعين: حارس في الشجرة ما بيناديهوش أي مكان هو تغطية على الورق، وأسوأ من
# غياب الحارس لأنه بيوهم بالتغطية. يُحسب من الشجرة وقت البوابة، لا من قائمة مكتوبة
# بالإيد بتقدم. المسموح بلا مستدعٍ يُعلن في scripts/guards-exceptions.txt بسبب مكتوب.
if [ "${SHARD:-0}" = "0" ]; then
    _inv=$(mktemp)
    for _f in scripts/*.sh scripts/*.py .github/workflows/*.yml .github/workflows/*.yaml; do
        [ -f "$_f" ] && cat "$_f" >> "$_inv"
    done
    _gcalled=0; _gci=0; _gexc=0; _gunc=""
    for _f in scripts/check-*; do
        [ -f "$_f" ] || continue
        _b=$(basename "$_f")
        _nall=$(grep -cF "$_b" "$_inv" 2>/dev/null || true)
        _nself=$(grep -cF "$_b" "$_f" 2>/dev/null || true)
        case " $GUARDS_REQUIRED " in
            *" scripts/$_b "*)
                _gcalled=$((_gcalled + 1)) ;;
            *)
                if [ "${_nall:-0}" -gt "${_nself:-0}" ]; then
                    _gci=$((_gci + 1))
                elif grep -qE "^$_b([[:space:]]|$)" scripts/guards-exceptions.txt 2>/dev/null; then
                    _gexc=$((_gexc + 1))
                else
                    _gunc="$_gunc $_b"
                fi ;;
        esac
    done
    rm -f "$_inv"
    _guncn=0; [ -n "$_gunc" ] && _guncn=$(printf '%s\n' $_gunc | wc -l)
    printf '[%s] guards: called=%d · ci-only=%d · uncalled=%d · exceptions=%d\n' \
        "$LABEL" "$_gcalled" "$_gci" "$_guncn" "$_gexc"
    if [ "$_guncn" -gt 0 ]; then
        echo "[$LABEL] FAIL: حرّاس بلا أي مستدعٍ ولا استثناء معلن:$_gunc" >&2
        echo "[$LABEL]   لكل واحد: يتوصّل، أو يتمسح، أو يتكتب في scripts/guards-exceptions.txt بسبب" >&2
        exit 1
    fi
fi

if [ -f "$GATE_REC" ]; then
	_sp=0; _sf=0; _ss=0; _sc=0; _sh=0; _st=0; _dv=0; _bad=""; _i=0
	while [ "$_i" -lt "$shards" ]; do
		_r="$GATE_DIR/.gate-shard-$_i.rec"
		if [ ! -f "$_r" ]; then _bad="$_bad s$_i(غايب)"; _i=$((_i+1)); continue; fi
		_p=0; _f=0; _s=0; _c=0; _g=0; _tt=0; _hd=""; _bn=""; _in=""; _d=0; _dvv=0
		while IFS='=' read -r _k _v; do
			case "$_k" in
				pass) _p=$_v ;; fail) _f=$_v ;; skip) _s=$_v ;;
				crash) _c=$_v ;; hang) _g=$_v ;; total) _tt=$_v ;; declared) _d=$_v ;;
				div) _dvv=$_v ;; head) _hd=$_v ;; bin) _bn=$_v ;; inputs) _in=$_v ;;
			esac
		done < "$_r"
		[ "$_in" = "$GATE_INPUTS" ] || _bad="$_bad s$_i(مدخلات)"
		[ "$_bn" = "$GATE_BIN" ] || _bad="$_bad s$_i(بصمة)"
		[ "$_tt" = "$total" ] || _bad="$_bad s$_i(مقام $_tt≠$total)"
		[ "$_d" = "$DECLARED" ] || _bad="$_bad s$_i(انحرافات $_d≠$DECLARED)"
		_sp=$((_sp+_p)); _sf=$((_sf+_f)); _ss=$((_ss+_s)); _sc=$((_sc+_c)); _sh=$((_sh+_g)); _st=$_tt
		_dv=$((_dv+_dvv))
		_i=$((_i+1))
	done
	# تقاطع السجل مع التشغيل: كل .expected بيختلف عن المرجع لازم يكون معترَفًا بيه
	# (قرار في conformance_known_diffs.txt أو دَين في expected-source-open.txt).
	# في التشغيل الكامل بس (٤٣ ثانية)، والمرجع غايب ⇒ unmeasured مش FAIL.
	# بوابة الشوارد الثمانية مش بوابة دمج: التقاطع مش بيتقاس فيها.
	_esrc="n/a"
	if [ "$shards" -eq 1 ]; then
		bash scripts/check-diff-registry.sh
		case $? in
			0) _esrc=ok ;;
			2) _esrc=unmeasured ;;
			*) _esrc=bad ;;
		esac
	fi
	if [ -n "$_bad" ]; then
		echo "[$LABEL] gate: الختم ما اتكتبش - شوارد ناقصة أو غير متسقة:$_bad" >&2
	elif [ "$_esrc" = "bad" ]; then
		echo "[$LABEL] gate: الختم ما اتكتبش - توقّع بيختلف عن المرجع ومش معترَف بيه في السجلين (شوف check-diff-registry فوق)" >&2
	elif [ "$_sf" -ne 0 ]; then
		echo "[$LABEL] gate: الختم ما اتكتبش - $_sf فاشلًا في الشوارد" >&2
	elif [ "${DECLARED:-0}" -ne "$((_dv+_sh))" ]; then
		echo "[$LABEL] gate: الختم ما اتكتبش - declared=${DECLARED:-0} · divergent+hang=$((_dv+_sh)) (MISMATCH): سطر معلن مش معدود أو معدود مش معلن" >&2
	elif [ "$((_sp+_sf+_ss+_sc+_sh))" -ne "$_st" ] || [ "$_st" -eq 0 ]; then
		echo "[$LABEL] gate: الختم ما اتكتبش - مجموع $((_sp+_sf+_ss+_sc+_sh)) من $_st (ناجح $_sp · فاشل $_sf · مقصي $_ss · انهيار $_sc · تعليق $_sh)" >&2
	else
		{
			echo "head=$GATE_HEAD"
			echo "inputs=$GATE_INPUTS"
			echo "bin=$GATE_BIN"
			echo "shards=$shards"
			_i=0
			while [ "$_i" -lt "$shards" ]; do
				_r="$GATE_DIR/.gate-shard-$_i.rec"
				_p=0; _f=0; _s=0
				while IFS='=' read -r _k _v; do
					case "$_k" in pass) _p=$_v ;; fail) _f=$_v ;; skip) _s=$_v ;; esac
				done < "$_r"
				echo "shard=$_i:$_p/$_f/$_s"
				_i=$((_i+1))
			done
			echo "crash=$_sc"
			echo "hang=$_sh"
			echo "total=$_st"
			echo "gate=$_sp/$_sf/$_ss"
			echo "matched=$((_sp-_dv))"
			echo "divergent=$_dv"
			echo "expected-source=$_esrc"
		echo "expected-manifest=$_em"
		echo "type-registry=$_trout"
			echo "when=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
		} > "$GATE_DIR/.gate-passed" 2>/dev/null \
			&& { if [ "${DECLARED:-0}" -eq "$((_dv+_sh))" ]; then echo "[$LABEL] declared=${DECLARED:-0} · divergent+hang=$((_dv+_sh)) · MATCH"; else echo "[$LABEL] MISMATCH: declared=${DECLARED:-0} · divergent+hang=$((_dv+_sh))"; fi; } \
			&& echo "[$LABEL] gate: الختم اتكتب - $shards شارد، $((_sp+_sf+_ss+_sc+_sh)) من $_st (ناجح $_sp · فاشل $_sf · مقصي $_ss · انهيار $_sc · تعليق $_sh) — **رقمين منفصلين: مطابق للمرجع $((_sp-_dv)) · تباعد متعمّد $_dv**"
	fi
fi
[ "$fail" -eq 0 ]
