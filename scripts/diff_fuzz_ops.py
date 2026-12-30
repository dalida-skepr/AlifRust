#!/usr/bin/env python3
"""فارق تفاضلي موسّع: نصوص وقوائم وقواميس ومقارنات وتنسيق، بين بنائنا والمرجع ++C.

الاستعمال: diff_fuzz_ops.py <seed> <ops> [outdir]
خروج 0 عند التطابق، 1 عند الاختلاف.
"""
import random, subprocess, sys, os

# المسارات تُؤخذ من البيئة، والافتراضي من جذر الشجرة - لا مسار مثبّت.
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OURS = os.environ.get('ALIF_OURS', os.path.join(ROOT, 'linuxBuild', 'build', 'alif'))
REF = os.environ.get('ALIF_REF', os.path.join(ROOT, 'alif-release-baseline'))


WORDS = ['ا', 'ب', 'ج', 'abc', 'xyz', 'مرحبا', 'نص', '', ' ', 'أ-ب-ج', '١٢٣']
NUMS = [0, 1, -1, 7, 255, 1000, -42]

def rstr(rng):
    return '"' + rng.choice(WORDS) + '"'

def rnum(rng):
    return str(rng.choice(NUMS))

def op_line(rng):
    k = rng.randrange(8)
    if k == 0:
        return f'اطبع({rstr(rng)} + {rstr(rng)})'
    if k == 1:
        return f'اطبع({rstr(rng)} * {rng.randint(0,3)})'
    if k == 2:
        return f'اطبع({rstr(rng)} == {rstr(rng)})'
    if k == 3:
        return f'اطبع(طول({rstr(rng)}))'
    if k == 4:
        return f'اطبع([{rnum(rng)}, {rnum(rng)}, {rstr(rng)}])'
    if k == 5:
        return f'اطبع(طول([{rnum(rng)}, {rnum(rng)}]))'
    if k == 6:
        return f'س = {{{rstr(rng)}: {rnum(rng)}, {rstr(rng)}: {rnum(rng)}}}\nاطبع(طول(س))'
    return f'اطبع(م"{{{rnum(rng)}:س}}" + م"{{{rstr(rng)}:>6}}")'

def program(seed, ops):
    rng = random.Random(seed)
    return f'# فارق تفاضلي موسّع، البذرة {seed}\n' + '\n'.join(op_line(rng) for _ in range(ops)) + '\n'

def main():
    seed = int(sys.argv[1]); ops = int(sys.argv[2])
    outdir = sys.argv[3] if len(sys.argv) > 3 else '/tmp/difffuzz2'
    os.makedirs(outdir, exist_ok=True)
    prog = os.path.join(outdir, f'ops_{seed}.alif')
    open(prog, 'w').write(program(seed, ops))
    ours = subprocess.run([OURS, prog], capture_output=True, text=True)
    ref = subprocess.run([REF, prog], capture_output=True, text=True)
    invalid = ('خطأ_' in ours.stdout) or ('خطأ_' in ref.stdout)
    same = ours.stdout == ref.stdout and ours.returncode == ref.returncode
    if same and not invalid:
        print(f'seed {seed}: IDENTICAL')
        return 0
    if same and invalid:
        print(f'seed {seed}: INVALID')
        return 2
    print(f'seed {seed}: DIFFERENT (kept at {prog})')
    for i, (o, r) in enumerate(zip(ours.stdout.split('\n'), ref.stdout.split('\n')), 1):
        if o != r:
            print(f'  line {i}: ours={o!r} ref={r!r}')
            break
    if ours.returncode != ref.returncode:
        print(f'  rc ours={ours.returncode} ref={ref.returncode}')
    return 1

if __name__ == '__main__':
    sys.exit(main())
