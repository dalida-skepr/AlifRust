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


# علامة تُثبت أن الشيفرة المعطّلة وصلت إلى الحزمة المبنية فعلًا:
# وجود الرمز في libalif_runtime.a دليل قاطع، وغيابه يعني أن القياس على نسخة قديمة.
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_status_ok_error: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)
