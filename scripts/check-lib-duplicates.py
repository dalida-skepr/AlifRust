#!/usr/bin/env python3
"""يفشل إذا عرّفت مكتبة ثابتة الرمز نفسه أكثر من مرة.

MSBuild لا يفحص التكرار داخل مكتبة ثابتة: الرابط لا يرى إلا الأعضاء التي
تُسحب. لذلك تبقى التعريفات المزدوجة كامنة في AlifCore.lib حتى لحظة ربط أول
برنامج، فتظهر كلها دفعة واحدة. هذا الفحص يقرأ `dumpbin /symbols` ويعدّ
التعريفات (لا الاستخدامات) لكل رمز.

الاستخدام:
    python3 scripts/check-lib-duplicates.py x64/Release/AlifCore.lib

يُطبع ملخص دائمًا. إذا لم يُقرأ أي رمز معرَّف فالنتيجة غير حاسمة ولا يُفشل
البناء، لأن صيغة dumpbin قد تتغيّر وتلك مشكلة في الفحص لا في المكتبة.
"""

import os
import re
import subprocess
import sys
from collections import defaultdict


# رسائل هذا السكربت قد تكون عربية، وطرفية ويندوز الافتراضية cp1252 فتُسقطه
# بـ UnicodeEncodeError عند أول رسالة - أي عند الفشل، وهو أسوأ موضع للسقوط.
# الإخراج UTF-8 مع بديل، مرة واحدة هنا لا عند كل طباعة.
try:
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
except Exception:
    pass
# سطر تعريف خارجي: عمود المقطع SECT<n> ثم External ثم الاسم بعد |
DEFINED = re.compile(r'\bSECT\d+\b.*\bExternal\b.*\|\s*(\S+)')
# رأس عضو داخل المكتبة: يبدأ باسم الملف وينتهي بـ : أو يظهر بعد "Dump of file"
MEMBER = re.compile(r'^\s*(\S+\.obj)\s*:')


def main():
    if len(sys.argv) < 2:
        print('usage: check-lib-duplicates.py <lib> [<lib>...]', file=sys.stderr)
        return 2

    total = 0
    failures = 0
    for lib in sys.argv[1:]:
        try:
            dumpbin = os.environ.get('DUMPBIN', 'dumpbin')
            out = subprocess.run([dumpbin, '/nologo', '/symbols', lib],
                                 capture_output=True, text=True, check=True).stdout
        except (OSError, subprocess.CalledProcessError) as exc:
            print('check-lib-duplicates: %s: %s' % (lib, exc), file=sys.stderr)
            continue

        seen = defaultdict(set)
        member = '<unknown>'
        for line in out.splitlines():
            m = MEMBER.match(line)
            if m:
                member = m.group(1)
                continue
            d = DEFINED.search(line)
            if d:
                seen[d.group(1)].add(member)

        defined = sum(len(v) for v in seen.values())
        total += defined
        dupes = {k: sorted(v) for k, v in seen.items() if len(v) > 1}
        print('check-lib-duplicates: %s: %d definitions, %d duplicated'
              % (lib, defined, len(dupes)))
        for name in sorted(dupes):
            print('  DUPLICATE %s in %s' % (name, ', '.join(dupes[name])))
        failures += len(dupes)

    if total == 0:
        print('check-lib-duplicates: read no definitions - inconclusive, not failing')
        return 0
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
