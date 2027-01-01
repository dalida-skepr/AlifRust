#!/usr/bin/env python3
"""List symbols defined in more than one bridge file, per language.

Why this exists: five link lines carry `--allow-multiple-definition`
(RUSTC_LIBS, RUSTE_LIBS, TYPES_LIBS, USTR_LIBS, OBJECTS_LIBS) because the
`*_switch.o` mechanism deliberately replaces a C++ object with a Rust object of
the same name and relies on link order. The linker therefore cannot report a
duplicate in those paths, so the duplicate class that broke CI on 30 December
(`alifRustC_tupleSize` in both `modules/bridges.cpp` and `ustr/bridges.cpp`) has
to be found by reading the sources.

This is a report, not a gate: a symbol in two files is a question ("which
compile path builds each file?"), not automatically a defect.
"""
import re
import sys
from pathlib import Path

CPP_DEF = re.compile(r'^\s*(?:extern\s+"C"\s+)?[A-Za-z_][\w \*&:<>,]*?\b(alifRustC_\w+|alifRust\w+)\s*\(', re.M)
RS_DEF = re.compile(r'^\s*pub\s+(?:unsafe\s+)?extern\s+"C"\s+fn\s+(\w+)', re.M)
RS_ANY = re.compile(r'^\s*(?:pub\s+)?(?:unsafe\s+)?fn\s+(alifRust\w+)', re.M)
# زوج المنصّة: واحد فقط يُصرَّف في أي بناء، فلا يُعدّ تكرارًا.
PLATFORM_PAIR = re.compile(r'_(posix|win|win32|linux|darwin)\.cpp$')


# مجلدات ليست مصدرًا: `rglob('*')` كان يقرأ كل `.cpp`/`.rs` تحت `target/` و`.git/`
# أيضًا - ١٣.٢ ثانية على شجرة نظيفة، معظمها في ملفات مولَّدة. تُقطع من المشي بدل
# أن تُقرأ ثم تُطرح: القراءة هي الكلفة.
SKIP_DIRS = {'.git', 'target', 'build', 'dist', 'node_modules', '__pycache__',
             'linuxBuild', 'winBuild'}


def _walk(root: Path):
    import os
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
        for name in filenames:
            yield Path(dirpath) / name


def scan(root: Path):
    where = {}
    for p in _walk(root):
        # كل `.cpp` لا ملفات الجسور وحدها: التعريف المكرَّر يظهر في `bridges_numeric.cpp`
        # أو `bridges_abstract.cpp` أو في ملف مصدر عادي، والأداة التي ترى نصف الحالة
        # تُطمئن كذبًا - وهي أسوأ من أداة غائبة.
        # ويُستثنى زوج المنصّة (`*_posix.cpp` / `*_win.cpp`): يُصرَّف واحد منهما فقط،
        # فالتكرار بينهما ليس تكرارًا في أي بناء.
        if p.suffix == '.cpp' and not PLATFORM_PAIR.search(p.name):
            text = p.read_text(encoding='utf-8', errors='ignore')
            for line in text.split('\n'):
                if '{' not in line or line.rstrip().endswith(';'):
                    continue
                for m in CPP_DEF.finditer(line):
                    where.setdefault(m.group(1), set()).add(str(p.relative_to(root)))
        elif p.suffix == '.rs':
            text = p.read_text(encoding='utf-8', errors='ignore')
            in_extern = 0
            for line in text.split('\n'):
                stripped = line.strip()
                if re.match(r'^extern\s+"C"\s*\{$', stripped):
                    in_extern += 1
                    continue
                if in_extern and stripped == '}':
                    in_extern -= 1
                    continue
                # A declaration inside `extern "C" { ... }` is not a definition.
                if in_extern or stripped.endswith(';'):
                    continue
                for rx in (RS_DEF, RS_ANY):
                    for m in rx.finditer(line):
                        where.setdefault(m.group(1), set()).add(str(p.relative_to(root)))
    return where


def main():
    root = Path(sys.argv[1] if len(sys.argv) > 1 else '.')
    where = scan(root)
    dups = {k: v for k, v in where.items() if len(v) > 1}
    if not dups:
        print('no symbol is defined in more than one bridge file')
        return 0
    print(f'{len(dups)} symbols defined in more than one bridge file '
          f'(each one is a question: which compile path builds each file?):')
    for k in sorted(dups):
        print(f'  {k}: ' + ', '.join(sorted(dups[k])))
    return 0


if __name__ == '__main__':
    sys.exit(main())
