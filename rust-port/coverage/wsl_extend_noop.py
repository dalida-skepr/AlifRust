# تعطيل مقصود لـwsl_extend_noop: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/wstrlist.rs'
old = '    let len2 = alifRustC_wslLength(list2);'
new = '    let len2: i64 = 0;\n    let _ = alifRustC_wslLength(list2);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): wsl_extend_noop' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
