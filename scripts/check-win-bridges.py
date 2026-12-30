#!/usr/bin/env python3
"""كل ملف جسور/switch يترجمه لينكس لازم يكون في مشروع ويندوز، وإلا الرموز تبقى غير محلولة.

`linuxBuild/Makefile` يأخذ `rust-port/objects/*.cpp` بـwildcard، فانقسام `bridges.cpp`
إلى سبعة ملفات دخل لينكس بلا تعديل. `winBuild/AlifCore.vcxproj` قائمة صريحة، فبقيت على
الملف القديم وحده: ربط ويندوز طلع بـ١٠٥ رمزًا غير محلول (`alifRustC_objects_isTypeType`،
`callOneArg`، `longDigitCount` …) وليس فيه عيب في الكود المنقول.

القاعدة: **ما يترجمه لينكس يترجمه ويندوز.** مجموعة «ما يترجمه لينكس» مشتقة من الربط
نفسه (`libalif_<crate>.a` في Makefile.in)، لا من قائمة محفوظة - فكريت غير موصول
(مثل `dtoa` اليوم) يُتخطّى بسبب مطبوع، ولا يمرّ صامتًا.

الخروج: 0 كل الملفات الموصولة مذكورة، 1 ملف ناقص، 2 تعذّر الفحص.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MK = os.path.join(ROOT, 'linuxBuild', 'Makefile.in')
PROJECTS = ['AlifCore.vcxproj', 'FreezeModule.vcxproj']


def main():
    paths = [MK] + [os.path.join(ROOT, 'winBuild', p) for p in PROJECTS]
    for p in paths:
        if not os.path.isfile(p):
            print('check-win-bridges: missing %s' % p, file=sys.stderr)
            return 2
    mk = open(MK, encoding='utf-8').read()
    vcx = {p: open(os.path.join(ROOT, 'winBuild', p), encoding='utf-8').read() for p in PROJECTS}
    linked = set(re.findall(r'libalif_([a-z0-9_]+)\.a', mk))

    missing = []
    skipped = []
    rust = os.path.join(ROOT, 'rust-port')
    for crate in sorted(os.listdir(rust)):
        d = os.path.join(rust, crate)
        if not os.path.isdir(d):
            continue
        files = [f for f in sorted(os.listdir(d))
                 if f.endswith('.cpp') and (f.startswith('bridges') or f.startswith('switch')
                                            or f == 'shim.cpp')]
        if not files:
            continue
        crate_name = crate.replace('-', '_')
        if crate_name not in linked:
            skipped.append(crate)
            continue
        for f in files:
            needle = '..\\rust-port\\%s\\%s' % (crate, f)
            for proj in PROJECTS:
                if needle not in vcx[proj]:
                    missing.append('%s: rust-port/%s/%s' % (proj, crate, f))

    for s in skipped:
        print('check-win-bridges: skipped crate %s (no libalif_%s.a in the Linux link)'
              % (s, s.replace('-', '_')))
    if missing:
        print('FATAL: %d bridge file(s) build on Linux and are missing from a Windows project:'
              % len(missing), file=sys.stderr)
        for m in missing:
            print('  rust-port/%s' % m, file=sys.stderr)
        print('  A bridge file the project does not compile leaves every symbol it defines '
              'unresolved at link time, with nothing wrong in the ported code.', file=sys.stderr)
        return 1
    print('check-win-bridges: every wired bridge file is in the Windows project')
    return 0


if __name__ == '__main__':
    sys.exit(main())
