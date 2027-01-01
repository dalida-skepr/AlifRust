#!/bin/bash
# شاهد مؤشر النهاية لـ alifOS_strToULong.
#
# بيبني تلات نُسخ من نفس الدالة ويقارن مخرجها على نفس المدخلات:
#   ref  = المرجع ++C المجمّد (reference_strtoul.cpp)
#   ours = جسم رست الحي من rust-port/objects/src/lib.rs
#   bug  = المرجع بالخطأ المسحوب (الخطوتان الزيادتان في فرع «صفر بلا بادئة»)
#
# الشرطان: ref == ours بالبايت، و ref != bug (لو اتساوى، الشاهد مش بيدخل).
set -u
cd "$(dirname "$0")" || exit 2

python3 build_witness.py || exit 2

CXX=${CXX:-g++}
RUSTC=${RUSTC:-$(command -v rustc || true)}
if [ -z "$RUSTC" ] && [ -n "${CARGO_HOME:-}" ]; then RUSTC="$CARGO_HOME/bin/rustc"; fi
if [ -z "$RUSTC" ]; then echo "FAIL: no rustc (set RUSTC= or CARGO_HOME=)"; exit 2; fi

$CXX -O0 -w -o ref ref.cpp || exit 2
$CXX -O0 -w -o bug bug.cpp || exit 2
"$RUSTC" --edition 2021 -O -A warnings -o ours ours.rs || exit 2

./ref > ref.out  || exit 2
./ours > ours.out || exit 2
./bug > bug.out  || exit 2

lines=$(wc -l < ref.out)
rc=0
if diff -q ref.out ours.out > /dev/null; then
    echo "PASS: ref == ours on $lines line(s)"
else
    echo "FAIL: ref != ours - the port no longer matches the reference on the end pointer"
    diff ref.out ours.out | head -10
    rc=1
fi

moved=$(diff ref.out bug.out | grep -c '^<')
if [ "$moved" -eq 0 ]; then
    echo "FAIL: the withdrawn version is indistinguishable - this witness does not enter"
    rc=1
else
    echo "PASS: the withdrawn version differs on $moved line(s) - the witness enters"
fi

exit $rc
