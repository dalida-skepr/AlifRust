#!/usr/bin/env python3
"""يصنّف أسماء خط الأساس: أي تكرار توقيعه واحد (نظافة)، وأي تكرار توقيعه مختلف (عيب).

التكرار بنفس التوقيع = نسخ `objcopy --redefine-sym` أو مساعد مشترك بين حزم: عيب نظافة.
التكرار بتوقيع مختلف = نداء يُقرأ بتفسير خاطئ بصمت (كما في `alifRustC_objects_errSetString`).
هذا السكربت يقرأ خط الأساس، ويستخرج لكل اسم قائمة معاملاته من كل ملف يعرّفه، ويطبع المختلف.

الاستعمال: python3 scripts/classify-duplicate-symbols.py [--strict]
  --strict: يخرج بـ1 إن وُجد اسم توقيعه مختلف (يصلح لبوابة).
"""
import io, os, re, sys

BASE = 'scripts/duplicate-symbols-baseline.txt'


def sig_of(name, obj):
    path = obj.rsplit(':', 1)[0]
    if not path.endswith('.o'):
        return None
    cpp = path[:-2] + '.cpp'
    if not os.path.exists(cpp):
        return None
    txt = io.open(cpp, encoding='utf-8', errors='replace').read()
    m = re.search(re.escape(name) + r'\s*\(([^)]*)\)', txt)
    if not m:
        return None
    # المعاملات: النوع بلا أسماء. `AlifObject* _o` و`AlifObject* _bytes` توقيع واحد.
    params = m.group(1).strip()
    if not params:
        return (cpp, '')
    kinds = []
    for p in params.split(','):
        p = re.sub(r'\b[A-Za-z_][A-Za-z0-9_]*\s*$', '', p.strip()).strip()
        kinds.append(re.sub(r'\s+', ' ', p))
    return (cpp, ','.join(kinds))


def main():
    strict = '--strict' in sys.argv
    rows = [l.split() for l in io.open(BASE, encoding='utf-8') if l.strip()]
    differ = []
    for row in rows:
        name = row[0]
        files = row[1].split(',') if len(row) > 1 else []
        sigs = {}
        for f in files:
            s = sig_of(name, f)
            if s and s[1] is not None:
                sigs.setdefault(s[1], []).append(s[0])
        if len(sigs) > 1:
            differ.append((name, sigs))
    print('classified %d baseline names, %d with differing signatures' % (len(rows), len(differ)))
    for name, sigs in differ:
        print('--', name)
        for sig, files in sigs.items():
            print('    (%s) -> %s' % (sig, files[0]))
    if strict and differ:
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
