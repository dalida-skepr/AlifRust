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
