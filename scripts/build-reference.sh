#!/bin/bash
# بناء المرجع ++C: التكوين الذي تُترجم فيه أجساد ++C بدل أغلفة رست.
#
# `make release` وحده ليس مرجعًا: linuxBuild/Makefile فيه `USE_RUST_RUNTIME ?= 1`،
# فكل بناء عادي يُصرّف بـ-DALIF_RUST_RUNTIME ويُسقط كل جسم ++C خلف الحارس. هذا
# السكربت يبني من شجرة كائنات فارغة وبـUSE_RUST_RUNTIME=0 وحده، ويطبع عدد رموز
# alifRust في الثنائي الناتج حتى يُرى الفرق بدل أن يُفترض.
#
#   bash scripts/build-reference.sh [مجلد الخروج]
set -euo pipefail
cd "$(dirname "$0")/.." || exit 2
. "$(dirname "$0")/rust-env.sh"

OUT=${1:-linuxBuild/build/alif-reference}

cd linuxBuild || exit 2
find build -name '*.o' -delete
rm -f build/alif build/freezemodule "$(basename "$OUT")"
make release USE_RUST_RUNTIME=0
cp -f build/alif "$(cd .. && pwd)/$OUT" 2>/dev/null || cp -f build/alif "../$OUT"
cd ..

echo "build-reference: $OUT"
echo "build-reference: alifRust symbols = $(nm "$OUT" 2>/dev/null | grep -c alifRust)"
echo "build-reference: alifRustRuntime = $(nm "$OUT" 2>/dev/null | grep -c alifRustRuntime)"
