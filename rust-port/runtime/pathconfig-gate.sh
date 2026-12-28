#!/bin/bash
# بوابة PathConfig: نفس المدخلات على تنفيذ رست وتنفيذ ++C، والخرجان يُقارنان
# بايتًا ببايت. «البرنامج يعمل» لا تكفي: مسار نسبي بدل مطلق أو فاصل زائد يكسر
# البحث عن الوحدات لاحقًا ولا يظهر في أي اختبار وظيفي.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT" || exit 2
. "$HERE/../../scripts/rust-env.sh"
SRC="$ROOT/source"
INC="-I $SRC/Alif -I $SRC/AlifCore/Include/Core -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic -I $SRC/Modules/_io -I $SRC/Modules/_io/clinic"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

( cd "$HERE" && cargo build --release > "$TMP/cargo.log" 2>&1 ) || { tail -5 "$TMP/cargo.log"; echo "pathconfig-gate: FAILED - crate build"; exit 1; }

c++ -std=c++20 -O2 -w $INC -DALIF_RUST_RUNTIME -c "$HERE/pathconfig-gate.cpp" -o "$TMP/gate.o" || { echo "pathconfig-gate: FAILED - harness"; exit 1; }
# نسخة ++C من ملف الإعداد وحده: هي المرجع الذي يُقارن به تنفيذ رست.
c++ -std=c++20 -O2 -w $INC -c "$SRC/AlifCore/Objects/PathConfig.cpp" -o "$TMP/PathConfig_cpp.o" || { echo "pathconfig-gate: FAILED - C++ reference object"; exit 1; }

OBJS=$(find linuxBuild/build/obj -name '*.o' \
	| grep -v 'config_check.o' \
	| grep -v 'AlifCore/Objects/PathConfig.o' \
	| grep -v 'AlifCore/Objects/UStrObject.o' \
	| grep -v 'build/obj/FreezeModule/FreezeModule.o' \
	| tr '\n' ' ')

# نفس مدخلات ربط gil-teardown: الجسور والحِزم التي يحتاجها الثنائي كاملًا.
c++ -std=c++20 -O2 -w $INC -DALIF_RUST_RUNTIME -c "$HERE/bridges.cpp" -o "$TMP/rt_bridges.o" || { echo "pathconfig-gate: FAILED - runtime bridges"; exit 1; }
c++ -std=c++20 -O2 -w $INC -DALIF_RUST_RUNTIME -c "$HERE/../cli/bridges.cpp" -o "$TMP/cli_bridges.o" || { echo "pathconfig-gate: FAILED - cli bridges"; exit 1; }
c++ -std=c++20 -O2 -w $INC -c "$HERE/../ustr/bridges.cpp" -o "$TMP/ustr_bridges.o" || { echo "pathconfig-gate: FAILED - ustr bridges"; exit 1; }
( cd "$HERE/../ustr" && cargo build --release > "$TMP/cargo_ustr.log" 2>&1 ) || { tail -5 "$TMP/cargo_ustr.log"; echo "pathconfig-gate: FAILED - ustr crate"; exit 1; }

link_one() {
	out=$1; pathobj=$2; extra=${3:-}
	c++ -std=c++20 -O1 -w $INC -DALIF_RUST_RUNTIME "$TMP/gate.o" $OBJS "$pathobj" $extra \
		"$HERE/../parser/bridges.o" "$TMP/rt_bridges.o" "$TMP/ustr_bridges.o" "$TMP/cli_bridges.o" \
		linuxBuild/build/UStrObject_rustc.o "$HERE/../ustr/switch.o" \
		linuxBuild/build/obj/AlifCore/Objects/GetPath.o \
		-Wl,--wrap=_Z31_alifPathConfig_computeSysPath0PK15AlifWStringListPP10AlifObject \
		-Wl,--allow-multiple-definition -Wl,--start-group \
		"$HERE/../ustr/target/release/libalif_ustr.a" "$HERE/../parser/target/release/libalif_parser.a" \
		"$HERE/../runtime/target/release/libalif_runtime.a" "$HERE/../cli/target/release/libalif_cli.a" \
		-Wl,--end-group -rdynamic -ldl -lpthread -lm -o "$out"
}

