#!/usr/bin/env python3
"""فارق تفاضلي على الأصناف: خانات الحساب والنص والفهرسة والوراثة، بين بنائنا والمرجع ++C."""
import random, re, subprocess, sys, os

# المسارات تُؤخذ من البيئة، والافتراضي من جذر الشجرة - لا مسار مثبّت.
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OURS = os.environ.get('ALIF_OURS', os.path.join(ROOT, 'linuxBuild', 'build', 'alif'))
REF = os.environ.get('ALIF_REF', os.path.join(ROOT, 'alif-release-baseline'))


HEAD = '''صنف أساس:
	دالة __اجمع__(ذاتي, آخر):
		ارجع "أساس+"
	دالة __طرح__(ذاتي, آخر):
		ارجع "أساس-"
	دالة __فهرس__(ذاتي, مفتاح):
		ارجع "أساس[مفتاح]"
	دالة __نص__(ذاتي):
		ارجع "أساس نص"
صنف فرع(أساس):
	دالة __اجمع__(ذاتي, آخر):
		ارجع "فرع+"
	دالة __فهرس__(ذاتي, مفتاح):
		ارجع "فرع[مفتاح]"
'''

def op_line(rng):
    k = rng.randrange(6)
    if k == 0:
        return 'اطبع(أساس() + أساس())'
    if k == 1:
        return 'اطبع(أساس() + فرع())'
    if k == 2:
        return 'اطبع(فرع() + أساس())'
    if k == 3:
        return 'اطبع(أساس()[5])'
    if k == 4:
        return 'اطبع(فرع()[5])'
    return 'اطبع(أساس())'

def main():
    seed = int(sys.argv[1]); ops = int(sys.argv[2])
    outdir = sys.argv[3] if len(sys.argv) > 3 else '/tmp/difffuzz3'
    os.makedirs(outdir, exist_ok=True)
    rng = random.Random(seed)
    prog = os.path.join(outdir, f'cls_{seed}.alif')
    open(prog, 'w').write(HEAD + '\n'.join(op_line(rng) for _ in range(ops)) + '\n')
    ours = subprocess.run([OURS, prog], capture_output=True, text=True)
    ref = subprocess.run([REF, prog], capture_output=True, text=True)
    norm = lambda t: re.sub(r'0x[0-9a-f]+', '0xADDR', t)
    invalid = ('خطأ_' in ours.stdout) or ('خطأ_' in ref.stdout)
    same = norm(ours.stdout) == norm(ref.stdout) and ours.returncode == ref.returncode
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
    return 1

if __name__ == '__main__':
    sys.exit(main())
