# تعطيل مقصود لـstatus_error_ok: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/status.rs'
old = '    alifRustC_statusSetType(out, TYPE_ERROR);'
new = '    alifRustC_statusSetType(out, TYPE_OK);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): status_error_ok' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
