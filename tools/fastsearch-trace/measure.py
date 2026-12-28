#!/usr/bin/env python3
"""قِس أي فرع من FASTSEARCH تأخذه حالة، وأي نتيجة تعطي.

الحالات هنا مكتوبة كما تكتب في اختبار ألف: النص والإبرة ونمط النداء. تُطبع
النتيجة مع أثر الاختيار، فتُقارن بـ`.expected` وتُقرأ معه.

الاستعمال: measure.py [مجلد العمل]، وفيه drv_u8 وdrv_u16 مبنيان.
"""
import os
import subprocess
import sys

WORK = sys.argv[1] if len(sys.argv) > 1 else '/tmp/fastsearch-trace'


def enc(s):
    return '.'.join(str(ord(c)) for c in s)


def run(cases, kind='u16'):
    lines = ['%s,%d,%d,hay:%s,needle:%s' % (c['mode'], c['start'], c['end'], enc(c['hay']), enc(c['needle']))
             for c in cases]
    return subprocess.run([os.path.join(WORK, 'drv_' + kind)], input='\n'.join(lines) + '\n',
                          capture_output=True, text=True).stdout


def parse(out, cases):
    """أثر كل حالة ونتيجتها، بترتيب الإدخال."""
    blocks = out.split('->')[1:]
    rows = []
    for case, body in zip(cases, blocks):
        keep = []
        for line in body.splitlines():
            line = line.strip()
            if line.startswith(('RESULT', '[HANDOFF', '[DISPATCH', '[twoWay', '[adaptive',
                                '[default', '[findChar')):
                if not (keep and keep[-1] == line):
                    keep.append(line)
        rows.append((case, keep))
    return rows


def show(rows):
    for case, keep in rows:
        print('%-22s n=%6d m=%5d  %s' % (case.get('name', ''), len(case['hay']), len(case['needle']),
                                         '  '.join(keep[:8])))


def find(hay, needle, start=0, end=None, name=''):
    return dict(name=name, mode='f', hay=hay, needle=needle,
                start=start, end=len(hay) if end is None else end)


def count(hay, needle, start=0, end=None, name=''):
    return dict(name=name, mode='c', hay=hay, needle=needle,
                start=start, end=len(hay) if end is None else end)


if __name__ == '__main__':
    S = 'أبج أبج أبج'
    conf174 = [find(S, 'بج', name='conf174 1'), find(S, 'س', name='conf174 2'),
               find(S, 'أبج أبج أبج س', name='conf174 3'), find(S, 'ج', 3, name='conf174 4'),
               find(S, 'أ', -3, name='conf174 5'), count(S, 'أ', name='conf174 6'),
               count(S, 'أبج', name='conf174 7'), count(S, 'س', name='conf174 8'),
               find('', 'أ', name='conf174 9'), count('', 'أ', name='conf174 10'),
               find('أ' * 500, 'أب', name='conf174 11'), count('أ' * 500, 'أب', name='conf174 12'),
               find('أ' * 3000 + 'أأأب', 'أأأب', name='conf174 13'),
               count('أ' * 3000 + 'أأأب', 'أأأب', name='conf174 14'),
               find('أ' * 3000 + 'أأأب', 'أب', name='conf174 15')]
    print('== conf174: كلها defaultFind أو findChar، ولا two-way')
    show(parse(run(conf174), conf174))
    print('== conf174 بالحروف اللاتينية')
    ascii_cases = [find('abababab', 'abab', name='conf174 16'), count('abababab', 'abab', name='conf174 17')]
    show(parse(run(ascii_cases, 'u8'), ascii_cases))

    N = 'أ' * 100 + 'ب' + 'أ' * 1299       # 1400، عدم التطابق عند 100، والفجوة صفر
    L = 'أ' * 100 + 'ب' + 'أ' * 2899       # 3000
    branches = [
        find('أ' * 2000 + 'ب' * 2000, 'ب' * 120, name='two-way إصابة'),
        find('أ' * 4000, 'ب' * 120, name='two-way إخفاق'),
        count('ب' * 4000, 'ب' * 120, name='two-way عدّ'),
        find('أ' * 2600 + N, N, name='تسليم find'),
        find('أ' * 4000, N, name='تسليم بلا مطابقة'),
        find('أ' * 2400 + 'ب' * 100, 'ب' * 100, name='الحدّ 2500'),
        find('أ' * 2399 + 'ب' * 100, 'ب' * 100, name='الحدّ 2499'),
        count(L + 'أ' * 3000 + L, L, name='تسليم count بعد مطابقة'),
    ]
    print('== conf175: الفروع التي لا تبلغها conf174')
    show(parse(run(branches), branches))
