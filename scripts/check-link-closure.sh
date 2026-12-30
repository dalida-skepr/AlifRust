#!/usr/bin/env bash
# بوابة إغلاق الربط: لكل هدف ربط، كل رمز غير معرَّف في أرشيفات رست لازم يكون له
# تعريف داخل ربط ذلك الهدف نفسه.
#
# سبب وجودها: ٣٠ ديسمبر، CI سقط في سبع وظائف معًا لأن `alifRustC_tupleSize` حُذف
# من ustr/bridges.cpp باعتباره «مكررًا». الملف USE_RUST_LEXER=1 يصرّف
# ustr/bridges.cpp ولا يصرّف modules/bridges.cpp، وهدف freezemodule يسحب أرشيف
# ustr لأن المحلل داخله - فالرمز بقي بلا تعريف. الخطأ ظهر بعد بناء كامل؛ وهذه
# البوابة تراه بـnm وقائمة ربط، بلا بناء.
#
# الطريقة: قائمة ربط كل هدف تُقرأ من make نفسه (make -n -B، بلا تنفيذ)، ثم ربط
# جزئي حقيقي (ld -r) لمدخلات الهدف، وnm -u على ناتجه. الربط الجزئي هو الوحيد
# الذي يعرف أي عضو أرشيف يُسحب فعلًا؛ nm -u على الأرشيف كله يعدّ رموز أعضاء لا
# تُسحب أبدًا، وقد أعطى ٣٨٢ إنذارًا كاذبًا على build/alif قبل هذا التصحيح.
#
# ملفّان لا ملف واحد: العيب الذي جاءت البوابة من أجله لم يظهر في ملف الشحن بل في
# «المحلل وحده»، حيث modules/bridges.cpp لا يُصرَّف أصلًا. فحص ملف واحد كان
# سيقول PASS على الشجرة المعطوبة نفسها.
#
# قيد صارم: الفحص يقرأ ملفات .o من القرص، وmake -n لا يعيد تصريف شيء. فالكائنات
# على القرص تخص آخر ملف بُني. لذلك يُقارن ختم الإعداد (build/.config-stamp،
# الذي يحمل مسارات USE_RUST_* الاثني عشر) قبل أي نداء make وبعده: تغيّره يعني أن
# ما سيُربط ليس ما على القرص، والفحص يرفض بدل أن يسمّي كائنات ملفٍ باسم آخر
# (قيس ٣٠ ديسمبر: ٢٠ رمزًا كاذبًا من هذا الباب بالضبط).
#
# الاستعمال: scripts/check-link-closure.sh [--profile lexer|full] [--verbose]
# الخروج: 0 سليم، 1 رمز بلا تعريف، 2 لم يُفحص أو رُفض (وهذا ليس نجاحًا)، 64 استعمال.
set -u
verbose=0; only=""
while [ $# -gt 0 ]; do
	case "$1" in
		--verbose) verbose=1; shift ;;
		--profile) only="${2:-}"; shift 2 ;;
		*) echo "unknown argument: $1" >&2; exit 64 ;;
	esac
done
case "$only" in ""|lexer|full) ;; *) echo "--profile يقبل lexer أو full" >&2; exit 64 ;; esac

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root" || exit 2

PROFILE_NAMES=(lexer full)
PROFILE_FLAGS=("USE_RUST_LEXER=1"
               "USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_TYPES=1 USE_RUST_MODULES=1")
TARGETS=(build/alif build/freezemodule)

# فهرس واحد لكل الشجرة: رمز ← الملف الذي يعرّفه. مرة واحدة، لا مرة لكل رمز.
index=$(mktemp); list=$(mktemp)
find linuxBuild/build/obj rust-port -name '*.o' -o -name '*.a' 2>/dev/null | sort -u > "$list"
xargs -d '\n' -a "$list" nm --defined-only -g 2>/dev/null \
	| awk '/^[^ ]+:$/{f=$0; sub(/:$/,"",f); next} NF>=3{s=$3; sub(/@.*/,"",s); print s"\t"f}' | sort -u > "$index"

# رموز المكتبات النظامية: تُحلّ وقت الربط من libc/libstdc++/... لا من كائنات
# الهدف. -print-file-name يعطي سكربت ربط نصيًا لـlibc، فتُجرَّب العائلة بجواره
# ويُقبل ما هو ELF فقط. ومحمّل النظام يعرّف __tls_get_addr وحده.
libsyms=$(mktemp)
{ for l in c m pthread dl rt gcc gcc_s stdc++; do
	for c in /lib/*/lib$l.so.* /usr/lib/*/lib$l.so.* /usr/lib/gcc/*/*/lib$l.so.*; do
		[ -f "$c" ] || continue
		head -c4 "$c" 2>/dev/null | grep -q ELF || continue
		nm -D --defined-only "$c" 2>/dev/null | awk 'NF>=3{s=$3; sub(/@.*/,"",s); print s}'
	done
  done
  for c in /lib64/ld-linux*.so.* /lib/*/ld-linux*.so.*; do
	[ -f "$c" ] || continue
	nm -D --defined-only "$c" 2>/dev/null | awk 'NF>=3{s=$3; sub(/@.*/,"",s); print s}'
  done; } | sort -u > "$libsyms"
# رموز يصنعها الرابط أو crtbegin/crtend، لا كائن في قائمة الربط. قائمة مغلقة
# ومسمّاة، لا نمط يبتلع ما لا نعرفه.
printf '%s\n' _GLOBAL_OFFSET_TABLE_ __bss_start _edata _end __ehdr_start __dso_handle atexit >> "$libsyms"
sort -u -o "$libsyms" "$libsyms"

