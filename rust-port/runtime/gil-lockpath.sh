#!/bin/bash
# بوابة مسار إنهاء الـGIL: تُنادي alifEval_finiGIL على مفسّر حيّ، بعد أن تكتمل
# التهيئة، وتؤكّد أن gil_ مُسح وأن destroy_gil نفّذ فعله.
#
# الشجرة نفسها تنادي الإنهاء قبل التهيئة فقط (AlifLifeCycle.cpp:309)، على مفسّر
# gil_ فيه nullptr، فترجع من أول فحص. هذا الاختبار هو المُنادي الوحيد للمسار
# الآخر، ويُربط بالثنائي الحقيقي بـ -Wl,--wrap، فلا تُعدَّل شيفرة تحت الاختبار.
#
#   ./rust-port/runtime/gil-lockpath.sh
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT" || exit 2
. "$(dirname "$0")/../../scripts/rust-env.sh"
SRC="$ROOT/source"
INC="-I $SRC/Alif -I $SRC/AlifCore/Include/Core -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

( cd "$HERE/../runtime" && cargo build --release > "$TMP/cargo_rt.log" 2>&1 ) || { tail -5 "$TMP/cargo_rt.log"; echo "gil-lockpath: FAILED - runtime crate build"; exit 1; }
c++ -std=c++20 -O2 -w $INC -DALIF_RUST_RUNTIME -c "$HERE/bridges.cpp" -o "$TMP/rt_bridges.o" || { echo "gil-lockpath: FAILED - runtime bridges"; exit 1; }
c++ -std=c++20 -O2 -w $INC -DALIF_RUST_RUNTIME -c "$HERE/../cli/bridges.cpp" -o "$TMP/cli_bridges.o" || { echo "gil-lockpath: FAILED - cli bridges"; exit 1; }
c++ -std=c++20 -O2 -w $INC -DALIF_RUST_RUNTIME -c "$HERE/gil-lockpath.cpp" -o "$TMP/gil_lockpath.o" || { echo "gil-lockpath: FAILED - test object"; exit 1; }

c++ -std=c++20 -O2 -w $INC -c "$HERE/../ustr/bridges.cpp" -o "$TMP/ustr_bridges.o" || { echo "gil-lockpath: FAILED - ustr bridges"; exit 1; }
( cd "$HERE/../ustr" && cargo build --release > "$TMP/cargo_ustr.log" 2>&1 ) || { tail -5 "$TMP/cargo_ustr.log"; echo "gil-lockpath: FAILED - ustr crate build"; exit 1; }

OBJS=$(find linuxBuild/build/obj -name '*.o' \
	| grep -v 'config_check.o' \
	| grep -v 'AlifCore/Objects/UStrObject.o' \
	| grep -v 'build/obj/FreezeModule/FreezeModule.o' \
	| tr '\n' ' ')

c++ -std=c++20 -O1 -w $INC -DALIF_RUST_RUNTIME "$TMP/gil_lockpath.o" $OBJS \
	"$HERE/../parser/bridges.o" "$TMP/rt_bridges.o" "$TMP/ustr_bridges.o" "$TMP/cli_bridges.o" \
	linuxBuild/build/UStrObject_rustc.o "$HERE/../ustr/switch.o" \
	linuxBuild/build/obj/AlifCore/Objects/GetPath.o \
	-Wl,--wrap=_Z16alifEval_initGILP10AlifThreadi \
	-Wl,--allow-multiple-definition -Wl,--start-group "$HERE/../ustr/target/release/libalif_ustr.a" "$HERE/../parser/target/release/libalif_parser.a" "$HERE/../runtime/target/release/libalif_runtime.a" "$HERE/../cli/target/release/libalif_cli.a" -Wl,--end-group \
	-rdynamic -ldl -lpthread -lm -o "$TMP/alif-lockpath" || { echo "gil-lockpath: FAILED - link"; exit 1; }

out=$(ALIF_GIL_TRACE=1 "$TMP/alif-lockpath" tests/cli_fixtures/ok.alif 2>&1)
rc=$?
if [ $rc -ne 0 ]; then
	echo "gil-lockpath: FAILED - the run did not finish (rc=$rc)"
	echo "$out" | tail -5
	exit 1
fi

line=$(echo "$out" | grep '^LOCKPATH:' | head -1)
case "$line" in
	"LOCKPATH: OK"*)
		# الحالة صحيحة لا تكفي: قد تكون الدالة ++C هي التي عملت. الأثر يُثبت أن
		# المسار المنقول إلى رست هو الذي نُفِّذ.
		if ! echo "$out" | grep -q '^\[gil\] take'; then
			echo "gil-lockpath: FAILED - the Rust take path did not run"
			exit 1
		fi
		if ! echo "$out" | grep -q '^\[gil\] drop'; then
			echo "gil-lockpath: FAILED - the Rust drop path did not run"
			exit 1
		fi
		echo "gil-lockpath: OK - $line"
		exit 0
		;;
	"")
		echo "gil-lockpath: FAILED - the teardown path was never entered"
		exit 1
		;;
	*)
		echo "gil-lockpath: FAILED - $line"
		exit 1
		;;
esac
