#!/bin/bash
# فحص تفاضلي دائم لدوال النص: يبني المسارين (++C، ورست) ويقارن ناتج برامج
# النص بايتًا ببايت. سطر نجاح واحد عند التطابق، وفشل بصوت عالٍ عند أول اختلاف.
#
#   ./rust-port/eval/ustrcheck.sh          # من جذر الشجرة
#
# لا يحتاج تشغيلًا يدويًا قبل كل التزام: مساره مكتوب هنا ليُستدعى من البوابة.
set -uo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
cd "$ROOT" || exit 2

# لا يعمل الفحص إلا إذا تغيّر شيء يخصّ النص: كرين eval أو جسوره أو كائن النص.
# غير ذلك يُتخطّى، لأن دقيقتين على كل التزام في الشجرة تجعل الناس تلتف على البوابة.
CHANGED=$(git -C "$ROOT" status --porcelain -- rust-port/eval/src rust-port/eval/ustr_bridges.cpp rust-port/eval/ustr_switch.cpp source/AlifCore/Objects/UStrObject.cpp 2>/dev/null)
STAGED=$(git -C "$ROOT" diff --cached --name-only -- rust-port/eval/src rust-port/eval/ustr_bridges.cpp rust-port/eval/ustr_switch.cpp source/AlifCore/Objects/UStrObject.cpp 2>/dev/null)
if [ "${USTRCHECK_FORCE:-0}" != "1" ] and [ -z "$CHANGED" ] and [ -z "$STAGED" ]; then
	echo "ustrcheck: skipped - nothing under the string path changed (USTRCHECK_FORCE=1 to force)"
	exit 0
fi

# The toolchain lives under /workspace in the development sandbox; on CI it is on
# PATH already, so only pin it when that tree exists.
if [ -d /workspace/toolchain/rustup ]; then

    export PATH=/workspace/toolchain/cargo/bin:$PATH
    export RUSTUP_HOME=/workspace/toolchain/rustup
    export CARGO_HOME=/workspace/toolchain/cargo
fi
SRC="$ROOT/source"
INC="-I $SRC/Alif -I $SRC/AlifCore/Include/Core -I $SRC/AlifCore/Include/Main
 -I $SRC/AlifCore/Include/Main/Atomics -I $SRC/AlifCore/Include/Main/mimalloc
 -I $SRC/AlifCore/Include/Main/StringLib -I $SRC/AlifCore/Include/Main/FrozenModules
 -I $SRC/AlifCore/Objects/clinic"
OBJ="$ROOT/linuxBuild/build/obj/AlifCore/Objects/UStrObject.o"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"; cp -f "$TMP/UStrObject.cpp.o" "$OBJ" 2>/dev/null' EXIT

fail() { echo "ustrcheck: FAILED - $1"; [ -n "${2:-}" ] && { echo "--- expected (++C)"; head -5 "$2"; echo "--- got (rust)"; head -5 "$3"; }; exit 1; }

echo "ustrcheck: building the eval crate"
( cd "$HERE" && cargo build --release > "$TMP/cargo.log" 2>&1 ) || { tail -5 "$TMP/cargo.log"; fail "cargo build"; }

echo "ustrcheck: building the C++ reference"
cp -f "$OBJ" "$TMP/UStrObject.cpp.o"
# Only the objects whose compile flags change are removed. Deleting every object -
# which this script used to do - made each run rebuild the whole tree twice and took
# the gate past a hundred seconds. The three below are the ones a flagged build
# compiles differently: the parser define, the CLI define and the string define.
rm -f "$OBJ" \
      linuxBuild/build/obj/AlifCore/Objects/AlifParser.o \
      linuxBuild/build/obj/Alif/alif.o \
      linuxBuild/build/alif
( cd linuxBuild && make release -j4 > "$TMP/build-cpp.log" 2>&1 ) || { tail -5 "$TMP/build-cpp.log"; fail "build (cpp)"; }
cp -f linuxBuild/build/alif "$TMP/alif_cpp"

echo "ustrcheck: building the Rust path"
c++ -std=c++20 -O2 -w $INC -c "$HERE/ustr_bridges.cpp" -o "$HERE/ustr_bridges.o" || fail "compile ustr_bridges.o"
rm -f "$OBJ" linuxBuild/build/alif
( cd linuxBuild && make release -j4 USE_RUST_EVAL=1 \
    RUSTE_LIBS='-Wl,--allow-multiple-definition $(RUSTE_OBJ) $(EVAL_DIR)/bridges.o $(EVAL_DIR)/eval_switch.o $(EVAL_DIR)/ustr_bridges.o -Wl,--start-group $(EVAL_DIR)/target/release/libalif_eval.a -Wl,--end-group' \
    > "$TMP/build-rust.log" 2>&1 ) || { tail -5 "$TMP/build-rust.log"; fail "build (rust)"; }
cp -f linuxBuild/build/alif "$TMP/alif_rust"

# برنامج مولَّد: نصوص طويلة ومختلطة، حتى لا يعتمد الفحص على أمثلة قصيرة وحدها
{
  echo 'ط = ""'
  echo 'لكل ع في مدى(0, 300):'
  echo '	ط = ط + "س"'
  echo 'اطبع(طول(ط))'
  echo 'م = "عربي 😀 € abc" + ط[0:50]'
  echo 'اطبع(م[0:12])'
  echo 'اطبع(م[-12:])'
  echo 'ق = {م: 1, ط: 2, "": 3}'
  echo 'اطبع(ق[م] + ق[ط] + ق[""])'
  echo 'اطبع(م == "عربي 😀 € abc" + ط[0:50])'
} > "$TMP/gen.alif"

n=0
for t in tests/ustr01_strings.alif tests/ustr02_hash.alif tests/ustr03_compare.alif tests/ustr04_utf8.alif "$TMP/gen.alif"; do
  "$TMP/alif_cpp"  "$t" > "$TMP/out_cpp"  2>&1
  "$TMP/alif_rust" "$t" > "$TMP/out_rust" 2>&1
  if ! diff -q "$TMP/out_cpp" "$TMP/out_rust" > /dev/null; then
    diff "$TMP/out_cpp" "$TMP/out_rust" | head -10 >&2
    fail "output differs on $t" "$TMP/out_cpp" "$TMP/out_rust"
  fi
  n=$((n + 1))
done

echo "ustrcheck: OK - $n programs identical between the C++ and Rust string paths"
