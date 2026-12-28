#!/bin/sh
# ضغط مسار الـGIL: عدة عمليات تُقلع وتُنهي المفسّر بالتوازي، كل واحدة بمهملة
# زمنية. التعلّق يُحسب منفصلًا عن الفشل، لأن التعلّق يعني قفلًا لم يُحرَّر،
# والفشل يعني نتيجة خاطئة أو انهيارًا.
#
#   bash scripts/gil-stress.sh [workers] [rounds] [timeout_seconds]
set -u
cd "$(dirname "$0")/.."

WORKERS=${1:-4}
ROUNDS=${2:-10}
TLIM=${3:-20}
BIN=${ALIF_BIN:-linuxBuild/build/alif}
PROG=${ALIF_STRESS_PROG:-benchmarks/b3_queens.alif}

[ -x "$BIN" ] || { echo "gil-stress: لا ثنائي في $BIN" >&2; exit 2; }
[ -f "$PROG" ] || { echo "gil-stress: لا برنامج في $PROG" >&2; exit 2; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

hangs=0
fails=0
ok=0
for r in $(seq 1 "$ROUNDS"); do
    i=0
    while [ "$i" -lt "$WORKERS" ]; do
        (
            timeout "$TLIM" "$BIN" "$PROG" >"$work/out.$r.$i" 2>"$work/err.$r.$i"
            echo "$?" >"$work/rc.$r.$i"
        ) &
        i=$((i+1))
    done
    wait
    i=0
    while [ "$i" -lt "$WORKERS" ]; do
        rc=$(cat "$work/rc.$r.$i" 2>/dev/null || echo 99)
        if [ "$rc" = "124" ] || [ "$rc" = "137" ]; then
            hangs=$((hangs+1))
            echo "HANG round $r worker $i"
        elif [ "$rc" != "0" ]; then
            fails=$((fails+1))
            echo "FAIL round $r worker $i rc=$rc: $(head -1 "$work/err.$r.$i" 2>/dev/null)"
        else
            ok=$((ok+1))
        fi
        i=$((i+1))
    done
done

# مسار الإنهاء لا يبلغه أي مُنادٍ في الشجرة: AlifLifeCycle ينادي alifEval_finiGIL
# قبل alifEval_initGIL على مفسّر gil_ فيه nullptr، فيرجع من أول فحص. فالضغط أعلاه
# لا يمرّ على destroy_gil أبدًا، وبوابة gil-teardown هي المُنادي الوحيد لذلك المسار،
# فتُشغَّل في نفس الجولة بدل أن تبقى بوابة منفصلة ينساها أحد.
if bash rust-port/runtime/gil-teardown.sh >"$work/teardown.log" 2>&1; then
    teardown=ok
else
    teardown=FAILED
    tail -3 "$work/teardown.log"
fi

# مسار القفل (take_gil/drop_gil) لا يُنفَّذ في تشغيل عادي أيضًا: لا خيوط في الشجرة
# وenabled يبقى صفرًا. بوابة gil-lockpath تُشعله وتنادي المسارين وتؤكّد الأثر.
if bash rust-port/runtime/gil-lockpath.sh >"$work/lockpath.log" 2>&1; then
    lockpath=ok
else
    lockpath=FAILED
    tail -3 "$work/lockpath.log"
fi

echo "gil-stress: ok=$ok fails=$fails hangs=$hangs teardown=$teardown lockpath=$lockpath (workers=$WORKERS rounds=$ROUNDS timeout=${TLIM}s)"
[ "$fails" -eq 0 ] && [ "$hangs" -eq 0 ] && [ "$teardown" = "ok" ] && [ "$lockpath" = "ok" ]
