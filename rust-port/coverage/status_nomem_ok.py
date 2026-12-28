# تعطيل مقصود لـstatus_nomem_ok: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/status.rs'
old = '    alifRustStatus_error(out, NO_MEMORY_MSG.as_ptr() as *const c_char);'
new = '    alifRustStatus_ok(out);\n    let _ = NO_MEMORY_MSG;'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): status_nomem_ok' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))


# علامة تُثبت أن الشيفرة المعطّلة وصلت إلى الحزمة المبنية فعلًا:
# وجود الرمز في libalif_runtime.a دليل قاطع، وغيابه يعني أن القياس على نسخة قديمة.
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_status_nomem_ok: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)
