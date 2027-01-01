#!/bin/bash
# حارس التنفيذ المزدوج: `#ifdef ALIF_RUST_RUNTIME` مع `#else` فيه جسم حقيقي.
# السبب: الحادثة `ffa06e03` — شريحة نقل دخلت بنسخة ++C كاملة في `#else`، فصار
# للدالة تنفيذان، والسلوك يعتمد على أي فرع يُصرَّف. البناء التزايدي يعدّي، والبوابة
# تعدّي، ولا شيء يقول إن الشجرة فيها نسختان.
# المسموح: تفويض سطر واحد في الفرعين، أو جسر صغير (٣ أسطر غير تعليق فأقل).
# الاستثناءات: `scripts/dual-impl-baseline.txt` بعدد لكل ملف — لا بأرقام أسطر،
# لأن السطر يزحف مع كل تعديل فيصير الخط ضجيجًا.
set -u
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$ROOT" || exit 2
BASE="$ROOT/scripts/dual-impl-baseline.txt"
MODE="${1:-}"
[ -f "$BASE" ] || { echo "dual-impl: لا خط أساس $BASE - لا شيء مقيس" >&2; exit 2; }
python3 - "$ROOT" "$BASE" "$MODE" "${2:-}" <<'PY'
import sys, glob, re, os, subprocess
root, basefile, mode = sys.argv[1], sys.argv[2], (sys.argv[3] if len(sys.argv)>3 else "")
LIMIT = 3
def sites(text):
    L = text.splitlines(); out = []
    for i,l in enumerate(L):
        if re.match(r'\s*#\s*ifdef\s+ALIF_RUST_RUNTIME', l):
            d=0; els=None; end=None
            for j in range(i+1, len(L)):
                s=L[j].strip()
                if re.match(r'#\s*if', s): d+=1
                elif re.match(r'#\s*endif', s):
                    if d==0: end=j; break
                    d-=1
                elif re.match(r'#\s*else', s) and d==0 and els is None: els=j
            if els is not None and end:
                body=[x for x in L[els+1:end] if x.strip() and not x.strip().startswith(('//','/*','*'))]
                if len(body) > LIMIT: out.append((i+1, len(body)))
    return out
files = sorted(glob.glob(os.path.join(root,'source','**','*.cpp'), recursive=True) +
               glob.glob(os.path.join(root,'source','**','*.h'), recursive=True) +
               glob.glob(os.path.join(root,'rust-port','**','*.cpp'), recursive=True))
if mode == '--range':
    rng = sys.argv[4]
    ch = subprocess.run(['git','-C',root,'diff','--name-only',rng], capture_output=True, text=True).stdout.split()
    rev = rng.split('..')[-1] or 'HEAD'
    counts = {}
    for f in ch:
        if not f.startswith(('source/','rust-port/')): continue
        try: text = subprocess.run(['git','-C',root,'show',f'{rev}:{f}'], capture_output=True, text=True).stdout
        except Exception: continue
        n = len(sites(text))
        if n: counts[f] = n
else:
    counts = {}
    for f in files:
        n = len(sites(open(f, errors='ignore').read()))
        if n: counts[f] = n
base = {}
for line in open(basefile):
    line=line.strip()
    if not line or line.startswith('#'): continue
    p,_,c = line.rpartition(' ')
    base[os.path.normpath(p)] = int(c)
bad = []
for f,n in sorted(counts.items()):
    rel = os.path.normpath(os.path.relpath(f, root)) if os.path.isabs(f) else os.path.normpath(f)
    if n > base.get(rel, 0): bad.append((rel, n, base.get(rel, 0)))
if bad:
    print(f"dual-impl: FAIL - {len(bad)} ملفًا فيه تنفيذ مزدوج جديد (#ifdef ALIF_RUST_RUNTIME مع #else بجسم > {LIMIT} أسطر):", file=sys.stderr)
    for rel,n,b in bad: print(f"  {rel}: {n} (خط الأساس {b})", file=sys.stderr)
    print("  صحّح: الجسم ++C يُمسح ويبقى تفويض سطر واحد، أو يُبرَّر في PROVIDERS.md ويُسجَّل في خط الأساس", file=sys.stderr)
    sys.exit(1)
print(f"dual-impl: OK - {len(counts)} ملفًا فيه تنفيذ مزدوج، لا زيادة على خط الأساس ({sum(base.values())} موضعًا معروفًا)")
PY
