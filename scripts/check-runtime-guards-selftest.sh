#!/bin/sh
# فحص البوابة نفسها: نزيل التعريف من Makefile.in مؤقتًا ونتأكد أن البوابة تفشل،
# ثم نعيد الملف ونتأكد أنها تنجح. بوابة لا يمكن أن تفشل ليست بوابة.
set -u
cd "$(dirname "$0")/.."

bak=$(mktemp)
cp linuxBuild/Makefile.in "$bak"
restore() {
    cp "$bak" linuxBuild/Makefile.in
    (cd linuxBuild && ./configure >/dev/null 2>&1)
    rm -f "$bak"
}
trap 'restore' EXIT INT TERM

sed -i 's/^\tCPPFLAGS += -DALIF_RUST_RUNTIME$/\tCPPFLAGS += /' linuxBuild/Makefile.in
if ! grep -q 'ALIF_RUST_RUNTIME' linuxBuild/Makefile.in; then
    echo "SELFTEST: لم يبق ذكر للتعريف في Makefile.in — التخريب لم يحدث"; exit 1
fi
(cd linuxBuild && ./configure >/dev/null 2>&1)

out=$(sh scripts/check-runtime-guards.sh 2>&1)
rc=$?
if [ "$rc" -eq 0 ]; then
    echo "SELFTEST FAILED: البوابة نجحت والبناء بلا -DALIF_RUST_RUNTIME"
    echo "$out"
    exit 1
fi
case "$out" in
    *"بلا -DALIF_RUST_RUNTIME"*) ;;
    *) echo "SELFTEST FAILED: فشلت البوابة لكن ليس بسبب التعريف"; echo "$out"; exit 1 ;;
esac

restore
trap - EXIT INT TERM

if ! sh scripts/check-runtime-guards.sh >/dev/null 2>&1; then
    echo "SELFTEST FAILED: البوابة تفشل بعد استعادة الملف"; exit 1
fi
echo "selftest: OK (تفشل بلا التعريف، وتنجح بعده)"
