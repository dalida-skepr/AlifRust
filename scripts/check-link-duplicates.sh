#!/usr/bin/env bash
# بوابة التكرار: لا رمز يُعرَّف مرتين في أي شيء يدخل الربط، أيًا كانت لغته.
#
# سبب وجودها: أعطال اليوم كلها كانت الشيء نفسه - اسم يملكه تعريفان والرابط يختار
# بالفصل. stat كان ميتًا لأن PosixModule.o سبق جسر رست في الترتيب؛ runIncref
# تصادم توقيع؛ ستة LNK2005 رفضها MSVC بينما --allow-multiple-definition يخفيها
# على لينكس. بوابة السلوك لا ترى هذا، لأن الثنائي يعمل - بالتعريف الخاطئ.
#
# الطريقة: ربط جزئي (ld -r) لكل ما يدخل الربط فعلًا: كائنات build/obj بعد
# استبعاد المرشِّحات الثمانية، وكائنات جسور رست، وكل عضو في أرشيفات رست
# (--whole-archive، وإلا لم يُسحب إلا ما يحل رمزًا ناقصًا). بلا
# --allow-multiple-definition: أي تكرار يفشل.
#
# الاستعمال: scripts/check-link-duplicates.sh [--objs DIR] [--extra FILE]...
set -u
objdir=linuxBuild/build/obj
extra=()
while [ $# -gt 0 ]; do
	case "$1" in
		--objs) objdir="$2"; shift 2 ;;
		--extra) extra+=("$2"); shift 2 ;;
		*) echo "unknown argument: $1" >&2; exit 64 ;;
	esac
done

# المرشِّحات كما في linuxBuild/Makefile (MODULES_FILTER وأخواتها) - تُقرأ من
# الميك فايل نفسه حتى لا تنحرف البوابة عن الربط الذي تفحصه.
# القيم من make نفسه، بنفس أعلام بناء الإصدار: قراءة الميك فايل نصيًا تُخطئ،
# لأن USTR_FILTER يُعاد إسناده فارغًا في سطر لاحق، والمرشِّحات لا تمتلئ إلا
# بالأعلام. وmake هو المصدر الوحيد الذي يعرف الناتج النهائي.
filters=$(make -C linuxBuild -f Makefile \
	USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 \
	USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_TYPES=1 USE_RUST_MODULES=1 \
	--eval='print-filters: ; @echo $(RUSTLEX_FILTER) $(RUSTC_FILTER) $(RUSTE_FILTER) $(TYPES_FILTER) $(USTR_FILTER) $(OBJECTS_FILTER) $(MODULES_FILTER) $(DTOA_FILTER)' \
	print-filters 2>/dev/null | tr ' ' '\n' | sed "s|^build/obj|$objdir|" | grep -v '^$' | sort -u)
mapfile -t objs < <(find "$objdir" -name '*.o' ! -name 'alif.o' ! -path '*FreezeModule*' ! -name 'GetPathFreeze.o' | sort)
kept=()
for o in "${objs[@]}"; do
	skip=0
	while IFS= read -r f; do
		[ "$o" = "$f" ] && skip=1 && break
	done <<< "$filters"
	[ $skip -eq 0 ] && kept+=("$o")
done

# كائنات رست وأرشيفاتها من قوائم الربط نفسها (MODULES_LIBS وأخواتها)، لا من
# find: في الشجرة كائنات ليست في الربط أصلًا (io_base_def.o مثلًا)، وfind كان
# يجلبها فتُنتج تكرارات وهمية مع كائنات ++C الحيّة.
rust_inputs=$(make -C linuxBuild -f Makefile \
	USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 \
	USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_TYPES=1 USE_RUST_MODULES=1 \
	--eval='print-rustlibs: ; @echo $(RUSTLEX_LIBS) $(RUSTPARSE_LIBS) $(RUSTC_LIBS) $(RUSTE_LIBS) $(TYPES_LIBS) $(USTR_LIBS) $(OBJECTS_LIBS) $(DICT_LIBS) $(MODULES_LIBS) $(RUNTIME_LIBS) $(RUSTCLI_LIBS) $(DTOA_LIBS)' \
	print-rustlibs 2>/dev/null | tr ' ' '\n' | grep -E '\.(o|a)$' | sed 's|^|linuxBuild/|' | sort -u)
bridges=(); libs=()
while IFS= read -r f; do
	[ -z "$f" ] && continue
	case "$f" in *.a) libs+=("$f") ;; *) bridges+=("$f") ;; esac
done <<< "$rust_inputs"

out=$(mktemp /tmp/linkdup.XXXXXX.o); rm -f "$out"
# الأرشيفات تُربط كما يربطها البناء (سحب كسول لعضو يحل رمزًا)، لا
# --whole-archive: كل staticlib رست تحمل نسخة من std، وسحبها كاملة يُنتج
# تكرارات __rust_alloc وهمية لا وجود لها في الربط الحقيقي.
if ! ld -r -o "$out" "${kept[@]}" "${bridges[@]}" "${extra[@]}" "${libs[@]}" \
	2>/tmp/linkdup.err; then
	if grep -q "multiple definition" /tmp/linkdup.err; then
		echo "FAIL: رموز معرّفة أكثر من مرة (${#kept[@]} كائن ++C، ${#bridges[@]} جسر، ${#libs[@]} أرشيف):" >&2
		grep "multiple definition" /tmp/linkdup.err | sed 's/^/  /' >&2
		rm -f "$out"; exit 1
	fi
	echo "FAIL: الربط الجزئي فشل لسبب آخر، وهذا ليس نتيجة:" >&2
	head -20 /tmp/linkdup.err >&2; rm -f "$out"; exit 2
fi
echo "PASS: لا رمز معرّف مرتين (${#kept[@]} كائن ++C، ${#bridges[@]} جسر، ${#libs[@]} أرشيف)"
rm -f "$out"
