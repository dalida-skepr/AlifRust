#!/usr/bin/env python3
"""فارق تفاضلي: يولّد برامج عمليات على أعداد كبيرة، ويشغّلها على بنائنا وعلى المرجع ++C، ويقارن.

الاستعمال: diff_fuzz.py <seed> <ops> [outdir]
يخرج 0 لو لا فرق، و1 لو فيه فرق (ويطبع العملية والمدخلين والمخرجين).
"""
import random, subprocess, sys, os

# المسارات تُؤخذ من البيئة، والافتراضي من جذر الشجرة - لا مسار مثبّت.
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OURS = os.environ.get('ALIF_OURS', os.path.join(ROOT, 'linuxBuild', 'build', 'alif'))
REF = os.environ.get('ALIF_REF', os.path.join(ROOT, 'alif-release-baseline'))


OPS = ['+', '-', '*', '<', '>', '==', '!=']  # '%' مش عامل في ألف: اتحقق منه وأُخرج

def big(rng):
    nd = rng.randint(10, 40)
    s = str(rng.randint(1, 9)) + ''.join(str(rng.randint(0, 9)) for _ in range(nd - 1))
    return ('-' if rng.random() < 0.4 else '') + s

def program(seed, ops):
    rng = random.Random(seed)
    lines = [f'# فارق تفاضلي، البذرة {seed}']
    for _ in range(ops):
        a, b = big(rng), big(rng)
        op = rng.choice(OPS)
        lines.append(f'اطبع({a} {op} {b})')
    return '\n'.join(lines) + '\n'

def main():
    seed = int(sys.argv[1]); ops = int(sys.argv[2])
    outdir = sys.argv[3] if len(sys.argv) > 3 else '/tmp/difffuzz'
    os.makedirs(outdir, exist_ok=True)
    prog = os.path.join(outdir, f'fuzz_{seed}.alif')
    open(prog, 'w').write(program(seed, ops))
    ours = subprocess.run([OURS, prog], capture_output=True, text=True)
    ref = subprocess.run([REF, prog], capture_output=True, text=True)
    # برنامج وقع في التحليل أو في خطأ وقت التشغيل لا يقيس شيئًا: يُعدّ INVALID لا IDENTICAL.
    invalid = ('خطأ_' in ours.stdout) or ('خطأ_' in ref.stdout)
    same = (ours.stdout == ref.stdout and ours.returncode == ref.returncode)
    if same and not invalid:
        print(f'seed {seed}: IDENTICAL')
        return 0
    if same and invalid:
        print(f'seed {seed}: INVALID')
        return 2
    print(f'seed {seed}: DIFFERENT')
    ol, rl = ours.stdout.split('\n'), ref.stdout.split('\n')
    for i, (o, r) in enumerate(zip(ol, rl), 1):
        if o != r:
            print(f'  line {i}: ours={o!r} ref={r!r}')
            break
    if ours.returncode != ref.returncode:
        print(f'  rc: ours={ours.returncode} ref={ref.returncode}')
    print(f'  program kept at {prog}')
    return 1

if __name__ == '__main__':
    sys.exit(main())
