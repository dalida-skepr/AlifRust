#!/usr/bin/env python3
"""`unsigned long` في جسر `extern "C"` = بايتات تُكتب بمقاس وتُقرأ بمقاس آخر.

`alifRustC_exceptions_layout(unsigned long* _out)` كتب ثمانية أعداد ٣٢ بت على MSVC في
مصفوفة خطوتها ٦٤ بت، فقرأت رست `88 | (32 << 32)` = ١٣٧٤٣٨٩٥٣٥٦٠ بدل ٨٨. على لينكس
`unsigned long` ٦٤ بت فما ظهر شيء. هذا تلف ذاكرة صامت، لا انفجار: القيم تُقرأ وتُكتب في
غير موضعها ويظهر العطل في مكان آخر تمامًا.

القاعدة: المعامل لا يكون نوعًا عرضه يختلف بين LP64 وMSVC. `int64_t`/`uint64_t`/`size_t`
هي الشكل المفضّل (ضمانة معيار). `long long` مقبولة لأنها ٦٤ بت على المنصتين، لكنها اتفاق
عُرف لا ضمانة معيار: الجسور الجديدة تُكتب بـ`int64_t` من أول مرة. `long`/`unsigned long`
مرفوضة.

الخروج: 0 نظيف، 1 مخالفة، 2 تعذّر الفحص.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUST = os.path.join(ROOT, 'rust-port')

FN = re.compile(r'\b([A-Za-z_][A-Za-z0-9_]*)\s*\(([^;{}()]*)\)\s*\{')
# أنواع عرضها يختلف: long وunsigned long، وليس long long.
# `long long` عرضه ٦٤ بت على المنصتين، فلا يُرفض. يُستبدل قبل الفحص حتى لا يُقرأ
# `long` الثاني في `long long` مخالفةً.
BAD = re.compile(r'\bunsigned\s+long\b|\blong\b')


def normalise(p):
    return p.replace('unsigned long long', 'ullong').replace('long long', 'llong')


def is_bridge(n):
    # كل `.cpp` تحت rust-port، لا الأسماء المعروفة وحدها: `shim.cpp`، `layoutcheck.cpp`،
    # `formatcases.cpp`، `gil-lockpath.cpp`، `gil-teardown.cpp` كلها جسور `extern "C"`
    # بأسماء لا تشبه `bridges*`. الفحص على الدوال `alifRustC_*`/`_alif*` لا على اسم الملف.
    return n.endswith('.cpp')


def main():
    hits = []
    files = 0
    params = 0
    for dirpath, _, names in os.walk(RUST):
        if 'target' in dirpath.split(os.sep):
            continue
        for n in sorted(names):
            if not is_bridge(n):
                continue
            path = os.path.join(dirpath, n)
            text = open(path, encoding='utf-8', errors='replace').read()
            files += 1
            for m in FN.finditer(text):
                name, plist = m.group(1), m.group(2)
                if not (name.startswith('alifRustC_') or name.startswith('_alif')):
                    continue
                for p in plist.split(','):
                    p = ' '.join(p.split())
                    if not p or p == 'void':
                        continue
                    params += 1
                    if BAD.search(normalise(p)):
                        hits.append('%s: %s(%s)' % (os.path.relpath(path, ROOT), name, p))
    if hits:
        print('FATAL: %d bridge parameter(s) use a width that differs between LP64 and MSVC:'
              % len(hits), file=sys.stderr)
        for h in hits:
            print('  %s' % h, file=sys.stderr)
        print('  Use size_t (the counterpart of usize) or uint64_t/int64_t. `unsigned long` is '
              '64 bits on Linux and 32 on MSVC: the bytes are written at one width and read at '
              'another, silently.', file=sys.stderr)
        return 1
    print('check-bridge-widths: %d parameters in %d bridge files, none of platform-dependent width'
          % (params, files))
    return 0


if __name__ == '__main__':
    sys.exit(main())
