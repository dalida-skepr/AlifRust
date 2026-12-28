# تعطيل مقصود لـconfig_globals_skip: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/config.rs'
old = '    alifRustC_cfgGlobalVars(cfg);'
new = '    // skipped'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): config_globals_skip' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))


# علامة تُثبت أن الشيفرة المعطّلة وصلت إلى الحزمة المبنية فعلًا:
# وجود الرمز في libalif_runtime.a دليل قاطع، وغيابه يعني أن القياس على نسخة قديمة.
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_config_globals_skip: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)
