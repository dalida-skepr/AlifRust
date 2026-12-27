# تعطيل مقصود لـsysexit_not_matched: يُطبَّق على نسخة نظيفة من المصدر.
import sys
path = 'rust-port/runtime/src/run.rs'
old = '    if alifRustC_runExceptionMatchesSystemExit() == 0 {\n        return 0;\n    }'
new = '    if true {\n        return 0;\n    }'
s = open(path, encoding='utf-8').read()
if s.count(old) != 1:
    print('ANCHOR NOT FOUND (%d matches): sysexit_not_matched' % s.count(old), file=sys.stderr)
    sys.exit(1)
open(path, 'w', encoding='utf-8').write(s.replace(old, new, 1))
s = open(path, encoding='utf-8').read()
s += '\n#[no_mangle]\npub static SABOTAGE_sysexit_not_matched: u8 = 0;\n'
open(path, 'w', encoding='utf-8').write(s)
