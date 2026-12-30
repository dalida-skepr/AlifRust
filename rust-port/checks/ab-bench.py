#!/usr/bin/env python3
"""قياس A/B بوسيط ومدى بدل تشغيل واحد.

يقيس ضجيج الأداة نفسها أولًا (A/A: الثنائي مع نفسه)، لأن أي أثر أصغر من ذلك
الضجيج لا يمكن نسبته. يطبع لكل برنامج: الوسيط والنطاق (أدنى-أعلى) للثنائيين،
ونسبة الوسيطين، ثم نسبة الكاناري (b1_nested) بجانب الإجمالي.

    python3 rust-port/checks/ab-bench.py <A> <B> [جولات] [برامج مفصولة بفاصلة]
"""
import subprocess, sys, statistics, time

a_bin, b_bin = sys.argv[1], sys.argv[2]
rounds = int(sys.argv[3]) if len(sys.argv) > 3 else 7
progs = (sys.argv[4].split(',') if len(sys.argv) > 4
         else ['b1_nested', 'b5_hash', 'b10_dict_func'])

def run(binary, prog):
    t = time.perf_counter()
    subprocess.run([binary, f'benchmarks/{prog}.alif'], capture_output=True)
    return time.perf_counter() - t

print(f"{'program':<16}{'A med':>8}{'A range':>16}{'B med':>8}{'B range':>16}{'B/A':>7}")
ta = tb = 0.0
stats = {}
for p in progs:
    xs, ys = [], []
    for i in range(rounds):
        order = ((a_bin, xs), (b_bin, ys)) if i % 2 == 0 else ((b_bin, ys), (a_bin, xs))
        for binary, acc in order:
            acc.append(run(binary, p))
    ma, mb = statistics.median(xs), statistics.median(ys)
    ta += ma; tb += mb
    stats[p] = (ma, mb, min(xs), max(xs), min(ys), max(ys))
    print(f"{p:<16}{ma*1000:8.0f}{min(xs)*1000:7.0f}-{max(xs)*1000:<8.0f}"
          f"{mb*1000:8.0f}{min(ys)*1000:7.0f}-{max(ys)*1000:<8.0f}{mb/ma:7.3f}")
print(f"{'TOTAL':<16}{ta*1000:8.0f}{'':16}{tb*1000:8.0f}{'':16}{tb/ta:7.3f}")

# ضجيج الأداة: أوسع نطاق نسبي بين الثنائيين، والكاناري بجانبه.
def rel_spread(p, which):
    lo, hi = (stats[p][2], stats[p][3]) if which == 'A' else (stats[p][4], stats[p][5])
    return (hi - lo) / lo
noise = max(max(rel_spread(p, 'A'), rel_spread(p, 'B')) for p in progs)
canary = rel_spread('b1_nested', 'A') if 'b1_nested' in stats else float('nan')
effect = abs(tb/ta - 1.0)
print(f"\nضجيج (أوسع نطاق نسبي) = {noise*100:.1f}%   كاناري b1 = {canary*100:.1f}%   أثر الإجمالي = {effect*100:.1f}%")
print("الحكم:", "الأثر أكبر من الضجيج - قابل للقراءة" if effect > noise
      else "الأثر داخل الضجيج - غير قابل للقياس")