stamp=linuxBuild/build/.config-stamp
stamp_before=$(mktemp)
if [ -f "$stamp" ]; then cp "$stamp" "$stamp_before"; else : > "$stamp_before"; fi

fail=0; skipped=0; checked=0
for pi in "${!PROFILE_NAMES[@]}"; do
	prof=${PROFILE_NAMES[$pi]}
	[ -n "$only" ] && [ "$prof" != "$only" ] && continue
	read -r -a flags <<< "${PROFILE_FLAGS[$pi]}"
	for tgt in "${TARGETS[@]}"; do
		# make -n يطبع أمر الربط الطويل على أسطر؛ الوصل قبل التحليل، وإلا قُرئت
		# قائمة الكائنات ناقصة (٢٥ من ١٦٨ في build/alif) وطلعت رموز «ناقصة» هي
		# في الأمر نفسه.
		line=$(make -C linuxBuild -n -B -f Makefile "${flags[@]}" "$tgt" 2>/dev/null \
			| sed -e ':a' -e '/\\$/N; s/\\\n//; ta' \
			| grep -E -- "-o (\./)?${tgt//\//\\/}( |$)" | tail -1)
		if [ -f "$stamp" ] && ! cmp -s "$stamp_before" "$stamp"; then
			echo "REFUSED: ختم الإعداد تغيّر عند طلب ملف $prof - الكائنات على القرص مبنية بملف آخر، فلا يُفحص هذا الملف. ابنِه أولًا ثم أعد الفحص." >&2
			rm -f "$index" "$list" "$libsyms" "$stamp_before"; exit 2
		fi
		if [ -z "$line" ]; then
			echo "SKIP: لا سطر ربط لـ$tgt في ملف $prof" >&2; skipped=1; continue
		fi
		inputs=()
		for tok in $line; do
			case "$tok" in
				*.o|*.a) p="$tok"; case "$p" in /*) ;; *) p="linuxBuild/$p" ;; esac
				         inputs+=("$p") ;;
			esac
		done
		if [ ${#inputs[@]} -eq 0 ]; then
			echo "SKIP: لم أستخرج مدخلات ربط لـ$tgt في ملف $prof" >&2; skipped=1; continue
		fi
		out=$(mktemp /tmp/closure.XXXXXX.o); rm -f "$out"
		if ! ld -r --allow-multiple-definition -o "$out" "${inputs[@]}" 2>/tmp/closure.err; then
			# ربط جزئي فاشل ليس نتيجة: قائمة مدخلاتي قد تكون ناقصة، وهذا لا يُقرأ
			# على أنه «الرمز موجود» ولا على أنه «الرمز ناقص».
			echo "SKIP: الربط الجزئي لـ$tgt في ملف $prof فشل، وهذا ليس نتيجة:" >&2
			head -3 /tmp/closure.err >&2; rm -f "$out"; skipped=1; continue
		fi
		undef=$(mktemp)
		nm -u "$out" 2>/dev/null | awk '$1=="U"{s=$2; sub(/@.*/,"",s); print s}' | sort -u > "$undef"
		missing=$(comm -23 "$undef" "$libsyms")
		# من يطلب الرمز؟ ثلاث معلومات في السطر: الرمز، الهدف، والملف الذي يطلبه
		# (والذي يعرّفه إن كان معرَّفًا في مكان آخر) - وإلا بقي القارئ يدوّر.
		req=$(mktemp)
		if [ -n "$missing" ]; then
			nm -u -A "${inputs[@]}" 2>/dev/null | awk '$2=="U"{s=$3; sub(/@.*/,"",s); print s"\t"$1}' | sort -u > "$req"
		fi
		if [ -n "$missing" ]; then
			while IFS= read -r sym; do
				[ -z "$sym" ] && continue
				where=$(grep -m1 -F "$sym	" "$index" | cut -f2)
				needer=$(grep -m1 -F "$sym	" "$req" | cut -f2)
				printf 'FAIL: %s - غير معرَّف في ربط %s (ملف %s)، يطلبه %s%s\n' "$sym" "$tgt" "$prof" "${needer:-؟}" "${where:+، ويعرّفه $where}"
				fail=1
			done <<< "$missing"
		fi
		checked=$((checked+1))
		# بصمة ما قرأه الفحص فعلًا: تغيّر أي كائن يغيّرها، فلا يُنسب رقم إلى شجرة
		# غير التي قيس عليها.
		digest=$(md5sum "${inputs[@]}" 2>/dev/null | sort -k2 | md5sum | cut -c1-12)
		[ $verbose -eq 1 ] && echo "  $prof/$tgt: ${#inputs[@]} مدخل ربط (بصمة الكائنات $digest)، $(printf '%s' "$missing" | grep -c .) رمز بلا تعريف"
		rm -f "$undef" "$out" "$req"
	done
done
rm -f "$index" "$list" "$libsyms" "$stamp_before"

if [ $fail -ne 0 ]; then exit 1; fi
if [ $skipped -ne 0 ] || [ $checked -eq 0 ]; then
	echo "INCOMPLETE: لم يُفحص كل شيء (انظر SKIP أعلاه) - هذا ليس PASS" >&2
	exit 2
fi
echo "PASS: كل رمز تطلبه أرشيفات رست معرَّف داخل ربط هدفه (${TARGETS[*]}، ملف ${only:-all})"
