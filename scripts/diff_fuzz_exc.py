#!/usr/bin/env python3
"""فارق تفاضلي: استثناءات وتقطيع وتنسيق عشري، بين بنائنا والمرجع ++C.

الاستعمال: diff_fuzz_exc.py <seed> <ops> [outdir]
خروج 0 عند التطابق، 1 عند الاختلاف، 2 عند برنامج غير صالح (فيه خطأ_ في المخرج).
"""
import random, os, subprocess, sys

# المسارات تُؤخذ من البيئة، والافتراضي من جذر الشجرة - لا مسار مثبّت.
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OURS = os.environ.get('ALIF_OURS', os.path.join(ROOT, 'linuxBuild', 'build', 'alif'))
REF = os.environ.get('ALIF_REF', os.path.join(ROOT, 'alif-release-baseline'))

TEXTS = ['"مرحبا بالعالم"', '"abcdef"', '"ا ب ج"', '"نص"']
FLOATS = ['1.5', '0.0', '-2.25', '100.125', '3.0']

def op_line(rng):
    k = rng.randrange(6)
    if k == 0:
        t = rng.choice(TEXTS)
        i = rng.randint(0, 3); j = rng.randint(i, 5)
        return f'اطبع({t}[{i}:{j}])'
    if k == 1:
        f = rng.choice(FLOATS)
        return f'اطبع(م"{{{f}:.2ه}}")'
    if k == 2:
        a, b = rng.choice(FLOATS), rng.choice(FLOATS)
        return f'اطبع({a} + {b})'
    if k == 3:
        a = rng.choice(FLOATS)
        return f'اطبع({a} * 2)'
    if k == 4:
        return ('حاول:\n\tاطلق خطأ_قيمة("داخلي")\n'
                'خلل خطأ_قيمة ك ه:\n\tاطبع("التقطنا:", ه)')
    return ('حاول:\n\tاطلق خطأ_نوع("وسط")\n'
            'خلل خطأ_نوع ك ه:\n\tاطبع("نوع:", ه)')

def main():
    seed = int(sys.argv[1]); ops = int(sys.argv[2])
    outdir = sys.argv[3] if len(sys.argv) > 3 else '/tmp/difffuzz4'
    os.makedirs(outdir, exist_ok=True)
    rng = random.Random(seed)
    prog = os.path.join(outdir, f'exc_{seed}.alif')
    open(prog, 'w').write(f'# فارق تفاضلي: استثناءات وتقطيع وعشري، البذرة {seed}\n' +
                          '\n'.join(op_line(rng) for _ in range(ops)) + '\n')
    ours = subprocess.run([OURS, prog], capture_output=True, text=True)
    ref = subprocess.run([REF, prog], capture_output=True, text=True)
    invalid = ('خطأ_' in (ours.stdout + ours.stderr)) or ('خطأ_' in (ref.stdout + ref.stderr))
    same = (ours.stdout == ref.stdout and ours.stderr == ref.stderr
            and ours.returncode == ref.returncode)
    if same and not invalid:
        print(f'seed {seed}: IDENTICAL'); return 0
    if same and invalid:
        print(f'seed {seed}: INVALID'); return 2
    print(f'seed {seed}: DIFFERENT (kept at {prog})')
    for i, (o, r) in enumerate(zip(ours.stdout.split('\n'), ref.stdout.split('\n')), 1):
        if o != r:
            print(f'  line {i}: ours={o!r} ref={r!r}'); break
    if ours.returncode != ref.returncode:
        print(f'  rc ours={ours.returncode} ref={ref.returncode}')
    return 1

if __name__ == '__main__':
    sys.exit(main())