# في ربط المرجع ++C تُستبدل كائنات PathConfig بنسخة بلا ماكرو، فتُفقد الجسور التي
# تطلبها الحِزمة من جهتها. الحِزمة لا تُستعمل في هذا الربط، فتُعرَّف هنا كي يُحلّ
# الربط ولا يُنفَّذ منها شيء.
cat > "$TMP/pc_stubs.cpp" <<'STUB'
#include <cstddef>
#include <cstdint>
#include <cstdlib>
extern "C" void* alifRustC_cfgStr(void*, int32_t) { abort(); }
extern "C" int32_t alifRustC_cfgInt(void*, int32_t) { abort(); }
extern "C" ptrdiff_t alifRustC_cfgListLen(void*) { abort(); }
extern "C" void* alifRustC_cfgListItem(void*, ptrdiff_t) { abort(); }
extern "C" int32_t alifRustC_cfgSetStr(void*, int32_t, void*) { abort(); }
extern "C" void alifRustC_cfgIntSet(void*, int32_t, int32_t) { abort(); }
extern "C" void* alifRustC_pcDup(void*) { abort(); }
extern "C" void alifRustC_pcFree(void*) { abort(); }
extern "C" void* alifRustC_pcAlloc(size_t) { abort(); }
extern "C" uint32_t alifRustC_pcDelim(void) { abort(); }
extern "C" size_t alifRustC_pcWcsLen(void*) { abort(); }
STUB
c++ -std=c++20 -O1 -w -c "$TMP/pc_stubs.cpp" -o "$TMP/pc_stubs.o" || { echo "pathconfig-gate: FAILED - stubs"; exit 1; }

link_one "$TMP/gate-rust" linuxBuild/build/obj/AlifCore/Objects/PathConfig.o 2>"$TMP/link1.log" || { tail -5 "$TMP/link1.log"; echo "pathconfig-gate: FAILED - link (rust)"; exit 1; }
link_one "$TMP/gate-cpp" "$TMP/PathConfig_cpp.o" "$TMP/pc_stubs.o" 2>"$TMP/link2.log" || { tail -5 "$TMP/link2.log"; echo "pathconfig-gate: FAILED - link (cpp)"; exit 1; }

"$TMP/gate-rust" tests/cli_fixtures/ok.alif >"$TMP/rust.out" 2>&1
"$TMP/gate-cpp" tests/cli_fixtures/ok.alif >"$TMP/cpp.out" 2>&1

# اسم الملف التنفيذي يظهر في مسار البرنامج، وهو يختلف بين البنائين بلا معنى؛
# يُوحَّد قبل المقارنة كي لا يُخفي الاختلاف الحقيقي وراء ضجيج.
sed -i "s|$TMP/gate-rust|BINARY|g" "$TMP/rust.out"
sed -i "s|$TMP/gate-cpp|BINARY|g" "$TMP/cpp.out"

if ! grep -q '^PATHCONFIG: computed=\[' "$TMP/rust.out" || ! grep -q '^PATHCONFIG: computed=\[' "$TMP/cpp.out"; then
	echo "pathconfig-gate: FAILED - no computed path"
	tail -n 3 "$TMP/rust.out" "$TMP/cpp.out"
	exit 1
fi

if ! diff -u "$TMP/cpp.out" "$TMP/rust.out" >"$TMP/diff.txt"; then
	echo "pathconfig-gate: FAILED - the two implementations disagree"
	head -20 "$TMP/diff.txt"
	exit 1
fi

echo "pathconfig-gate: OK - both implementations agree:"
grep '^PATHCONFIG: computed=' "$TMP/rust.out"
