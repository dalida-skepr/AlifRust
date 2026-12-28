#!/bin/bash
# بوابة محرّك التنسيق: كل حالة في الجدول تُنسَّق مرتين — مرة بمحرّك ++C
# (alifUStr_fromFormat) ومرة بمحرّك رست (alifRustUStr_formatOne) — ويُقارن
# الناتج نصًّا بايتًا ببايت في نفس التشغيل. لا يُقبل أي اختلاف.
#
#   ./rust-port/eval/formatcases.sh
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
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

( cd "$HERE" && cargo build --release > "$TMP/cargo.log" 2>&1 ) || { tail -5 "$TMP/cargo.log"; echo "formatcases: FAILED - crate build"; exit 1; }
c++ -std=c++20 -O2 -w $INC -c "$HERE/../ustr/bridges.cpp" -o "$TMP/ustr_bridges.o" || { echo "formatcases: FAILED - bridges"; exit 1; }

# المرجع يجب أن يكون ++C خالصًا: نستبعد كائن النص من القائمة ونبني نسخة بلا علم.
c++ -std=c++20 -O2 -w $INC -c "$SRC/AlifCore/Objects/UStrObject.cpp" -o "$TMP/UStrObject_cpp.o" || { echo "formatcases: FAILED - compile the C++ reference object"; exit 1; }

OBJS=$(find linuxBuild/build/obj -name '*.o' \
	| grep -v 'AlifCore/Objects/UStrObject.o' \
	| grep -v 'build/obj/Alif/alif.o' \
	| grep -v 'build/obj/FreezeModule/FreezeModule.o' \
	| grep -v 'AlifCore/Objects/GetPath.o' | tr '\n' ' ')

c++ -std=c++20 -O1 -w $INC "$HERE/formatcases.cpp" "$HERE/bridges.o" "$TMP/ustr_bridges.o" "$TMP/UStrObject_cpp.o" $OBJS \
	-Wl,--allow-multiple-definition -Wl,--start-group "$HERE/../ustr/target/release/libalif_ustr.a" -Wl,--end-group \
	-rdynamic -ldl -lpthread -lm -o "$TMP/formatcases" || { echo "formatcases: FAILED - link"; exit 1; }

"$TMP/formatcases" > "$TMP/out" 2>&1
rc=$?
if [ $rc -ne 0 ]; then
	echo "formatcases: FAILED - the table reported a difference (or crashed)"
	grep -A2 DIFF "$TMP/out" | head -20
	tail -1 "$TMP/out"
	exit 1
fi
echo "formatcases: OK - $(grep -c SAME "$TMP/out") cases identical between the C++ and Rust formatting engines"
