#!/bin/bash
# The canonical release build, in one place so CI and a local run execute the
# same commands. Anything measured or shipped comes from this, and a build with
# extra defines is a different binary whose numbers do not belong in the same
# table (see rust-port/NOTES.md, "The one canonical benchmark build").
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
cd "$ROOT"

CLEAN=0
for arg in "$@"; do
	case "$arg" in
		--clean) CLEAN=1 ;;
		*) echo "build-release: unknown option $arg" >&2; exit 2 ;;
	esac
done

ALIF_PGO=1 bash rust-port/build.sh
# المسح اختياري كما في بناء المرجع: حذف كل كائن في كل تشغيل يعني أن بناءً لا
# يكتمل في نافذة أمر واحدة (نافذة الحارة ١١٨ ثانية) لا يكتمل أبدًا. مع --clean
# يبقى المسح الكامل طريقًا إلى بصمة من الصفر؛ وبدونه يُستأنف، ومبدّل الإعدادات
# في Makefile يعيد تصريف ما تغيّر.
if [ "$CLEAN" = 1 ]; then
	echo "build-release: --clean: every object is deleted before building"
	find linuxBuild/build/obj -name "*.o" -delete 2>/dev/null || true
	rm -f linuxBuild/build/alif
elif [ -d linuxBuild/build/obj ] && [ -n "$(find linuxBuild/build/obj -name '*.o' -print -quit 2>/dev/null)" ]; then
	echo "build-release: resuming an existing build (pass --clean for a from-zero build)"
fi
cd linuxBuild
# USE_RUST_TYPES is on deliberately: the type-object ports cannot move a
# benchmark, and code that measures the same is code we ship - the point is
# deleting C++, not only deleting slow C++. If this ever moves a benchmark the
# wrong way, it goes back off with the number attached.
make release USE_RUST_LEXER=1 USE_RUST_PARSER=1 USE_RUST_COMPILER=1 USE_RUST_EVAL=1 \
             USE_RUST_CLI=1 USE_RUST_USTR=1 USE_RUST_TYPES=1 USE_RUST_MODULES=1

# بصمة الثنائي قبل/بعد لها معنى واحد فقط: أن الثنائي أحدث من كل أرشيف رست دخل فيه.
# البناء قد يُقطع (حد نداء، أو خطأ في وحدة أخرى) بعد تحديث أرشيف وقبل الربط، فيبقى
# الثنائي القديم ويُقاس كأنه الجديد - أخضر كاذب لا يكشفه أي شيء بعد ذلك. هذا الفحص
# يمنع ذلك عند المصدر: أرشيف أحدث من الثنائي = البناء لم يكتمل، ولا يُسلَّم رقم.
BIN="$ROOT/linuxBuild/build/alif"
stale=""
for ar in "$ROOT"/rust-port/*/target/release/*.a; do
	[ -f "$ar" ] || continue
	if [ "$ar" -nt "$BIN" ]; then
		stale="$stale $(basename "$ar")"
	fi
done
if [ -n "$stale" ]; then
	echo "build-release: the binary is older than:$stale - the link did not run, so this binary is not the build" >&2
	exit 1
fi
echo "build-release: binary $(md5sum "$BIN" | cut -d' ' -f1) is newer than every Rust archive"
