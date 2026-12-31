#!/usr/bin/env python3
"""فارق تفاضلي: سلسلة استثناء ملتقطة، مقارنة عدد صحيح ضخم بعائم، وتنسيق سداسي عشر عربي.

الاستعمال: diff_fuzz_mix.py <seed> <ops> [outdir]
خروج 0 تطابق، 1 اختلاف، 2 برنامج غير صالح.
"""
import random, os, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OURS = os.environ.get('ALIF_OURS', os.path.join(ROOT, 'linuxBuild', 'build', 'alif'))
REF = os.environ.get('ALIF_REF', os.path.join(ROOT, 'alif-release-baseline'))

HEAD = '''دالة رفع(ه):
	اطلق خطأ_قيمة("خارجي") من ه
'''

def big(rng):
    n = rng.randint(20, 35)
    return str(rng.randint(1, 9)) + ''.join(str(rng.randint(0, 9)) for _ in range(n - 1))

def op_line(rng):
    k = rng.randrange(4)
    if k == 0:
        return ('حاول:\n\tحاول:\n\t\tاطلق خطأ_نوع("وسط")\n'
                '\tخلل خطأ_نوع ك ه:\n\t\tرفع(ه)\n'
                'خلل خطأ_قيمة ك خ:\n\tاطبع("سلسلة:", خ)')
    if k == 1:
        return f'اطبع({big(rng)} > {rng.choice(["1.5","-2.25","0.0","1000000.5"])})'
    if k == 2:
        return f'اطبع({big(rng)} < {rng.choice(["1.5","-2.25","0.0","1000000.5"])})'
    return f'اطبع(م"{{{big(rng)}:س}}")'

def main():
    seed = int(sys.argv[1]); ops = int(sys.argv[2])
    outdir = sys.argv[3] if len(sys.argv) > 3 else '/tmp/difffuzz5'
    os.makedirs(outdir, exist_ok=True)
    rng = random.Random(seed)
    prog = os.path.join(outdir, f'mix_{seed}.alif')
    open(prog, 'w').write(f'# فارق تفاضلي مختلط، البذرة {seed}\n' + HEAD +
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
