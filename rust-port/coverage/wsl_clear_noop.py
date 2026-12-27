# تعطيل مقصود لـwsl_clear_noop: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/wstrlist.rs'
old = 'pub unsafe extern "C" fn alifRustWStringList_clear(list: P) {'
new = 'pub unsafe extern "C" fn alifRustWStringList_clear(list: P) {\n    if true { return; }'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): wsl_clear_noop' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
