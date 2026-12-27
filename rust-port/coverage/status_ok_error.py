# تعطيل مقصود لـstatus_ok_error: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/status.rs'
old = 'pub unsafe extern "C" fn alifRustStatus_ok(out: P) {\n    alifRustC_statusClear(out);\n    alifRustC_statusSetType(out, TYPE_OK);'
new = 'pub unsafe extern "C" fn alifRustStatus_ok(out: P) {\n    alifRustC_statusClear(out);\n    alifRustC_statusSetType(out, TYPE_ERROR);'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): status_ok_error' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
