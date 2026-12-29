#!/usr/bin/env python3
"""Every negative assertion in the conformance corpus must look up the name it denies.

A test that cannot fail looks exactly like a test that passes, and it passes faster. The
failure mode this catches, found once in objlist35_methods: a loop over method names whose
حاول body printed the verdict without touching the object, so every name was reported as
present. Two shapes are rejected:

  1. a حاول block handled by خطأ_صفة whose body performs no lookup at all;
  2. inside a لكل loop, a حاول block handled by خطأ_صفة whose body never uses the loop
     variable - a fixed call repeated once per name.

Exit status 1 and one line per offending program when either shape appears.
"""
import glob
import os
import re
import sys


# رسائل هذا السكربت قد تكون عربية، وطرفية ويندوز الافتراضية cp1252 فتُسقطه
# بـ UnicodeEncodeError عند أول رسالة - أي عند الفشل، وهو أسوأ موضع للسقوط.
# الإخراج UTF-8 مع بديل، مرة واحدة هنا لا عند كل طباعة.
try:
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
except Exception:
    pass
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'tests', 'conformance')


def blocks(lines):
    i = 0
    while i < len(lines):
        if lines[i].strip().startswith('حاول:'):
            body, j = [], i + 1
            while j < len(lines) and not lines[j].strip().startswith('خلل'):
                body.append(lines[j])
                j += 1
            yield i, body, (lines[j].strip() if j < len(lines) else '')
            i = j
        i += 1


def loop_var_at(lines, idx):
    for j in range(idx, -1, -1):
        s = lines[j].strip()
        if s.startswith('لكل'):
            m = re.match(r'لكل\s+(\S+)\s+في\s', s)
            return m.group(1) if m else None
        if s and not lines[j].startswith(('\t', ' ')):
            return None
    return None


def _selects_with(text, var):
    """True when the loop variable chooses what is looked up: obj.<var> or obj[<var>].

    Printing the variable is not selection - that is how a loop reports a verdict it never
    measured.
    """
    return re.search(r'\.\s*' + re.escape(var) + r'\b', text) is not None or \
        re.search(r'\[\s*' + re.escape(var) + r'\s*\]', text) is not None


def main():
    bad = 0
    for path in sorted(glob.glob(os.path.join(ROOT, '*.alif'))):
        lines = open(path, encoding='utf-8').read().split('\n')
        for idx, body, handler in blocks(lines):
            if 'خطأ_صفة' not in handler:
                continue
            text = '\n'.join(body)
            name = os.path.basename(path)
            if not ('.' in text or '(' in text):
                print('%s:%d: asserts خطأ_صفة with no lookup in the body' % (name, idx + 1))
                bad += 1
                continue
            var = loop_var_at(lines, idx)
            if var and not _selects_with(text, var):
                print('%s:%d: loop over %s but the body never selects anything with it'
                      % (name, idx + 1, var))
                bad += 1
    print('negative assertions: %s' % ('%d problem(s)' % bad if bad else 'clean'))
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
