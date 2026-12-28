# تعطيل مقصود لـstatus_exception_true: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/status.rs'
old = '    (alifRustC_statusType(s) != TYPE_OK) as c_int'
new = '    1 as c_int'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): status_exception_true' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))


# علامة تُثبت أن الشيفرة المعطّلة وصلت إلى الحزمة المبنية فعلًا:
# وجود الرمز في libalif_runtime.a دليل قاطع، وغيابه يعني أن القياس على نسخة قديمة.
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_status_exception_true: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)
