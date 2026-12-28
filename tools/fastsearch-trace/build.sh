#!/bin/sh
# ابنِ السائقين حول نسخة FastSearch.h ذات الأثر، ثم قِس.
# الاستعمال: tools/fastsearch-trace/build.sh [مجلد العمل]
set -eu
WORK="${1:-/tmp/fastsearch-trace}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$WORK"
python3 "$ROOT/tools/fastsearch-trace/mk_trace.py" \
    "$ROOT/source/AlifCore/Include/Main/StringLib/FastSearch.h" "$WORK/FastSearchTrace.h"
python3 "$ROOT/tools/fastsearch-trace/gen_drivers.py" "$WORK/FastSearchTrace.h" "$WORK"
for k in u8 u16; do
    g++ -O1 -I"$ROOT/source/AlifCore/Include/Main" -o "$WORK/drv_$k" "$WORK/drv_$k.cpp"
done
echo "بُني: $WORK/drv_u8 $WORK/drv_u16"
