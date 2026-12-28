#!/bin/bash
# بوابة محرّك التنسيق: تُنسّق كل حالة بالمحرّك الحيّ (رست) وتقارن الناتج
# بايتًا ببايت بالملف formatcases.expected.
#
# من أين جاء formatcases.expected: من منسّق ++C نفسه، كما كان في الالتزام
# eb163a5b (آخر التزام يحمل uStr_fromFormatArg بجسم ++C)، ببناء المرجع
# التالي في مجلد مؤقت. الملف مخرَج مرجعي محفوظ، لا يُعاد توليده من مخرَج
# رست أبدًا: توليده من المحرّك الذي يُقاس هو نفسه إلغاء للبوابة.
#
#   ./rust-port/eval/formatcases.sh                       # البوابة
#   ./rust-port/eval/formatcases.sh --regenerate-reference # لإعادة التوليد (نادر، ويُراجع الفرق)
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT" || exit 2
export PATH=/workspace/toolchain/cargo/bin:$PATH
export RUSTUP_HOME=/workspace/toolchain/rustup
export CARGO_HOME=/workspace/toolchain/cargo
SRC="$ROOT/source"
INC="-I $SRC/Alif -I $SRC/AlifCore/Include/Core -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic"
CPP_REF_COMMIT=eb163a5b
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# حِزمة النص وحدها: هي التي تُربط أدناه.
( cd "$HERE/../ustr" && cargo build --release > "$TMP/cargo.log" 2>&1 ) || { tail -5 "$TMP/cargo.log"; echo "formatcases: FAILED - crate build"; exit 1; }
c++ -std=c++20 -O2 -w $INC -c "$HERE/../ustr/bridges.cpp" -o "$TMP/ustr_bridges.o" || { echo "formatcases: FAILED - bridges"; exit 1; }
( cd "$HERE/../runtime" && cargo build --release > "$TMP/cargo_rt.log" 2>&1 ) || { tail -5 "$TMP/cargo_rt.log"; echo "formatcases: FAILED - runtime crate build"; exit 1; }
c++ -std=c++20 -O2 -w $INC -DALIF_RUST_RUNTIME -c "$HERE/../runtime/bridges.cpp" -o "$TMP/rt_bridges.o" || { echo "formatcases: FAILED - runtime bridges"; exit 1; }

OBJS=$(find linuxBuild/build/obj -name '*.o' \
	| grep -v 'config_check.o' \
	| grep -v 'AlifCore/Objects/UStrObject.o' \
	| grep -v 'build/obj/Alif/alif.o' \
	| grep -v 'build/obj/FreezeModule/FreezeModule.o' \
	| tr '\n' ' ')
# كائن النص: إمّا كائن الشجرة (المسار الحيّ) أو كائن المرجع المبني من الالتزام المثبّت.
if [ "${1:-}" = "--regenerate-reference" ]; then
	git show "$CPP_REF_COMMIT:source/AlifCore/Objects/UStrObject.cpp" > "$TMP/UStrObject_ref.cpp" || { echo "formatcases: FAILED - cannot read the reference source"; exit 1; }
	c++ -std=c++20 -O2 -w $INC -I "$SRC/AlifCore/Objects" -DFORMATCASES_REFERENCE -c "$TMP/UStrObject_ref.cpp" -o "$TMP/UStrObject_ref.o" || { echo "formatcases: FAILED - compile the reference object"; exit 1; }
	DEFS="-DFORMATCASES_REFERENCE"
	USTR_OBJ="$TMP/UStrObject_ref.o"
else
	USTR_OBJ="linuxBuild/build/UStrObject_rustc.o $HERE/../ustr/switch.o"
	DEFS=""
fi

# كائنات الشجرة قد تكون مبنية بUSE_RUST_PARSER=1، وعندها يطلب AlifParser.o
# alifRustParser_parseFile: نضيف جسر المحلل وحِزمته حتى يُربط الهيكل في الحالتين.
c++ -std=c++20 -O1 -w $INC -DALIF_RUST_RUNTIME $DEFS "$HERE/formatcases.cpp" "$HERE/bridges.o" "$TMP/ustr_bridges.o" $USTR_OBJ $OBJS \
	"$HERE/../parser/bridges.o" "$TMP/rt_bridges.o" linuxBuild/build/obj/AlifCore/Objects/GetPath.o \
	-Wl,--wrap=alifRustUStr_formatTo \
	-Wl,--allow-multiple-definition -Wl,--start-group "$HERE/../ustr/target/release/libalif_ustr.a" "$HERE/../parser/target/release/libalif_parser.a" "$HERE/../runtime/target/release/libalif_runtime.a" -Wl,--end-group \
	-rdynamic -ldl -lpthread -lm -o "$TMP/formatcases" || { echo "formatcases: FAILED - link"; exit 1; }

"$TMP/formatcases" > "$TMP/out" 2>&1
rc=$?
if [ $rc -ne 0 ]; then
	echo "formatcases: FAILED - the table reported a difference (or crashed)"
	grep -A2 DIFF "$TMP/out" | head -20
	tail -1 "$TMP/out"
	exit 1
fi

if [ "${1:-}" = "--regenerate-reference" ]; then
	cp "$TMP/out" "$HERE/formatcases.expected"
	echo "formatcases: regenerated from the C++ reference at $CPP_REF_COMMIT ($(grep -c '' "$TMP/out") lines) - review the diff"
	exit 0
fi

if ! diff -u "$HERE/formatcases.expected" "$TMP/out" > "$TMP/diff" 2>&1; then
	echo "formatcases: FAILED - the table does not match formatcases.expected"
	head -40 "$TMP/diff"
	exit 1
fi
echo "formatcases: OK - $(grep -c '' "$TMP/out") cases match the recorded C++ reference output"
