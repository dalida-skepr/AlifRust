#!/bin/bash
# حارس: نداء داخلي في كائن ++C بيروح لجسم ++C بعد إعادة التسمية.
# objcopy --redefine-sym بيعيد تسمية الرمز، والـrelocation اللي بيشاور عليه بيمشي معاه،
# فالنداء الداخلي بيتحوّل لـ<الاسم>_cpp تلقائيًا ويستدعي جسم ++C بدل جسم رست.
# التخريب على جسم رست بعد كده لا يثبت شيئًا عن هذا المسار.
set -u
BUILD="${1:-linuxBuild/build}"
BIN="${2:-}"
ALLOWED="${SWITCH_BYPASS_ALLOWED-AlifCompile_rustc.o:_alifCompiler_exitScope_cpp
AlifCompile_rustc.o:_alifCompiler_getRefType_cpp
AlifCompile_rustc.o:_alifCompiler_optimizeAndAssemble_cpp}"
LIST=$(mktemp)
# قائمة فارغة = لا سطر وهمي: `printf '%s\n' ""` يكتب سطرًا فارغًا، فيُقرأ مدخلًا
# قديمًا غير موجود ويفشل الحارس على لا شيء.
if [ -n "$ALLOWED" ]; then printf '%s\n' "$ALLOWED" > "$LIST"; else : > "$LIST"; fi
# حارس بيفشل لأن الأوراكل غايب أسوأ من حارس غايب: بيعلّم الناس إزاي يعطّلوه.
# الكائنات مش موجودة (شجرة منسوخة جزئيًا، أو بناء لسه ما اتعملش) ⇒ **غير مقيس**، مش FAIL.
# الحكم على التجاوز يحتاج كائنات موجودة؛ من غيرها مفيش ما يُحكم عليه.
_obj_count=$(ls "$BUILD"/*.o 2>/dev/null | wc -l)
if [ "$_obj_count" -eq 0 ]; then
	echo "switch-bypass: مفيش كائنات في $BUILD - الحارس مش مقيس (مش FAIL)" >&2
	exit 2
fi
FOUND=$(mktemp)
for f in "$BUILD"/*.o; do
	[ -e "$f" ] || continue
	objdump -dr "$f" 2>/dev/null | grep -E 'R_X86_64_(PLT32|PC32)' | awk '{print $3}' \
		| sed 's/-0x[0-9a-f]*$//' | grep '_cpp$' | sort -u | while read -r sym; do
			plain=$(printf '%s' "$sym" | c++filt | sed 's/(.*//')
			printf '%s:%s\n' "$(basename "$f")" "$plain"
		done >> "$FOUND"
done
sort -u -o "$FOUND" "$FOUND"
total=$(grep -c '' "$FOUND" || true)
allowed=$(grep -c '' "$LIST" || true)
new=$(comm -23 "$FOUND" <(sort -u "$LIST") | grep -c '' || true)
gone=$(comm -13 "$FOUND" <(sort -u "$LIST") | grep -c '' || true)
echo "switch-bypass: $total internal call(s) reach a C++ body after renaming (allowed $allowed)"
fail=0
if [ "$new" -gt 0 ]; then
	echo "FAIL: internal call(s) to a C++ body that are not on the allowed list:" >&2
	comm -23 "$FOUND" <(sort -u "$LIST") | sed 's/^/  /' >&2
	echo "  fix: delete the C++ body so internal and external calls both reach Rust (see UStrObject.cpp), or stop renaming the function." >&2
	fail=1
fi
if [ "$gone" -gt 0 ]; then
	echo "FAIL: allowed entries no longer found - the fix landed, update ALLOWED in this script:" >&2
	comm -13 "$FOUND" <(sort -u "$LIST") | sed 's/^/  /' >&2
	fail=1
fi
# ---------------------------------------------------------------------------
# الطبقة الثانية: الثنائي النهائي.
# «مستبعد من الربط» != «مش في الثنائي» != «مش بيتنفّذ». الفحص الأول فوق يسأل عن
# الـrelocations داخل الكائنات؛ وهذا يسأل عن الثنائي: كل رمز `_cpp` معرَّف فيه هو
# جسم ++C محفوظ كمرجع، والمطلوب ألا يناديه إلا طبقة رست. الطبقة دي كانت غير
# محروسة بالكامل: `alifTokenizer_get` مش في أي `ported*.txt`، فحارس الأجسام مش
# شايفه، والجسم ++C موجود في الثنائي (1760 بايت) و`call` ليه صفر - بفضل فحص
# يدوي، لا حارس. الأسماء أدناه مش مخمَّنة: `rg -o '\b\w+_cpp\b' rust-port`
# يرجّع اثنين، وكل واحد له سبب مكتوب. أي رمز آخر بمستدعٍ = فشل باسمه وعدده.
BINARY_ALLOWED='alifStaticType_initBuiltin_cpp:rust-port/types/bridges.cpp: بناء الأنواع المدمجة عبر الجسم ++C'
# خط أساس: نداءات ++C داخلية معروفة ومقيسة، تُنقص ولا تُمدّ. الاسم هنا يُنبّه ولا
# يُفشل؛ والاسم الجديد بمستدعٍ يفشل. الثلاثة نداءات حقيقية من `alifAST_compile`
# إلى أجسام ++C محفوظة في المترجم (مقيسة على ثنائي حقيقي) — مسار واحد، والتبديل
# غير نافذ فيه حتى ينقل مسلك codegen `AlifAST.cpp`.
BINARY_BASELINE='_alifCompiler_exitScope_cpp:نداء من alifAST_compile داخل AlifCompile.cpp
_alifCompiler_optimizeAndAssemble_cpp:نداء من alifAST_compile داخل AlifCompile.cpp
_alifCompiler_getRefType_cpp:نداء من _alifCompiler_lookupArg_cpp داخل AlifCompile.cpp'
if [ -z "$BIN" ]; then
	echo "switch-bypass: لا ثنائي معطى - الفحص الثنائي لم يُنفَّذ؛ نادِه بالثنائي لتغطيته" >&2
else
	if [ ! -f "$BIN" ]; then
		echo "switch-bypass: $BIN غير موجود - لا يُقاس ثنائي غائب" >&2
		exit 2
	fi
	for t in nm objdump; do
		command -v "$t" >/dev/null 2>&1 || { echo "switch-bypass: $t مفقود - لا قياس بلا binutils" >&2; exit 2; }
	done
	# الأسماء قد تكون mangled (نداء ++C) أو مجرّدة (هدف objcopy --redefine-sym).
	# التوحيد: -C للفك، ثم حذف قوس المعاملات، فالمقارنة على الاسم وحده.
	SYMS=$(nm -C --defined-only --print-size "$BIN" 2>/dev/null | awk '{n=$4; sub(/\(.*/,"",n); if (n ~ /_cpp$/) print n"\t"$2}' | sort -u)
	if [ -z "$SYMS" ]; then
		echo "switch-bypass: صفر رمز _cpp في $BIN - الطبقة غير موجودة، وصفر مقيس ليس نجاحًا" >&2
		exit 2
	fi
	CALLS=$(mktemp)
	# عدّ **مواضع النداء** لا ذكر الاسم، وثلاث دقائق تفرق:
	# 1. `call sym` نداء. `jmp sym` من دالة أخرى tail call، ويُحتسب.
	# 2. `jmp sym+0x1a4` قفزة إلى يبل **داخل الدالة نفسها** (جدول `switch`)، وليست
	#    نداءً. شيل الانزياح قبل المقارنة كان يحوّلها إلى `sym` فيولّد ٢١ مستدعيًا
	#    وهميًا لـ`alifTokenizer_get_cpp` على ثنائي حقيقي. الانزياح يبقى، والمقارنة
	#    على الاسم وحده تفشل له — وهو المطلوب.
	# 3. `sym@plt` نداء عبر PLT ويُحتسب بعد نسخ اللاحقة؛ `sym@got.plt` ستَب PLT نفسه
	#    وليس موضع نداء، فيُستثنى.
	# والدالة الحالية تُتتبَّع من أسطر `<name>:`: `jmp` إلى نفس الدالة لا يُحتسب.
	objdump -d -C --no-show-raw-insn "$BIN" 2>/dev/null \
		| awk '
			/^[0-9a-f]+ <.*>:$/ { cur=$2; gsub(/[<>:]/,"",cur); next }
			{
				if ($2 != "call" && $2 != "jmp") next
				for (i=1; i<=NF; i++) {
					if ($i !~ /^</) continue
					s=$i; gsub(/[<>]/,"",s)
					if (s ~ /@got/) continue
					if (s ~ /\+0x/) continue
					sub(/@plt$/,"",s)
					if ($2 == "jmp" && s == cur) continue
					print s
				}
			}' \
		| sort | uniq -c > "$CALLS"
	nsym=$(printf '%s\n' "$SYMS" | grep -c . || true)
	echo "switch-bypass: $nsym C++ bod(y/ies) kept as *_cpp in $(basename "$BIN")"
	while IFS="$(printf '\t')" read -r sym size; do
		[ -n "$sym" ] || continue
		c=$(awk -v s="$sym" '$2==s {print $1; exit}' "$CALLS")
		[ -n "$c" ] || c=0
		[ "$c" -eq 0 ] && continue
		reason=$(printf '%s\n' "$BINARY_ALLOWED" | awk -F: -v s="$sym" '$1==s {print substr($0, index($0,":")+1); exit}')
		baseline=$(printf '%s\n' "$BINARY_BASELINE" | awk -F: -v s="$sym" '$1==s {print substr($0, index($0,":")+1); exit}')
		if [ -n "$reason" ]; then
			echo "switch-bypass: ALLOWED $sym - $c caller(s) - $reason"
		elif [ -n "$baseline" ]; then
			echo "switch-bypass: BASELINE $sym - $c caller(s) - $baseline"
		else
			echo "FAIL: $sym has $c caller(s) in the binary - the switch is not effective for this entry" >&2
			fail=1
		fi
	done <<EOF
$SYMS
EOF
	printf '%s\n' "$BINARY_ALLOWED" | while IFS=: read -r s _r; do
		[ -n "$s" ] || continue
		printf '%s\n' "$SYMS" | awk -v s="$s" '$1==s{f=1} END{exit !f}' || \
			echo "switch-bypass: WARN - القائمة تذكر $s ولا وجود له في الثنائي؛ احذف المدخل" >&2
	done
	rm -f "$CALLS"
fi
rm -f "$LIST" "$FOUND"
[ "$fail" -eq 0 ] && echo "switch-bypass: OK - no unlisted internal call reaches a C++ body"
exit "$fail"
